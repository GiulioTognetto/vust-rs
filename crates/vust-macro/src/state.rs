use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Fields, ItemStruct, Result, parse_quote};

pub fn expand_state_attr(attr: TokenStream, mut input: ItemStruct) -> Result<TokenStream> {
    let mut derive_default = true;
    if !attr.is_empty() {
        let parser = syn::meta::parser(|meta| {
            if meta.path.is_ident("no_default") {
                derive_default = false;
                Ok(())
            } else if meta.path.is_ident("default") {
                derive_default = true;
                Ok(())
            } else {
                Err(meta.error("unsupported `#[state(...)]` argument; expected `no_default`"))
            }
        });
        syn::parse::Parser::parse2(parser, attr)?;
    }

    let struct_name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let Fields::Named(fields_named) = &mut input.fields else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "`#[state]` requires a struct with named fields",
        ));
    };

    let mut reactive_fields = Vec::new();

    for field in &mut fields_named.named {
        let ident = field.ident.as_ref().unwrap();
        if ident == "__dirty" || ident == "dirty" {
            return Err(syn::Error::new_spanned(
                ident,
                "`#[state]` manages dirty tracking automatically; remove this field",
            ));
        }

        let mut is_skip = false;
        field.attrs.retain(|attr| {
            if !attr.path().is_ident("state") {
                return true;
            }
            let _ = attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("skip") {
                    is_skip = true;
                }
                Ok(())
            });
            false
        });

        if !is_skip {
            reactive_fields.push((ident.clone(), field.ty.clone()));
        }
    }

    if reactive_fields.len() > 64 {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "`#[state]` supports up to 64 reactive fields per struct",
        ));
    }

    fields_named.named.push(parse_quote! {
        #[doc(hidden)]
        __dirty: ::vust::__private::DirtyMask
    });

    if derive_default {
        input
            .attrs
            .push(parse_quote!(#[derive(::core::default::Default)]));
    }

    let mut mask_consts = Vec::new();
    let mut setters = Vec::new();

    for (idx, (ident, ty)) in reactive_fields.iter().enumerate() {
        let shift = idx as u32;
        let const_name = format_ident!("MASK_{}", ident.to_string().to_uppercase());
        let set_fn = format_ident!("set_{}", ident);
        let mutate_fn = format_ident!("mutate_{}", ident);

        mask_consts.push(quote! {
            pub const #const_name: ::vust::__private::DirtyMask = 1u64 << #shift;
        });

        setters.push(quote! {
            #[inline]
            pub fn #set_fn(&mut self, value: #ty) {
                self.#ident = value;
                self.__dirty |= Self::#const_name;
            }

            #[inline]
            pub fn #mutate_fn<F>(&mut self, f: F)
            where
                F: ::core::ops::FnOnce(&mut #ty),
            {
                f(&mut self.#ident);
                self.__dirty |= Self::#const_name;
            }
        });
    }

    Ok(quote! {
        #input

        impl #impl_generics #struct_name #ty_generics #where_clause {
            #(#mask_consts)*

            #(#setters)*
        }

        impl #impl_generics ::vust::__private::ReactiveState for #struct_name #ty_generics #where_clause {
            #[inline]
            fn dirty_flags(&self) -> ::vust::__private::DirtyMask {
                self.__dirty
            }

            #[inline]
            fn clear_dirty(&mut self) {
                self.__dirty = ::vust::__private::CLEAN_MASK;
            }
        }
    })
}