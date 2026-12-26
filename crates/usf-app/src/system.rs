use crate::{App, Schedule};
use usf_ecs::SystemSet;

/// A system or system composition accepted by the application scheduler.
/// The backend-specific conversion is confined to this implementation module.
pub trait SystemFunction<Marker> {
    #[doc(hidden)]
    fn register(self, app: &mut App, schedule: Schedule);
    #[doc(hidden)]
    fn register_chained(self, app: &mut App, schedule: Schedule);
    #[doc(hidden)]
    fn register_chained_ignore_deferred(self, app: &mut App, schedule: Schedule);
    #[doc(hidden)]
    fn register_chained_weak(self, app: &mut App, schedule: Schedule);
    #[doc(hidden)]
    fn register_label<L: usf_ecs::ScheduleLabel>(self, app: &mut App, schedule: L);
    #[doc(hidden)]
    fn register_chained_label<L: usf_ecs::ScheduleLabel>(self, app: &mut App, schedule: L);
    #[doc(hidden)]
    fn register_chained_ignore_deferred_label<L: usf_ecs::ScheduleLabel>(
        self,
        app: &mut App,
        schedule: L,
    );
    #[doc(hidden)]
    fn register_chained_weak_label<L: usf_ecs::ScheduleLabel>(self, app: &mut App, schedule: L);
    #[doc(hidden)]
    fn register_sub_app_label<L: usf_ecs::ScheduleLabel>(
        self,
        app: &mut crate::SubApp,
        schedule: L,
    );
    #[doc(hidden)]
    fn register_chained_sub_app_label<L: usf_ecs::ScheduleLabel>(
        self,
        app: &mut crate::SubApp,
        schedule: L,
    );
}

/// Hidden registration contract for USF-owned system configuration wrappers.
#[doc(hidden)]
pub trait ConfiguredSystemFunction<Marker> {
    fn register_configured(self, app: &mut App, schedule: Schedule);
    fn register_configured_label<L: usf_ecs::ScheduleLabel>(self, app: &mut App, schedule: L);
    fn register_configured_sub_app_label<L: usf_ecs::ScheduleLabel>(
        self,
        app: &mut crate::SubApp,
        schedule: L,
    );
}

/// A system composition carrying one authored system-set assignment.
pub struct InSet<F, S> {
    pub(crate) system: F,
    pub(crate) set: S,
}

/// A system composition carrying a run condition.
pub struct RunIf<F, C> {
    pub(crate) system: F,
    pub(crate) condition: C,
}

/// A system composition carrying both a set assignment and run condition.
pub struct InSetIf<F, S, C> {
    pub(crate) system: F,
    pub(crate) set: S,
    pub(crate) condition: C,
}

impl<S, Marker> SystemFunction<Marker> for S
where
    S: bevy_ecs::schedule::IntoScheduleConfigs<bevy_ecs::system::ScheduleSystem, Marker>,
{
    fn register(self, app: &mut App, schedule: Schedule) {
        app.add_backend_systems(schedule, self);
    }
    fn register_chained(self, app: &mut App, schedule: Schedule) {
        app.add_backend_systems(schedule, self.chain());
    }
    fn register_chained_ignore_deferred(self, app: &mut App, schedule: Schedule) {
        app.add_backend_systems(schedule, self.chain_ignore_deferred());
    }
    fn register_chained_weak(self, app: &mut App, schedule: Schedule) {
        app.add_backend_systems(schedule, self.chain_weak());
    }
    fn register_label<L: usf_ecs::ScheduleLabel>(self, app: &mut App, schedule: L) {
        app.inner
            .add_systems(usf_ecs::BackendScheduleLabel(schedule), self);
    }
    fn register_chained_label<L: usf_ecs::ScheduleLabel>(self, app: &mut App, schedule: L) {
        app.inner
            .add_systems(usf_ecs::BackendScheduleLabel(schedule), self.chain());
    }
    fn register_chained_ignore_deferred_label<L: usf_ecs::ScheduleLabel>(
        self,
        app: &mut App,
        schedule: L,
    ) {
        app.inner.add_systems(
            usf_ecs::BackendScheduleLabel(schedule),
            self.chain_ignore_deferred(),
        );
    }
    fn register_chained_weak_label<L: usf_ecs::ScheduleLabel>(self, app: &mut App, schedule: L) {
        app.inner
            .add_systems(usf_ecs::BackendScheduleLabel(schedule), self.chain_weak());
    }
    fn register_sub_app_label<L: usf_ecs::ScheduleLabel>(
        self,
        app: &mut crate::SubApp,
        schedule: L,
    ) {
        app.inner
            .add_systems(usf_ecs::BackendScheduleLabel(schedule), self);
    }
    fn register_chained_sub_app_label<L: usf_ecs::ScheduleLabel>(
        self,
        app: &mut crate::SubApp,
        schedule: L,
    ) {
        app.inner
            .add_systems(usf_ecs::BackendScheduleLabel(schedule), self.chain());
    }
}

impl<F, S, Marker> ConfiguredSystemFunction<Marker> for InSet<F, S>
where
    F: bevy_ecs::schedule::IntoScheduleConfigs<bevy_ecs::system::ScheduleSystem, Marker>,
    S: SystemSet,
{
    fn register_configured(self, app: &mut App, schedule: Schedule) {
        app.add_backend_systems(
            schedule,
            self.system.in_set(usf_ecs::BackendSystemSet(self.set)),
        );
    }
    fn register_configured_label<L: usf_ecs::ScheduleLabel>(self, app: &mut App, schedule: L) {
        app.inner.add_systems(
            usf_ecs::BackendScheduleLabel(schedule),
            self.system.in_set(usf_ecs::BackendSystemSet(self.set)),
        );
    }
    fn register_configured_sub_app_label<L: usf_ecs::ScheduleLabel>(
        self,
        app: &mut crate::SubApp,
        schedule: L,
    ) {
        app.inner.add_systems(
            usf_ecs::BackendScheduleLabel(schedule),
            self.system.in_set(usf_ecs::BackendSystemSet(self.set)),
        );
    }
}

impl<F, C, Marker, ConditionMarker> ConfiguredSystemFunction<(Marker, ConditionMarker)>
    for RunIf<F, C>
where
    F: bevy_ecs::schedule::IntoScheduleConfigs<bevy_ecs::system::ScheduleSystem, Marker>,
    C: bevy_ecs::system::IntoSystem<(), bool, ConditionMarker>,
    <C as bevy_ecs::system::IntoSystem<(), bool, ConditionMarker>>::System:
        bevy_ecs::system::ReadOnlySystem,
{
    fn register_configured(self, app: &mut App, schedule: Schedule) {
        app.add_backend_systems(schedule, self.system.run_if(self.condition));
    }
    fn register_configured_label<L: usf_ecs::ScheduleLabel>(self, app: &mut App, schedule: L) {
        app.inner.add_systems(
            usf_ecs::BackendScheduleLabel(schedule),
            self.system.run_if(self.condition),
        );
    }
    fn register_configured_sub_app_label<L: usf_ecs::ScheduleLabel>(
        self,
        app: &mut crate::SubApp,
        schedule: L,
    ) {
        app.inner.add_systems(
            usf_ecs::BackendScheduleLabel(schedule),
            self.system.run_if(self.condition),
        );
    }
}

impl<F, S, C, Marker, ConditionMarker> ConfiguredSystemFunction<(Marker, ConditionMarker)>
    for InSetIf<F, S, C>
where
    F: bevy_ecs::schedule::IntoScheduleConfigs<bevy_ecs::system::ScheduleSystem, Marker>,
    S: SystemSet,
    C: bevy_ecs::system::IntoSystem<(), bool, ConditionMarker>,
    <C as bevy_ecs::system::IntoSystem<(), bool, ConditionMarker>>::System:
        bevy_ecs::system::ReadOnlySystem,
{
    fn register_configured(self, app: &mut App, schedule: Schedule) {
        use bevy_ecs::schedule::IntoScheduleConfigs as _;
        app.add_backend_systems(
            schedule,
            self.system
                .in_set(usf_ecs::BackendSystemSet(self.set))
                .run_if(self.condition),
        );
    }
    fn register_configured_label<L: usf_ecs::ScheduleLabel>(self, app: &mut App, schedule: L) {
        use bevy_ecs::schedule::IntoScheduleConfigs as _;
        app.inner.add_systems(
            usf_ecs::BackendScheduleLabel(schedule),
            self.system
                .in_set(usf_ecs::BackendSystemSet(self.set))
                .run_if(self.condition),
        );
    }
    fn register_configured_sub_app_label<L: usf_ecs::ScheduleLabel>(
        self,
        app: &mut crate::SubApp,
        schedule: L,
    ) {
        use bevy_ecs::schedule::IntoScheduleConfigs as _;
        app.inner.add_systems(
            usf_ecs::BackendScheduleLabel(schedule),
            self.system
                .in_set(usf_ecs::BackendSystemSet(self.set))
                .run_if(self.condition),
        );
    }
}
