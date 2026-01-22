use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Fields, Meta};

/// Derive macro for the `VariantDefault` trait.
///
/// All variants have a default value by default (using `Default::default()` for fields).
/// Use `#[variant_default(skip)]` to opt-out a variant from having a default.
///
/// # Example
///
/// ```ignore
/// use variant_default::VariantDefault;
/// use strum::{EnumDiscriminants, IntoDiscriminant};
///
/// #[derive(VariantDefault, EnumDiscriminants, Clone)]
/// #[strum_discriminants(name(MyEnumKind))]
/// enum MyEnum {
///     UnitVariant,
///     TupleVariant(i32, String),
///     #[variant_default(skip)]
///     NoDefault { x: i32 },
/// }
/// ```
#[proc_macro_derive(VariantDefault, attributes(variant_default))]
pub fn derive_variant_default(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let variants = match &input.data {
        Data::Enum(data) => &data.variants,
        _ => {
            return syn::Error::new_spanned(&input, "VariantDefault can only be derived for enums")
                .to_compile_error()
                .into();
        }
    };

    let mut match_arms = Vec::new();

    for variant in variants {
        let variant_ident = &variant.ident;
        let is_skipped = variant.attrs.iter().any(|attr| {
            if !attr.path().is_ident("variant_default") {
                return false;
            }
            if let Meta::List(meta_list) = &attr.meta {
                meta_list.tokens.to_string() == "skip"
            } else {
                false
            }
        });

        if !is_skipped {
            let constructor = match &variant.fields {
                Fields::Unit => quote! { #name::#variant_ident },
                Fields::Unnamed(fields) => {
                    let defaults = fields.unnamed.iter().map(|_| quote! { Default::default() });
                    quote! { #name::#variant_ident(#(#defaults),*) }
                }
                Fields::Named(fields) => {
                    let field_defaults = fields.named.iter().map(|f| {
                        let field_name = &f.ident;
                        quote! { #field_name: Default::default() }
                    });
                    quote! { #name::#variant_ident { #(#field_defaults),* } }
                }
            };

            match_arms.push(quote! {
                d if d == <#name as ::strum::IntoDiscriminant>::Discriminant::from(&#constructor) => {
                    Some(#constructor)
                }
            });
        }
    }

    let expanded = quote! {
        impl #impl_generics ::variant_default::VariantDefault for #name #ty_generics #where_clause {
            fn variant_default(d: <Self as ::strum::IntoDiscriminant>::Discriminant) -> Option<Self> {
                match d {
                    #(#match_arms)*
                    _ => None
                }
            }
        }
    };

    TokenStream::from(expanded)
}
