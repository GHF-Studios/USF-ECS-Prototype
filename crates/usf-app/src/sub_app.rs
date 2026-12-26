use crate::{ConfiguredSystemFunction, InSet, InSetIf, RunIf, SystemFunction};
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

    /// Configure build diagnostics and deferred synchronization for schedules
    /// currently present in this sub-app. Schedules created later use their
    /// own defaults.
    pub fn configure_schedules(&mut self, settings: usf_ecs::ScheduleBuildSettings) -> &mut Self {
        self.inner
            .configure_schedules(crate::schedule::backend_build_settings(settings));
        self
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
    pub fn add_systems<L, F, M>(&mut self, label: L, systems: F)
    where
        L: ScheduleLabel,
        F: SystemFunction<M>,
    {
        systems.register_sub_app_label(self, label);
    }

    pub fn add_chained_systems<L, F, M>(&mut self, label: L, systems: F)
    where
        L: ScheduleLabel,
        F: SystemFunction<M>,
    {
        systems.register_chained_sub_app_label(self, label);
    }

    pub fn add_systems_to_set<L, S, F, M>(&mut self, label: L, set: S, systems: F)
    where
        L: ScheduleLabel,
        S: usf_ecs::SystemSet,
        InSet<F, S>: ConfiguredSystemFunction<M>,
    {
        InSet {
            system: systems,
            set,
        }
        .register_configured_sub_app_label(self, label);
    }

    pub fn add_systems_if<L, F, C, M, CM>(&mut self, label: L, systems: F, condition: C)
    where
        L: ScheduleLabel,
        RunIf<F, C>: ConfiguredSystemFunction<(M, CM)>,
    {
        RunIf {
            system: systems,
            condition,
        }
        .register_configured_sub_app_label(self, label);
    }

    pub fn add_systems_to_set_if<L, S, F, C, M, CM>(
        &mut self,
        label: L,
        set: S,
        systems: F,
        condition: C,
    ) where
        L: ScheduleLabel,
        S: usf_ecs::SystemSet,
        InSetIf<F, S, C>: ConfiguredSystemFunction<(M, CM)>,
    {
        InSetIf {
            system: systems,
            set,
            condition,
        }
        .register_configured_sub_app_label(self, label);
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
