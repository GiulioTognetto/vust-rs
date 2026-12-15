/// Modificatori dichiarativi applicabili agli event listener nel template (es. `on:submit.prevent`).
/// Vengono applicati da `vust-dom` direttamente sull'evento nativo prima di invocare l'handler Rust.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct EventModifiers {
    pub prevent_default: bool,
    pub stop_propagation: bool,
    pub once: bool,
    pub capture: bool,
}

impl EventModifiers {
    pub const fn new() -> Self {
        Self {
            prevent_default: false,
            stop_propagation: false,
            once: false,
            capture: false,
        }
    }
}

/// Contesto imperativo passato agli handler che necessitano di controllare la propagazione a runtime
/// (es. prevenire il submit solo se una validazione fallisce).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct EventCtx {
    pub prevent_default: bool,
    pub stop_propagation: bool,
}

impl EventCtx {
    #[inline]
    pub fn prevent_default(&mut self) {
        self.prevent_default = true;
    }

    #[inline]
    pub fn stop_propagation(&mut self) {
        self.stop_propagation = true;
    }
}

/// Dati estratti per eventi puntatore/mouse (`click`, `dblclick`, `mousedown`, `mousemove`, `mouseup`).
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct MouseEventData {
    pub client_x: f64,
    pub client_y: f64,
    pub button: i16,
    pub ctrl_key: bool,
    pub shift_key: bool,
    pub alt_key: bool,
    pub meta_key: bool,
}

/// Dati estratti per eventi tastiera (`keydown`, `keyup`, `keypress`).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct KeyboardEventData {
    pub key: String,
    pub code: String,
    pub ctrl_key: bool,
    pub shift_key: bool,
    pub alt_key: bool,
    pub meta_key: bool,
    pub repeat: bool,
}

/// Dati estratti per elementi form (`input`, `change`).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct InputEventData {
    pub value: String,
    pub checked: bool,
}

/// Payload tipizzato popolato dal backend solo per la categoria dell'evento richiesto.
#[derive(Debug, Default, Clone, PartialEq)]
pub enum EventPayload {
    #[default]
    None,
    Mouse(MouseEventData),
    Keyboard(KeyboardEventData),
    Input(InputEventData),
}

/// Firma della callback associata all'evento.
pub enum EventCallback<S> {
    /// Handler puro senza payload (es. `on:click=CounterState::increment`).
    Simple(fn(&mut S)),
    /// Handler con accesso ai dati tipizzati dell'evento e al contesto imperativo.
    WithPayload(fn(&mut S, EventPayload, &mut EventCtx)),
}

/// Collega un evento DOM a una mutazione tipizzata dello stato `&mut S`.
pub struct EventHandler<S> {
    /// Indice nell'array piatto dei nodi dinamici.
    pub node_index: usize,
    /// Nome dell'evento DOM standard (es. `"click"`, `"input"`, `"keydown"`).
    pub event_name: &'static str,
    /// Modificatori statici dichiarati nel template.
    pub modifiers: EventModifiers,
    /// Funzione da invocare quando scatta l'evento.
    pub callback: EventCallback<S>,
}

#[doc(hidden)]
pub struct SimpleHandlerMarker;

#[doc(hidden)]
pub struct PayloadHandlerMarker;

pub trait IntoEventCallback<S, Marker> {
    fn into_callback(self) -> EventCallback<S>;
}

impl<S, F> IntoEventCallback<S, SimpleHandlerMarker> for F
where
    F: Fn(&mut S) + Copy + 'static,
{
    #[inline]
    fn into_callback(self) -> EventCallback<S> {
        const {
            assert!(
                core::mem::size_of::<F>() == 0,
                "event handlers cannot capture environment variables; use state fields instead"
            );
        }
        // Sicuro perché F è ZST + Copy: un pointer nullo/dangling non viene mai dereferenziato per ZST
        fn invoke<S, F: Fn(&mut S)>(state: &mut S) {
            let f: F = unsafe { core::mem::MaybeUninit::uninit().assume_init() };
            f(state);
        }
        EventCallback::Simple(invoke::<S, F>)
    }
}

impl<S, F> IntoEventCallback<S, PayloadHandlerMarker> for F
where
    F: Fn(&mut S, EventPayload, &mut EventCtx) + Copy + 'static,
{
    #[inline]
    fn into_callback(self) -> EventCallback<S> {
        const {
            assert!(
                core::mem::size_of::<F>() == 0,
                "event handlers cannot capture environment variables; use state fields instead"
            );
        }
        fn invoke<S, F: Fn(&mut S, EventPayload, &mut EventCtx)>(
            state: &mut S,
            payload: EventPayload,
            ctx: &mut EventCtx,
        ) {
            let f: F = unsafe { core::mem::MaybeUninit::uninit().assume_init() };
            f(state, payload, ctx);
        }
        EventCallback::WithPayload(invoke::<S, F>)
    }
}