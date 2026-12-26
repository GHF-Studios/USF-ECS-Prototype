//! USF-owned app lifecycle and schedule surface, implemented with a private backend.
#![forbid(unsafe_code)]

mod app;
mod schedule;

pub use app::{App, Plugin, SystemFunction};
pub use schedule::Schedule;

pub const SUBSTRATE_VERSION: &str = "0.20.1";

pub mod prelude {
    pub use crate::{App, Plugin, Schedule, SystemFunction};
    pub use usf_ecs::prelude::*;
}
