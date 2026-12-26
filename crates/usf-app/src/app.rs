use bevy_ecs::schedule::IntoScheduleConfigs as _;
use std::sync::Arc;
use usf_ecs::{BackendCommandsExt, BackendWorldExt, Commands, Message};

use crate::sub_app::NamedSubApp;
use crate::{
    AppExit, ConfiguredSystemFunction, InSet, InSetIf, Plugin, PluginGroup, RunIf, Schedule,
    SubApp, SystemFunction,
};

/// Application host for USF ECS content. Backend app and world types stay
/// private; content composes plugins, systems, and USF ECS types here.
pub struct App {
    pub(crate) inner: bevy_app::App,
    plugins: Vec<Arc<dyn Plugin>>,
    finished_plugins: bool,
    cleaned_plugins: bool,
}

impl App {
    pub(crate) fn add_backend_systems<M>(
        &mut self,
        schedule: Schedule,
        systems: impl bevy_ecs::schedule::IntoScheduleConfigs<bevy_ecs::system::ScheduleSystem, M>,
    ) {
        self.inner.add_systems(schedule.backend_label(), systems);
    }

    /// Create an app with the standard main schedule and lifecycle resources.
    pub fn new() -> Self {
        Self::from_backend(bevy_app::App::new())
    }

    /// Create an app with an empty world and no default schedules.
    pub fn empty() -> Self {
        Self::from_backend(bevy_app::App::empty())
    }

    fn from_backend(inner: bevy_app::App) -> Self {
        Self {
            inner,
            plugins: Vec::new(),
            finished_plugins: false,
            cleaned_plugins: false,
        }
    }

    fn runner_app(inner: bevy_app::App) -> Self {
        Self {
            inner,
            plugins: Vec::new(),
            finished_plugins: true,
            cleaned_plugins: true,
        }
    }

    pub fn add_plugin<P: Plugin>(&mut self, plugin: P) -> &mut Self {
        assert!(
            !self.finished_plugins,
            "plugins cannot be added after app setup is finished"
        );
        if plugin.is_unique()
            && self
                .plugins
                .iter()
                .any(|added| added.plugin_type_id() == plugin.plugin_type_id())
        {
            panic!("plugin `{}` may only be added once", plugin.name());
        }
        plugin.build(self);
        self.plugins.push(Arc::new(plugin));
        self
    }

    pub fn add_plugins<G: PluginGroup>(&mut self, group: G) -> &mut Self {
        group.build().finish(self);
        self
    }

    pub fn add_systems<M>(
        &mut self,
        schedule: Schedule,
        systems: impl SystemFunction<M>,
    ) -> &mut Self {
        systems.register(self, schedule);
        self
    }

    /// Configure build diagnostics and deferred synchronization for schedules
    /// currently present in this app. Schedules created later use their own
    /// defaults.
    pub fn configure_schedules(&mut self, settings: usf_ecs::ScheduleBuildSettings) -> &mut Self {
        self.inner
            .configure_schedules(crate::schedule::backend_build_settings(settings));
        self
    }

    /// Add a tuple of systems with a strict sequential order and the normal
    /// deferred-command barriers between each system.
    pub fn add_chained_systems<M>(
        &mut self,
        schedule: Schedule,
        systems: impl SystemFunction<M>,
    ) -> &mut Self {
        systems.register_chained(self, schedule);
        self
    }

    /// Chain systems while leaving deferred-command application to the
    /// schedule's regular synchronization points.
    pub fn add_chained_systems_ignore_deferred<M>(
        &mut self,
        schedule: Schedule,
        systems: impl SystemFunction<M>,
    ) -> &mut Self {
        systems.register_chained_ignore_deferred(self, schedule);
        self
    }

    /// Chain systems with weak ordering edges that do not override existing
    /// ordering relationships.
    pub fn add_chained_systems_weak<M>(
        &mut self,
        schedule: Schedule,
        systems: impl SystemFunction<M>,
    ) -> &mut Self {
        systems.register_chained_weak(self, schedule);
        self
    }

    /// Add systems to an authored schedule label.
    pub fn add_systems_to<L: usf_ecs::ScheduleLabel, M>(
        &mut self,
        schedule: L,
        systems: impl SystemFunction<M>,
    ) -> &mut Self {
        systems.register_label(self, schedule);
        self
    }

    pub fn add_chained_systems_to<L: usf_ecs::ScheduleLabel, M>(
        &mut self,
        schedule: L,
        systems: impl SystemFunction<M>,
    ) -> &mut Self {
        systems.register_chained_label(self, schedule);
        self
    }

    pub fn add_chained_systems_to_ignore_deferred<L: usf_ecs::ScheduleLabel, M>(
        &mut self,
        schedule: L,
        systems: impl SystemFunction<M>,
    ) -> &mut Self {
        systems.register_chained_ignore_deferred_label(self, schedule);
        self
    }

    pub fn add_chained_systems_to_weak<L: usf_ecs::ScheduleLabel, M>(
        &mut self,
        schedule: L,
        systems: impl SystemFunction<M>,
    ) -> &mut Self {
        systems.register_chained_weak_label(self, schedule);
        self
    }

    pub fn add_systems_if<F, C, M, CM>(
        &mut self,
        schedule: Schedule,
        systems: F,
        condition: C,
    ) -> &mut Self
    where
        RunIf<F, C>: ConfiguredSystemFunction<(M, CM)>,
    {
        RunIf {
            system: systems,
            condition,
        }
        .register_configured(self, schedule);
        self
    }

    pub fn add_systems_to_if<L, F, C, M, CM>(
        &mut self,
        schedule: L,
        systems: F,
        condition: C,
    ) -> &mut Self
    where
        L: usf_ecs::ScheduleLabel,
        RunIf<F, C>: ConfiguredSystemFunction<(M, CM)>,
    {
        RunIf {
            system: systems,
            condition,
        }
        .register_configured_label(self, schedule);
        self
    }

    pub fn init_schedule<L: usf_ecs::ScheduleLabel>(&mut self, label: L) -> &mut Self {
        self.inner
            .init_schedule(usf_ecs::BackendScheduleLabel(label));
        self
    }

    pub fn run_schedule<L: usf_ecs::ScheduleLabel>(&mut self, label: L) {
        self.inner
            .world_mut()
            .run_schedule(usf_ecs::BackendScheduleLabel(label));
    }

    /// Configure one system set in an authored or built-in schedule.
    pub fn configure_set<L, S>(&mut self, schedule: L, set: S) -> &mut Self
    where
        L: usf_ecs::ScheduleLabel,
        S: usf_ecs::SystemSet,
    {
        self.inner.configure_sets(
            usf_ecs::BackendScheduleLabel(schedule),
            usf_ecs::BackendSystemSet(set),
        );
        self
    }

    pub fn configure_set_before<L, S, B>(&mut self, schedule: L, set: S, before: B) -> &mut Self
    where
        L: usf_ecs::ScheduleLabel,
        S: usf_ecs::SystemSet,
        B: usf_ecs::SystemSet,
    {
        self.inner.configure_sets(
            usf_ecs::BackendScheduleLabel(schedule),
            usf_ecs::BackendSystemSet(set).before(usf_ecs::BackendSystemSet(before)),
        );
        self
    }

    pub fn configure_set_after<L, S, A>(&mut self, schedule: L, set: S, after: A) -> &mut Self
    where
        L: usf_ecs::ScheduleLabel,
        S: usf_ecs::SystemSet,
        A: usf_ecs::SystemSet,
    {
        self.inner.configure_sets(
            usf_ecs::BackendScheduleLabel(schedule),
            usf_ecs::BackendSystemSet(set).after(usf_ecs::BackendSystemSet(after)),
        );
        self
    }

    /// Add a system composition directly to an authored system set.
    pub fn add_systems_to_set<L, S, F, M>(&mut self, schedule: L, set: S, systems: F) -> &mut Self
    where
        L: usf_ecs::ScheduleLabel,
        S: usf_ecs::SystemSet,
        InSet<F, S>: ConfiguredSystemFunction<M>,
    {
        InSet {
            system: systems,
            set,
        }
        .register_configured_label(self, schedule);
        self
    }

    /// Add a system composition to a set in one of the standard app phases.
    pub fn add_systems_to_phase_set<S, F, M>(
        &mut self,
        schedule: Schedule,
        set: S,
        systems: F,
    ) -> &mut Self
    where
        S: usf_ecs::SystemSet,
        InSet<F, S>: ConfiguredSystemFunction<M>,
    {
        InSet {
            system: systems,
            set,
        }
        .register_configured(self, schedule);
        self
    }

    /// Add a system to a set in an app phase and gate it behind a run condition.
    pub fn add_systems_to_phase_set_if<S, F, C, M, CM>(
        &mut self,
        schedule: Schedule,
        set: S,
        systems: F,
        condition: C,
    ) -> &mut Self
    where
        S: usf_ecs::SystemSet,
        InSetIf<F, S, C>: ConfiguredSystemFunction<(M, CM)>,
    {
        InSetIf {
            system: systems,
            set,
            condition,
        }
        .register_configured(self, schedule);
        self
    }

    /// Add a system to an authored set and gate it behind a run condition.
    pub fn add_systems_to_set_if<L, S, F, C, M, CM>(
        &mut self,
        schedule: L,
        set: S,
        systems: F,
        condition: C,
    ) -> &mut Self
    where
        L: usf_ecs::ScheduleLabel,
        S: usf_ecs::SystemSet,
        InSetIf<F, S, C>: ConfiguredSystemFunction<(M, CM)>,
    {
        InSetIf {
            system: systems,
            set,
            condition,
        }
        .register_configured_label(self, schedule);
        self
    }

    pub fn configure_phase_set_before<S: usf_ecs::SystemSet, B: usf_ecs::SystemSet>(
        &mut self,
        schedule: Schedule,
        set: S,
        before: B,
    ) -> &mut Self {
        let configured = usf_ecs::BackendSystemSet(set).before(usf_ecs::BackendSystemSet(before));
        self.inner
            .configure_sets(schedule.backend_label(), configured);
        self
    }

    pub fn add_message<T: Send + Sync + 'static>(&mut self) -> &mut Self {
        self.inner.add_message::<Message<T>>();
        self
    }

    /// Register a callback for a globally triggered event payload.
    pub fn add_observer<T, F>(&mut self, mut observer: F) -> &mut Self
    where
        T: Send + Sync + 'static,
        F: FnMut(&mut T, Commands<'_, '_>) + Send + Sync + 'static,
    {
        self.inner.add_observer(
            move |mut event: bevy_ecs::observer::On<usf_ecs::Event<T>>,
                  commands: bevy_ecs::system::Commands| {
                observer(event.event_mut().as_inner_mut(), commands.usf_commands());
            },
        );
        self
    }

    /// Register a callback for an event targeted at a USF entity.
    pub fn add_entity_observer<T, F>(&mut self, mut observer: F) -> &mut Self
    where
        T: Send + Sync + 'static,
        F: FnMut(usf_ecs::Entity, &mut T, Commands<'_, '_>) + Send + Sync + 'static,
    {
        self.inner.add_observer(
            move |mut event: bevy_ecs::observer::On<usf_ecs::EntityEvent<T>>,
                  commands: bevy_ecs::system::Commands| {
                let target = event.event().target();
                observer(
                    target,
                    event.event_mut().as_inner_mut(),
                    commands.usf_commands(),
                );
            },
        );
        self
    }

    pub fn world(&self) -> usf_ecs::WorldRef<'_> {
        self.inner.world().usf_view()
    }
    pub fn world_mut(&mut self) -> usf_ecs::WorldMut<'_> {
        self.inner.world_mut().usf_view_mut()
    }

    /// Run one app update. This executes the configured main schedule once.
    pub fn update(&mut self) {
        assert!(
            self.finish(),
            "app plugins are not ready; finish setup before updating"
        );
        self.inner.update();
    }

    pub fn try_update(&mut self) -> bool {
        if !self.finish() {
            return false;
        }
        self.inner.update();
        true
    }

    /// Run the app's configured runner until it returns an exit status.
    pub fn run(&mut self) -> AppExit {
        while !self.finish() {
            std::thread::yield_now();
        }
        self.cleanup();
        self.inner.run().into()
    }

    /// Replace the app runner, for example to provide a window/event loop.
    pub fn set_runner(&mut self, runner: impl FnOnce(App) -> AppExit + 'static) -> &mut Self {
        self.inner
            .set_runner(move |inner| runner(App::runner_app(inner)).into());
        self
    }

    /// Whether an exit request has been written to the app's message stream.
    pub fn should_exit(&self) -> Option<AppExit> {
        self.inner.should_exit().map(Into::into)
    }

    /// Request application shutdown. The status is observed by the runner via
    /// [`App::should_exit`].
    pub fn request_exit(&mut self, status: AppExit) {
        self.inner.add_message::<bevy_app::AppExit>();
        let exit: bevy_app::AppExit = status.into();
        self.inner.world_mut().write_message(exit);
    }

    /// Attach a separately scheduled world under a stable app-local name.
    pub fn insert_sub_app(&mut self, name: impl Into<String>, sub_app: SubApp) -> &mut Self {
        self.inner
            .insert_sub_app(NamedSubApp::new(name), sub_app.inner);
        self
    }

    pub fn remove_sub_app(&mut self, name: &str) -> Option<SubApp> {
        self.inner
            .remove_sub_app(NamedSubApp::new(name))
            .map(|inner| SubApp { inner })
    }

    pub fn update_sub_app(&mut self, name: &str) -> bool {
        let label = NamedSubApp::new(name);
        if self.inner.get_sub_app(label.clone()).is_none() {
            return false;
        }
        self.inner.update_sub_app_by_label(label);
        true
    }

    pub fn sub_app_world(&self, name: &str) -> Option<usf_ecs::WorldRef<'_>> {
        self.inner
            .get_sub_app(NamedSubApp::new(name))
            .map(|sub_app| sub_app.world().usf_view())
    }

    pub fn sub_app_world_mut(&mut self, name: &str) -> Option<usf_ecs::WorldMut<'_>> {
        self.inner
            .get_sub_app_mut(NamedSubApp::new(name))
            .map(|sub_app| sub_app.world_mut().usf_view_mut())
    }

    /// Complete plugin setup after all plugins have been added.
    pub fn plugins_ready(&self) -> bool {
        self.plugins.iter().all(|plugin| plugin.ready(self))
    }

    /// Finish plugin setup once every plugin reports readiness. Returns false
    /// when asynchronous plugin setup is still in progress.
    pub fn finish(&mut self) -> bool {
        if self.finished_plugins {
            return true;
        }
        if !self.plugins_ready() {
            return false;
        }
        let mut index = 0;
        while index < self.plugins.len() {
            let plugin = Arc::clone(&self.plugins[index]);
            plugin.finish(self);
            index += 1;
        }
        self.inner.finish();
        self.finished_plugins = true;
        true
    }

    /// Run plugin cleanup after finish.
    pub fn cleanup(&mut self) {
        if self.cleaned_plugins {
            return;
        }
        if !self.finish() {
            return;
        }
        self.inner.cleanup();
        let mut index = 0;
        while index < self.plugins.len() {
            let plugin = Arc::clone(&self.plugins[index]);
            plugin.cleanup(self);
            index += 1;
        }
        self.cleaned_plugins = true;
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}
