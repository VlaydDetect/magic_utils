use syn::{punctuated::Punctuated, Attribute, Expr, Ident, Lit, LitStr, Meta, Token, Variant};

#[derive(Clone, Copy)]
struct Directions<T> {
    output: Option<T>,
    input: Option<T>,
}

impl<T> Default for Directions<T> {
    fn default() -> Self {
        Self {
            output: None,
            input: None,
        }
    }
}

#[derive(Clone, Default)]
pub struct SerdeNaming {
    cases: Directions<VariantCase>,
}

#[derive(Default)]
pub struct SerdeVariantNames {
    pub output: Option<LitStr>,
    pub input: Option<LitStr>,
    pub aliases: Vec<LitStr>,
}

impl SerdeNaming {
    pub fn from_attrs(attrs: &[Attribute]) -> syn::Result<Self> {
        let mut cases = Directions::default();
        for meta in serde_metas(attrs)? {
            if meta.path().is_ident("rename_all") {
                let next = directional_settings(meta, VariantCase::parse)?;
                apply_direction(&mut cases.output, next.output, "rename_all serialize")?;
                apply_direction(&mut cases.input, next.input, "rename_all deserialize")?;
            }
        }
        Ok(Self {
            cases: Directions {
                output: cases.output.map(|(case, _)| case),
                input: cases.input.map(|(case, _)| case),
            },
        })
    }

    pub fn variant_names(
        &self,
        variant: &Variant,
        use_serde_case: bool,
    ) -> syn::Result<SerdeVariantNames> {
        let mut names = Directions::default();
        let mut aliases = Vec::new();
        for meta in serde_metas(&variant.attrs)? {
            if meta.path().is_ident("rename") {
                let next = directional_settings(meta, |value| Ok(value.clone()))?;
                apply_direction(&mut names.output, next.output, "rename serialize")?;
                apply_direction(&mut names.input, next.input, "rename deserialize")?;
            } else if meta.path().is_ident("alias") {
                let value = meta.require_name_value()?;
                aliases.push(string_value(&value.value)?.clone());
            }
        }
        let ident = &variant.ident;
        Ok(SerdeVariantNames {
            output: pick_name(names.output, self.cases.output, ident, use_serde_case),
            input: pick_name(names.input, self.cases.input, ident, use_serde_case),
            aliases,
        })
    }
}

fn pick_name(
    explicit: Option<(LitStr, LitStr)>,
    case: Option<VariantCase>,
    ident: &Ident,
    use_serde_case: bool,
) -> Option<LitStr> {
    explicit.map(|(name, _)| name).or_else(|| {
        case.filter(|_| use_serde_case)
            .map(|case| case.apply(ident))
    })
}

fn serde_metas(attrs: &[Attribute]) -> syn::Result<Vec<Meta>> {
    let mut metas = Vec::new();
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("serde")) {
        metas.extend(attr.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)?);
    }
    Ok(metas)
}

fn directional_settings<T>(
    meta: Meta,
    parse: impl Fn(&LitStr) -> syn::Result<T>,
) -> syn::Result<Directions<(T, LitStr)>> {
    if let Meta::NameValue(meta) = &meta {
        let value = string_value(&meta.value)?;
        return Ok(Directions {
            output: Some((parse(value)?, value.clone())),
            input: Some((parse(value)?, value.clone())),
        });
    }

    let mut settings = Directions::default();
    for item in meta
        .require_list()?
        .parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)?
    {
        let item = item.require_name_value()?;
        let value = string_value(&item.value)?;
        let entry = Some((parse(value)?, value.clone()));
        if item.path.is_ident("serialize") {
            apply_direction(&mut settings.output, entry, "serialize")?;
        } else if item.path.is_ident("deserialize") {
            apply_direction(&mut settings.input, entry, "deserialize")?;
        } else {
            return Err(syn::Error::new_spanned(
                &item.path,
                "expected serialize or deserialize",
            ));
        }
    }
    Ok(settings)
}

fn apply_direction<T>(
    target: &mut Option<(T, LitStr)>,
    new: Option<(T, LitStr)>,
    setting: &str,
) -> syn::Result<()> {
    if let Some((value, location)) = new {
        if target.is_some() {
            return Err(syn::Error::new_spanned(
                &location,
                format!("duplicate Serde {setting}"),
            ));
        }
        *target = Some((value, location));
    }
    Ok(())
}

fn string_value(expr: &Expr) -> syn::Result<&LitStr> {
    if let Expr::Lit(expr) = expr {
        if let Lit::Str(value) = &expr.lit {
            return Ok(value);
        }
    }
    Err(syn::Error::new_spanned(
        expr,
        "expected a string literal in Serde naming",
    ))
}

#[derive(Clone, Copy)]
enum VariantCase {
    Lower,
    Upper,
    Pascal,
    Camel,
    Snake,
    ScreamingSnake,
    Kebab,
    ScreamingKebab,
}

impl VariantCase {
    fn parse(value: &LitStr) -> syn::Result<Self> {
        match value.value().as_str() {
            "lowercase" => Ok(Self::Lower),
            "UPPERCASE" => Ok(Self::Upper),
            "PascalCase" => Ok(Self::Pascal),
            "camelCase" => Ok(Self::Camel),
            "snake_case" => Ok(Self::Snake),
            "SCREAMING_SNAKE_CASE" => Ok(Self::ScreamingSnake),
            "kebab-case" => Ok(Self::Kebab),
            "SCREAMING-KEBAB-CASE" => Ok(Self::ScreamingKebab),
            _ => Err(syn::Error::new_spanned(
                value,
                "unsupported Serde variant rename_all rule",
            )),
        }
    }

    fn apply(self, ident: &Ident) -> LitStr {
        let name = ident.to_string();
        let name = name.strip_prefix("r#").unwrap_or(&name);
        let transformed = match self {
            Self::Lower => name.to_ascii_lowercase(),
            Self::Upper => name.to_ascii_uppercase(),
            Self::Pascal => name.to_owned(),
            Self::Camel => {
                let mut chars = name.chars();
                let mut output = String::with_capacity(name.len());
                if let Some(first) = chars.next() {
                    output.push(first.to_ascii_lowercase());
                }
                output.push_str(chars.as_str());
                output
            }
            Self::Snake => split_variant_name(name, '_', false),
            Self::ScreamingSnake => split_variant_name(name, '_', true),
            Self::Kebab => split_variant_name(name, '-', false),
            Self::ScreamingKebab => split_variant_name(name, '-', true),
        };
        LitStr::new(&transformed, ident.span())
    }
}

// Serde splits before every uppercase character, including acronym letters.
fn split_variant_name(name: &str, separator: char, uppercase: bool) -> String {
    let mut output = String::with_capacity(name.len());
    for (position, ch) in name.char_indices() {
        if position != 0 && ch.is_uppercase() {
            output.push(separator);
        }
        output.push(if uppercase {
            ch.to_ascii_uppercase()
        } else {
            ch.to_ascii_lowercase()
        });
    }
    output
}
