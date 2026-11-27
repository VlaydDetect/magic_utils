use crate::helpers::non_enum_error;
use proc_macro2::TokenStream;
use quote::quote;
use std::collections::HashSet;
use syn::{Data, DeriveInput, Fields};

pub fn enum_partial_eq_inner(ast: &DeriveInput) -> syn::Result<TokenStream> {
    let name = &ast.ident;
    let variants = match &ast.data {
        Data::Enum(data) => &data.variants,
        _ => return Err(non_enum_error()),
    };

    let mut payload_types = HashSet::new();
    let mut enum_arms = Vec::new();
    let mut payload_impls = Vec::new();
    for variant in variants {
        let payload = match &variant.fields {
            Fields::Unnamed(fields) if fields.unnamed.len() == 1 => &fields.unnamed[0].ty,
            _ => {
                return Err(syn::Error::new_spanned(
                    variant,
                    "EnumPartialEq requires a single-field tuple variant",
                ))
            }
        };
        if !payload_types.insert(payload) {
            return Err(syn::Error::new_spanned(
                payload,
                "EnumPartialEq requires distinct payload types",
            ));
        }

        let ident = &variant.ident;
        enum_arms.push(quote! {
            (Self::#ident(left), Self::#ident(right)) => left == right,
        });
        payload_impls.push(quote! {
            #[automatically_derived]
            impl ::core::cmp::PartialEq<#payload> for #name {
                #[inline]
                fn eq(&self, other: &#payload) -> bool {
                    match self {
                        Self::#ident(value) => value == other,
                        _ => false,
                    }
                }
            }

            #[automatically_derived]
            impl ::core::cmp::PartialEq<#name> for #payload {
                #[inline]
                fn eq(&self, other: &#name) -> bool {
                    ::core::cmp::PartialEq::eq(other, self)
                }
            }
        });
    }

    Ok(quote! {
        #[automatically_derived]
        impl ::core::cmp::PartialEq for #name {
            #[inline]
            fn eq(&self, other: &Self) -> bool {
                match (self, other) {
                    #(#enum_arms)*
                    _ => false,
                }
            }
        }

        #(#payload_impls)*
    })
}

#[cfg(test)]
mod tests {
    use super::enum_partial_eq_inner;
    use syn::parse_quote;

    #[test]
    fn rejects_unsupported_variant_shapes() {
        for input in [
            parse_quote!(
                enum Value {
                    Unit,
                }
            ),
            parse_quote!(
                enum Value {
                    Record { field: bool },
                }
            ),
            parse_quote!(
                enum Value {
                    Pair(bool, bool),
                }
            ),
        ] {
            assert!(enum_partial_eq_inner(&input)
                .unwrap_err()
                .to_string()
                .contains("single-field tuple variant"));
        }
    }

    #[test]
    fn rejects_identical_payload_types() {
        let input = parse_quote!(
            enum Value {
                First(bool),
                Second(#[allow(dead_code)] bool),
            }
        );
        assert!(enum_partial_eq_inner(&input)
            .unwrap_err()
            .to_string()
            .contains("distinct payload types"));
    }
}
