use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::spanned::Spanned;
use syn::visit_mut::{self, VisitMut};
use syn::{
    ExprStruct, FnArg, Ident, ImplItem, ItemImpl, LitFloat, LitInt, LitStr, Macro, Result, Token,
    Type, braced, parse_quote,
};

pub const fn compute_scope_id(name: &str) -> u32 {
    let bytes = name.as_bytes();
    let mut hash: u32 = 0x811c_9dc5;
    let mut i = 0;
    while i < bytes.len() {
        hash ^= bytes[i] as u32;
        hash = hash.wrapping_mul(0x0100_0193);
        i += 1;
    }
    hash
}

pub fn scope_attribute(name: &str) -> String {
    format!("data-v-{:08x}", compute_scope_id(name))
}

pub fn scope_css_string(raw_css: &str, scope_attr: &str) -> String {
    let mut out = String::with_capacity(raw_css.len() + 64);
    let selector_suffix = format!("[{scope_attr}]");

    for block in raw_css.split('}') {
        let trimmed = block.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some((selectors, body)) = trimmed.split_once('{') {
            if selectors.trim().starts_with('@') {
                out.push_str(selectors.trim());
                out.push('{');
                out.push_str(body.trim());
                out.push('}');
                continue;
            }
            let scoped_selectors: Vec<String> = selectors
                .split(',')
                .map(|sel| format!("{}{}", sel.trim(), selector_suffix))
                .collect();
            out.push_str(&scoped_selectors.join(", "));
            out.push_str(" { ");
            out.push_str(body.trim());
            out.push_str(" } ");
        }
    }
    out
}

pub struct ScopedCssInput {
    pub scope_attr: String,
    pub rules: Vec<CssRule>,
}

pub struct CssRule {
    pub selector: String,
    pub declarations: Vec<(Ident, String, String)>,
}

impl Parse for ScopedCssInput {
    fn parse(input: ParseStream) -> Result<Self> {
        let scope_lit: LitStr = input.parse()?;
        input.parse::<Token![=>]>()?;

        let mut rules = Vec::new();
        while !input.is_empty() {
            rules.push(input.parse()?);
        }

        Ok(ScopedCssInput {
            scope_attr: scope_lit.value(),
            rules,
        })
    }
}

impl Parse for CssRule {
    fn parse(input: ParseStream) -> Result<Self> {
        let selector = if input.peek(LitStr) {
            input.parse::<LitStr>()?.value()
        } else {
            let ident = Ident::parse_any(input)?;
            ident.to_string().trim_start_matches("r#").to_string()
        };

        let content;
        braced!(content in input);

        let mut declarations = Vec::new();
        while !content.is_empty() {
            let prop_ident = Ident::parse_any(&content)?;
            let prop_name = prop_ident
                .to_string()
                .trim_start_matches("r#")
                .replace('_', "-");

            content.parse::<Token![:]>()?;
            let val_str = parse_css_value(&content)?;

            declarations.push((prop_ident, prop_name, val_str));

            if content.peek(Token![,]) {
                content.parse::<Token![,]>()?;
            } else {
                break;
            }
        }

        Ok(CssRule {
            selector,
            declarations,
        })
    }
}

fn parse_css_value(input: ParseStream) -> Result<String> {
    if input.peek(LitStr) {
        return Ok(input.parse::<LitStr>()?.value());
    }

    if input.peek(LitInt) || input.peek(LitFloat) {
        let num = if input.peek(LitInt) {
            input.parse::<LitInt>()?.base10_digits().to_string()
        } else {
            input.parse::<LitFloat>()?.base10_digits().to_string()
        };

        if input.peek(Token![%]) {
            input.parse::<Token![%]>()?;
            return Ok(format!("{num}%"));
        }

        if input.peek(Ident) {
            let unit_ident: Ident = input.parse()?;
            let unit = unit_ident.to_string();
            return match unit.as_str() {
                "px" | "rem" | "em" | "vh" | "vw" | "vmin" | "vmax" | "ch" | "ex" | "s" | "ms"
                | "fr" | "deg" | "rad" | "turn" => Ok(format!("{num}{unit}")),
                _ => Err(syn::Error::new_spanned(
                    unit_ident,
                    format!("unknown CSS unit `{unit}`"),
                )),
            };
        }

        return Ok(num);
    }

    if input.peek(Ident::peek_any) {
        let ident = Ident::parse_any(input)?;
        return Ok(ident.to_string().trim_start_matches("r#").replace('_', "-"));
    }

    Err(input.error("expected CSS value (e.g. `12 px`, `1.5 rem`, `\"#f3efe6\"`, `flex`)"))
}

pub fn expand_scoped_css(input: ScopedCssInput) -> Result<TokenStream> {
    let mut raw_css = String::new();
    let mut prop_checks = Vec::new();

    for rule in &input.rules {
        raw_css.push_str(&rule.selector);
        raw_css.push_str(" { ");
        for (prop_ident, prop_name, val) in &rule.declarations {
            let span = prop_ident.span();
            prop_checks.push(quote_spanned! { span =>
                ::vust::__private::css::check_prop(::vust::__private::css::props::#prop_ident);
            });
            raw_css.push_str(prop_name);
            raw_css.push_str(": ");
            raw_css.push_str(val);
            raw_css.push_str("; ");
        }
        raw_css.push_str("} ");
    }

    let scoped = scope_css_string(&raw_css, &input.scope_attr);
    Ok(quote! {
        {
            #(#prop_checks)*
            #scoped
        }
    })
}

struct ComponentMacroInjector {
    state_ty: Type,
    scope_attr: String,
}

impl VisitMut for ComponentMacroInjector {
    fn visit_macro_mut(&mut self, mac: &mut Macro) {
        let span = mac.span();
        if mac.path.is_ident("view") {
            let state_ty = &self.state_ty;
            let scope = &self.scope_attr;
            let tokens = &mac.tokens;
            mac.path = parse_quote!(::vust::__private::__vust_view_internal);
            mac.tokens = quote_spanned! { span => #state_ty, #scope => #tokens };
        } else if mac.path.is_ident("scoped_css") {
            let scope = &self.scope_attr;
            let tokens = &mac.tokens;
            mac.path = parse_quote!(::vust::__private::__vust_scoped_css_internal);
            mac.tokens = quote_spanned! { span => #scope => #tokens };
        }
        visit_mut::visit_macro_mut(self, mac);
    }
}

struct StateLiteralInjector {
    state_ident: String,
}

impl VisitMut for StateLiteralInjector {
    fn visit_expr_struct_mut(&mut self, expr: &mut ExprStruct) {
        let is_state_struct = expr
            .path
            .segments
            .last()
            .map(|seg| seg.ident == self.state_ident)
            .unwrap_or(false);

        if is_state_struct && expr.rest.is_none() {
            let has_dirty = expr.fields.iter().any(|f| match &f.member {
                syn::Member::Named(id) => id == "__dirty",
                _ => false,
            });
            if !has_dirty {
                expr.fields.push(parse_quote! {
                    __dirty: ::vust::__private::CLEAN_MASK
                });
            }
        }
        visit_mut::visit_expr_struct_mut(self, expr);
    }
}

pub fn expand_component_impl(mut item_impl: ItemImpl) -> Result<TokenStream> {
    let comp_name = match &*item_impl.self_ty {
        Type::Path(tp) => tp
            .path
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_else(|| "Component".to_string()),
        _ => "Component".to_string(),
    };

    let mut state_ty: Type = parse_quote!(());
    let mut has_props = false;
    let mut has_script = false;

    for item in &item_impl.items {
        match item {
            ImplItem::Type(assoc) => {
                if assoc.ident == "State" {
                    state_ty = assoc.ty.clone();
                } else if assoc.ident == "Props" {
                    has_props = true;
                }
            }
            ImplItem::Fn(func) if func.sig.ident == "script" => {
                has_script = true;
            }
            _ => {}
        }
    }

    if !has_props {
        item_impl.items.insert(
            0,
            parse_quote! {
                type Props = ();
            },
        );
    }

    if !has_script {
        item_impl.items.push(parse_quote! {
            fn script(_props: Self::Props) -> Self::State {
                ::core::default::Default::default()
            }
        });
    }

    let state_ident = match &state_ty {
        Type::Path(tp) => tp
            .path
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_default(),
        _ => String::new(),
    };

    for item in &mut item_impl.items {
        if let ImplItem::Fn(func) = item {
            if func.sig.ident == "template" {
                if let Some(FnArg::Typed(pat_type)) = func.sig.inputs.first() {
                    let pat = &pat_type.pat;
                    func.block.stmts.insert(0, parse_quote! { let _ = &#pat; });
                }
            } else if func.sig.ident == "script" && !state_ident.is_empty() {
                let mut lit_injector = StateLiteralInjector {
                    state_ident: state_ident.clone(),
                };
                lit_injector.visit_block_mut(&mut func.block);
            }
        }
    }

    let scope_attr = scope_attribute(&comp_name);
    let mut injector = ComponentMacroInjector {
        state_ty,
        scope_attr,
    };
    injector.visit_item_impl_mut(&mut item_impl);

    Ok(quote! { #item_impl })
}

pub struct GlobalCssInput {
    pub rules: Vec<CssRule>,
}

impl Parse for GlobalCssInput {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut rules = Vec::new();
        while !input.is_empty() {
            rules.push(input.parse()?);
        }
        Ok(GlobalCssInput { rules })
    }
}

pub fn expand_global_css(input: GlobalCssInput) -> Result<TokenStream> {
    let mut raw_css = String::new();
    let mut prop_checks = Vec::new();

    for rule in &input.rules {
        raw_css.push_str(&rule.selector);
        raw_css.push_str(" { ");
        for (prop_ident, prop_name, val) in &rule.declarations {
            let span = prop_ident.span();
            prop_checks.push(quote_spanned! { span =>
                ::vust::__private::css::check_prop(::vust::__private::css::props::#prop_ident);
            });
            raw_css.push_str(prop_name);
            raw_css.push_str(": ");
            raw_css.push_str(val);
            raw_css.push_str("; ");
        }
        raw_css.push_str("} ");
    }

    Ok(quote! {
        {
            #(#prop_checks)*
            #raw_css
        }
    })
}