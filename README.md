Allow per-variant default value to be defined on a enum.

It gives a trait:

```
pub trait VariantDefault: strum::IntoDiscriminant {
    fn variant_default(d: Self::Discriminant) -> Option<Self>;
}
```