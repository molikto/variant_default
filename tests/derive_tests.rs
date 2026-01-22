#![allow(dead_code)]

use strum::EnumDiscriminants;
use variant_default::VariantDefault;

#[test]
fn test_unit_variant() {
    #[derive(VariantDefault, EnumDiscriminants, Clone, PartialEq, Debug)]
    #[strum_discriminants(name(UnitEnumKind))]
    enum UnitEnum {
        #[variant_default]
        A,
        #[variant_default]
        B,
        C,
    }

    assert_eq!(UnitEnum::variant_default(UnitEnumKind::A), Some(UnitEnum::A));
    assert_eq!(UnitEnum::variant_default(UnitEnumKind::B), Some(UnitEnum::B));
    assert_eq!(UnitEnum::variant_default(UnitEnumKind::C), None);
}

#[test]
fn test_tuple_variant() {
    #[derive(VariantDefault, EnumDiscriminants, Clone, PartialEq, Debug)]
    #[strum_discriminants(name(TupleEnumKind))]
    enum TupleEnum {
        #[variant_default]
        Single(i32),
        #[variant_default]
        Double(String, bool),
        NoDefault(u8),
    }

    assert_eq!(
        TupleEnum::variant_default(TupleEnumKind::Single),
        Some(TupleEnum::Single(0))
    );
    assert_eq!(
        TupleEnum::variant_default(TupleEnumKind::Double),
        Some(TupleEnum::Double(String::new(), false))
    );
    assert_eq!(TupleEnum::variant_default(TupleEnumKind::NoDefault), None);
}

#[test]
fn test_named_variant() {
    #[derive(VariantDefault, EnumDiscriminants, Clone, PartialEq, Debug)]
    #[strum_discriminants(name(NamedEnumKind))]
    enum NamedEnum {
        #[variant_default]
        Point { x: i32, y: i32 },
        #[variant_default]
        Config { name: String, enabled: bool },
        NoDefault { value: u64 },
    }

    assert_eq!(
        NamedEnum::variant_default(NamedEnumKind::Point),
        Some(NamedEnum::Point { x: 0, y: 0 })
    );
    assert_eq!(
        NamedEnum::variant_default(NamedEnumKind::Config),
        Some(NamedEnum::Config {
            name: String::new(),
            enabled: false
        })
    );
    assert_eq!(NamedEnum::variant_default(NamedEnumKind::NoDefault), None);
}

#[test]
fn test_mixed_variants() {
    #[derive(VariantDefault, EnumDiscriminants, Clone, PartialEq, Debug)]
    #[strum_discriminants(name(MixedEnumKind))]
    enum MixedEnum {
        #[variant_default]
        Unit,
        #[variant_default]
        Tuple(i32, String),
        #[variant_default]
        Named { a: bool, b: Vec<u8> },
        NoDefaultUnit,
        NoDefaultTuple(f64),
    }

    assert_eq!(
        MixedEnum::variant_default(MixedEnumKind::Unit),
        Some(MixedEnum::Unit)
    );
    assert_eq!(
        MixedEnum::variant_default(MixedEnumKind::Tuple),
        Some(MixedEnum::Tuple(0, String::new()))
    );
    assert_eq!(
        MixedEnum::variant_default(MixedEnumKind::Named),
        Some(MixedEnum::Named {
            a: false,
            b: Vec::new()
        })
    );
    assert_eq!(MixedEnum::variant_default(MixedEnumKind::NoDefaultUnit), None);
    assert_eq!(
        MixedEnum::variant_default(MixedEnumKind::NoDefaultTuple),
        None
    );
}

#[test]
fn test_all_variants_have_default() {
    #[derive(VariantDefault, EnumDiscriminants, Clone, PartialEq, Debug)]
    #[strum_discriminants(name(AllDefaultKind))]
    enum AllDefault {
        #[variant_default]
        A,
        #[variant_default]
        B(i32),
        #[variant_default]
        C { x: bool },
    }

    assert!(AllDefault::variant_default(AllDefaultKind::A).is_some());
    assert!(AllDefault::variant_default(AllDefaultKind::B).is_some());
    assert!(AllDefault::variant_default(AllDefaultKind::C).is_some());
}

#[test]
fn test_no_variants_have_default() {
    #[derive(VariantDefault, EnumDiscriminants, Clone, PartialEq, Debug)]
    #[strum_discriminants(name(NoDefaultKind))]
    enum NoDefault {
        A,
        B(i32),
        C { x: bool },
    }

    assert_eq!(NoDefault::variant_default(NoDefaultKind::A), None);
    assert_eq!(NoDefault::variant_default(NoDefaultKind::B), None);
    assert_eq!(NoDefault::variant_default(NoDefaultKind::C), None);
}
