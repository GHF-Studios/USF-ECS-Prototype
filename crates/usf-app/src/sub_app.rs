use crate::{
    IntoSystemSetConfigs, ScheduleExecutor, ScheduleExecutorError, ScheduleTarget, SystemFunction,
};
use bevy_ecs::schedule::ScheduleLabel as _;
use usf_ecs::{
    BackendScheduleLabel, BackendWorldExt, Disabled, ScheduleLabel, TableStorage, WorldMut,
    WorldRef,
};

/// A separately scheduled world attached to a parent [`crate::App`].
pub struct SubApp {
    pub(crate) inner: bevy_app::SubApp,
}

impl SubApp {
    pub fn new() -> Self {
        let mut inner = bevy_app::SubApp::new();
        inner
            .world_mut()
            .usf_view_mut()
            .register_disabling_component::<Disabled, TableStorage>();
        Self { inner }
    }

    pub fn world(&self) -> WorldRef<'_> {
        self.inner.world().usf_view()
    }
    pub fn world_mut(&mut self) -> WorldMut<'_> {
        self.inner.world_mut().usf_view_mut()
    }

    pub fn insert_resource<T: Send + Sync + 'static>(&mut self, resource: T) -> &mut Self {
        self.world_mut().insert_resource(resource);
        self
    }

    pub fn init_resource<T: Default + Send + Sync + 'static>(&mut self) -> &mut Self {
        self.world_mut().init_resource::<T>();
        self
    }

    pub fn init_resource_with<T: Send + Sync + 'static>(
        &mut self,
        initialize: impl FnOnce(&mut WorldMut<'_>) -> T,
    ) -> &mut Self {
        self.world_mut().init_resource_with(initialize);
        self
    }

    pub fn insert_local_resource<T: 'static>(&mut self, resource: T) -> &mut Self {
        self.world_mut().insert_local_resource(resource);
        self
    }

    pub fn init_local_resource<T: Default + 'static>(&mut self) -> &mut Self {
        self.world_mut().init_local_resource::<T>();
        self
    }

    pub fn init_local_resource_with<T: 'static>(
        &mut self,
        initialize: impl FnOnce(&mut WorldMut<'_>) -> T,
    ) -> &mut Self {
        self.world_mut().init_local_resource_with(initialize);
        self
    }

    /// Choose the schedule run by this sub-app during its parent's update.
    pub fn set_update_schedule<L: ScheduleLabel>(&mut self, label: L) {
        self.inner.update_schedule = Some(BackendScheduleLabel(label).intern());
    }

    /// Configure extraction from the parent app's main world before this
    /// sub-app's update schedule runs. The source is read-only and the target
    /// is the sub-app's mutable world.
    pub fn set_extract<F>(&mut self, mut extract: F) -> &mut Self
    where
        F: FnMut(WorldRef<'_>, &mut WorldMut<'_>) + Send + 'static,
    {
        self.inner.set_extract(move |source, target| {
            extract(source.usf_view(), &mut target.usf_view_mut());
        });
        self
    }

    /// Configure build diagnostics and deferred synchronization for schedules
    /// currently present in this sub-app. Schedules created later use their
    /// own defaults.
    pub fn configure_schedules(&mut self, settings: usf_ecs::ScheduleBuildSettings) -> &mut Self {
        self.inner
            .configure_schedules(crate::schedule::backend_build_settings(settings));
        self
    }

    /// Run the configured update schedule once and clear change-detection
    /// trackers. This bypasses the parent app's extraction/update traversal.
    pub fn update(&mut self) {
        self.inner.update();
    }

    /// Run this schedule directly once, outside the parent's update traversal.
    /// Calling this with `FixedUpdate` runs it exactly once and bypasses the
    /// fixed-update accumulator and loop.
    pub fn run_schedule<L: ScheduleTarget>(&mut self, label: L) {
        label.run_sub_app(self);
    }

    /// Inspect a schedule already present in this sub-app without initializing
    /// or rebuilding it.
    pub fn inspect_schedule<L: ScheduleTarget>(
        &self,
        label: L,
    ) -> Option<crate::ScheduleInspection> {
        label.inspect_sub_app(self)
    }

    /// Set the executor for a schedule already present in this sub-app.
    ///
    /// Selecting a multi-threaded executor returns an error when this crate
    /// was built without its `multi_threaded` feature.
    pub fn set_schedule_executor<L: ScheduleTarget>(
        &mut self,
        label: L,
        executor: ScheduleExecutor,
    ) -> Result<&mut Self, ScheduleExecutorError> {
        label.set_executor_sub_app(self, executor)?;
        Ok(self)
    }

    /// Add systems to an authored sub-app schedule.
    pub fn add_systems<L: ScheduleTarget, F, M>(&mut self, label: L, systems: F)
    where
        F: SystemFunction<M>,
    {
        label.add_to_sub_app(self, systems);
    }

    /// Register a system in the sub-app's world for later push-driven execution.
    pub fn register_system<I, O, M>(
        &mut self,
        system: impl usf_ecs::IntoSystem<I, O, M> + 'static,
    ) -> usf_ecs::SystemId<I, O>
    where
        I: usf_ecs::SystemInput + usf_ecs::__private::SystemInput + 'static,
        for<'i> I:
            usf_ecs::__private::SystemInput<Inner<'i> = <I as usf_ecs::SystemInput>::Inner<'i>>,
        O: 'static,
    {
        self.world_mut().register_system(system)
    }

    /// Register a system with a strong handle that queues cleanup after the
    /// last handle clone is dropped.
    pub fn register_tracked_system<I, O, M>(
        &mut self,
        system: impl usf_ecs::IntoSystem<I, O, M> + 'static,
    ) -> usf_ecs::SystemHandle<I, O>
    where
        I: usf_ecs::SystemInput + usf_ecs::__private::SystemInput + 'static,
        for<'i> I:
            usf_ecs::__private::SystemInput<Inner<'i> = <I as usf_ecs::SystemInput>::Inner<'i>>,
        O: 'static,
    {
        self.world_mut().register_tracked_system(system)
    }

    pub fn configure_sets<L: ScheduleTarget>(
        &mut self,
        schedule: L,
        sets: impl IntoSystemSetConfigs,
    ) {
        schedule.configure_sub_app(self, sets.into_usf_set_configs());
    }

    /// Remove systems belonging to a configured set in the selected schedule.
    /// The backend may rebuild the schedule immediately to preserve its graph
    /// invariants; use an `AllowBreakages` policy only when that is intended.
    pub fn remove_systems_in_set<L: ScheduleTarget, S: usf_ecs::SystemSet>(
        &mut self,
        schedule: L,
        set: S,
        policy: crate::ScheduleCleanupPolicy,
    ) -> Result<usize, crate::ScheduleEditError> {
        schedule.remove_systems_in_set_from_sub_app(self, set, policy)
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
