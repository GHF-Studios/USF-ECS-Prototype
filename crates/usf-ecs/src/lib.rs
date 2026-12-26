//! USF-owned ECS authoring types backed by a private Bevy ECS implementation.
#![forbid(unsafe_code)]

mod bundle;
mod component;
mod entity;
mod message;
mod system_param;
mod world;

pub use bundle::Bundle;
pub use component::{
    Component, ComponentMut, Resource, ResourceMut, ResourceRef, SparseStorage, Storage,
    StorageKind, TableStorage, WorldResourceMut,
};
pub use entity::Entity;
pub use message::{Message, MessageReader, MessageWriter};
pub use system_param::{Commands, Query, QueryMut};
#[doc(hidden)]
pub use world::BackendWorldExt;
pub use world::{WorldMut, WorldRef};

/// Bevy version used internally by this implementation.
pub const SUBSTRATE_VERSION: &str = "0.20.1";

/// Common USF ECS authoring imports.
pub mod prelude {
    pub use crate::{
        Bundle, Commands, Component, ComponentMut, Entity, Message, MessageReader, MessageWriter,
        Query, QueryMut, Resource, ResourceMut, ResourceRef, SparseStorage, Storage, StorageKind,
        TableStorage, WorldMut, WorldRef, WorldResourceMut,
    };
}
