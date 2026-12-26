use core::ops::{Deref, DerefMut};

/// State initialized once per system and retained between executions.
#[derive(bevy_ecs::system::SystemParam)]
pub struct Local<'s, T: bevy_ecs::world::FromWorld + Send + 'static> {
    inner: bevy_ecs::system::Local<'s, T>,
}
impl<T: bevy_ecs::world::FromWorld + Send + 'static> Deref for Local<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.inner
    }
}
impl<T: bevy_ecs::world::FromWorld + Send + 'static> DerefMut for Local<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.inner
    }
}
