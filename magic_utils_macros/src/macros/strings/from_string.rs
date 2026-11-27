use proc_macro2::{Ident, Span, TokenStream};
use quote::quote;
use std::collections::{HashMap, HashSet};
use syn::{Data, DeriveInput, Fields, LitStr};

use crate::helpers::{
    missing_parse_err_attr_error, non_enum_error, occurrence_error, HasInnerVariantProperties,
    HasMagicVariantProperties, HasTypeProperties,
};

pub fn from_string_inner(ast: &DeriveInput) -> syn::Result<TokenStream> {
    let name = &ast.ident;
    let (impl_generics, ty_generics, where_clause) = ast.generics.split_for_impl();
    let variants = match &ast.data {
        Data::Enum(v) => &v.variants,
        _ => return Err(non_enum_error()),
    };

    let type_properties = ast.get_type_properties()?;
    let magic_module_path = type_properties.crate_module_path();
    let input = Ident::new("__magic_input", Span::mixed_site());

    let mut default_kw = None;
    let mut fallback = None;
    let mut phf_exact_match_arms = Vec::new();
    let mut standard_match_arms = Vec::new();
    let mut checked_aliases = type_properties.strict_aliases.map(|_| HashMap::new());
    for variant in variants {
        let ident = &variant.ident;
        let variant_properties = variant.get_variant_properties()?;

        if variant_properties.disabled.is_some() {
            continue;
        }

        if let Some(kw) = variant_properties.default {
            if let Some(fst_kw) = default_kw {
                return Err(occurrence_error(fst_kw, kw, "default"));
            }

            default_kw = Some(kw);
            fallback = Some(match &variant.fields {
                Fields::Unnamed(fields) if fields.unnamed.len() == 1 => {
                    quote! { #name::#ident(::core::convert::Into::into(#input)) }
                }
                Fields::Named(fields) if fields.named.len() == 1 => {
                    let field = &fields.named[0].ident;
                    quote! { #name::#ident { #field: ::core::convert::Into::into(#input) } }
                }
                _ => return Err(syn::Error::new_spanned(
                    variant,
                    "EnumString fallback requires a variant with one field convertible from &str",
                )),
            });

            continue;
        }

        let params = match &variant.fields {
            Fields::Unit => quote! {},
            Fields::Unnamed(fields) => {
                if let Some(ref value) = variant_properties.default_with {
                    let func = proc_macro2::Ident::new(&value.value(), value.span());
                    let defaults = vec![quote! { #func() }];
                    quote! { (#(#defaults),*) }
                } else {
                    let defaults =
                        ::core::iter::repeat_n(quote!(Default::default()), fields.unnamed.len());
                    quote! { (#(#defaults),*) }
                }
            }
            Fields::Named(fields) => {
                let mut defaults = vec![];
                for field in &fields.named {
                    let meta = field.get_variant_inner_properties()?;
                    let field = field.ident.as_ref().unwrap();

                    if let Some(default_with) = meta.default_with {
                        let func =
                            proc_macro2::Ident::new(&default_with.value(), default_with.span());
                        defaults.push(quote! {
                            #field: #func()
                        });
                    } else {
                        defaults.push(quote! { #field: Default::default() });
                    }
                }

                quote! { {#(#defaults),*} }
            }
        };

        let is_ascii_case_insensitive = variant_properties
            .ascii_case_insensitive
            .unwrap_or(type_properties.ascii_case_insensitive);

        // If we don't have any custom variants, add the default serialized name.
        let mut phf_keys = HashSet::new();
        for serialization in variant_properties.get_serializations(variant, &type_properties)? {
            if let Some(groups) = &mut checked_aliases {
                if !check_alias(groups, ident, &serialization, is_ascii_case_insensitive)? {
                    continue;
                }
            }

            if type_properties.use_phf {
                let dedup = checked_aliases.is_some() || type_properties.serde_naming.is_some();
                let mut keys = vec![serialization.clone()];
                if is_ascii_case_insensitive {
                    // Store the lowercase and UPPERCASE variants in the phf map to capture
                    let ser_string = serialization.value();

                    keys.push(LitStr::new(
                        &ser_string.to_ascii_lowercase(),
                        serialization.span(),
                    ));
                    keys.push(LitStr::new(
                        &ser_string.to_ascii_uppercase(),
                        serialization.span(),
                    ));
                    standard_match_arms.push(quote! { _ if #input.eq_ignore_ascii_case(#serialization) => #name::#ident #params, });
                }
                for key in keys {
                    if !dedup || phf_keys.insert(key.value()) {
                        phf_exact_match_arms.push(quote! { #key => #name::#ident #params, });
                    }
                }
            } else {
                standard_match_arms.push(if !is_ascii_case_insensitive {
                    quote! { #serialization => #name::#ident #params, }
                } else {
                    quote! { _ if #input.eq_ignore_ascii_case(#serialization) => #name::#ident #params, }
                });
            }
        }
    }

    let error_type = if let Some(infallible) = type_properties.infallible {
        if type_properties.parse_err_ty.is_some() || type_properties.parse_err_fn.is_some() {
            return Err(syn::Error::new_spanned(
                infallible,
                "EnumString infallible cannot be combined with parse_err_ty or parse_err_fn",
            ));
        }
        if fallback.is_none() {
            return Err(syn::Error::new_spanned(
                infallible,
                "EnumString infallible requires an enabled #[magic(default)] variant",
            ));
        }
        quote! { ::core::convert::Infallible }
    } else {
        match (&type_properties.parse_err_ty, &type_properties.parse_err_fn) {
            (None, None) => quote! { #magic_module_path::ParseError },
            (Some(ty), factory) if factory.is_some() || fallback.is_some() => quote! { #ty },
            _ => return Err(missing_parse_err_attr_error()),
        }
    };
    let default = if let Some(fallback) = fallback {
        quote! { ::core::result::Result::Ok(#fallback) }
    } else if let Some(factory) = &type_properties.parse_err_fn {
        quote! { ::core::result::Result::Err(#factory(#input)) }
    } else {
        quote! { ::core::result::Result::Err(#magic_module_path::ParseError::VariantNotFound) }
    };

    let phf_body = if phf_exact_match_arms.is_empty() {
        quote!()
    } else {
        quote! {
            use #magic_module_path::_private_phf_reexport_for_macro_if_phf_feature as phf;
            static PHF: phf::Map<&'static str, #name> = phf::phf_map! {
                #(#phf_exact_match_arms)*
            };
            if let ::core::option::Option::Some(value) = PHF.get(#input).cloned() {
                return ::core::result::Result::Ok(value);
            }
        }
    };

    let standard_match_body = if standard_match_arms.is_empty() {
        default
    } else {
        quote! {
            ::core::result::Result::Ok(match #input {
                #(#standard_match_arms)*
                _ => return #default,
            })
        }
    };

    let from_str = quote! {
        #[allow(clippy::use_self)]
        #[automatically_derived]
        impl #impl_generics ::core::str::FromStr for #name #ty_generics #where_clause {
            type Err = #error_type;

            #[inline]
            fn from_str(#input: &str) -> ::core::result::Result< #name #ty_generics , <Self as ::core::str::FromStr>::Err> {
                #phf_body
                #standard_match_body
            }
        }
    };
    let conversion = if type_properties.infallible.is_some() {
        let error = Ident::new("__magic_error", Span::mixed_site());
        quote! {
            #[automatically_derived]
            impl #impl_generics ::core::convert::From<&str> for #name #ty_generics #where_clause {
                #[inline]
                fn from(#input: &str) -> Self {
                    match <Self as ::core::str::FromStr>::from_str(#input) {
                        ::core::result::Result::Ok(value) => value,
                        ::core::result::Result::Err(#error) => match #error {},
                    }
                }
            }
        }
    } else {
        quote! {
            #[automatically_derived]
            impl #impl_generics ::core::convert::TryFrom<&str> for #name #ty_generics #where_clause {
                type Error = #error_type;

                #[inline]
                fn try_from(#input: &str) -> ::core::result::Result<Self, Self::Error> {
                    <Self as ::core::str::FromStr>::from_str(#input)
                }
            }
        }
    };

    Ok(quote! {
        #from_str
        #conversion
    })
}

struct CheckedAlias<'a> {
    variant: &'a Ident,
    spelling: LitStr,
    ascii_case_insensitive: bool,
}

fn check_alias<'a>(
    groups: &mut HashMap<String, Vec<CheckedAlias<'a>>>,
    variant: &'a Ident,
    spelling: &LitStr,
    ascii_case_insensitive: bool,
) -> syn::Result<bool> {
    let value = spelling.value();
    let group = groups.entry(value.to_ascii_lowercase()).or_default();
    for previous in group.iter() {
        let overlaps = ascii_case_insensitive
            || previous.ascii_case_insensitive
            || previous.spelling.value() == value;
        if !overlaps {
            continue;
        }
        if previous.variant == variant {
            return Ok(false);
        }
        let mut error = syn::Error::new_spanned(
            spelling,
            format!(
                "EnumString alias `{value}` for `{variant}` overlaps with `{}`",
                previous.variant
            ),
        );
        error.combine(syn::Error::new_spanned(
            &previous.spelling,
            "conflicting alias declared here",
        ));
        return Err(error);
    }
    group.push(CheckedAlias {
        variant,
        spelling: spelling.clone(),
        ascii_case_insensitive,
    });
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::from_string_inner;
    use syn::parse_quote;

    #[test]
    fn strict_mode_reports_both_exact_or_case_folded_aliases() {
        for input in [
            parse_quote! {
                #[magic(strict_aliases)]
                enum Value { #[magic(serialize = "GET")] A, #[magic(serialize = "GET")] B }
            },
            parse_quote! {
                #[magic(strict_aliases, use_phf)]
                enum Value { #[magic(serialize = "GET")] A, #[magic(serialize = "get", ascii_case_insensitive)] B }
            },
        ] {
            let errors: Vec<_> = from_string_inner(&input).unwrap_err().into_iter().collect();
            assert_eq!(errors.len(), 2);
            assert!(errors[0].to_string().contains("overlaps"));
            assert_eq!(errors[1].to_string(), "conflicting alias declared here");
        }
    }
}
