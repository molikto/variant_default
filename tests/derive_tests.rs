#![allow(dead_code)]

use strum::EnumDiscriminants;
use variant_default::VariantDefault;

#[test]
fn test_unit_variant() {
    #[derive(VariantDefault, EnumDiscriminants, Clone, PartialEq, Debug)]
    #[strum_discriminants(name(UnitEnumKind))]
    enum UnitEnum {
        A,
        B,
        #[variant_default(skip)]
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
        Single(i32),
        Double(String, bool),
        #[variant_default(skip)]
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
        Point { x: i32, y: i32 },
        Config { name: String, enabled: bool },
        #[variant_default(skip)]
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
        Unit,
        Tuple(i32, String),
        Named { a: bool, b: Vec<u8> },
        #[variant_default(skip)]
        NoDefaultUnit,
        #[variant_default(skip)]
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
        A,
        B(i32),
        C { x: bool },
    }

    assert!(AllDefault::variant_default(AllDefaultKind::A).is_some());
    assert!(AllDefault::variant_default(AllDefaultKind::B).is_some());
    assert!(AllDefault::variant_default(AllDefaultKind::C).is_some());
}

#[test]
fn test_all_variants_skipped() {
    #[derive(VariantDefault, EnumDiscriminants, Clone, PartialEq, Debug)]
    #[strum_discriminants(name(AllSkippedKind))]
    enum AllSkipped {
        #[variant_default(skip)]
        A,
        #[variant_default(skip)]
        B(i32),
        #[variant_default(skip)]
        C { x: bool },
    }

    assert_eq!(AllSkipped::variant_default(AllSkippedKind::A), None);
    assert_eq!(AllSkipped::variant_default(AllSkippedKind::B), None);
    assert_eq!(AllSkipped::variant_default(AllSkippedKind::C), None);
}

#[test]
fn test_default_discriminant_name() {
    // Without #[strum_discriminants(name(...))], strum generates {EnumName}Discriminants
    #[derive(VariantDefault, EnumDiscriminants, Clone, PartialEq, Debug)]
    enum MyEnum {
        Foo,
        Bar(i32),
        #[variant_default(skip)]
        Baz { x: String },
    }

    assert_eq!(
        MyEnum::variant_default(MyEnumDiscriminants::Foo),
        Some(MyEnum::Foo)
    );
    assert_eq!(
        MyEnum::variant_default(MyEnumDiscriminants::Bar),
        Some(MyEnum::Bar(0))
    );
    assert_eq!(MyEnum::variant_default(MyEnumDiscriminants::Baz), None);
}
