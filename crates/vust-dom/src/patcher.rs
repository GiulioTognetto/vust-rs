use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlInputElement, Node};
use vust_core::{BindingTarget, DomPatch};

pub fn apply_patches(nodes: &[Node], patches: &[DomPatch]) {
    for patch in patches {
        let Some(node) = nodes.get(patch.node_index) else {
            continue;
        };

        match patch.target {
            BindingTarget::Text => {
                node.set_text_content(Some(&patch.value));
            }
            BindingTarget::Attribute(attr) => {
                if let Some(el) = node.dyn_ref::<Element>() {
                    if attr == "value" {
                        if let Some(input) = el.dyn_ref::<HtmlInputElement>() {
                            input.set_value(&patch.value);
                        }
                    }
                    let _ = el.set_attribute(attr, &patch.value);
                }
            }
            BindingTarget::BooleanAttribute(attr) => {
                if let Some(el) = node.dyn_ref::<Element>() {
                    let is_truthy = !patch.value.is_empty() && patch.value != "false";
                    if is_truthy {
                        let _ = el.set_attribute(attr, "");
                    } else {
                        let _ = el.remove_attribute(attr);
                    }
                }
            }
        }
    }
}