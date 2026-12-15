use wasm_bindgen::JsCast;
use web_sys::{
    AddEventListenerOptions, Event, HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement,
    KeyboardEvent, MouseEvent, Node,
};
use vust_core::{
    EventCtx, EventModifiers, EventPayload, InputEventData, KeyboardEventData, MouseEventData,
};

pub fn apply_static_modifiers(event: &Event, modifiers: EventModifiers) {
    if modifiers.prevent_default {
        event.prevent_default();
    }
    if modifiers.stop_propagation {
        event.stop_propagation();
    }
}

pub fn apply_runtime_ctx(event: &Event, ctx: EventCtx) {
    if ctx.prevent_default {
        event.prevent_default();
    }
    if ctx.stop_propagation {
        event.stop_propagation();
    }
}

pub fn build_listener_options(modifiers: EventModifiers) -> AddEventListenerOptions {
    let opts = AddEventListenerOptions::new();
    opts.set_once(modifiers.once);
    opts.set_capture(modifiers.capture);
    opts
}

pub fn extract_payload(event_name: &str, event: &Event) -> EventPayload {
    match event_name {
        "click" | "dblclick" | "mousedown" | "mouseup" | "mousemove" | "mouseenter"
        | "mouseleave" => {
            if let Some(me) = event.dyn_ref::<MouseEvent>() {
                EventPayload::Mouse(MouseEventData {
                    client_x: me.client_x() as f64,
                    client_y: me.client_y() as f64,
                    button: me.button(),
                    ctrl_key: me.ctrl_key(),
                    shift_key: me.shift_key(),
                    alt_key: me.alt_key(),
                    meta_key: me.meta_key(),
                })
            } else {
                EventPayload::None
            }
        }
        "keydown" | "keyup" | "keypress" => {
            if let Some(ke) = event.dyn_ref::<KeyboardEvent>() {
                EventPayload::Keyboard(KeyboardEventData {
                    key: ke.key(),
                    code: ke.code(),
                    ctrl_key: ke.ctrl_key(),
                    shift_key: ke.shift_key(),
                    alt_key: ke.alt_key(),
                    meta_key: ke.meta_key(),
                    repeat: ke.repeat(),
                })
            } else {
                EventPayload::None
            }
        }
        "input" | "change" => extract_input_payload(event),
        _ => EventPayload::None,
    }
}

fn extract_input_payload(event: &Event) -> EventPayload {
    let Some(target) = event.target() else {
        return EventPayload::None;
    };

    if let Some(input) = target.dyn_ref::<HtmlInputElement>() {
        return EventPayload::Input(InputEventData {
            value: input.value(),
            checked: input.checked(),
        });
    }
    if let Some(textarea) = target.dyn_ref::<HtmlTextAreaElement>() {
        return EventPayload::Input(InputEventData {
            value: textarea.value(),
            checked: false,
        });
    }
    if let Some(select) = target.dyn_ref::<HtmlSelectElement>() {
        return EventPayload::Input(InputEventData {
            value: select.value(),
            checked: false,
        });
    }

    EventPayload::None
}

pub fn attach_listener(
    node: &Node,
    event_name: &str,
    modifiers: EventModifiers,
    callback: &js_sys::Function,
) {
    let opts = build_listener_options(modifiers);
    let _ = node.add_event_listener_with_callback_and_add_event_listener_options(
        event_name, callback, &opts,
    );
}