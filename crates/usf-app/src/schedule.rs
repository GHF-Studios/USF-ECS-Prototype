/// Built-in execution strategies for a schedule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleExecutor {
    /// Run ready systems on the calling thread.
    SingleThreaded,
    /// Run independent systems concurrently when the app was built with the
    /// `multi_threaded` feature.
    MultiThreaded,
}

/// A requested schedule execution strategy is unavailable in this build.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleExecutorError {
    /// The requested schedule has not been initialized in this app.
    ScheduleNotFound,
    /// The app was built without the `multi_threaded` feature.
    MultiThreadedUnavailable,
}

impl core::fmt::Display for ScheduleExecutorError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::ScheduleNotFound => f.write_str("schedule was not found in the app"),
            Self::MultiThreadedUnavailable => {
                f.write_str("multi-threaded schedule execution is unavailable in this build")
            }
        }
    }
}

impl core::error::Error for ScheduleExecutorError {}

/// How much schedule structure to remove with a system set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScheduleCleanupPolicy {
    /// Remove the set and its systems, preserving transitive ordering where
    /// possible. Nested sets are retained.
    #[default]
    RemoveSetAndSystems,
    /// Remove only the systems in the set and preserve the set itself.
    RemoveSystemsOnly,
    /// Remove the set and its systems without repairing transitive ordering.
    RemoveSetAndSystemsAllowBreakages,
    /// Remove only the systems without repairing transitive ordering.
    RemoveSystemsOnlyAllowBreakages,
}

/// Failure while editing an app schedule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleEditError {
    /// The schedule graph must be initialized before this edit can be applied.
    Uninitialized,
    /// The requested set is not present in the schedule.
    SetNotFound,
    /// The requested schedule is not present in the app.
    ScheduleNotFound,
    /// The schedule failed to rebuild after the edit.
    ScheduleBuildFailed,
}

impl ScheduleCleanupPolicy {
    pub(crate) fn backend(self) -> bevy_ecs::schedule::ScheduleCleanupPolicy {
        use bevy_ecs::schedule::ScheduleCleanupPolicy as Backend;
        match self {
            Self::RemoveSetAndSystems => Backend::RemoveSetAndSystems,
            Self::RemoveSystemsOnly => Backend::RemoveSystemsOnly,
            Self::RemoveSetAndSystemsAllowBreakages => Backend::RemoveSetAndSystemsAllowBreakages,
            Self::RemoveSystemsOnlyAllowBreakages => Backend::RemoveSystemsOnlyAllowBreakages,
        }
    }
}

impl ScheduleEditError {
    pub(crate) fn from_backend(error: bevy_ecs::schedule::ScheduleError) -> Self {
        use bevy_ecs::schedule::ScheduleError as Backend;
        match error {
            Backend::Uninitialized => Self::Uninitialized,
            Backend::SetNotFound => Self::SetNotFound,
            Backend::ScheduleNotFound => Self::ScheduleNotFound,
            Backend::ScheduleBuildError(_) => Self::ScheduleBuildFailed,
        }
    }
}

impl core::fmt::Display for ScheduleEditError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Uninitialized => f.write_str("schedule must be initialized before editing"),
            Self::SetNotFound => f.write_str("system set was not found in the schedule"),
            Self::ScheduleNotFound => f.write_str("schedule was not found in the app"),
            Self::ScheduleBuildFailed => f.write_str("schedule failed to rebuild after editing"),
        }
    }
}

impl core::error::Error for ScheduleEditError {}

/// A copy-out view of the executable systems in one schedule.
///
/// `execution_order` is absent until the backend has initialized the schedule;
/// inspecting a schedule never initializes or rebuilds it. System names use
/// Bevy's normal debug-name behavior and may be placeholders when debug names
/// are disabled in the build.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleInspection {
    /// Number of systems registered in the schedule, initialized or not.
    pub system_count: usize,
    /// Executable order when the schedule is initialized; otherwise absent.
    pub execution_order: Option<Vec<String>>,
    /// Number of hierarchy edges between schedule systems and sets.
    pub hierarchy_edge_count: usize,
    /// Number of explicit dependency edges in the schedule graph.
    pub dependency_edge_count: usize,
    /// Count of detected conflicting system pairs once the schedule is built.
    pub conflicting_system_pairs: Option<usize>,
}

/// Opaque identity for a schedule accepted by [`App`](crate::App).
///
/// This lets the app surface bridge built-in and authored labels without
/// making the backend's interned-label type part of a public signature.
#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct ScheduleIdentity(bevy_ecs::schedule::InternedScheduleLabel);

impl ScheduleIdentity {
    pub(crate) fn new(label: bevy_ecs::schedule::InternedScheduleLabel) -> Self {
        Self(label)
    }

    pub(crate) fn backend(self) -> bevy_ecs::schedule::InternedScheduleLabel {
        self.0
    }
}

impl ScheduleInspection {
    pub(crate) fn from_backend(schedule: &bevy_ecs::schedule::Schedule) -> Self {
        let systems = schedule.systems().ok();
        let initialized = systems.is_some();
        Self {
            system_count: schedule.systems_len(),
            execution_order: systems.map(|systems| {
                systems
                    .map(|(_, system)| system.name().to_string())
                    .collect()
            }),
            hierarchy_edge_count: schedule.graph().hierarchy().graph().edge_count(),
            dependency_edge_count: schedule.graph().dependency().graph().edge_count(),
            conflicting_system_pairs: initialized
                .then(|| schedule.graph().conflicting_systems().len()),
        }
    }
}

impl ScheduleExecutor {
    pub(crate) fn validate(self) -> Result<(), ScheduleExecutorError> {
        match self {
            Self::SingleThreaded => Ok(()),
            Self::MultiThreaded => {
                #[cfg(feature = "multi_threaded")]
                {
                    Ok(())
                }
                #[cfg(not(feature = "multi_threaded"))]
                {
                    Err(ScheduleExecutorError::MultiThreadedUnavailable)
                }
            }
        }
    }

    pub(crate) fn apply(self, schedule: &mut bevy_ecs::schedule::Schedule) {
        match self {
            Self::SingleThreaded => {
                schedule.set_executor(bevy_ecs::schedule::SingleThreadedExecutor::new());
            }
            Self::MultiThreaded => {
                #[cfg(feature = "multi_threaded")]
                schedule.set_executor(bevy_ecs::schedule::MultiThreadedExecutor::new());
                #[cfg(not(feature = "multi_threaded"))]
                unreachable!("availability is checked before modifying the schedule");
            }
        }
    }
}

pub(crate) fn backend_build_settings(
    settings: usf_ecs::ScheduleBuildSettings,
) -> bevy_ecs::schedule::ScheduleBuildSettings {
    use bevy_ecs::schedule::LogLevel as BackendLogLevel;

    let log_level = |level| match level {
        usf_ecs::LogLevel::Ignore => BackendLogLevel::Ignore,
        usf_ecs::LogLevel::Warn => BackendLogLevel::Warn,
        usf_ecs::LogLevel::Error => BackendLogLevel::Error,
    };

    bevy_ecs::schedule::ScheduleBuildSettings {
        ambiguity_detection: log_level(settings.ambiguity_detection),
        hierarchy_detection: log_level(settings.hierarchy_detection),
        auto_insert_apply_deferred: settings.auto_insert_apply_deferred,
        use_shortnames: settings.use_shortnames,
        report_sets: settings.report_sets,
    }
}

/// A custom schedule constructed from a USF label. Scheduling operations are
/// available here and on `App`; the backend schedule stays private.
pub struct Schedule {
    pub(crate) inner: bevy_ecs::schedule::Schedule,
}

impl Schedule {
    pub fn new<L: usf_ecs::ScheduleLabel>(label: L) -> Self {
        Self {
            inner: bevy_ecs::schedule::Schedule::new(usf_ecs::BackendScheduleLabel(label)),
        }
    }

    /// Add systems and their fluent configuration to this schedule.
    pub fn add_systems<M>(&mut self, systems: impl crate::IntoSystemConfigs<M>) -> &mut Self {
        self.inner.add_systems(systems.into_usf_configs().inner);
        self
    }

    /// Configure authored system-set labels in this schedule.
    pub fn configure_sets(&mut self, sets: impl crate::IntoSystemSetConfigs) -> &mut Self {
        self.inner.configure_sets(sets.into_usf_set_configs().inner);
        self
    }

    /// Apply schedule validation and deferred synchronization settings.
    pub fn set_build_settings(&mut self, settings: usf_ecs::ScheduleBuildSettings) -> &mut Self {
        self.inner
            .set_build_settings(crate::schedule::backend_build_settings(settings));
        self
    }

    /// Choose how ready systems execute.
    pub fn set_executor(
        &mut self,
        executor: ScheduleExecutor,
    ) -> Result<&mut Self, ScheduleExecutorError> {
        executor.validate()?;
        executor.apply(&mut self.inner);
        Ok(self)
    }

    /// Build this schedule against the supplied world if it has not already
    /// been initialized. A schedule initialized here must later run against
    /// that same world instance; create a fresh schedule for another world.
    pub fn initialize(
        &mut self,
        world: &mut usf_ecs::WorldMut<'_>,
    ) -> Result<(), ScheduleEditError> {
        self.inner
            .initialize(usf_ecs::__private::backend_world_mut(world))
            .map(|_| ())
            .map_err(|_| ScheduleEditError::ScheduleBuildFailed)
    }

    /// Run this schedule directly against the supplied world. If initialized
    /// already, the supplied world must be the same world instance.
    pub fn run(&mut self, world: &mut usf_ecs::WorldMut<'_>) {
        self.inner.run(usf_ecs::__private::backend_world_mut(world));
    }

    pub(crate) fn into_backend(self) -> bevy_ecs::schedule::Schedule {
        self.inner
    }
}

/// Built-in application schedule phases. These names represent distinct
/// phases of one app update; use `FixedUpdate` for fixed-step simulation work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuiltInSchedule {
    PreStartup,
    Startup,
    PostStartup,
    First,
    PreUpdate,
    RunFixedMainLoop,
    FixedFirst,
    FixedPreUpdate,
    Update,
    FixedUpdate,
    FixedPostUpdate,
    FixedLast,
    SpawnScene,
    PostUpdate,
    Last,
}

// Match Bevy's convenient `add_systems(Update, ...)` value names while keeping
// one USF-owned schedule identity and conversion point.
#[allow(non_upper_case_globals)]
pub const PreStartup: BuiltInSchedule = BuiltInSchedule::PreStartup;
#[allow(non_upper_case_globals)]
pub const Startup: BuiltInSchedule = BuiltInSchedule::Startup;
#[allow(non_upper_case_globals)]
pub const PostStartup: BuiltInSchedule = BuiltInSchedule::PostStartup;
#[allow(non_upper_case_globals)]
pub const First: BuiltInSchedule = BuiltInSchedule::First;
#[allow(non_upper_case_globals)]
pub const PreUpdate: BuiltInSchedule = BuiltInSchedule::PreUpdate;
#[allow(non_upper_case_globals)]
pub const RunFixedMainLoop: BuiltInSchedule = BuiltInSchedule::RunFixedMainLoop;
#[allow(non_upper_case_globals)]
pub const FixedFirst: BuiltInSchedule = BuiltInSchedule::FixedFirst;
#[allow(non_upper_case_globals)]
pub const FixedPreUpdate: BuiltInSchedule = BuiltInSchedule::FixedPreUpdate;
#[allow(non_upper_case_globals)]
pub const Update: BuiltInSchedule = BuiltInSchedule::Update;
#[allow(non_upper_case_globals)]
pub const FixedUpdate: BuiltInSchedule = BuiltInSchedule::FixedUpdate;
#[allow(non_upper_case_globals)]
pub const FixedPostUpdate: BuiltInSchedule = BuiltInSchedule::FixedPostUpdate;
#[allow(non_upper_case_globals)]
pub const FixedLast: BuiltInSchedule = BuiltInSchedule::FixedLast;
#[allow(non_upper_case_globals)]
pub const SpawnScene: BuiltInSchedule = BuiltInSchedule::SpawnScene;
#[allow(non_upper_case_globals)]
pub const PostUpdate: BuiltInSchedule = BuiltInSchedule::PostUpdate;
#[allow(non_upper_case_globals)]
pub const Last: BuiltInSchedule = BuiltInSchedule::Last;

impl BuiltInSchedule {
    pub(crate) fn backend_label(self) -> ScheduleIdentity {
        use bevy_ecs::schedule::ScheduleLabel as _;
        ScheduleIdentity::new(match self {
            Self::PreStartup => bevy_app::PreStartup.intern(),
            Self::Startup => bevy_app::Startup.intern(),
            Self::PostStartup => bevy_app::PostStartup.intern(),
            Self::First => bevy_app::First.intern(),
            Self::PreUpdate => bevy_app::PreUpdate.intern(),
            Self::RunFixedMainLoop => bevy_app::RunFixedMainLoop.intern(),
            Self::FixedFirst => bevy_app::FixedFirst.intern(),
            Self::FixedPreUpdate => bevy_app::FixedPreUpdate.intern(),
            Self::Update => bevy_app::Update.intern(),
            Self::FixedUpdate => bevy_app::FixedUpdate.intern(),
            Self::FixedPostUpdate => bevy_app::FixedPostUpdate.intern(),
            Self::FixedLast => bevy_app::FixedLast.intern(),
            Self::SpawnScene => bevy_app::SpawnScene.intern(),
            Self::PostUpdate => bevy_app::PostUpdate.intern(),
            Self::Last => bevy_app::Last.intern(),
        })
    }
}
