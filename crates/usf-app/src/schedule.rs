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
    /// The app was built without the `multi_threaded` feature.
    MultiThreadedUnavailable,
}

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

/// Built-in application schedules. These names represent distinct phases of
/// one app update; use `FixedUpdate` for fixed-step simulation work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Schedule {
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
pub const PreStartup: Schedule = Schedule::PreStartup;
#[allow(non_upper_case_globals)]
pub const Startup: Schedule = Schedule::Startup;
#[allow(non_upper_case_globals)]
pub const PostStartup: Schedule = Schedule::PostStartup;
#[allow(non_upper_case_globals)]
pub const First: Schedule = Schedule::First;
#[allow(non_upper_case_globals)]
pub const PreUpdate: Schedule = Schedule::PreUpdate;
#[allow(non_upper_case_globals)]
pub const RunFixedMainLoop: Schedule = Schedule::RunFixedMainLoop;
#[allow(non_upper_case_globals)]
pub const FixedFirst: Schedule = Schedule::FixedFirst;
#[allow(non_upper_case_globals)]
pub const FixedPreUpdate: Schedule = Schedule::FixedPreUpdate;
#[allow(non_upper_case_globals)]
pub const Update: Schedule = Schedule::Update;
#[allow(non_upper_case_globals)]
pub const FixedUpdate: Schedule = Schedule::FixedUpdate;
#[allow(non_upper_case_globals)]
pub const FixedPostUpdate: Schedule = Schedule::FixedPostUpdate;
#[allow(non_upper_case_globals)]
pub const FixedLast: Schedule = Schedule::FixedLast;
#[allow(non_upper_case_globals)]
pub const SpawnScene: Schedule = Schedule::SpawnScene;
#[allow(non_upper_case_globals)]
pub const PostUpdate: Schedule = Schedule::PostUpdate;
#[allow(non_upper_case_globals)]
pub const Last: Schedule = Schedule::Last;

impl Schedule {
    pub(crate) fn backend_label(self) -> bevy_ecs::schedule::InternedScheduleLabel {
        use bevy_ecs::schedule::ScheduleLabel as _;
        match self {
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
        }
    }
}
