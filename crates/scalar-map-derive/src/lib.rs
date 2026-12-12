//! **`#[derive(MapScalar)]`**: the generated half of
//! `geom_core::scalar_map` (that module's docs are the contract).
//!
//! The derive writes `MapScalar<T>` for a struct or enum generic over a
//! scalar `T` (its first type parameter, or the one
//! `#[map_scalar(scalar = S)]` names). Every field is bound by pattern,
//! never by `..`, and the value is rebuilt field by field:
//!
//! - a field whose type names `T` is mapped through its own
//!   `MapScalar<T>`, so a type with no map (a certificate) does not
//!   compile there;
//! - a field whose type does not name `T` holds no scalar and is cloned.
//!
//! The impl is bounded `T: Real` whatever the type asks of `T`.
//!
//! So a field added to a derived type is mapped the day it is added, and
//! one the map cannot cross fails to compile until its record is written
//! by hand, with every field mapped or dropped by name.

#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

use proc_macro::TokenStream;
use proc_macro2::{Ident, Span, TokenStream as Tokens, TokenTree};
use quote::{format_ident, quote};
use syn::{
    Data, DeriveInput, Fields, GenericParam, Generics, Type, parse_macro_input, spanned::Spanned,
};

/// See the crate docs.
#[proc_macro_derive(MapScalar, attributes(map_scalar))]
pub fn derive_map_scalar(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match expand(&input) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}

fn expand(input: &DeriveInput) -> syn::Result<Tokens> {
    let scalar = scalar_param(input)?;
    let name = &input.ident;
    let target = Ident::new("__MapScalarTarget", Span::call_site());
    // The impl is bounded on the scalar's `Real`, which the map needs,
    // whatever the type itself asks of it: a type bounded only on what
    // its own methods read (`T: Copy`) derives with no bound added to it.
    let mut generics = input.generics.clone();
    generics
        .make_where_clause()
        .predicates
        .push(syn::parse_quote!(#scalar: ::geom_core::Real));
    let (impl_generics, _, where_clause) = generics.split_for_impl();
    let (_, ty_generics, _) = input.generics.split_for_impl();
    let at_args = substituted_args(&input.generics, &scalar, &target);
    let body = match &input.data {
        Data::Struct(data) => {
            let (pattern, rebuilt) = fields(&data.fields, &scalar)?;
            quote! {
                let #name #pattern = self;
                #name #rebuilt
            }
        }
        Data::Enum(data) => {
            let arms = data
                .variants
                .iter()
                .map(|v| {
                    let variant = &v.ident;
                    let (pattern, rebuilt) = fields(&v.fields, &scalar)?;
                    Ok(quote! { #name::#variant #pattern => #name::#variant #rebuilt })
                })
                .collect::<syn::Result<Vec<_>>>()?;
            quote! {
                match self {
                    #(#arms,)*
                }
            }
        }
        Data::Union(u) => {
            return Err(syn::Error::new(
                u.union_token.span(),
                "MapScalar is derived for structs and enums",
            ));
        }
    };
    Ok(quote! {
        impl #impl_generics ::geom_core::scalar_map::MapScalar<#scalar> for #name #ty_generics
            #where_clause
        {
            type At<#target: ::geom_core::Real> = #name #at_args;

            #[allow(clippy::clone_on_copy, clippy::needless_borrow)]
            fn map_scalar<#target: ::geom_core::Real>(
                &self,
                by: &mut ::geom_core::scalar_map::Mapping<'_, #scalar, #target>,
            ) -> #name #at_args {
                #body
            }
        }
    })
}

/// The scalar parameter: `#[map_scalar(scalar = S)]`, else the first type
/// parameter.
fn scalar_param(input: &DeriveInput) -> syn::Result<Ident> {
    for attr in &input.attrs {
        if attr.path().is_ident("map_scalar") {
            let mut named = None;
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("scalar") {
                    named = Some(meta.value()?.parse::<Ident>()?);
                    Ok(())
                } else {
                    Err(meta.error("expected `scalar = <type parameter>`"))
                }
            })?;
            if let Some(named) = named {
                return Ok(named);
            }
        }
    }
    input
        .generics
        .params
        .iter()
        .find_map(|p| match p {
            GenericParam::Type(t) => Some(t.ident.clone()),
            _ => None,
        })
        .ok_or_else(|| {
            syn::Error::new(
                input.ident.span(),
                "MapScalar needs a scalar type parameter to map",
            )
        })
}

/// The type's own generic arguments with the scalar replaced by `target`.
fn substituted_args(generics: &Generics, scalar: &Ident, target: &Ident) -> Tokens {
    if generics.params.is_empty() {
        return Tokens::new();
    }
    let args = generics.params.iter().map(|p| match p {
        GenericParam::Type(t) if t.ident == *scalar => quote! { #target },
        GenericParam::Type(t) => {
            let id = &t.ident;
            quote! { #id }
        }
        GenericParam::Lifetime(l) => {
            let lt = &l.lifetime;
            quote! { #lt }
        }
        GenericParam::Const(c) => {
            let id = &c.ident;
            quote! { #id }
        }
    });
    quote! { < #(#args),* > }
}

/// The pattern that binds every field and the expression that rebuilds
/// the value at the target scalar.
fn fields(fields: &Fields, scalar: &Ident) -> syn::Result<(Tokens, Tokens)> {
    let mapped = |binding: &Ident, ty: &Type| {
        if names(ty, scalar) {
            quote! { ::geom_core::scalar_map::MapScalar::<#scalar>::map_scalar(#binding, by) }
        } else {
            quote! { ::core::clone::Clone::clone(#binding) }
        }
    };
    Ok(match fields {
        Fields::Named(named) => {
            let bindings: Vec<Ident> = named
                .named
                .iter()
                .map(|f| {
                    f.ident
                        .clone()
                        .ok_or_else(|| syn::Error::new(f.span(), "unnamed"))
                })
                .collect::<syn::Result<_>>()?;
            let values = named
                .named
                .iter()
                .zip(&bindings)
                .map(|(f, b)| mapped(b, &f.ty));
            (
                quote! { { #(#bindings),* } },
                quote! { { #(#bindings: #values),* } },
            )
        }
        Fields::Unnamed(unnamed) => {
            let bindings: Vec<Ident> = (0..unnamed.unnamed.len())
                .map(|i| format_ident!("__field{i}"))
                .collect();
            let values = unnamed
                .unnamed
                .iter()
                .zip(&bindings)
                .map(|(f, b)| mapped(b, &f.ty));
            (quote! { ( #(#bindings),* ) }, quote! { ( #(#values),* ) })
        }
        Fields::Unit => (Tokens::new(), Tokens::new()),
    })
}

/// Whether `ty` names the scalar parameter anywhere in its tokens.
fn names(ty: &Type, scalar: &Ident) -> bool {
    fn walk(tokens: Tokens, scalar: &Ident) -> bool {
        tokens.into_iter().any(|t| match t {
            TokenTree::Ident(id) => id == *scalar,
            TokenTree::Group(g) => walk(g.stream(), scalar),
            TokenTree::Punct(_) | TokenTree::Literal(_) => false,
        })
    }
    walk(quote! { #ty }, scalar)
}
