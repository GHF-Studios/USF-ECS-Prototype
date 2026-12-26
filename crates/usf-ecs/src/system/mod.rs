mod input;
mod local;
mod param;

/// A value accepted as a system parameter by the USF scheduling surface.
/// Backend scheduling and access analysis are implemented by the ECS substrate.
pub use input::In;
pub use local::Local;
pub use param::{
    ParamSet, ReadOnlySystemParam, StaticSystemParam, SystemParam, SystemParamError, SystemState,
};
