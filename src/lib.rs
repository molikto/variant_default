//! A derive macro for defining per-variant default values on enums.
//!
//! This crate provides the `VariantDefault` trait and its derive macro,
//! allowing you to specify default values for individual enum variants.
//!
//! # Example
//!
//! ```
//! use variant_default::VariantDefault;
//! use strum::{EnumDiscriminants, IntoDiscriminant};
//!
//! #[derive(VariantDefault, EnumDiscriminants, Clone, PartialEq, Debug)]
//! #[strum_discriminants(name(MyEnumKind))]
//! enum MyEnum {
//!     #[variant_default]
//!     UnitVariant,
//!     #[variant_default]
//!     TupleVariant(i32, String),
//!     NoDefault { x: i32 },
//! }
//!
//! // Get the default value for a specific variant
//! assert_eq!(
//!     MyEnum::variant_default(MyEnumKind::UnitVariant),
//!     Some(MyEnum::UnitVariant)
//! );
//! assert_eq!(
//!     MyEnum::variant_default(MyEnumKind::TupleVariant),
//!     Some(MyEnum::TupleVariant(0, String::new()))
//! );
//! assert_eq!(
//!     MyEnum::variant_default(MyEnumKind::NoDefault),
//!     None
//! );
//! ```

pub use strum::IntoDiscriminant;
pub use variant_default_derive::VariantDefault;

/// A trait for enums that can provide a default value for each variant.
///
/// This trait works with `strum::IntoDiscriminant` to allow getting
/// a default instance of an enum given its discriminant.
///
/// Use the `#[derive(VariantDefault)]` macro and mark variants with
/// `#[variant_default]` to automatically implement this trait.
pub trait VariantDefault: IntoDiscriminant + Sized {
    /// Returns the default value for the given discriminant, if one is defined.
    ///
    /// Returns `None` if the variant does not have a `#[variant_default]` attribute.
    fn variant_default(d: Self::Discriminant) -> Option<Self>;
}
