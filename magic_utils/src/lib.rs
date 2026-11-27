//! # Magic Utils
//!
//! Magic Utils is a set of macros and traits for working with
//! enums and strings easier in Rust.

mod additional_attributes;

use core::iter::FusedIterator;

#[cfg(feature = "phf")]
#[doc(hidden)]
pub use phf as _private_phf_reexport_for_macro_if_phf_feature;

/// The `ParseError` enum is a collection of all the possible reasons
/// an enum can fail to parse from a string.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum ParseError {
    VariantNotFound,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> Result<(), std::fmt::Error> {
        // We could use our macro here, but this way we don't take a dependency on the
        // macros crate.
        match self {
            ParseError::VariantNotFound => write!(f, "Matching variant not found"),
        }
    }
}

impl std::error::Error for ParseError {
    fn description(&self) -> &str {
        match self {
            ParseError::VariantNotFound => {
                "Unable to find a variant of the given enum matching the string given. Matching \
                 can be extended with the Serialize attribute and is case sensitive."
            }
        }
    }
}

/// This trait designates that an `Enum` can be iterated over. It can
/// be auto generated using the [`EnumIter`](derive.EnumIter.html) derive macro.
///
/// # Example
///
/// ```rust
/// # use std::fmt::Debug;
/// // You need to bring the type into scope to use it!!!
/// use magic_utils::{EnumIter, IntoEnumIterator};
///
/// #[derive(EnumIter, Debug)]
/// enum Color {
///     Red,
///     Green { range: usize },
///     Blue(usize),
///     Yellow,
/// }
///
/// // Iterate over the items in an enum and perform some function on them.
/// fn generic_iterator<E, F>(pred: F)
/// where
///     E: IntoEnumIterator,
///     F: Fn(E),
/// {
///     for e in E::iter() {
///         pred(e)
///     }
/// }
///
/// generic_iterator::<Color, _>(|color| println!("{:?}", color));
/// ```
pub trait IntoEnumIterator: Sized {
    type Iterator: Iterator<Item = Self>
        + Clone
        + DoubleEndedIterator
        + ExactSizeIterator
        + FusedIterator;

    fn iter() -> Self::Iterator;
}

pub trait VariantIterator: Sized {
    type Iterator: Iterator<Item = Self>;

    fn iter() -> Self::Iterator;
}

/// Describes the Rust names of an enum's variants.
pub trait VariantMetadata {
    /// The number of variants compiled for the current configuration.
    const VARIANT_COUNT: usize;
    /// Rust variant names in declaration order.
    const VARIANT_NAMES: &'static [&'static str];

    /// The Rust name of the current variant.
    fn variant_name(&self) -> &'static str;
}

/// Structural information about one variant in the current build.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VariantInfo {
    name: &'static str,
    index: usize,
    description: Option<&'static str>,
}

impl VariantInfo {
    /// Creates a descriptor with a zero-based index in declaration order.
    pub const fn new(name: &'static str, index: usize, description: Option<&'static str>) -> Self {
        Self {
            name,
            index,
            description,
        }
    }

    /// Returns the Rust identifier of the variant.
    pub const fn name(self) -> &'static str {
        self.name
    }

    /// Returns the variant's zero-based index in the current build.
    pub const fn index(self) -> usize {
        self.index
    }

    /// Returns the variant's documentation when present.
    pub const fn description(self) -> Option<&'static str> {
        self.description
    }
}

/// Describes an enum's variants and their positions in declaration order.
///
/// The derive of `VariantMetadata` implements this trait for the same enum.
/// Indices depend on declaration order and the active Rust configuration.
pub trait EnumMetadata: VariantMetadata {
    /// The descriptor for every compiled variant, ordered by index.
    const VARIANT_INFOS: &'static [VariantInfo];

    /// Returns the Rust name of the enum.
    fn enum_name() -> &'static str;

    /// Returns an index into `Self::VARIANT_INFOS` for the current variant.
    fn variant_index(&self) -> usize;

    /// Returns the descriptor for the current variant.
    fn variant_info(&self) -> &'static VariantInfo {
        &Self::VARIANT_INFOS[self.variant_index()]
    }
}

/// Provides the user-defined metadata record associated with each compiled variant.
///
/// ```
/// use magic_utils::{TypedVariantMetadata, VariantMetadata};
///
/// struct StatusInfo {
///     code: u16,
///     message: &'static str,
/// }
///
/// #[derive(VariantMetadata)]
/// #[magic(metadata = StatusInfo)]
/// enum HttpStatus {
///     #[magic(meta(code = 200, message = "OK"))]
///     Ok,
///     #[magic(meta(code = 404, message = "Not Found"))]
///     NotFound,
/// }
///
/// assert_eq!(HttpStatus::Ok.metadata().code, 200);
/// assert_eq!(HttpStatus::NotFound.metadata().message, "Not Found");
/// ```
///
/// ```compile_fail
/// use magic_utils::VariantMetadata;
/// struct Info { code: u16 }
/// #[derive(VariantMetadata)]
/// #[magic(metadata = Info)]
/// enum MissingMetadata { Value }
/// ```
///
/// ```compile_fail
/// use magic_utils::VariantMetadata;
/// struct Info { code: u16 }
/// #[derive(VariantMetadata)]
/// #[magic(metadata = Info)]
/// enum DuplicateMetadata {
///     #[magic(meta(code = 1), meta(code = 2))]
///     Value,
/// }
/// ```
///
/// ```compile_fail
/// use magic_utils::VariantMetadata;
/// struct Info { code: u16 }
/// #[derive(VariantMetadata)]
/// #[magic(metadata = Info)]
/// enum IncorrectMetadata {
///     #[magic(meta(code = "not a number"))]
///     Value,
/// }
/// ```
pub trait TypedVariantMetadata: EnumMetadata {
    /// The concrete type supplied in `#[magic(metadata = Type)]`.
    type Metadata: Sync + 'static;

    #[doc(hidden)]
    /// Returns the static records indexed by the ordinals in `EnumMetadata`.
    fn metadata_records() -> &'static [Self::Metadata];

    /// Returns the static record for the current variant.
    fn metadata(&self) -> &'static Self::Metadata {
        &Self::metadata_records()[self.variant_index()]
    }
}

/// Associates additional pieces of information with an Enum. This can be
/// autoimplemented by deriving `EnumMessage` and annotating your variants with
/// `#[magic(message="...")]`.
///
/// # Example
///
/// ```rust
/// # use std::fmt::Debug;
/// // You need to bring the type into scope to use it!!!
/// use magic_utils::EnumMessage;
///
/// #[derive(PartialEq, Eq, Debug, EnumMessage)]
/// enum Pet {
///     #[magic(message="I have a dog")]
///     #[magic(detailed_message="My dog's name is Spots")]
///     Dog,
///     /// I am documented.
///     #[magic(message="I don't have a cat")]
///     Cat,
/// }
///
/// let my_pet = Pet::Dog;
/// assert_eq!("I have a dog", my_pet.get_message().unwrap());
/// ```
pub trait EnumMessage {
    fn get_message(&self) -> Option<&'static str>;
    fn get_detailed_message(&self) -> Option<&'static str>;

    /// Get the doc comment associated with a variant if it exists.
    fn get_documentation(&self) -> Option<&'static str>;
    fn get_serializations(&self) -> &'static [&'static str];
}

/// `EnumProperty` is a trait that makes it possible to store additional information
/// with enum variants. This trait is designed to be used with the macro of the same
/// name in the `magic_utils_macros` crate. Currently, the only string literals are supported
/// in attributes, the other methods will be implemented as additional attribute types
/// become stabilized.
///
/// # Example
///
/// ```rust
/// # use std::fmt::Debug;
/// // You need to bring the type into scope to use it!!!
/// use magic_utils::EnumProperty;
///
/// #[derive(PartialEq, Eq, Debug, EnumProperty)]
/// enum Class {
///     #[magic(props(Teacher="Ms.Frizzle", Room="201"))]
///     History,
///     #[magic(props(Teacher="Mr.Smith"))]
///     #[magic(props(Room="103"))]
///     Mathematics,
///     #[magic(props(Time="2:30"))]
///     Science,
/// }
///
/// let history = Class::History;
/// assert_eq!("Ms.Frizzle", history.get_str("Teacher").unwrap());
/// ```
pub trait EnumProperty {
    fn get_str(&self, prop: &str) -> Option<&'static str>;
    fn get_int(&self, _prop: &str) -> Option<i64> {
        None
    }

    fn get_bool(&self, _prop: &str) -> Option<bool> {
        None
    }
}

/// A trait for capturing the number of variants in Enum. This trait can be autoderived by
/// `magic_utils_macros`.
pub trait EnumCount {
    const COUNT: usize;
}

/// A trait for retrieving the names of each variant in Enum. This trait can
/// be autoderived by `magic_utils_macros`.
pub trait VariantNames {
    /// Names of the variants of this enum
    const VARIANTS: &'static [&'static str];
}

/// A trait for retrieving the enum generated by [`EnumDiscriminants`] from an associated
/// Type on the original enumeration. This trait can be auto-derived by `strum_macros`.
pub trait IntoDiscriminant {
    /// Enum listing the same variants as this enum but without any data fields
    type Discriminant;

    fn discriminant(&self) -> Self::Discriminant;
}

/// A trait for retrieving a static array containing all the variants in an Enum.
/// This trait can be autoderived by `magic_utils_macros`. For derived usage, all the
/// variants in the enumerator need to be unit-types, which means you can't autoderive
/// enums with inner data in one or more variants. Consider using it alongside
/// [`EnumDiscriminants`] if you require inner data but still want to have an
/// static array of variants.
pub trait VariantArray: Sized + 'static {
    const VARIANTS: &'static [Self];
}

#[cfg(feature = "derive")]
pub use magic_utils_macros::*;

macro_rules! document_macro_rexports {
    ($($export:ident),+) => {
        $(
            #[cfg(all(docsrs, feature = "derive"))]
            #[cfg_attr(docsrs, doc(cfg(feature = "derive")))]
            pub use magic_utils_macros::$export;
        )+
    };
}

// We actually only re-export these items individually if we're building
// for docsrs. You can do a weird thing where you rename the macro
// and then reference it through strum. The renaming feature should be deprecated now that
// 2018 edition is almost 2 years old, but we'll need to give people some time to do that.
document_macro_rexports! {
    AsRefStr,
    Display,
    EnumCount,
    EnumDiscriminants,
    EnumLookup,
    EnumSet,
    EnumIter,
    EnumMessage,
    EnumProperty,
    EnumString,
    VariantNames,
    VariantMetadata,
    FromRepr,
    IntoStaticStr,
    VariantArray,
    IntoVariants,
    EnumPartialEq
}
