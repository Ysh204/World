//! Proc macros for World — generates application-defined world views, not a universal World trait.

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Fields, Type};

/// Derive a world view trait implementation for a struct bundling capabilities.
///
/// ```ignore
/// #[derive(WorldView)]
/// struct AppCapabilities<C, N, D> {
///     clock: C,
///     net: N,
///     data: D,
/// }
/// ```
#[proc_macro_derive(WorldView, attributes(world))]
pub fn derive_world_view(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let generics = &input.generics;

    let fields = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => &fields.named,
            _ => panic!("WorldView requires named fields"),
        },
        _ => panic!("WorldView only supports structs"),
    };

    let mut assoc_types = Vec::new();
    let mut accessors = Vec::new();
    let mut trait_name = None;

    for attr in &input.attrs {
        if attr.path().is_ident("world") {
            if let syn::Meta::List(meta) = &attr.meta {
                let tokens = meta.tokens.to_string();
                if tokens.contains("trait") {
                    if let Some(t) = tokens.split('=').nth(1) {
                        trait_name = Some(
                            syn::parse_str(t.trim())
                                .expect("invalid world trait name"),
                        );
                    }
                }
            }
        }
    }

    for field in fields {
        let field_name = field.ident.as_ref().unwrap();
        let field_type = &field.ty;
        let type_ident = syn::Ident::new(
            &field_name.to_string().to_uppercase(),
            field_name.span(),
        );

        assoc_types.push(quote! { type #type_ident = #field_type; });
        accessors.push(quote! {
            fn #field_name(&self) -> &#field_type {
                &self.#field_name
            }
        });
    }

    let view_trait: Type = trait_name.unwrap_or_else(|| {
        syn::parse_str(&format!("{}View", name)).expect("trait name")
    });

    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    let expanded = quote! {
        pub trait #view_trait {
            #(#assoc_types)*
            #(#accessors)*
        }

        impl #impl_generics #view_trait for #name #ty_generics #where_clause {
            #(#assoc_types)*
            #(#accessors)*
        }
    };

    TokenStream::from(expanded)
}
