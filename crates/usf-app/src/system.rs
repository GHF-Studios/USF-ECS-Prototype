use crate::{App, Schedule};

/// A system or system composition accepted by the application scheduler.
/// Schedule configuration is also available through focused `App` methods,
/// so content does not need the backend's extension traits in scope.
pub trait SystemFunction<Marker> {
    #[doc(hidden)]
    fn register(self, app: &mut App, schedule: Schedule);
    #[doc(hidden)]
    fn register_label<L: usf_ecs::ScheduleLabel>(self, app: &mut App, schedule: L);
}

impl<S, Marker> SystemFunction<Marker> for S
where
    S: bevy_ecs::schedule::IntoScheduleConfigs<bevy_ecs::system::ScheduleSystem, Marker>,
{
    fn register(self, app: &mut App, schedule: Schedule) {
        app.add_backend_systems(schedule, self);
    }
    fn register_label<L: usf_ecs::ScheduleLabel>(self, app: &mut App, schedule: L) {
        app.inner
            .add_systems(usf_ecs::BackendScheduleLabel(schedule), self);
    }
}
