use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::spanned::Spanned;
use syn::{
    Expr, Ident, LitStr, Result, Token, Type, braced, bracketed, parenthesized, visit::Visit,
};

pub struct ViewInput {
    pub state_ty: Type,
    pub scope_attr: String,
    pub nodes: Vec<VNode>,
}

impl Parse for ViewInput {
    fn parse(input: ParseStream) -> Result<Self> {
        let state_ty: Type = input.parse()?;
        input.parse::<Token![,]>()?;
        let scope_lit: LitStr = input.parse()?;
        input.parse::<Token![=>]>()?;

        let mut nodes = Vec::new();
        while !input.is_empty() {
            nodes.push(input.parse()?);
        }

        Ok(Self {
            state_ty,
            scope_attr: scope_lit.value(),
            nodes,
        })
    }
}

pub enum VNode {
    Element(VElement),
    StaticText(LitStr),
    DynamicExpr(Expr),
}

pub struct VElement {
    pub tag_ident: Ident,
    pub tag_name: String,
    pub classes: Vec<String>,
    pub id: Option<String>,
    pub attrs: Vec<VAttr>,
    pub children: Vec<VNode>,
    pub span: Span,
}

pub struct VAttr {
    pub name: String,
    pub kind: AttrKind,
    pub modifiers: Vec<String>,
    pub expr: Expr,
    pub span: Span,
}

pub enum AttrKind {
    Event(String),
    Bind(String),
    BoolAttr(String),
    Normal,
}

impl Parse for VNode {
    fn parse(input: ParseStream) -> Result<Self> {
        if input.peek(LitStr) {
            return Ok(VNode::StaticText(input.parse()?));
        }

        if input.peek(syn::token::Paren) {
            let content;
            parenthesized!(content in input);
            let expr: Expr = content.parse()?;
            return Ok(VNode::DynamicExpr(expr));
        }

        if input.peek(Ident::peek_any) && input.peek2(Token![.]) {
            let fork = input.fork();
            let first = Ident::parse_any(&fork)?;
            if first == "state" {
                let expr: Expr = input.parse()?;
                return Ok(VNode::DynamicExpr(expr));
            }
        }

        Ok(VNode::Element(input.parse()?))
    }
}

fn parse_kebab_name(input: ParseStream) -> Result<String> {
    let first = Ident::parse_any(input)?;
    let mut name = first.to_string();
    if let Some(stripped) = name.strip_prefix("r#") {
        name = stripped.to_string();
    }

    while input.peek(Token![-]) {
        input.parse::<Token![-]>()?;
        let part = Ident::parse_any(input)?;
        name.push('-');
        name.push_str(&part.to_string());
    }
    Ok(name)
}

impl Parse for VElement {
    fn parse(input: ParseStream) -> Result<Self> {
        let tag_ident = Ident::parse_any(input)?;
        let span = tag_ident.span();
        let tag_name = tag_ident.to_string().trim_start_matches("r#").to_string();

        let mut classes = Vec::new();
        let mut id = None;

        loop {
            if input.peek(Token![.]) {
                input.parse::<Token![.]>()?;
                classes.push(parse_kebab_name(input)?);
            } else if input.peek(Token![#]) {
                input.parse::<Token![#]>()?;
                id = Some(parse_kebab_name(input)?);
            } else {
                break;
            }
        }

        let mut attrs = Vec::new();
        if input.peek(syn::token::Bracket) {
            let content;
            bracketed!(content in input);
            while !content.is_empty() {
                let attr_span = content.span();
                let raw_name = parse_kebab_name(&content)?;

                let mut modifiers = Vec::new();
                while content.peek(Token![.]) {
                    content.parse::<Token![.]>()?;
                    modifiers.push(parse_kebab_name(&content)?);
                }

                content.parse::<Token![=]>()?;
                let expr: Expr = content.parse()?;

                let (kind, name) = if let Some(ev) = raw_name.strip_prefix("on_") {
                    (AttrKind::Event(ev.to_string()), ev.to_string())
                } else if let Some(prop) = raw_name.strip_prefix("bind_") {
                    (AttrKind::Bind(prop.to_string()), prop.to_string())
                } else if let Some(prop) = raw_name.strip_prefix("bool_") {
                    (AttrKind::BoolAttr(prop.to_string()), prop.to_string())
                } else {
                    (AttrKind::Normal, raw_name)
                };

                attrs.push(VAttr {
                    name,
                    kind,
                    modifiers,
                    expr,
                    span: attr_span,
                });

                if content.peek(Token![,]) {
                    content.parse::<Token![,]>()?;
                } else {
                    break;
                }
            }
        }

        let mut children = Vec::new();
        if input.peek(Token![;]) {
            input.parse::<Token![;]>()?;
        } else {
            let content;
            braced!(content in input);
            while !content.is_empty() {
                children.push(content.parse()?);
            }
        }

        Ok(VElement {
            tag_ident,
            tag_name,
            classes,
            id,
            attrs,
            children,
            span,
        })
    }
}

struct StateMaskCollector {
    mask_exprs: Vec<TokenStream>,
}

impl<'ast> Visit<'ast> for StateMaskCollector {
    fn visit_expr_field(&mut self, node: &'ast syn::ExprField) {
        if let syn::Expr::Path(base) = &*node.base {
            if base.path.is_ident("state") {
                if let syn::Member::Named(field_ident) = &node.member {
                    let const_ident = Ident::new(
                        &format!("MASK_{}", field_ident.to_string().to_uppercase()),
                        field_ident.span(),
                    );
                    self.mask_exprs.push(quote! { Self::State::#const_ident });
                }
            }
        }
        syn::visit::visit_expr_field(self, node);
    }
}

fn collect_dirty_mask(expr: &Expr) -> TokenStream {
    let mut collector = StateMaskCollector {
        mask_exprs: Vec::new(),
    };
    collector.visit_expr(expr);

    if collector.mask_exprs.is_empty() {
        quote! { ::vust::__private::ALL_DIRTY_MASK }
    } else {
        let masks = collector.mask_exprs;
        quote! { #(#masks)|* }
    }
}

fn escape_html_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}

fn escape_html_attr(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}

fn is_void_tag(tag: &str) -> bool {
    matches!(
        tag,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

struct CompileState {
    html: String,
    next_node_index: usize,
    tag_checks: Vec<TokenStream>,
    bindings: Vec<TokenStream>,
    handlers: Vec<TokenStream>,
}

pub fn expand_view(input: ViewInput) -> Result<TokenStream> {
    let mut ctx = CompileState {
        html: String::new(),
        next_node_index: 0,
        tag_checks: Vec::new(),
        bindings: Vec::new(),
        handlers: Vec::new(),
    };

    for node in &input.nodes {
        compile_node(node, &input.state_ty, &input.scope_attr, &mut ctx)?;
    }

    let static_html = &ctx.html;
    let tag_checks = &ctx.tag_checks;
    let bindings = &ctx.bindings;
    let handlers = &ctx.handlers;

    Ok(quote! {
        {
            #(#tag_checks)*
            ::vust::__private::View {
                static_html: #static_html,
                bindings: ::std::vec![ #(#bindings),* ],
                handlers: ::std::vec![ #(#handlers),* ],
            }
        }
    })
}

fn compile_node(
    node: &VNode,
    state_ty: &Type,
    scope_attr: &str,
    ctx: &mut CompileState,
) -> Result<()> {
    match node {
        VNode::StaticText(lit) => {
            ctx.html.push_str(&escape_html_text(&lit.value()));
            Ok(())
        }
        VNode::DynamicExpr(expr) => {
            let node_index = ctx.next_node_index;
            ctx.next_node_index += 1;
            ctx.html.push_str("<!--vust-->");

            let mask = collect_dirty_mask(expr);
            let span = expr.span();
            ctx.bindings.push(quote_spanned! { span =>
                ::vust::__private::Binding {
                    node_index: #node_index,
                    target: ::vust::__private::BindingTarget::Text,
                    mask: #mask,
                    eval: |state: &#state_ty| ::std::string::ToString::to_string(&(#expr)),
                }
            });
            Ok(())
        }
        VNode::Element(el) => compile_element(el, state_ty, scope_attr, ctx),
    }
}

fn compile_element(
    el: &VElement,
    state_ty: &Type,
    scope_attr: &str,
    ctx: &mut CompileState,
) -> Result<()> {
    let tag_ident = &el.tag_ident;
    let tag_name = &el.tag_name;
    let span = el.span;

    if !tag_name.contains('-') {
        ctx.tag_checks.push(quote_spanned! { span =>
            ::vust::__private::html::check_tag::<::vust::__private::html::#tag_ident>();
        });
    }

    let mut static_attrs: Vec<(String, Option<String>)> = vec![(scope_attr.to_string(), None)];
    if let Some(id) = &el.id {
        static_attrs.push(("id".to_string(), Some(id.clone())));
    }

    let mut merged_classes = el.classes.clone();
    let mut needs_ref = false;

    for attr in &el.attrs {
        let name = &attr.name;
        let expr = &attr.expr;
        let attr_span = attr.span;

        match &attr.kind {
            AttrKind::Event(ev) => {
                needs_ref = true;
                let node_index = ctx.next_node_index;

                let mut prevent_default = false;
                let mut stop_propagation = false;
                let mut once = false;
                let mut capture = false;

                for m in &attr.modifiers {
                    match m.as_str() {
                        "prevent" => prevent_default = true,
                        "stop" => stop_propagation = true,
                        "once" => once = true,
                        "capture" => capture = true,
                        _ => {
                            return Err(syn::Error::new(
                                attr_span,
                                format!("unknown event modifier `.{m}`"),
                            ));
                        }
                    }
                }

                ctx.handlers.push(quote_spanned! { attr_span =>
                    ::vust::__private::EventHandler {
                        node_index: #node_index,
                        event_name: #ev,
                        modifiers: ::vust::__private::EventModifiers {
                            prevent_default: #prevent_default,
                            stop_propagation: #stop_propagation,
                            once: #once,
                            capture: #capture,
                        },
                        callback: ::vust::__private::IntoEventCallback::<#state_ty, _>::into_callback(#expr),
                    }
                });
            }
            AttrKind::Bind(prop) => {
                needs_ref = true;
                let node_index = ctx.next_node_index;
                let mask = collect_dirty_mask(expr);
                ctx.bindings.push(quote_spanned! { attr_span =>
                    ::vust::__private::Binding {
                        node_index: #node_index,
                        target: ::vust::__private::BindingTarget::Attribute(#prop),
                        mask: #mask,
                        eval: |state: &#state_ty| ::std::string::ToString::to_string(&(#expr)),
                    }
                });
            }
            AttrKind::BoolAttr(prop) => {
                needs_ref = true;
                let node_index = ctx.next_node_index;
                let mask = collect_dirty_mask(expr);
                ctx.bindings.push(quote_spanned! { attr_span =>
                    ::vust::__private::Binding {
                        node_index: #node_index,
                        target: ::vust::__private::BindingTarget::BooleanAttribute(#prop),
                        mask: #mask,
                        eval: |state: &#state_ty| ::std::string::ToString::to_string(&(#expr)),
                    }
                });
            }
            AttrKind::Normal => {
                if name == "class" {
                    if let Expr::Lit(syn::ExprLit {
                        lit: syn::Lit::Str(lit_str),
                        ..
                    }) = expr
                    {
                        merged_classes.push(lit_str.value());
                        continue;
                    }
                }

                if let Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(lit_str),
                    ..
                }) = expr
                {
                    static_attrs.push((name.clone(), Some(lit_str.value())));
                } else {
                    needs_ref = true;
                    let node_index = ctx.next_node_index;
                    let mask = collect_dirty_mask(expr);
                    ctx.bindings.push(quote_spanned! { attr_span =>
                        ::vust::__private::Binding {
                            node_index: #node_index,
                            target: ::vust::__private::BindingTarget::Attribute(#name),
                            mask: #mask,
                            eval: |state: &#state_ty| ::std::string::ToString::to_string(&(#expr)),
                        }
                    });
                }
            }
        }
    }

    if !merged_classes.is_empty() {
        static_attrs.push(("class".to_string(), Some(merged_classes.join(" "))));
    }

    if needs_ref {
        static_attrs.push(("data-vust-ref".to_string(), None));
        ctx.next_node_index += 1;
    }

    ctx.html.push('<');
    ctx.html.push_str(tag_name);
    for (k, v) in &static_attrs {
        ctx.html.push(' ');
        ctx.html.push_str(k);
        if let Some(val) = v {
            ctx.html.push_str("=\"");
            ctx.html.push_str(&escape_html_attr(val));
            ctx.html.push('"');
        }
    }

    if is_void_tag(tag_name) {
        ctx.html.push_str(" />");
        return Ok(());
    }

    ctx.html.push('>');
    for child in &el.children {
        compile_node(child, state_ty, scope_attr, ctx)?;
    }
    ctx.html.push_str("</");
    ctx.html.push_str(tag_name);
    ctx.html.push('>');

    Ok(())
}