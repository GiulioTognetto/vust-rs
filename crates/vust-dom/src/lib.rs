pub mod events;
pub mod patcher;
pub mod style;
pub mod template;

use std::any::type_name;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Element, Event, Node};
use vust_core::{Component, ComponentInstance, EventCallback, EventPayload};

use crate::events::{
    apply_runtime_ctx, apply_static_modifiers, attach_listener, extract_payload,
};
use crate::patcher::apply_patches;
use crate::style::inject_component_style;
use crate::template::instantiate_template;

struct MountedComponent<C: Component> {
    core: ComponentInstance<C>,
    nodes: Vec<Node>,
}

/// Monta un componente Vust con `props` esplicite dentro l'elemento DOM `target`.
pub fn mount<C: Component>(target: &Element, props: C::Props) {
    let window = web_sys::window().expect("no global `window` exists");
    let document = window.document().expect("window has no `document`");

    inject_component_style(&document, type_name::<C>(), C::style());

    let mut core = ComponentInstance::<C>::new(props);
    let initial = core.initial_patches();

    let cloned = instantiate_template(&document, core.view.static_html);
    apply_patches(&cloned.dynamic_nodes, &initial);

    let mounted = Rc::new(RefCell::new(MountedComponent {
        core,
        nodes: cloned.dynamic_nodes,
    }));

    let handler_count = mounted.borrow().core.view.handlers.len();
    for handler_idx in 0..handler_count {
        let (node_index, event_name, modifiers, needs_payload) = {
            let m = mounted.borrow();
            let h = &m.core.view.handlers[handler_idx];
            let needs_payload = matches!(h.callback, EventCallback::WithPayload(_));
            (h.node_index, h.event_name, h.modifiers, needs_payload)
        };

        let mounted_clone = Rc::clone(&mounted);
        let closure = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
            apply_static_modifiers(&event, modifiers);

            let payload = if needs_payload {
                extract_payload(event_name, &event)
            } else {
                EventPayload::None
            };

            let mut m = mounted_clone.borrow_mut();
            let result = m.core.dispatch_event(handler_idx, payload);
            apply_runtime_ctx(&event, result.ctx);

            if !result.patches.is_empty() {
                apply_patches(&m.nodes, &result.patches);
            }
        });

        let node = &mounted.borrow().nodes[node_index];
        attach_listener(
            node,
            event_name,
            modifiers,
            closure.as_ref().unchecked_ref(),
        );
        closure.forget();
    }

    target
        .append_child(&cloned.fragment)
        .expect("failed to append mounted component to target");
}

/// Monta un componente senza props (`Props = ()`) nell'elemento corrispondente al selettore CSS (es. `"#app"`).
pub fn mount_to<C: Component<Props = ()>>(selector: &str) {
    let document = web_sys::window()
        .expect("no global `window` exists")
        .document()
        .expect("window has no `document`");
    let target = document
        .query_selector(selector)
        .expect("invalid CSS selector")
        .unwrap_or_else(|| panic!("mount target `{selector}` not found in DOM"));
    mount::<C>(&target, ());
}

/// Monta un componente senza props (`Props = ()`) direttamente dentro `document.body`.
pub fn mount_to_body<C: Component<Props = ()>>() {
    let document = web_sys::window()
        .expect("no global `window` exists")
        .document()
        .expect("window has no `document`");
    let body = document.body().expect("document has no `<body>`");
    mount::<C>(body.as_ref(), ());
}