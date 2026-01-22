# variant_default

A derive macro for getting default values per enum variant.

## Overview

This crate provides the `VariantDefault` trait and its derive macro, allowing you to get a default instance of an enum given its discriminant. It works with [strum](https://crates.io/crates/strum)'s `EnumDiscriminants` to provide type-safe variant selection.

All variants have a default by default (fields use `Default::default()`). Use `#[variant_default(skip)]` to opt-out specific variants.

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
variant-default = "0.1"
strum = { version = "0.27", features = ["derive"] }
```

## Usage

```rust
use variant_default::VariantDefault;
use strum::{EnumDiscriminants, IntoDiscriminant};

#[derive(VariantDefault, EnumDiscriminants, Clone, PartialEq, Debug)]
enum Command {
    Start,
    Stop,
    Move { x: i32, y: i32 },
    Send(String, u32),
    #[variant_default(skip)]
    Custom(Box<dyn Fn()>),  // No default - not all types implement Default
}

// Get default values by discriminant
assert_eq!(
    Command::variant_default(CommandDiscriminants::Start),
    Some(Command::Start)
);
assert_eq!(
    Command::variant_default(CommandDiscriminants::Move),
    Some(Command::Move { x: 0, y: 0 })
);
assert_eq!(
    Command::variant_default(CommandDiscriminants::Send),
    Some(Command::Send(String::new(), 0))
);
assert_eq!(
    Command::variant_default(CommandDiscriminants::Custom),
    None  // Skipped variant returns None
);
```

## Custom Discriminant Names

By default, strum generates `{EnumName}Discriminants`. You can customize this:

```rust
#[derive(VariantDefault, EnumDiscriminants)]
#[strum_discriminants(name(CommandKind))]
enum Command {
    Start,
    Stop,
}

// Now use CommandKind instead of CommandDiscriminants
let _ = Command::variant_default(CommandKind::Start);
```

## The Trait

```rust
pub trait VariantDefault: strum::IntoDiscriminant + Sized {
    fn variant_default(d: Self::Discriminant) -> Option<Self>;
}
```

## License

MIT
