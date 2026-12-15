use wasm_bindgen::JsCast;
use web_sys::{Document, DocumentFragment, Element, HtmlTemplateElement, Node, Text};

pub struct ClonedTemplate {
    pub fragment: DocumentFragment,
    pub dynamic_nodes: Vec<Node>,  // Unified array matching macro's node_index order
}

pub fn instantiate_template(document: &Document, static_html: &str) -> ClonedTemplate {
    let template: HtmlTemplateElement = document
        .create_element("template")
        .expect("failed to create <template>")
        .unchecked_into();

    template.set_inner_html(static_html);

    let fragment: DocumentFragment = template
        .content()
        .clone_node_with_deep(true)
        .expect("failed to clone template content")
        .unchecked_into();

    let mut dynamic_nodes = Vec::new();
    collect_nodes(&fragment, document, &mut dynamic_nodes);

    ClonedTemplate {
        fragment,
        dynamic_nodes,
    }
}

fn collect_nodes(node: &Node, document: &Document, out: &mut Vec<Node>) {
    // First check the current node
    if node.node_type() == Node::COMMENT_NODE {
        if node.node_value().as_deref() == Some("vust") {
            // Replace comment node with an empty text node so set_text_content works correctly
            let text_node: Text = document.create_text_node("");
            if let Some(parent) = node.parent_node() {
                let _ = parent.replace_child(&text_node, node);
            }
            out.push(text_node.into());
            return;
        }
    } else if let Some(el) = node.dyn_ref::<Element>() {
        if el.has_attribute("data-vust-ref") {
            let _ = el.remove_attribute("data-vust-ref");
            out.push(node.clone());
        }
    }

    // Then recurse into children (depth-first, matching macro emission order)
    let children = node.child_nodes();
    let len = children.length();
    for i in 0..len {
        if let Some(child) = children.item(i) {
            collect_nodes(&child, document, out);
        }
    }
}