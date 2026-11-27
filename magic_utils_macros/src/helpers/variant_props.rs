use std::default::Default;
use syn::{Ident, Lit, LitStr, Variant};

use super::case_style::{CaseStyle, CaseStyleHelpers};
use super::metadata::{kw, MetadataField, VariantExt, VariantMeta};
use super::occurrence_error;
use super::serde_naming::SerdeVariantNames;
use super::type_props::MagicTypeProperties;

pub trait HasMagicVariantProperties {
    fn get_variant_properties(&self) -> syn::Result<MagicVariantProperties>;
}

#[derive(Clone, Default)]
pub struct MagicVariantProperties {
    pub transparent: Option<kw::transparent>,
    pub disabled: Option<kw::disabled>,
    pub default: Option<kw::default>,
    pub default_with: Option<LitStr>,
    pub ascii_case_insensitive: Option<bool>,
    pub message: Option<LitStr>,
    pub detailed_message: Option<LitStr>,
    pub documentation: Vec<LitStr>,
    pub props: Vec<(LitStr, Lit)>,
    pub metadata_fields: Option<(kw::meta, Vec<MetadataField>)>,
    serialize: Vec<LitStr>,
    pub to_string: Option<LitStr>,
    ident: Option<Ident>,
    pub into: Option<kw::into>,
}

impl MagicVariantProperties {
    fn ident_as_str(&self, case_style: Option<CaseStyle>) -> LitStr {
        let ident = self.ident.as_ref().expect("identifier");
        LitStr::new(&ident.convert_case(case_style), ident.span())
    }

    pub fn get_preferred_name(
        &self,
        variant: &Variant,
        props: &MagicTypeProperties,
    ) -> syn::Result<LitStr> {
        let serde = serde_names(variant, props)?;
        let mut output = self.to_string.as_ref().cloned().unwrap_or_else(|| {
            self.serialize
                .iter()
                .max_by_key(|s| s.value().len())
                .cloned()
                .or(serde.output)
                .unwrap_or_else(|| self.ident_as_str(props.case_style))
        });

        if let Some(prefix) = &props.prefix {
            output = LitStr::new(&(prefix.value() + &output.value()), output.span());
        }

        if let Some(suffix) = &props.suffix {
            output = LitStr::new(&(output.value() + &suffix.value()), output.span());
        }

        Ok(output)
    }

    pub fn get_serializations(
        &self,
        variant: &Variant,
        props: &MagicTypeProperties,
    ) -> syn::Result<Vec<LitStr>> {
        let serde = serde_names(variant, props)?;
        let mut attrs = self.serialize.clone();
        if let Some(to_string) = &self.to_string {
            attrs.push(to_string.clone());
        }

        if attrs.is_empty() {
            attrs.push(
                serde
                    .input
                    .unwrap_or_else(|| self.ident_as_str(props.case_style)),
            );
        }

        for alias in serde.aliases {
            if !attrs
                .iter()
                .any(|existing| existing.value() == alias.value())
            {
                attrs.push(alias);
            }
        }
        Ok(attrs)
    }
}

fn serde_names(variant: &Variant, props: &MagicTypeProperties) -> syn::Result<SerdeVariantNames> {
    match &props.serde_naming {
        Some(naming) => naming.variant_names(variant, props.case_style.is_none()),
        None => Ok(SerdeVariantNames::default()),
    }
}

impl HasMagicVariantProperties for Variant {
    fn get_variant_properties(&self) -> syn::Result<MagicVariantProperties> {
        let mut output = MagicVariantProperties {
            ident: Some(self.ident.clone()),
            ..Default::default()
        };

        let mut message_kw = None;
        let mut detailed_message_kw = None;
        let mut transparent_kw = None;
        let mut disabled_kw = None;
        let mut default_kw = None;
        let mut default_with_kw = None;
        let mut to_string_kw = None;
        let mut ascii_case_insensitive_kw = None;
        let mut into_kw = None;
        let mut metadata_kw = None;
        for meta in self.get_metadata()? {
            match meta {
                VariantMeta::Message { value, kw } => {
                    if let Some(fst_kw) = message_kw {
                        return Err(occurrence_error(fst_kw, kw, "message"));
                    }

                    message_kw = Some(kw);
                    output.message = Some(value);
                }
                VariantMeta::DetailedMessage { value, kw } => {
                    if let Some(fst_kw) = detailed_message_kw {
                        return Err(occurrence_error(fst_kw, kw, "detailed_message"));
                    }

                    detailed_message_kw = Some(kw);
                    output.detailed_message = Some(value);
                }
                VariantMeta::Documentation { value } => {
                    output.documentation.push(value);
                }
                VariantMeta::Serialize { value, .. } => {
                    output.serialize.push(value);
                }
                VariantMeta::ToString { value, kw } => {
                    if let Some(fst_kw) = to_string_kw {
                        return Err(occurrence_error(fst_kw, kw, "to_string"));
                    }

                    to_string_kw = Some(kw);
                    output.to_string = Some(value);
                }
                VariantMeta::Transparent(kw) => {
                    if let Some(fst_kw) = transparent_kw {
                        return Err(occurrence_error(fst_kw, kw, "transparent"));
                    }

                    transparent_kw = Some(kw);
                    output.transparent = Some(kw);
                }
                VariantMeta::Disabled(kw) => {
                    if let Some(fst_kw) = disabled_kw {
                        return Err(occurrence_error(fst_kw, kw, "disabled"));
                    }

                    disabled_kw = Some(kw);
                    output.disabled = Some(kw);
                }
                VariantMeta::Default(kw) => {
                    if let Some(fst_kw) = default_kw {
                        return Err(occurrence_error(fst_kw, kw, "default"));
                    }

                    default_kw = Some(kw);
                    output.default = Some(kw);
                }
                VariantMeta::DefaultWith { kw, value } => {
                    if let Some(fst_kw) = default_with_kw {
                        return Err(occurrence_error(fst_kw, kw, "default_with"));
                    }

                    default_with_kw = Some(kw);
                    output.default_with = Some(value);
                }
                VariantMeta::AsciiCaseInsensitive { kw, value } => {
                    if let Some(fst_kw) = ascii_case_insensitive_kw {
                        return Err(occurrence_error(fst_kw, kw, "ascii_case_insensitive"));
                    }

                    ascii_case_insensitive_kw = Some(kw);
                    output.ascii_case_insensitive = Some(value);
                }
                VariantMeta::Props { props, .. } => {
                    output.props.extend(props);
                }
                VariantMeta::Metadata { kw, fields } => {
                    if let Some(first) = metadata_kw.replace(kw) {
                        return Err(occurrence_error(first, kw, "meta"));
                    }
                    output.metadata_fields = Some((kw, fields));
                }
                VariantMeta::Into { kw } => {
                    if let Some(fst_kw) = into_kw {
                        return Err(occurrence_error(fst_kw, kw, "into"));
                    }

                    into_kw = Some(kw);
                    output.into = into_kw;
                }
            }
        }

        Ok(output)
    }
}
