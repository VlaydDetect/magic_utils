use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Fields};

use crate::helpers::non_enum_error;

pub fn enum_set_inner(ast: &DeriveInput) -> syn::Result<TokenStream> {
    let variants = match &ast.data {
        Data::Enum(data) => &data.variants,
        _ => return Err(non_enum_error()),
    };
    let enum_name = &ast.ident;
    let set_name = format_ident!("{}Set", enum_name);
    let visibility = &ast.vis;
    let generics = &ast.generics;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    let mut ordinals = Vec::with_capacity(variants.len());
    let mut keys = Vec::with_capacity(variants.len());
    for (index, variant) in variants.iter().enumerate() {
        if !matches!(variant.fields, Fields::Unit) {
            return Err(syn::Error::new_spanned(
                variant,
                "EnumSet requires unit variants",
            ));
        }
        let ident = &variant.ident;
        let pattern = quote!(#enum_name::#ident);
        ordinals.push(quote!(#pattern => #index,));
        // In expression position the variant path infers the enum parameters from its context.
        keys.push(quote!(#enum_name::#ident));
    }
    let word_count = variants.len().div_ceil(64);
    let uninhabited = quote!(match key {});
    let (contains, insert, remove, iterate, ordinal_fn) = if variants.is_empty() {
        (
            uninhabited.clone(),
            uninhabited.clone(),
            uninhabited,
            quote!(::core::iter::empty()),
            quote!(),
        )
    } else {
        let locate = quote! {
            let index = Self::ordinal(key);
            let mask = 1_u64 << (index % 64);
        };
        (
            quote! {
                #locate
                self.words[index / 64] & mask != 0
            },
            quote! {
                #locate
                let word = &mut self.words[index / 64];
                let changed = *word & mask == 0;
                *word |= mask;
                changed
            },
            quote! {
                #locate
                let word = &mut self.words[index / 64];
                let changed = *word & mask != 0;
                *word &= !mask;
                changed
            },
            quote! {
                ::core::iter::Iterator::filter_map(
                    ::core::iter::Iterator::enumerate(::core::iter::IntoIterator::into_iter([#(#keys),*])),
                    move |(index, key)| {
                        let mask = 1_u64 << (index % 64);
                        (self.words[index / 64] & mask != 0).then_some(key)
                    },
                )
            },
            quote! {
                fn ordinal(key: #enum_name #ty_generics) -> usize {
                    match key { #(#ordinals)* }
                }
            },
        )
    };
    let doc = format!("A set of `{enum_name}` variants.");
    Ok(quote! {
        #[doc = #doc]
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #visibility struct #set_name #generics #where_clause {
            words: [u64; #word_count],
        }

        #[automatically_derived]
        impl #impl_generics ::core::default::Default for #set_name #ty_generics #where_clause {
            fn default() -> Self {
                Self::new()
            }
        }

        #[automatically_derived]
        impl #impl_generics #set_name #ty_generics #where_clause {
            /// Creates an empty set.
            #visibility const fn new() -> Self {
                Self { words: [0; #word_count] }
            }

            /// Returns whether the set contains no variants.
            #visibility fn is_empty(&self) -> bool {
                self.words.iter().all(|word| *word == 0)
            }

            /// Returns whether the variant is in the set.
            #visibility fn contains(&self, key: #enum_name #ty_generics) -> bool {
                #contains
            }

            /// Inserts the variant and returns whether it was newly added.
            #visibility fn insert(&mut self, key: #enum_name #ty_generics) -> bool {
                #insert
            }

            /// Removes the variant and returns whether it was present.
            #visibility fn remove(&mut self, key: #enum_name #ty_generics) -> bool {
                #remove
            }

            /// Returns the set of variants present in either set.
            #visibility fn union(&self, other: &Self) -> Self {
                Self { words: ::core::array::from_fn(|index| self.words[index] | other.words[index]) }
            }

            /// Returns the set of variants present in both sets.
            #visibility fn intersection(&self, other: &Self) -> Self {
                Self { words: ::core::array::from_fn(|index| self.words[index] & other.words[index]) }
            }

            /// Iterates over the members in declaration order.
            #visibility fn iter(&self) -> impl ::core::iter::Iterator<Item = #enum_name #ty_generics> + '_ {
                #iterate
            }

            #ordinal_fn
        }
    })
}
