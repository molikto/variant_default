//! A derive macro for defining per-variant default values on enums.
//!
//! This crate provides the `VariantDefault` trait and its derive macro,
//! allowing you to get a default value for each enum variant.
//!
//! All variants have a default by default (using `Default::default()` for fields).
//! Use `#[variant_default(skip)]` to opt-out a variant.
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
//!     UnitVariant,
//!     TupleVariant(i32, String),
//!     #[variant_default(skip)]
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
/// Use `#[derive(VariantDefault)]` to automatically implement this trait.
/// All variants have defaults by default; use `#[variant_default(skip)]` to opt-out.
pub trait VariantDefault: IntoDiscriminant + Sized {
    /// Returns the default value for the given discriminant, if one is defined.
    ///
    /// Returns `None` if the variant has `#[variant_default(skip)]`.
    fn variant_default(d: Self::Discriminant) -> Option<Self>;

    /// Change to the variant specified by the discriminant, by default 
    /// it just calls `variant_default`.
    fn change_to_variant(&self, d: Self::Discriminant) -> Option<Self> {
        Self::variant_default(d)
    }
}
