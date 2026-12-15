use std::cell::RefCell;
use std::collections::HashSet;
use web_sys::Document;
use vust_core::scope_hash;

thread_local! {
    static INJECTED_STYLES: RefCell<HashSet<u32>> = RefCell::new(HashSet::new());
}

pub fn inject_component_style(document: &Document, type_name: &str, css: &str) {
    if css.is_empty() {
        return;
    }

    let id = scope_hash(type_name);
    let already_injected = INJECTED_STYLES.with(|set| !set.borrow_mut().insert(id));
    if already_injected {
        return;
    }

    if let Some(head) = document.head() {
        let style_el = document
            .create_element("style")
            .expect("failed to create <style> element");
        let _ = style_el.set_attribute("data-vust-style", &format!("{id:08x}"));
        style_el.set_text_content(Some(css));
        let _ = head.append_child(&style_el);
    }
}