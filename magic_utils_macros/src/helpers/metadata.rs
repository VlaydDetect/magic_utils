use syn::{
    parenthesized,
    parse::{Parse, ParseStream},
    parse2, parse_str,
    punctuated::Punctuated,
    Attribute, DeriveInput, Expr, ExprLit, Field, Ident, Lit, LitBool, LitStr, Meta, MetaNameValue,
    Path, Token, Type, Variant, Visibility,
};

use super::case_style::CaseStyle;

pub mod kw {
    use syn::custom_keyword;
    pub use syn::token::Crate;

    // enum metadata
    custom_keyword!(serialize_all);
    custom_keyword!(const_into_str);
    custom_keyword!(use_phf);
    custom_keyword!(prefix);
    custom_keyword!(suffix);
    custom_keyword!(parse_err_ty);
    custom_keyword!(parse_err_fn);
    custom_keyword!(infallible);
    custom_keyword!(strict_aliases);
    custom_keyword!(serde);
    custom_keyword!(metadata);
    custom_keyword!(lookup);
    custom_keyword!(field);

    // enum discriminant metadata
    custom_keyword!(derive);
    custom_keyword!(name);
    custom_keyword!(vis);

    // variant metadata
    custom_keyword!(message);
    custom_keyword!(detailed_message);
    custom_keyword!(serialize);
    custom_keyword!(to_string);
    custom_keyword!(transparent);
    custom_keyword!(disabled);
    custom_keyword!(default);
    custom_keyword!(default_with);
    custom_keyword!(props);
    custom_keyword!(ascii_case_insensitive);
    custom_keyword!(into);
    custom_keyword!(meta);
}

pub enum EnumMeta {
    SerializeAll {
        kw: kw::serialize_all,
        case_style: CaseStyle,
    },
    AsciiCaseInsensitive(kw::ascii_case_insensitive),
    Crate {
        kw: kw::Crate,
        crate_module_path: Path,
    },
    UsePhf(kw::use_phf),
    Prefix {
        kw: kw::prefix,
        prefix: LitStr,
    },
    Suffix {
        kw: kw::suffix,
        suffix: LitStr,
    },
    ParseErrTy {
        kw: kw::parse_err_ty,
        path: Path,
    },
    ParseErrFn {
        kw: kw::parse_err_fn,
        path: Path,
    },
    ConstIntoStr(kw::const_into_str),
    Infallible(kw::infallible),
    StrictAliases(kw::strict_aliases),
    Serde(kw::serde),
    Metadata {
        kw: kw::metadata,
        record: Path,
    },
    Lookup {
        kw: kw::lookup,
        lookup: LookupField,
    },
}

impl Parse for EnumMeta {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let lookahead = input.lookahead1();
        if lookahead.peek(kw::serialize_all) {
            let kw = input.parse::<kw::serialize_all>()?;
            input.parse::<Token![=]>()?;
            let case_style = input.parse()?;
            Ok(EnumMeta::SerializeAll { kw, case_style })
        } else if lookahead.peek(kw::Crate) {
            let kw = input.parse::<kw::Crate>()?;
            input.parse::<Token![=]>()?;
            let path_str: LitStr = input.parse()?;
            let path_tokens = parse_str(&path_str.value())?;
            let crate_module_path = parse2(path_tokens)?;
            Ok(EnumMeta::Crate {
                kw,
                crate_module_path,
            })
        } else if lookahead.peek(kw::ascii_case_insensitive) {
            Ok(EnumMeta::AsciiCaseInsensitive(input.parse()?))
        } else if lookahead.peek(kw::use_phf) {
            Ok(EnumMeta::UsePhf(input.parse()?))
        } else if lookahead.peek(kw::prefix) {
            let kw = input.parse::<kw::prefix>()?;
            input.parse::<Token![=]>()?;
            let prefix = input.parse()?;
            Ok(EnumMeta::Prefix { kw, prefix })
        } else if lookahead.peek(kw::suffix) {
            let kw = input.parse::<kw::suffix>()?;
            input.parse::<Token![=]>()?;
            let suffix = input.parse()?;
            Ok(EnumMeta::Suffix { kw, suffix })
        } else if lookahead.peek(kw::parse_err_ty) {
            let kw = input.parse::<kw::parse_err_ty>()?;
            input.parse::<Token![=]>()?;
            let path: Path = input.parse()?;
            Ok(EnumMeta::ParseErrTy { kw, path })
        } else if lookahead.peek(kw::parse_err_fn) {
            let kw = input.parse::<kw::parse_err_fn>()?;
            input.parse::<Token![=]>()?;
            let path: Path = input.parse()?;
            Ok(EnumMeta::ParseErrFn { kw, path })
        } else if lookahead.peek(kw::const_into_str) {
            Ok(EnumMeta::ConstIntoStr(input.parse()?))
        } else if lookahead.peek(kw::infallible) {
            Ok(EnumMeta::Infallible(input.parse()?))
        } else if lookahead.peek(kw::strict_aliases) {
            Ok(EnumMeta::StrictAliases(input.parse()?))
        } else if lookahead.peek(kw::serde) {
            Ok(EnumMeta::Serde(input.parse()?))
        } else if lookahead.peek(kw::metadata) {
            let kw = input.parse()?;
            input.parse::<Token![=]>()?;
            Ok(EnumMeta::Metadata {
                kw,
                record: input.parse()?,
            })
        } else if lookahead.peek(kw::lookup) {
            let kw = input.parse()?;
            let content;
            parenthesized!(content in input);
            Ok(EnumMeta::Lookup {
                kw,
                lookup: content.parse()?,
            })
        } else {
            Err(lookahead.error())
        }
    }
}

#[derive(Clone)]
pub struct LookupField {
    pub name: Ident,
    pub ty: Box<Type>,
}

impl Parse for LookupField {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut name = None;
        let mut ty = None;
        while !input.is_empty() {
            let lookahead = input.lookahead1();
            if lookahead.peek(kw::field) {
                let field: kw::field = input.parse()?;
                input.parse::<Token![=]>()?;
                if name.replace(input.parse()?).is_some() {
                    return Err(syn::Error::new_spanned(field, "duplicate lookup field"));
                }
            } else if lookahead.peek(Token![type]) {
                let key_type: Token![type] = input.parse()?;
                input.parse::<Token![=]>()?;
                if ty.replace(Box::new(input.parse()?)).is_some() {
                    return Err(syn::Error::new_spanned(key_type, "duplicate lookup type"));
                }
            } else {
                return Err(lookahead.error());
            }
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(Self {
            name: name.ok_or_else(|| input.error("lookup requires field = ..."))?,
            ty: ty.ok_or_else(|| input.error("lookup requires type = ..."))?,
        })
    }
}

pub enum EnumDiscriminantsMeta {
    Derive { _kw: kw::derive, paths: Vec<Path> },
    Name { kw: kw::name, name: Ident },
    Vis { kw: kw::vis, vis: Visibility },
    Other(Meta),
}

impl Parse for EnumDiscriminantsMeta {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        if input.peek(kw::derive) {
            let _kw = input.parse()?;
            let content;
            parenthesized!(content in input);
            let paths = content.parse_terminated(Path::parse, Token![,])?;
            Ok(EnumDiscriminantsMeta::Derive {
                _kw,
                paths: paths.into_iter().collect(),
            })
        } else if input.peek(kw::name) {
            let kw = input.parse()?;
            let content;
            parenthesized!(content in input);
            let name = content.parse()?;
            Ok(EnumDiscriminantsMeta::Name { kw, name })
        } else if input.peek(kw::vis) {
            let kw = input.parse()?;
            let content;
            parenthesized!(content in input);
            let vis = content.parse()?;
            Ok(EnumDiscriminantsMeta::Vis { kw, vis })
        } else {
            Ok(EnumDiscriminantsMeta::Other(input.parse()?))
        }
    }
}

pub trait DeriveInputExt {
    /// Get all the magic metadata associated with an enum.
    fn get_metadata(&self) -> syn::Result<Vec<EnumMeta>>;

    /// Get all the `magic_discriminants` metadata associated with an enum.
    fn get_discriminants_metadata(&self) -> syn::Result<Vec<EnumDiscriminantsMeta>>;
}

impl DeriveInputExt for DeriveInput {
    fn get_metadata(&self) -> syn::Result<Vec<EnumMeta>> {
        get_metadata_inner("magic", &self.attrs)
    }

    fn get_discriminants_metadata(&self) -> syn::Result<Vec<EnumDiscriminantsMeta>> {
        get_metadata_inner("magic_discriminants", &self.attrs)
    }
}

pub enum VariantMeta {
    Message {
        kw: kw::message,
        value: LitStr,
    },
    DetailedMessage {
        kw: kw::detailed_message,
        value: LitStr,
    },
    Serialize {
        _kw: kw::serialize,
        value: LitStr,
    },
    Documentation {
        value: LitStr,
    },
    ToString {
        kw: kw::to_string,
        value: LitStr,
    },
    Transparent(kw::transparent),
    Disabled(kw::disabled),
    Default(kw::default),
    DefaultWith {
        kw: kw::default_with,
        value: LitStr,
    },
    AsciiCaseInsensitive {
        kw: kw::ascii_case_insensitive,
        value: bool,
    },
    Props {
        _kw: kw::props,
        props: Vec<(LitStr, Lit)>,
    },
    Metadata {
        kw: kw::meta,
        fields: Vec<MetadataField>,
    },
    Into {
        kw: kw::into,
    },
}

impl Parse for VariantMeta {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let lookahead = input.lookahead1();
        if lookahead.peek(kw::message) {
            let kw = input.parse()?;
            let _: Token![=] = input.parse()?;
            let value = input.parse()?;
            Ok(VariantMeta::Message { kw, value })
        } else if lookahead.peek(kw::detailed_message) {
            let kw = input.parse()?;
            let _: Token![=] = input.parse()?;
            let value = input.parse()?;
            Ok(VariantMeta::DetailedMessage { kw, value })
        } else if lookahead.peek(kw::serialize) {
            let _kw = input.parse()?;
            let _: Token![=] = input.parse()?;
            let value = input.parse()?;
            Ok(VariantMeta::Serialize { _kw, value })
        } else if lookahead.peek(kw::to_string) {
            let kw = input.parse()?;
            let _: Token![=] = input.parse()?;
            let value = input.parse()?;
            Ok(VariantMeta::ToString { kw, value })
        } else if lookahead.peek(kw::transparent) {
            Ok(VariantMeta::Transparent(input.parse()?))
        } else if lookahead.peek(kw::disabled) {
            Ok(VariantMeta::Disabled(input.parse()?))
        } else if lookahead.peek(kw::default) {
            Ok(VariantMeta::Default(input.parse()?))
        } else if lookahead.peek(kw::default_with) {
            let kw = input.parse()?;
            let _: Token![=] = input.parse()?;
            let value = input.parse()?;
            Ok(VariantMeta::DefaultWith { kw, value })
        } else if lookahead.peek(kw::ascii_case_insensitive) {
            let kw = input.parse()?;
            let value = if input.peek(Token![=]) {
                let _: Token![=] = input.parse()?;
                input.parse::<LitBool>()?.value
            } else {
                true
            };
            Ok(VariantMeta::AsciiCaseInsensitive { kw, value })
        } else if lookahead.peek(kw::props) {
            let _kw = input.parse()?;
            let content;
            parenthesized!(content in input);
            let props = content.parse_terminated(Prop::parse, Token![,])?;
            Ok(VariantMeta::Props {
                _kw,
                props: props
                    .into_iter()
                    .map(|Prop(k, v)| (LitStr::new(&k.to_string(), k.span()), v))
                    .collect(),
            })
        } else if lookahead.peek(kw::into) {
            let kw = input.parse()?;
            Ok(VariantMeta::Into { kw })
        } else if lookahead.peek(kw::meta) {
            let kw = input.parse()?;
            let fields;
            parenthesized!(fields in input);
            let fields = fields.parse_terminated(MetadataField::parse, Token![,])?;
            Ok(VariantMeta::Metadata {
                kw,
                fields: fields.into_iter().collect(),
            })
        } else {
            Err(lookahead.error())
        }
    }
}

#[derive(Clone)]
pub struct MetadataField {
    pub name: Ident,
    pub value: Expr,
}

impl Parse for MetadataField {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let name = input.parse()?;
        input.parse::<Token![=]>()?;
        let value = input.parse()?;
        Ok(Self { name, value })
    }
}

struct Prop(Ident, Lit);

impl Parse for Prop {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        use syn::ext::IdentExt;

        let k = Ident::parse_any(input)?;
        let _: Token![=] = input.parse()?;
        let v = input.parse()?;

        Ok(Prop(k, v))
    }
}

pub trait VariantExt {
    /// Get all the metadata associated with an enum variant.
    fn get_metadata(&self) -> syn::Result<Vec<VariantMeta>>;
}

impl VariantExt for Variant {
    fn get_metadata(&self) -> syn::Result<Vec<VariantMeta>> {
        let result = get_metadata_inner("magic", &self.attrs)?;
        self.attrs
            .iter()
            .filter(|attr| attr.meta.path().is_ident("doc"))
            .try_fold(result, |mut vec, attr| {
                if let Meta::NameValue(MetaNameValue {
                    value:
                        Expr::Lit(ExprLit {
                            lit: Lit::Str(value),
                            ..
                        }),
                    ..
                }) = &attr.meta
                {
                    vec.push(VariantMeta::Documentation {
                        value: value.clone(),
                    })
                }
                Ok(vec)
            })
    }
}

fn get_metadata_inner<'a, T: Parse>(
    ident: &str,
    it: impl IntoIterator<Item = &'a Attribute>,
) -> syn::Result<Vec<T>> {
    it.into_iter()
        .filter(|attr| attr.path().is_ident(ident))
        .try_fold(Vec::new(), |mut vec, attr| {
            vec.extend(attr.parse_args_with(Punctuated::<T, Token![,]>::parse_terminated)?);
            Ok(vec)
        })
}

pub enum InnerVariantMeta {
    DefaultWith { kw: kw::default_with, value: LitStr },
}

impl Parse for InnerVariantMeta {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let lookahead = input.lookahead1();
        if lookahead.peek(kw::default_with) {
            let kw = input.parse()?;
            let _: Token![=] = input.parse()?;
            let value = input.parse()?;
            Ok(InnerVariantMeta::DefaultWith { kw, value })
        } else {
            Err(lookahead.error())
        }
    }
}

pub trait InnerVariantExt {
    /// Get all the metadata associated with an enum variant inner.
    fn get_named_metadata(&self) -> syn::Result<Vec<InnerVariantMeta>>;
}

impl InnerVariantExt for Field {
    fn get_named_metadata(&self) -> syn::Result<Vec<InnerVariantMeta>> {
        let result = get_metadata_inner("magic", &self.attrs)?;
        self.attrs
            .iter()
            .filter(|attr| attr.meta.path().is_ident("default_with"))
            .try_fold(result, |vec, _attr| Ok(vec))
    }
}
