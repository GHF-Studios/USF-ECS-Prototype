use crate::{Component, ComponentType, Entity, Storage, TableStorage};

/// Entities whose component of type `T` was removed since this system last
/// read the stream. Each system owns an independent cursor, like a message reader.
#[derive(bevy_ecs::system::SystemParam)]
pub struct RemovedComponents<'w, 's, T: ComponentType, S: Storage = TableStorage> {
    inner: bevy_ecs::lifecycle::RemovedComponents<'w, 's, Component<T, S>>,
}

impl<T: ComponentType, S: Storage> RemovedComponents<'_, '_, T, S> {
    pub fn read(&mut self) -> impl Iterator<Item = Entity> + '_ {
        self.inner.read().map(Entity::from_backend)
    }

    pub fn len(&self) -> usize {
        self.inner.len()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn clear(&mut self) {
        self.inner.clear();
    }
}
