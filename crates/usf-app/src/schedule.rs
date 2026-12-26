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
