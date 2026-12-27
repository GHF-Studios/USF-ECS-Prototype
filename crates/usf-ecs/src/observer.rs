use crate::{BackendCommandsExt, Commands, Entity, WorldMut};

/// Identity of a world-registered observer. It is valid only in the world
/// that created it and becomes stale when the observer is removed or its
/// world is dropped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ObserverId {
    world: bevy_ecs::world::WorldId,
    entity: Entity,
}

impl WorldMut<'_> {
    /// Register a callback for a globally triggered event payload.
    pub fn add_observer<T, F>(&mut self, mut observer: F) -> ObserverId
    where
        T: Send + Sync + 'static,
        F: FnMut(&mut T, Commands<'_, '_>) + Send + Sync + 'static,
    {
        let entity = self
            .inner
            .add_observer(
                move |mut event: bevy_ecs::observer::On<crate::Event<T>>,
                      commands: bevy_ecs::system::Commands| {
                    observer(event.event_mut().as_inner_mut(), commands.usf_commands());
                },
            )
            .id();
        ObserverId {
            world: self.inner.id(),
            entity: Entity::from_backend(entity),
        }
    }

    /// Register a callback for an event targeted at a USF entity.
    pub fn add_entity_observer<T, F>(&mut self, mut observer: F) -> ObserverId
    where
        T: Send + Sync + 'static,
        F: FnMut(Entity, &mut T, Commands<'_, '_>) + Send + Sync + 'static,
    {
        let entity = self
            .inner
            .add_observer(
                move |mut event: bevy_ecs::observer::On<crate::EntityEvent<T>>,
                      commands: bevy_ecs::system::Commands| {
                    let target = event.event().target();
                    observer(
                        target,
                        event.event_mut().as_inner_mut(),
                        commands.usf_commands(),
                    );
                },
            )
            .id();
        ObserverId {
            world: self.inner.id(),
            entity: Entity::from_backend(entity),
        }
    }

    /// Remove an observer previously returned by [`WorldMut::add_observer`].
    /// Returns false if the observer belongs to another world or is already gone.
    pub fn remove_observer(&mut self, observer: ObserverId) -> bool {
        observer.world == self.inner.id() && self.inner.despawn(observer.entity.backend())
    }
}
