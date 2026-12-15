use crate::binding::BindingTarget;
use crate::component::Component;
use crate::event::{EventCallback, EventCtx, EventPayload};
use crate::reactivity::{ALL_DIRTY_MASK, CLEAN_MASK, ReactiveState};
use crate::view::View;

/// Singola mutazione calcolata dal runtime da applicare al backend di rendering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomPatch {
    pub node_index: usize,
    pub target: BindingTarget,
    pub value: String,
}

/// Risultato dell'esecuzione di un evento: patch DOM da applicare ed eventuali azioni sul flusso dell'evento.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct DispatchResult {
    pub patches: Vec<DomPatch>,
    pub ctx: EventCtx,
}

/// Istanza viva di un componente, completamente agnostica dal backend DOM.
pub struct ComponentInstance<C: Component> {
    pub state: C::State,
    pub view: View<C::State>,
}

impl<C: Component> ComponentInstance<C> {
    /// Istanzia il componente eseguendo `script(props)` e costruendo la `View` iniziale.
    pub fn new(props: C::Props) -> Self {
        let state = C::script(props);
        let view = C::template(&state);
        Self { state, view }
    }

    /// Esegue il primo flush completo di tutti i binding al momento del mount.
    pub fn initial_patches(&mut self) -> Vec<DomPatch> {
        let patches = self.collect_patches(ALL_DIRTY_MASK);
        self.state.clear_dirty();
        patches
    }

    /// Invoca l'event handler all'indice `handler_index` con il relativo `EventPayload`,
    /// valuta la bitmask risultante e restituisce le sole patch DOM necessarie.
    pub fn dispatch_event(
        &mut self,
        handler_index: usize,
        payload: EventPayload,
    ) -> DispatchResult {
        let mut ctx = EventCtx::default();

        if let Some(handler) = self.view.handlers.get(handler_index) {
            match handler.callback {
                EventCallback::Simple(cb) => cb(&mut self.state),
                EventCallback::WithPayload(cb) => cb(&mut self.state, payload, &mut ctx),
            }
        }

        let flags = self.state.dirty_flags();
        if flags == CLEAN_MASK {
            return DispatchResult {
                patches: Vec::new(),
                ctx,
            };
        }

        let patches = self.collect_patches(flags);
        self.state.clear_dirty();

        DispatchResult { patches, ctx }
    }

    fn collect_patches(&self, active_mask: u64) -> Vec<DomPatch> {
        let mut patches = Vec::new();
        for binding in &self.view.bindings {
            if (active_mask & binding.mask) != 0 {
                patches.push(DomPatch {
                    node_index: binding.node_index,
                    target: binding.target,
                    value: (binding.eval)(&self.state),
                });
            }
        }
        patches
    }
}