use crate::binding::Binding;
use crate::event::EventHandler;

/// Rappresentazione compilata del template di un componente.
pub struct View<S> {
    /// Markup HTML statico con marcatori `<!--vust-->` e `data-vust-ref`.
    pub static_html: &'static str,
    /// Elenco ordinato dei binding reattivi.
    pub bindings: Vec<Binding<S>>,
    /// Elenco ordinato degli event listener.
    pub handlers: Vec<EventHandler<S>>,
}

impl<S> View<S> {
    /// Crea una vista puramente statica senza binding né eventi.
    pub const fn static_only(static_html: &'static str) -> Self {
        Self {
            static_html,
            bindings: Vec::new(),
            handlers: Vec::new(),
        }
    }
}