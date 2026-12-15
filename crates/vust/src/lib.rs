pub use vust_core::{
    ALL_DIRTY_MASK, Binding, BindingTarget, CLEAN_MASK, Component, ComponentInstance, DirtyMask,
    DispatchResult, DomPatch, EventCallback, EventCtx, EventHandler, EventModifiers,
    EventPayload, InputEventData, KeyboardEventData, MouseEventData, ReactiveState, View,
    scope_hash,
};
pub use vust_macro::{component, global_css, scoped_css, state, view};

pub mod prelude {
    pub use crate::{
        CLEAN_MASK, Component, DirtyMask, EventCtx, EventPayload, InputEventData,
        KeyboardEventData, MouseEventData, ReactiveState, View, component, global_css, mount,
        mount_to, mount_to_body, scoped_css, state, view,
    };
}

#[doc(hidden)]
pub mod __private {
    pub use vust_core::{
        ALL_DIRTY_MASK, Binding, BindingTarget, CLEAN_MASK, DirtyMask, EventCallback,
        EventHandler, EventModifiers, IntoEventCallback, ReactiveState, View, css, html,
    };
    pub use vust_macro::{__vust_scoped_css_internal, __vust_view_internal};
}

#[cfg(target_arch = "wasm32")]
pub use vust_dom::{mount, mount_to, mount_to_body};

#[cfg(not(target_arch = "wasm32"))]
pub fn mount<C: Component>(_target: &(), _props: C::Props) {
    unimplemented!("`vust::mount` is only available on `wasm32` targets");
}

#[cfg(not(target_arch = "wasm32"))]
pub fn mount_to<C: Component<Props = ()>>(_selector: &str) {
    unimplemented!("`vust::mount_to` is only available on `wasm32` targets");
}

#[cfg(not(target_arch = "wasm32"))]
pub fn mount_to_body<C: Component<Props = ()>>() {
    unimplemented!("`vust::mount_to_body` is only available on `wasm32` targets");
}

#[cfg(not(target_arch = "wasm32"))]
#[doc(hidden)]
pub fn __serve_pkg(pkg_name: &str, addr: &str, title: &str, selector: &str) {
    vust_server::serve(pkg_name, addr, title, selector);
}

#[macro_export]
macro_rules! app {
    ($component:ty) => {
        $crate::app!($component, addr = "127.0.0.1:8080", selector = "#app");
    };
    ($component:ty, addr = $addr:expr) => {
        $crate::app!($component, addr = $addr, selector = "#app");
    };
    ($component:ty, addr = $addr:expr, selector = $selector:expr) => {
        #[cfg(target_arch = "wasm32")]
        {
            $crate::mount_to::<$component>($selector);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            $crate::__serve_pkg(env!("CARGO_PKG_NAME"), $addr, stringify!($component), $selector);
        }
    };
}