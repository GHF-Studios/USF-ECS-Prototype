use core::{fmt::Debug, hash::Hash};

/// A label that identifies a schedule in an app. User types derive
/// `usf_ecs::ScheduleLabel`; the adapter below supplies backend identity.
pub trait ScheduleLabel: Clone + Debug + Eq + Hash + Send + Sync + 'static {}

/// A label used to group systems for ordering and configuration.
pub trait SystemSet: Clone + Debug + Eq + Hash + Send + Sync + 'static {}

/// Private-to-the-contract bridge that lets authored labels participate in
/// backend schedules without requiring the authored type to implement backend traits.
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq, Hash, bevy_ecs::schedule::ScheduleLabel)]
pub struct BackendScheduleLabel<T: ScheduleLabel>(pub T);

#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq, Hash, bevy_ecs::schedule::SystemSet)]
pub struct BackendSystemSet<T: SystemSet>(pub T);
