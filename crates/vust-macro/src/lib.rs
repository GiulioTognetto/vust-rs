use proc_macro::TokenStream;
use syn::{ItemImpl, ItemStruct, parse_macro_input};

mod state;
mod style;
mod view;

#[proc_macro_attribute]
pub fn state(attr: TokenStream, item: TokenStream) -> TokenStream {
    if item.is_empty() {
        return item;
    }

    let input = match syn::parse::<ItemStruct>(item.clone()) {
        Ok(parsed) => parsed,
        Err(err) => {
            let mut out = proc_macro2::TokenStream::from(item);
            out.extend(err.to_compile_error());
            return out.into();
        }
    };

    match state::expand_state_attr(attr.into(), input) {
        Ok(tokens) => tokens.into(),
        Err(err) => {
            let mut out = proc_macro2::TokenStream::from(item);
            out.extend(err.to_compile_error());
            return out.into();
        }
    }
}

#[proc_macro]
pub fn view(_input: TokenStream) -> TokenStream {
    syn::Error::new(
        proc_macro2::Span::call_site(),
        "`view!` must be used inside a `#[component]` impl block",
    )
    .to_compile_error()
    .into()
}

#[proc_macro]
pub fn scoped_css(_input: TokenStream) -> TokenStream {
    syn::Error::new(
        proc_macro2::Span::call_site(),
        "`scoped_css!` must be used inside a `#[component]` impl block",
    )
    .to_compile_error()
    .into()
}

#[proc_macro]
pub fn global_css(input: TokenStream) -> TokenStream {
    let parsed = parse_macro_input!(input as style::GlobalCssInput);
    match style::expand_global_css(parsed) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

#[proc_macro_attribute]
pub fn component(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemImpl);
    match style::expand_component_impl(input) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

#[doc(hidden)]
#[proc_macro]
pub fn __vust_view_internal(input: TokenStream) -> TokenStream {
    let parsed = parse_macro_input!(input as view::ViewInput);
    match view::expand_view(parsed) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

#[doc(hidden)]
#[proc_macro]
pub fn __vust_scoped_css_internal(input: TokenStream) -> TokenStream {
    let parsed = parse_macro_input!(input as style::ScopedCssInput);
    match style::expand_scoped_css(parsed) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}