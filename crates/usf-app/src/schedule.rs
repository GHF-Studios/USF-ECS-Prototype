/// Schedules supported by the initial USF app surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Schedule {
    Startup,
    Update,
    FixedUpdate,
    PostUpdate,
}
