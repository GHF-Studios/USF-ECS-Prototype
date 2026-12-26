use bevy_ecs::schedule::ScheduleLabel as _;
use usf_ecs::{BackendScheduleLabel, BackendWorldExt, ScheduleLabel, WorldMut, WorldRef};

/// A separately scheduled world attached to a parent [`crate::App`].
pub struct SubApp {
    pub(crate) inner: bevy_app::SubApp,
}

impl SubApp {
    pub fn new() -> Self {
        Self {
            inner: bevy_app::SubApp::new(),
        }
    }

    pub fn world(&self) -> WorldRef<'_> {
        self.inner.world().usf_view()
    }
    pub fn world_mut(&mut self) -> WorldMut<'_> {
        self.inner.world_mut().usf_view_mut()
    }

    /// Choose the schedule run by this sub-app during its parent's update.
    pub fn set_update_schedule<L: ScheduleLabel>(&mut self, label: L) {
        self.inner.update_schedule = Some(BackendScheduleLabel(label).intern());
    }

    /// Run the configured schedule and clear change-detection trackers.
    pub fn update(&mut self) {
        self.inner.update();
    }

    pub fn run_schedule<L: ScheduleLabel>(&mut self, label: L) {
        self.inner
            .world_mut()
            .run_schedule(BackendScheduleLabel(label));
    }

    /// Add systems to an authored sub-app schedule.
    pub fn add_systems<L, M>(
        &mut self,
        label: L,
        systems: impl bevy_ecs::schedule::IntoScheduleConfigs<bevy_ecs::system::ScheduleSystem, M>,
    ) where
        L: ScheduleLabel,
    {
        self.inner.add_systems(BackendScheduleLabel(label), systems);
    }

    pub fn add_systems_to_set<L, S, M>(
        &mut self,
        label: L,
        set: S,
        systems: impl bevy_ecs::schedule::IntoScheduleConfigs<bevy_ecs::system::ScheduleSystem, M>,
    ) where
        L: ScheduleLabel,
        S: usf_ecs::SystemSet,
    {
        self.inner.add_systems(
            BackendScheduleLabel(label),
            systems.in_set(usf_ecs::BackendSystemSet(set)),
        );
    }

    pub fn add_systems_if<L, M, C, CM>(
        &mut self,
        label: L,
        systems: impl bevy_ecs::schedule::IntoScheduleConfigs<bevy_ecs::system::ScheduleSystem, M>,
        condition: C,
    ) where
        L: ScheduleLabel,
        C: bevy_ecs::system::IntoSystem<(), bool, CM>,
        <C as bevy_ecs::system::IntoSystem<(), bool, CM>>::System: bevy_ecs::system::ReadOnlySystem,
    {
        self.inner
            .add_systems(BackendScheduleLabel(label), systems.run_if(condition));
    }
}

impl Default for SubApp {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, bevy_app::AppLabel)]
pub(crate) struct NamedSubApp(String);

impl NamedSubApp {
    pub(crate) fn new(name: impl Into<String>) -> Self {
        Self(name.into())
    }
}
