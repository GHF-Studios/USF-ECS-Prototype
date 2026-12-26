use crate::{Bundle, Component, ComponentMut, Entity, Resource, Storage, WorldResourceMut};

/// Read-only access to a USF ECS world.
pub struct WorldRef<'w> {
    pub(crate) inner: &'w bevy_ecs::world::World,
}

impl<'w> WorldRef<'w> {
    fn new(inner: &'w bevy_ecs::world::World) -> Self {
        Self { inner }
    }
    pub fn get<T: Send + Sync + 'static, S: Storage>(&self, entity: Entity) -> Option<&T> {
        self.inner
            .get::<Component<T, S>>(entity.backend())
            .map(|value| &value.0)
    }
    pub fn get_resource<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.inner
            .get_resource::<Resource<T>>()
            .map(|value| &value.0)
    }
}

/// Mutable access to a USF ECS world.
pub struct WorldMut<'w> {
    pub(crate) inner: &'w mut bevy_ecs::world::World,
}

impl<'w> WorldMut<'w> {
    fn new(inner: &'w mut bevy_ecs::world::World) -> Self {
        Self { inner }
    }
    pub fn spawn_empty(&mut self) -> Entity {
        Entity::from_backend(self.inner.spawn_empty().id())
    }
    pub fn get<T: Send + Sync + 'static, S: Storage>(&self, entity: Entity) -> Option<&T> {
        self.inner
            .get::<Component<T, S>>(entity.backend())
            .map(|value| &value.0)
    }
    pub fn spawn<B: Bundle>(&mut self, bundle: B) -> Entity {
        bundle.spawn_into(self)
    }
    pub fn insert<B: Bundle>(&mut self, entity: Entity, bundle: B) -> bool {
        bundle.insert_into(self, entity)
    }
    pub fn remove<T: Send + Sync + 'static, S: Storage>(&mut self, entity: Entity) -> Option<T> {
        self.inner
            .get_entity_mut(entity.backend())
            .ok()?
            .take::<Component<T, S>>()
            .map(Component::into_inner)
    }
    pub fn get_mut<T: Send + Sync + 'static, S: Storage>(
        &mut self,
        entity: Entity,
    ) -> Option<ComponentMut<'_, T, S>> {
        self.inner
            .get_mut::<Component<T, S>>(entity.backend())
            .map(ComponentMut::new)
    }
    pub fn despawn(&mut self, entity: Entity) -> bool {
        self.inner.despawn(entity.backend())
    }
    pub fn insert_resource<T: Send + Sync + 'static>(&mut self, resource: Resource<T>) {
        self.inner.insert_resource(resource);
    }
    pub fn get_resource<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.inner
            .get_resource::<Resource<T>>()
            .map(|value| &value.0)
    }
    pub fn remove_resource<T: Send + Sync + 'static>(&mut self) -> Option<T> {
        self.inner
            .remove_resource::<Resource<T>>()
            .map(Resource::into_inner)
    }
    pub fn get_resource_mut<T: Send + Sync + 'static>(
        &mut self,
    ) -> Option<WorldResourceMut<'_, T>> {
        self.inner
            .get_resource_mut::<Resource<T>>()
            .map(WorldResourceMut::new)
    }
}

/// Internal bridge used by `usf-app` to produce world views without making
/// backend world types part of a public method signature.
#[doc(hidden)]
pub trait BackendWorldExt {
    fn usf_view(&self) -> WorldRef<'_>;
    fn usf_view_mut(&mut self) -> WorldMut<'_>;
}
impl BackendWorldExt for bevy_ecs::world::World {
    fn usf_view(&self) -> WorldRef<'_> {
        WorldRef::new(self)
    }
    fn usf_view_mut(&mut self) -> WorldMut<'_> {
        WorldMut::new(self)
    }
}
