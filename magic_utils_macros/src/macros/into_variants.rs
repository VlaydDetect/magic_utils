use crate::helpers::{non_enum_error, HasMagicVariantProperties};
use proc_macro2::{Span, TokenStream};
use quote::quote;
use std::collections::HashSet;
use syn::{Data, DeriveInput, Fields};

pub fn into_variants_inner(ast: &DeriveInput) -> syn::Result<TokenStream> {
    let name = &ast.ident;
    let gen = &ast.generics;
    let (impl_generics, ty_generics, where_clause) = gen.split_for_impl();

    let variants = match &ast.data {
        Data::Enum(v) => &v.variants,
        _ => return Err(non_enum_error()),
    };

    let mut variants_set = HashSet::new();
    if variants.iter().any(|v| match &v.fields {
        Fields::Unnamed(f) => f.unnamed.len() != 1 || !variants_set.insert(f.unnamed[0].clone()),
        _ => false,
    }) {
        return Err(syn::Error::new(
            Span::call_site(),
            "All enum tuple-variants must have a single unique element.",
        ));
    }

    let mut arms = Vec::new();
    if variants
        .iter()
        .map(|v| v.get_variant_properties())
        .collect::<syn::Result<Vec<_>>>()?
        .iter()
        .any(|p| p.into.is_some())
    {
        for variant in variants {
            let ident = &variant.ident;
            let variant_properties = variant.get_variant_properties()?;

            if variant_properties.into.is_none() {
                continue;
            }

            arms.push(match &variant.fields {
                Fields::Unnamed(fields) => {
                    let field = &fields.unnamed[0];
                    let ty = &field.ty;

                    quote! {
                        impl #impl_generics ::std::convert::From<#ty> for #name #ty_generics #where_clause {
                            fn from(value: #ty) -> Self {
                                Self::#ident(value)
                            }
                        }
                    }
                }
                Fields::Named(_) => quote! {},
                Fields::Unit => quote! {},
            })
        }
    } else {
        arms = variants.iter().map(|v| match &v.fields {
            Fields::Unnamed(fields) => {
                let field = &fields.unnamed[0];
                let ty = &field.ty;
                let ident = &v.ident;

                quote! {
                    impl #impl_generics ::std::convert::From<#ty> for #name #ty_generics #where_clause {
                        fn from(value: #ty) -> Self {
                            Self::#ident(value)
                        }
                    }
                }
            }
            Fields::Named(_) => quote! {},
            Fields::Unit => quote! {},
        }).collect();
    }

    Ok(quote! {
        #(#arms)*
    })
}
