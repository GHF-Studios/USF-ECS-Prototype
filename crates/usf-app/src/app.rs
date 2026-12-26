use crate::Schedule;
use usf_ecs::{BackendWorldExt, Message, WorldMut, WorldRef};

/// A USF application. Backend app details are deliberately private.
pub struct App {
    inner: bevy_app::App,
}

/// A content plugin contributes USF systems and setup to an app.
pub trait Plugin: Send + Sync + 'static {
    fn build(&self, app: &mut App);
}

/// Implemented for functions and system-config tuples accepted by the backend.
/// Its public contract contains only USF-owned types.
#[doc(hidden)]
pub trait SystemFunction<Marker>: Send + 'static {
    #[doc(hidden)]
    fn register(self, app: &mut App, schedule: Schedule);
}

impl<Marker, F> SystemFunction<Marker> for F
where
    F: bevy_ecs::schedule::IntoScheduleConfigs<bevy_ecs::system::ScheduleSystem, Marker>
        + Send
        + 'static,
{
    fn register(self, app: &mut App, schedule: Schedule) {
        match schedule {
            Schedule::Startup => {
                app.inner.add_systems(bevy_app::Startup, self);
            }
            Schedule::Update => {
                app.inner.add_systems(bevy_app::Update, self);
            }
            Schedule::FixedUpdate => {
                app.inner.add_systems(bevy_app::FixedUpdate, self);
            }
            Schedule::PostUpdate => {
                app.inner.add_systems(bevy_app::PostUpdate, self);
            }
        }
    }
}

impl App {
    pub fn new() -> Self {
        Self {
            inner: bevy_app::App::new(),
        }
    }

    pub fn add_plugin<P: Plugin>(&mut self, plugin: P) -> &mut Self {
        plugin.build(self);
        self
    }

    pub fn add_systems<Marker, F: SystemFunction<Marker>>(
        &mut self,
        schedule: Schedule,
        systems: F,
    ) -> &mut Self {
        systems.register(self, schedule);
        self
    }

    pub fn add_message<T: Send + Sync + 'static>(&mut self) -> &mut Self {
        self.inner.add_message::<Message<T>>();
        self
    }

    pub fn world(&self) -> WorldRef<'_> {
        self.inner.world().usf_view()
    }
    pub fn world_mut(&mut self) -> WorldMut<'_> {
        self.inner.world_mut().usf_view_mut()
    }
    pub fn update(&mut self) {
        self.inner.update();
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}
