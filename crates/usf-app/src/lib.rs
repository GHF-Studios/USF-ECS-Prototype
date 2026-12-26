//! USF-owned app lifecycle and schedule surface, implemented with a private backend.
#![forbid(unsafe_code)]

mod app;
mod exit;
mod plugin;
mod schedule;
mod sub_app;
mod system;

pub use app::App;
pub use exit::AppExit;
pub use plugin::{Plugin, PluginGroup, PluginGroupBuilder};
pub use schedule::Schedule;
pub use sub_app::SubApp;
pub use system::SystemFunction;
#[doc(hidden)]
pub use system::{ConfiguredSystemFunction, InSet, InSetIf, RunIf};

pub const SUBSTRATE_VERSION: &str = "0.20.1";

pub mod prelude {
    pub use crate::{
        App, AppExit, Plugin, PluginGroup, PluginGroupBuilder, Schedule, SubApp, SystemFunction,
    };
    pub use usf_ecs::prelude::*;
}
