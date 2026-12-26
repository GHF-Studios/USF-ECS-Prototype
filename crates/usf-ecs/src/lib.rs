//! USF's ECS-facing API surface.
//!
//! This prototype deliberately forwards Bevy ECS 0.20.1's public types and
//! operations instead of wrapping their storage or reimplementing behavior.
//! Authored crates depend on `usf-ecs`; this crate owns the Bevy dependency and
//! the version/feature boundary.

#![forbid(unsafe_code)]

/// The Bevy ECS version this API surface is pinned to.
pub const SUBSTRATE_VERSION: &str = "0.20.1";

pub use bevy_ecs::{
    archetype, batching, bundle, change_detection, component, entity, entity_disabling, error,
    event, hierarchy, intern, label, lifecycle, message, name, never, observer, query,
    relationship, resource, schedule, spawn, storage, system, template, traversal, world,
};

#[cfg(feature = "reflection")]
pub use bevy_ecs::reflect;

pub use bevy_ecs::{ptr, utils};

/// Establishes the crate path expected by the ECS derive macros.
///
/// Invoke once in the crate root before deriving components, resources, or
/// other ECS types. Authored content then names only `usf_ecs`; the compatibility
/// path required by the upstream derive expansions stays inside this seam.
#[macro_export]
macro_rules! content_crate {
    () => {
        #[allow(unused_imports)]
        extern crate usf_ecs as bevy_ecs;
    };
}

/// Common ECS authoring imports, aligned with Bevy's 0.20.1 prelude.
pub mod prelude {
    pub use bevy_ecs::prelude::*;
}
