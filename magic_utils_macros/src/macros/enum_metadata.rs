use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::{ext::IdentExt, Data, DeriveInput, Fields, LitStr, PathArguments};

use crate::helpers::{non_enum_error, HasMagicVariantProperties, HasTypeProperties};

pub fn variant_metadata_inner(ast: &DeriveInput) -> syn::Result<TokenStream> {
    let variant_list = match &ast.data {
        Data::Enum(data) => &data.variants,
        _ => return Err(non_enum_error()),
    };
    let props = ast.get_type_properties()?;
    let crate_path = props.crate_module_path();
    let enum_ident = &ast.ident;
    let enum_name = enum_ident.unraw().to_string();
    let (impl_generics, ty_generics, where_clause) = ast.generics.split_for_impl();
    let count = variant_list.len();
    let mut names = Vec::with_capacity(count);
    let mut infos = Vec::with_capacity(count);
    let mut arms = Vec::with_capacity(count);
    let mut records = Vec::new();
    for (index, variant) in variant_list.iter().enumerate() {
        let ident = &variant.ident;
        let name = ident.unraw().to_string();
        let variant_props = variant.get_variant_properties()?;
        let documentation = variant_props.documentation;
        if props.metadata_record.is_some() {
            let (_, fields) = variant_props.metadata_fields.ok_or_else(|| {
                syn::Error::new_spanned(ident, "expected #[magic(meta(...))] on this variant")
            })?;
            records.push(fields);
        }
        let description = if documentation.is_empty() {
            quote!(::core::option::Option::None)
        } else {
            let lines = documentation.iter().map(LitStr::value).collect::<Vec<_>>();
            let text = lines
                .iter()
                .map(|line| line.strip_prefix(' ').unwrap_or(line))
                .collect::<Vec<_>>()
                .join("\n");
            quote!(::core::option::Option::Some(#text))
        };
        let fields = match variant.fields {
            Fields::Unit => quote!(),
            Fields::Unnamed(_) => quote!((..)),
            Fields::Named(_) => quote!({ .. }),
        };
        names.push(name.clone());
        infos.push(quote!(#crate_path::VariantInfo::new(#name, #index, #description)));
        arms.push(quote!(Self::#ident #fields => #index));
    }
    let ordinal = if variant_list.is_empty() {
        quote!(match *self {})
    } else {
        quote!(match self { #(#arms),* })
    };

    let typed = props.metadata_record.map(|record| {
        let storage = format_ident!("__MAGIC_UTILS_{}_RECORDS", enum_ident.unraw(), span = Span::mixed_site());
        let mut constructor = record.clone();
        for segment in &mut constructor.segments {
            if let PathArguments::AngleBracketed(arguments) = &mut segment.arguments {
                arguments.colon2_token.get_or_insert_default();
            }
        }
        let initializers = records.iter().map(|fields| {
            let fields = fields.iter().map(|field| {
                let name = &field.name;
                let value = &field.value;
                quote!(#name: #value)
            });
            quote!(#constructor { #(#fields),* })
        });
        quote! {
            #[automatically_derived]
            impl #impl_generics #crate_path::TypedVariantMetadata for #enum_ident #ty_generics #where_clause {
                type Metadata = #record;

                fn metadata_records() -> &'static [Self::Metadata] {
                    #[allow(non_upper_case_globals)]
                    static #storage: [#record; #count] = [#(#initializers),*];
                    &#storage
                }
            }
        }
    });

    Ok(quote! {
        #[automatically_derived]
        impl #impl_generics #crate_path::VariantMetadata for #enum_ident #ty_generics #where_clause {
            const VARIANT_COUNT: usize = #count;
            const VARIANT_NAMES: &'static [&'static str] = &[#(#names),*];

            fn variant_name(&self) -> &'static str {
                <Self as #crate_path::EnumMetadata>::variant_info(self).name()
            }
        }

        #[automatically_derived]
        impl #impl_generics #crate_path::EnumMetadata for #enum_ident #ty_generics #where_clause {
            const VARIANT_INFOS: &'static [#crate_path::VariantInfo] = &[#(#infos),*];

            fn enum_name() -> &'static str {
                #enum_name
            }

            fn variant_index(&self) -> usize {
                #ordinal
            }
        }
        #typed
    })
}
