use core::ops::{Deref, DerefMut};

/// A value accepted as a system parameter by the USF scheduling surface.
/// Implementations use the private ECS substrate's access analysis.
pub trait SystemParam: bevy_ecs::system::SystemParam {}
impl<P: bevy_ecs::system::SystemParam> SystemParam for P {}

/// A system parameter that can be fetched without mutable world access.
pub trait ReadOnlySystemParam: SystemParam + bevy_ecs::system::ReadOnlySystemParam {}
impl<P: SystemParam + bevy_ecs::system::ReadOnlySystemParam> ReadOnlySystemParam for P {}

/// Explicit opt-in to a parameter whose access is scoped independently from
/// the surrounding system's world borrow.
#[derive(bevy_ecs::system::SystemParam)]
pub struct StaticSystemParam<'w, 's, P: SystemParam + 'static> {
    inner: bevy_ecs::system::StaticSystemParam<'w, 's, P>,
}
impl<'w, 's, P: SystemParam + 'static> Deref for StaticSystemParam<'w, 's, P> {
    type Target = <P as bevy_ecs::system::SystemParam>::Item<'w, 's>;
    fn deref(&self) -> &Self::Target {
        &*self.inner
    }
}
impl<'w, 's, P: SystemParam + 'static> DerefMut for StaticSystemParam<'w, 's, P> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut *self.inner
    }
}
