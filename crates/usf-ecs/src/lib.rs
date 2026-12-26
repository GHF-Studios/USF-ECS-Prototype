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

/// Common ECS authoring imports, aligned with Bevy's 0.20.1 prelude.
pub mod prelude {
    pub use bevy_ecs::prelude::*;
}
