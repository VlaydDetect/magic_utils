use crate::helpers::non_enum_error;
use proc_macro2::{Span, TokenStream};
use quote::quote;
use std::collections::HashSet;
use syn::{Data, DeriveInput, Fields};

pub fn enum_partial_eq_inner(ast: &DeriveInput) -> syn::Result<TokenStream> {
    let name = &ast.ident;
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

    let arms1 = variants.iter().map(|v| {
        let ident = &v.ident;
        quote! {
            (#name::#ident(__self), #name::#ident(__arg)) => __self == __arg,
        }
    });

    let arms2 = variants.iter().map(|v| {
        let ident = &v.ident;
        match &v.fields {
            Fields::Unnamed(un) => {
                let ty = &un.unnamed.first().unwrap().ty;

                quote! {
                    impl ::std::cmp::PartialEq<#ty> for #name {
                        #[inline]
                        fn eq(&self, other: &#ty) -> bool {
                            match self {
                                #name::#ident(value) => value == other,
                                _ => false,
                            }
                        }
                    }

                    impl ::std::cmp::PartialEq<#name> for #ty {
                        #[inline]
                        fn eq(&self, other: &#name) -> bool {
                            other.eq(self)
                        }
                    }
                }
            }
            _ => quote! {}
        }
    });

    Ok(quote! {
        impl ::std::cmp::PartialEq for #name {
            #[inline]
            fn eq(&self, other: &Self) -> bool {
                match (self, other) {
                    #(#arms1)*
                    _ => unreachable!(),
                }
            }
        }

        #(#arms2)*
    }.into())
}
