//! USF-owned ECS authoring types backed by a private Bevy ECS implementation.
#![forbid(unsafe_code)]

extern crate self as usf_ecs;

mod bundle;
mod change_detection;
mod commands;
mod component;
mod entity;
mod event;
mod message;
mod query;
mod query_param;
mod query_state;
mod resource;
mod schedule;
mod system;
mod world;

pub use bundle::Bundle;
pub use change_detection::RemovedComponents;
pub use commands::{BackendCommandsExt, Command, Commands, EntityCommands};
pub use component::{
    Component, ComponentHook, ComponentMut, ComponentType, SparseStorage, Storage, StorageKind,
    TableStorage,
};
pub use entity::Entity;
pub use event::{EntityEvent, Event};
pub use message::{Message, MessageReader, MessageWriter};
pub use query::{
    Added, AnyOf, Changed, Has, Maybe, Or, Query, QueryCardinalityError, QueryCombinationsMut,
    QueryEntityError, QueryFilter, QueryManyMut, QueryMut, Read, ReadQueryData, With, Without,
    Write, WriteQueryData,
};
pub use query_param::{Populated, Single};
pub use query_state::{QueryState, ReadQueryState};
pub use resource::{
    LocalResourceMut, LocalResourceRef, Resource, ResourceMut, ResourceRef, WorldLocalResourceMut,
    WorldResourceMut,
};
#[doc(hidden)]
pub use schedule::{BackendScheduleLabel, BackendSystemSet};
pub use schedule::{LogLevel, ScheduleBuildSettings};
pub use schedule::{ScheduleLabel, SystemSet};
pub use system::{
    In, Local, ParamSet, ReadOnlySystemParam, StaticSystemParam, SystemParam, SystemParamError,
    SystemState,
};
pub use usf_ecs_macros::{Bundle, Component, ScheduleLabel, SystemSet};
#[doc(hidden)]
pub use world::BackendWorldExt;
pub use world::{ComponentHookContext, DeferredWorld, EntityMut, EntityRef, WorldMut, WorldRef};

/// Bevy version used internally by this implementation.
pub const SUBSTRATE_VERSION: &str = "0.20.1";

/// Common USF ECS authoring imports.
pub mod prelude {
    pub use crate::{
        Added, AnyOf, Bundle, Changed, Command, Commands, Component, ComponentHook,
        ComponentHookContext, ComponentMut, ComponentType, DeferredWorld, Entity, EntityCommands,
        EntityEvent, EntityMut, EntityRef, Event, Has, In, Local, LocalResourceMut,
        LocalResourceRef, LogLevel, Maybe, Message, MessageReader, MessageWriter, Or, ParamSet,
        Populated, Query, QueryCardinalityError, QueryCombinationsMut, QueryEntityError,
        QueryFilter, QueryManyMut, QueryMut, QueryState, Read, ReadOnlySystemParam, ReadQueryData,
        ReadQueryState, RemovedComponents, Resource, ResourceMut, ResourceRef,
        ScheduleBuildSettings, ScheduleLabel, Single, SparseStorage, StaticSystemParam, Storage,
        StorageKind, SystemParam, SystemParamError, SystemSet, SystemState, TableStorage, With,
        Without, WorldLocalResourceMut, WorldMut, WorldRef, WorldResourceMut, Write,
        WriteQueryData,
    };
}
