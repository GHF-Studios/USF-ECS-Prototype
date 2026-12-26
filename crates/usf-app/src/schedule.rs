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
