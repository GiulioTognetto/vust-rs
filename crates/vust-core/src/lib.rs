pub mod binding;
pub mod component;
pub mod event;
pub mod prelude;
pub mod reactivity;
pub mod runtime;
pub mod view;
pub mod html;
pub mod css;
pub use prelude::*;

#[cfg(test)]
mod tests {
    use super::*;

    struct Counter;

    struct CounterState {
        count: i32,
        step: i32,
        label: String,
        unrelated: &'static str,
        dirty: DirtyMask,
    }

    impl CounterState {
        const MASK_COUNT: DirtyMask = 1 << 0;
        const MASK_STEP: DirtyMask = 1 << 1;
        const MASK_LABEL: DirtyMask = 1 << 2;
        const MASK_UNRELATED: DirtyMask = 1 << 3;

        fn increment(&mut self) {
            self.count += self.step;
            self.dirty |= Self::MASK_COUNT;
        }

        fn double_step(&mut self) {
            self.step *= 2;
            self.dirty |= Self::MASK_STEP;
        }

        fn touch_unrelated(&mut self) {
            self.unrelated = "modificato";
            self.dirty |= Self::MASK_UNRELATED;
        }

        fn on_label_input(&mut self, payload: EventPayload, ctx: &mut EventCtx) {
            if let EventPayload::Input(input) = payload {
                if input.value.is_empty() {
                    ctx.prevent_default();
                    return;
                }
                self.label = input.value;
                self.dirty |= Self::MASK_LABEL;
            }
        }
    }

    impl ReactiveState for CounterState {
        fn dirty_flags(&self) -> DirtyMask {
            self.dirty
        }

        fn clear_dirty(&mut self) {
            self.dirty = CLEAN_MASK;
        }
    }

    impl Component for Counter {
        type Props = i32;
        type State = CounterState;

        fn script(initial: Self::Props) -> Self::State {
            CounterState {
                count: initial,
                step: 1,
                label: "Contatore".into(),
                unrelated: "iniziale",
                dirty: CLEAN_MASK,
            }
        }

        fn template(_state: &Self::State) -> View<Self::State> {
            View {
                static_html: "<div><p><!--vust--></p><span><!--vust--></span><h1><!--vust--></h1><button data-vust-ref>+</button><button data-vust-ref>2x</button><button data-vust-ref>noop</button><input data-vust-ref /></div>",
                bindings: vec![
                    Binding {
                        node_index: 0,
                        target: BindingTarget::Text,
                        mask: CounterState::MASK_COUNT,
                        eval: |s| s.count.to_string(),
                    },
                    Binding {
                        node_index: 1,
                        target: BindingTarget::Text,
                        mask: CounterState::MASK_COUNT | CounterState::MASK_STEP,
                        eval: |s| format!("prossimo: {}", s.count + s.step),
                    },
                    Binding {
                        node_index: 2,
                        target: BindingTarget::Text,
                        mask: CounterState::MASK_LABEL,
                        eval: |s| s.label.clone(),
                    },
                ],
                handlers: vec![
                    EventHandler {
                        node_index: 3,
                        event_name: "click",
                        modifiers: EventModifiers::new(),
                        callback: EventCallback::Simple(CounterState::increment),
                    },
                    EventHandler {
                        node_index: 4,
                        event_name: "click",
                        modifiers: EventModifiers::new(),
                        callback: EventCallback::Simple(CounterState::double_step),
                    },
                    EventHandler {
                        node_index: 5,
                        event_name: "click",
                        modifiers: EventModifiers::new(),
                        callback: EventCallback::Simple(CounterState::touch_unrelated),
                    },
                    EventHandler {
                        node_index: 6,
                        event_name: "input",
                        modifiers: EventModifiers::new(),
                        callback: EventCallback::WithPayload(CounterState::on_label_input),
                    },
                ],
            }
        }

        fn style() -> &'static str {
            "div { display: flex; }"
        }
    }

    #[test]
    fn selective_bitmask_updates_only_dependent_nodes() {
        let mut instance = ComponentInstance::<Counter>::new(10);

        let init = instance.initial_patches();
        assert_eq!(init.len(), 3);
        assert_eq!(init[0].value, "10");
        assert_eq!(init[1].value, "prossimo: 11");
        assert_eq!(init[2].value, "Contatore");
        assert_eq!(instance.state.dirty_flags(), CLEAN_MASK);

        let res = instance.dispatch_event(1, EventPayload::None);
        assert_eq!(res.patches.len(), 1);
        assert_eq!(res.patches[0].node_index, 1);
        assert_eq!(res.patches[0].value, "prossimo: 12");

        let res = instance.dispatch_event(2, EventPayload::None);
        assert!(res.patches.is_empty());

        let res = instance.dispatch_event(0, EventPayload::None);
        assert_eq!(res.patches.len(), 2);
        assert_eq!(res.patches[0].value, "12");
        assert_eq!(res.patches[1].value, "prossimo: 14");
    }

    #[test]
    fn payload_events_and_imperative_ctx() {
        let mut instance = ComponentInstance::<Counter>::new(0);
        instance.initial_patches();

        let empty_input = EventPayload::Input(InputEventData {
            value: String::new(),
            checked: false,
        });
        let res = instance.dispatch_event(3, empty_input);
        assert!(res.ctx.prevent_default);
        assert!(res.patches.is_empty());

        let valid_input = EventPayload::Input(InputEventData {
            value: "Nuovo titolo".into(),
            checked: false,
        });
        let res = instance.dispatch_event(3, valid_input);
        assert!(!res.ctx.prevent_default);
        assert_eq!(res.patches.len(), 1);
        assert_eq!(res.patches[0].node_index, 2);
        assert_eq!(res.patches[0].value, "Nuovo titolo");
    }

    #[test]
    fn deterministic_scope_hash() {
        let h1 = scope_hash("Counter");
        let h2 = scope_hash("Counter");
        let h3 = scope_hash("OtherComponent");
        assert_eq!(h1, h2);
        assert_ne!(h1, h3);
    }
}