use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, parse_macro_input};

mod query_data;
mod system_input;
mod system_param;

/// Marks authored Rust data as a component payload accepted by USF queries.
/// The stored ECS component remains a USF-owned carrier.
#[proc_macro_derive(Component, attributes(component, require, entities))]
pub fn derive_component(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let mut hooks = std::collections::BTreeMap::<String, syn::Path>::new();
    let mut required = Vec::<(syn::Type, Option<syn::Expr>)>::new();
    let mut clone_behavior = quote!(::usf_ecs::PayloadCloneBehavior::Default);
    let mut clone_payload_enabled = false;
    for attribute in input
        .attrs
        .iter()
        .filter(|attribute| attribute.path().is_ident("component"))
    {
        let result = attribute.parse_nested_meta(|meta| {
            let Some(name) = meta.path.get_ident().map(ToString::to_string) else {
                return Err(meta.error("component hook name must be an identifier"));
            };
            if name == "clone_behavior" {
                let behavior = meta.value()?.parse::<syn::LitStr>()?;
                clone_behavior = match behavior.value().as_str() {
                    "default" => quote!(::usf_ecs::PayloadCloneBehavior::Default),
                    "ignore" => quote!(::usf_ecs::PayloadCloneBehavior::Ignore),
                    "clone" => {
                        clone_payload_enabled = true;
                        quote!(::usf_ecs::PayloadCloneBehavior::Clone)
                    }
                    _ => {
                        return Err(syn::Error::new_spanned(
                            behavior,
                            "expected \"default\", \"ignore\", or \"clone\"",
                        ));
                    }
                };
                return Ok(());
            }
            let path: syn::Path = meta.value()?.parse()?;
            if !matches!(
                name.as_str(),
                "on_add" | "on_insert" | "on_discard" | "on_remove" | "on_despawn"
            ) {
                return Err(meta.error("unsupported component hook"));
            }
            hooks.insert(name, path);
            Ok(())
        });
        if let Err(error) = result {
            return error.to_compile_error().into();
        }
    }
    for attribute in input
        .attrs
        .iter()
        .filter(|attribute| attribute.path().is_ident("require"))
    {
        let result = attribute.parse_nested_meta(|meta| {
            let required_type = syn::Type::Path(syn::TypePath {
                qself: None,
                path: meta.path.clone(),
            });
            let constructor = if meta.input.peek(syn::Token![=]) {
                Some(meta.value()?.parse::<syn::Expr>()?)
            } else {
                None
            };
            required.push((required_type, constructor));
            Ok(())
        });
        if let Err(error) = result {
            return error.to_compile_error().into();
        }
    }
    let mut generics = input.generics.clone();
    let type_generics = input.generics.split_for_impl().1;
    generics
        .make_where_clause()
        .predicates
        .push(syn::parse_quote!(#name #type_generics: Send + Sync + 'static));
    let mapped_members: Vec<_> = match &input.data {
        syn::Data::Struct(data) => data
            .fields
            .iter()
            .enumerate()
            .filter(|(_, field)| {
                field
                    .attrs
                    .iter()
                    .any(|attribute| attribute.path().is_ident("entities"))
            })
            .map(|(index, field)| {
                let ty = &field.ty;
                generics
                    .make_where_clause()
                    .predicates
                    .push(syn::parse_quote!(#ty: ::usf_ecs::MapEntities));
                field
                    .ident
                    .clone()
                    .map(syn::Member::Named)
                    .unwrap_or_else(|| syn::Member::Unnamed(syn::Index::from(index)))
            })
            .collect(),
        _ => Vec::new(),
    };
    let clone_payload = if clone_payload_enabled {
        generics
            .make_where_clause()
            .predicates
            .push(syn::parse_quote!(#name #type_generics: ::core::clone::Clone));
        quote! {
            fn clone_payload(value: &Self) -> Option<Self> {
                Some(value.clone())
            }
        }
    } else {
        quote!()
    };
    let map_entities = mapped_members
        .iter()
        .map(|member| quote!(::usf_ecs::MapEntities::map_entities(&mut self.#member, mapper);));
    for (required_type, constructor) in &required {
        if constructor.is_some() {
            generics.make_where_clause().predicates.push(
                syn::parse_quote!(#required_type: ::usf_ecs::ComponentType + Send + Sync + 'static),
            );
        } else {
            generics.make_where_clause().predicates.push(syn::parse_quote!(
                #required_type: ::usf_ecs::ComponentType + ::core::default::Default + Send + Sync + 'static
            ));
        }
    }
    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    let hook_constants = hooks.iter().map(|(hook, path)| {
        let hook = syn::Ident::new(&hook.to_ascii_uppercase(), name.span());
        quote! {
            const #hook: Option<::usf_ecs::ComponentHook> = Some(#path);
        }
    });
    let required_registrations =
        required
            .iter()
            .map(|(required_type, constructor)| match constructor {
                Some(constructor) => quote! {
                builder.register_with::<#required_type, ::usf_ecs::TableStorage>(|| #constructor);
                    },
                None => quote! {
                builder.register::<#required_type, ::usf_ecs::TableStorage>();
                    },
            });
    let expanded = quote! {
        impl #impl_generics ::usf_ecs::ComponentType for #name #type_generics #where_clause {
            const CLONE_BEHAVIOR: ::usf_ecs::PayloadCloneBehavior = #clone_behavior;
            #(#hook_constants)*
            #clone_payload
            fn map_entities<__UsfMapper: ::usf_ecs::EntityMapper>(
                &mut self,
                mapper: &mut __UsfMapper,
            ) {
                #(#map_entities)*
            }
            fn register_required_components<__UsfStorage: ::usf_ecs::Storage>(
                builder: &mut ::usf_ecs::RequiredComponentsBuilder<'_, '_, '_>,
            ) {
                #(#required_registrations)*
            }
        }
    };
    expanded.into()
}

/// Bridges a manually implemented USF `FromWorld` contract into the backend
/// hook required by Bevy's `with_input_from` system adapter.
#[proc_macro_derive(FromWorld)]
pub fn derive_from_world(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
    quote! {
        impl #impl_generics ::usf_ecs::__private::bevy_ecs::world::FromWorld
            for #name #type_generics #where_clause
        {
            fn from_world(
                world: &mut ::usf_ecs::__private::bevy_ecs::world::World,
            ) -> Self {
                <Self as ::usf_ecs::FromWorld>::from_world(
                    &mut ::usf_ecs::__private::world_mut_from_backend(world),
                )
            }
        }
    }
    .into()
}

/// Recursively remaps every field in an authored entity-bearing data struct.
#[proc_macro_derive(MapEntities)]
pub fn derive_map_entities(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let fields = match &input.data {
        syn::Data::Struct(data) => &data.fields,
        _ => {
            return syn::Error::new_spanned(name, "MapEntities can only be derived for structs")
                .to_compile_error()
                .into();
        }
    };

    let mut generics = input.generics.clone();
    for field in &fields.iter().collect::<Vec<_>>() {
        let ty = &field.ty;
        generics
            .make_where_clause()
            .predicates
            .push(syn::parse_quote!(#ty: ::usf_ecs::MapEntities));
    }
    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    let members = fields.iter().enumerate().map(|(index, field)| {
        field
            .ident
            .clone()
            .map(syn::Member::Named)
            .unwrap_or_else(|| syn::Member::Unnamed(syn::Index::from(index)))
    });
    let expanded = quote! {
        impl #impl_generics ::usf_ecs::MapEntities for #name #type_generics #where_clause {
            fn map_entities<__UsfMapper: ::usf_ecs::EntityMapper>(
                &mut self,
                mapper: &mut __UsfMapper,
            ) {
                #( ::usf_ecs::MapEntities::map_entities(&mut self.#members, mapper); )*
            }
        }
    };
    expanded.into()
}

/// Composes fields of a Rust struct as an ECS component bundle.
#[proc_macro_derive(Bundle)]
pub fn derive_bundle(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let fields = match &input.data {
        syn::Data::Struct(data) => &data.fields,
        _ => {
            return syn::Error::new_spanned(name, "Bundle can only be derived for structs")
                .to_compile_error()
                .into();
        }
    };
    let (accessors, field_types): (Vec<_>, Vec<_>) = fields
        .iter()
        .enumerate()
        .map(|(index, field)| {
            let accessor = field
                .ident
                .as_ref()
                .map(|ident| quote!(#ident))
                .unwrap_or_else(|| {
                    let index = syn::Index::from(index);
                    quote!(#index)
                });
            (accessor, field.ty.clone())
        })
        .unzip();
    let mut generics = input.generics.clone();
    for ty in &field_types {
        generics
            .make_where_clause()
            .predicates
            .push(syn::parse_quote!(#ty: ::usf_ecs::ComponentType + Send + Sync + 'static));
    }
    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    let values = accessors
        .iter()
        .map(|field| quote!(::usf_ecs::Component::new(self.#field)));
    let bundle = quote!((#(#values,)*));
    let batch_values = accessors
        .iter()
        .map(|field| quote!(::usf_ecs::Component::new(value.#field)));
    let batch_bundle = quote!((#(#batch_values,)*));
    let tuple_types = field_types
        .iter()
        .map(|ty| quote!(::usf_ecs::Component<#ty>));
    let tuple_type = quote!((#(#tuple_types,)*));
    let expanded = quote! {
        impl #impl_generics ::usf_ecs::Bundle for #name #type_generics #where_clause {
            fn spawn_many_into<I>(bundles: I, world: &mut ::usf_ecs::WorldMut<'_>) -> ::std::vec::Vec<::usf_ecs::Entity>
            where I: ::std::iter::IntoIterator<Item = Self> {
                <#tuple_type as ::usf_ecs::Bundle>::spawn_many_into(
                    bundles.into_iter().map(|value| #batch_bundle),
                    world,
                )
            }
            fn spawn_into(self, world: &mut ::usf_ecs::WorldMut<'_>) -> ::usf_ecs::Entity {
                world.spawn(#bundle).id()
            }
            fn insert_into(self, world: &mut ::usf_ecs::WorldMut<'_>, entity: ::usf_ecs::Entity) -> bool {
                world.insert(entity, #bundle)
            }
            fn command_spawn(self, commands: &mut ::usf_ecs::Commands<'_, '_>) -> ::usf_ecs::Entity {
                commands.spawn(#bundle).id()
            }
            fn command_insert(self, commands: &mut ::usf_ecs::Commands<'_, '_>, entity: ::usf_ecs::Entity) {
                commands.insert(entity, #bundle);
            }
        }
    };
    expanded.into()
}

/// Defines a system-set label using the USF-facing namespace.
#[proc_macro_derive(SystemSet)]
pub fn derive_system_set(input: TokenStream) -> TokenStream {
    derive_label(input, "SystemSet")
}

/// Defines a schedule label using the USF-facing namespace.
#[proc_macro_derive(ScheduleLabel)]
pub fn derive_schedule_label(input: TokenStream) -> TokenStream {
    derive_label(input, "ScheduleLabel")
}

/// Implements a custom system parameter using the USF-facing parameter fields.
///
/// The generated backend implementation points through `usf_ecs`'s hidden
/// support path, so authored crates do not need a direct `bevy_ecs` dependency.
#[proc_macro_derive(SystemParam, attributes(system_param))]
pub fn derive_system_param(input: TokenStream) -> TokenStream {
    system_param::derive(input)
}

/// Implements the USF and substrate contracts for a one-field input wrapper.
#[proc_macro_derive(SystemInput)]
pub fn derive_system_input(input: TokenStream) -> TokenStream {
    system_input::derive(input)
}

/// Bridges a USF-authored input conversion into the substrate system contract.
#[proc_macro_derive(FromInput, attributes(from_input))]
pub fn derive_from_input(input: TokenStream) -> TokenStream {
    system_input::derive_from_input(input)
}

/// Composes supported USF query fields into a named query-data shape.
#[proc_macro_derive(QueryData, attributes(query_data))]
pub fn derive_query_data(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    query_data::derive(input).into()
}

fn derive_label(input: TokenStream, usf_trait: &str) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let generics = &input.generics;
    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    let usf_trait = syn::Ident::new(usf_trait, name.span());
    let expanded = quote! {
        impl #impl_generics ::usf_ecs::#usf_trait for #name #type_generics #where_clause {}
    };
    expanded.into()
}
