use core::ops::{Deref, DerefMut};

/// Input supplied by a caller when a system is run manually.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct In<T>(pub T);
impl<T: 'static> bevy_ecs::system::SystemInput for In<T> {
    type Param<'i> = In<T>;
    type Inner<'i> = T;
    fn wrap(this: Self::Inner<'_>) -> Self::Param<'_> {
        In(this)
    }
}
impl<T> Deref for In<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
impl<T> DerefMut for In<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}
