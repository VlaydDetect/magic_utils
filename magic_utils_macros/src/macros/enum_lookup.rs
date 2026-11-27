use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use std::collections::HashMap;
use syn::{ext::IdentExt, Data, DeriveInput, Expr, Fields, Lit, Type, UnOp};

use crate::helpers::{non_enum_error, HasMagicVariantProperties, HasTypeProperties};

#[derive(Eq, Hash, PartialEq)]
enum Key {
    Integer { negative: bool, magnitude: u128 },
    String(String),
}

enum KeyType {
    Integer { signed: bool },
    String,
}

impl KeyType {
    fn parse(ty: &Type) -> syn::Result<Self> {
        match ty {
            Type::Reference(reference)
                if reference.mutability.is_none()
                    && reference
                        .lifetime
                        .as_ref()
                        .is_none_or(|lifetime| lifetime.ident == "static")
                    && matches!(reference.elem.as_ref(), Type::Path(path) if path.path.is_ident("str")) =>
            {
                return Ok(Self::String);
            }
            Type::Path(path) if path.qself.is_none() => {
                if let Some(segment) = path.path.segments.last() {
                    match segment.ident.to_string().as_str() {
                        "u8" | "u16" | "u32" | "u64" | "u128" | "usize" => {
                            return Ok(Self::Integer { signed: false });
                        }
                        "i8" | "i16" | "i32" | "i64" | "i128" | "isize" => {
                            return Ok(Self::Integer { signed: true });
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        Err(syn::Error::new_spanned(
            ty,
            "lookup type must be an integer primitive or &'static str",
        ))
    }

    fn normalize(&self, expr: &Expr) -> syn::Result<Key> {
        match self {
            Self::String => {
                if let Expr::Lit(literal) = expr {
                    if let Lit::Str(value) = &literal.lit {
                        return Ok(Key::String(value.value()));
                    }
                }
                Err(syn::Error::new_spanned(
                    expr,
                    "lookup key must be a string literal",
                ))
            }
            Self::Integer { signed } => {
                let (negative, literal) = match expr {
                    Expr::Unary(unary) if matches!(unary.op, UnOp::Neg(_)) && *signed => {
                        (true, unary.expr.as_ref())
                    }
                    _ => (false, expr),
                };
                if let Expr::Lit(literal) = literal {
                    if let Lit::Int(value) = &literal.lit {
                        let magnitude = value.base10_parse()?;
                        return Ok(Key::Integer {
                            negative: negative && magnitude != 0,
                            magnitude,
                        });
                    }
                }
                Err(syn::Error::new_spanned(
                    expr,
                    "lookup key must be an integer literal of the declared type",
                ))
            }
        }
    }
}

pub fn enum_lookup_inner(ast: &DeriveInput) -> syn::Result<TokenStream> {
    let variants = match &ast.data {
        Data::Enum(data) => &data.variants,
        _ => return Err(non_enum_error()),
    };
    let props = ast.get_type_properties()?;
    let library = props.crate_module_path();
    let record = props.metadata_record.ok_or_else(|| {
        syn::Error::new_spanned(&ast.ident, "EnumLookup requires #[magic(metadata = Type)]")
    })?;
    let lookup = props.lookup.ok_or_else(|| {
        syn::Error::new_spanned(
            &ast.ident,
            "EnumLookup requires #[magic(lookup(field = ..., type = ...))]",
        )
    })?;
    let field = &lookup.name;
    let key_type = KeyType::parse(&lookup.ty)?;
    let (arg_type, field_type) = match key_type {
        KeyType::String => (quote!(&str), quote!(&'static str)),
        KeyType::Integer { .. } => {
            let ty = lookup.ty.as_ref();
            (quote!(#ty), quote!(#ty))
        }
    };

    let mut seen = HashMap::new();
    let mut cases = Vec::with_capacity(variants.len());
    for (index, variant) in variants.iter().enumerate() {
        let (annotation, fields) = variant
            .get_variant_properties()?
            .metadata_fields
            .ok_or_else(|| {
                syn::Error::new_spanned(
                    &variant.ident,
                    "expected #[magic(meta(...))] on this variant",
                )
            })?;
        let key = fields
            .into_iter()
            .find(|entry| entry.name.unraw() == field.unraw())
            .map(|entry| entry.value)
            .ok_or_else(|| {
                syn::Error::new_spanned(
                    annotation,
                    format!("missing metadata lookup field `{field}`"),
                )
            })?;
        if let Some(first) = seen.insert(key_type.normalize(&key)?, key.clone()) {
            let mut error = syn::Error::new_spanned(&key, "duplicate enum metadata lookup key");
            error.combine(syn::Error::new_spanned(
                first,
                "first declaration of this key",
            ));
            return Err(error);
        }
        cases.push((
            format_ident!("__MAGIC_LOOKUP_KEY_{index}"),
            key,
            &variant.ident,
        ));
    }

    let keys: Vec<_> = cases
        .iter()
        .map(|(constant, key, _)| quote!(const #constant: #field_type = #key;))
        .collect();
    let lookup_arms = cases
        .iter()
        .enumerate()
        .map(|(index, (constant, _, _))| quote!(#constant => __magic_records.get(#index),));
    let lookup_name = format_ident!("lookup_by_{}", field.unraw());
    let lookup_doc = format!("Returns the metadata record indexed by `{field}`, if a key matches.");
    let vis = &ast.vis;
    let from_key = variants
        .iter()
        .all(|var| matches!(var.fields, Fields::Unit))
        .then(|| {
            let method = format_ident!("from_{}", field.unraw());
            let doc = format!("Constructs the variant with this `{field}` key, if present.");
            let arms = cases.iter().map(|(constant, _, variant)| {
            quote!(#constant => ::core::option::Option::Some(Self::#variant),)
        });
            quote! {
                #[doc = #doc]
                #vis fn #method(key: #arg_type) -> ::core::option::Option<Self> {
                    #(#keys)*
                    match key {
                        #(#arms)*
                        _ => ::core::option::Option::None,
                    }
                }
            }
        });
    let enum_ident = &ast.ident;
    let (impl_generics, ty_generics, where_clause) = ast.generics.split_for_impl();

    Ok(quote! {
        #[automatically_derived]
        impl #impl_generics #enum_ident #ty_generics #where_clause {
            #[doc = #lookup_doc]
            #vis fn #lookup_name(key: #arg_type) -> ::core::option::Option<&'static #record> {
                let _: fn(&#record) -> #field_type = |record| record.#field;
                #(#keys)*
                let __magic_records = <Self as #library::TypedVariantMetadata>::metadata_records();
                match key {
                    #(#lookup_arms)*
                    _ => ::core::option::Option::None,
                }
            }
            #from_key
        }
    })
}

#[cfg(test)]
mod tests {
    use super::enum_lookup_inner;
    use syn::parse_quote;

    #[test]
    fn duplicate_lookup_keys_report_both_declarations() {
        for input in [
            parse_quote! {
                #[magic(metadata = Info, lookup(field = key, type = u16))]
                enum State { #[magic(meta(key = 404))] A, #[magic(meta(key = 0x0194))] B }
            },
            parse_quote! {
                #[magic(metadata = Info, lookup(field = key, type = i16))]
                enum State { #[magic(meta(key = -0))] A, #[magic(meta(key = 0_i16))] B }
            },
            parse_quote! {
                #[magic(metadata = Info, lookup(field = key, type = &'static str))]
                enum State { #[magic(meta(key = "same"))] A, #[magic(meta(key = r"same"))] B }
            },
        ] {
            let messages = enum_lookup_inner(&input)
                .unwrap_err()
                .into_iter()
                .map(|error| error.to_string())
                .collect::<Vec<_>>();
            assert_eq!(
                messages,
                [
                    "duplicate enum metadata lookup key",
                    "first declaration of this key"
                ]
            );
        }
    }
}
