//! USF's application-lifecycle API surface, aligned with Bevy App 0.20.1.
//!
//! `usf-app` forwards Bevy's application and plugin model without taking
//! ownership of an application entry point. The host chooses how to construct
//! and run an app; content may provide plugins using this crate's API.

#![forbid(unsafe_code)]

/// The Bevy App version this API surface is pinned to.
pub const SUBSTRATE_VERSION: &str = "0.20.1";

pub use bevy_app::*;

/// Common application imports, aligned with Bevy App 0.20.1's prelude.
pub mod prelude {
    pub use bevy_app::prelude::*;
}

/// The ECS surface paired with this application API.
pub use usf_ecs as ecs;
