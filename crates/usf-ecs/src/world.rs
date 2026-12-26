use crate::{
    Bundle, Component, ComponentMut, ComponentType, Entity, EntityEvent, Event, Resource, Storage,
    TableStorage, WorldLocalResourceMut, WorldResourceMut,
};

/// Read-only access to a USF ECS world.
pub struct WorldRef<'w> {
    pub(crate) inner: &'w bevy_ecs::world::World,
}

impl<'w> WorldRef<'w> {
    fn new(inner: &'w bevy_ecs::world::World) -> Self {
        Self { inner }
    }
    pub fn entity_count(&self) -> u32 {
        self.inner.entity_count()
    }
    pub fn contains_entity(&self, entity: Entity) -> bool {
        self.inner.get_entity(entity.backend()).is_ok()
    }
    pub fn entity(&self, entity: Entity) -> Option<EntityRef<'_>> {
        self.inner
            .get_entity(entity.backend())
            .ok()
            .map(|inner| EntityRef { inner })
    }
    pub fn entities(&self) -> impl Iterator<Item = Entity> + '_ {
        self.inner
            .iter_entities()
            .map(|entity| Entity::from_backend(entity.id()))
    }
    pub fn get<T: ComponentType, S: Storage>(&self, entity: Entity) -> Option<&T> {
        self.inner
            .get::<Component<T, S>>(entity.backend())
            .map(|value| &value.0)
    }
    pub fn get_resource<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.inner
            .get_resource::<Resource<T>>()
            .map(|value| &value.0)
    }
    pub fn get_local_resource<T: 'static>(&self) -> Option<&T> {
        self.inner.get_non_send::<T>()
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
    pub fn entity_count(&self) -> u32 {
        self.inner.entity_count()
    }
    pub fn contains_entity(&self, entity: Entity) -> bool {
        self.inner.get_entity(entity.backend()).is_ok()
    }
    pub fn entity_mut(&mut self, entity: Entity) -> Option<EntityMut<'_>> {
        self.inner
            .get_entity_mut(entity.backend())
            .ok()
            .map(|inner| EntityMut { inner })
    }
    pub fn spawn_empty(&mut self) -> Entity {
        Entity::from_backend(self.inner.spawn_empty().id())
    }
    pub fn get<T: ComponentType, S: Storage>(&self, entity: Entity) -> Option<&T> {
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
    pub fn remove<T: ComponentType, S: Storage>(&mut self, entity: Entity) -> Option<T> {
        self.inner
            .get_entity_mut(entity.backend())
            .ok()?
            .take::<Component<T, S>>()
            .map(Component::into_inner)
    }
    pub fn get_mut<T: ComponentType, S: Storage>(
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
    pub fn trigger<T: Send + Sync + 'static>(&mut self, value: T) {
        self.inner.trigger(Event::new(value));
    }
    pub fn trigger_for<T: Send + Sync + 'static>(&mut self, target: Entity, value: T) {
        self.inner.trigger(EntityEvent::new(target, value));
    }
    pub fn write_message<T: Send + Sync + 'static>(&mut self, value: T) -> bool {
        self.inner
            .write_message(crate::Message::new(value))
            .is_some()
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
    pub fn insert_local_resource<T: 'static>(&mut self, value: T) {
        self.inner.insert_non_send(value);
    }
    pub fn get_local_resource<T: 'static>(&self) -> Option<&T> {
        self.inner.get_non_send::<T>()
    }
    pub fn get_local_resource_mut<T: 'static>(&mut self) -> Option<WorldLocalResourceMut<'_, T>> {
        self.inner
            .get_non_send_mut::<T>()
            .map(WorldLocalResourceMut::new)
    }
    pub fn remove_local_resource<T: 'static>(&mut self) -> Option<T> {
        self.inner.remove_non_send::<T>()
    }
}

/// A checked read view of one entity.
pub struct EntityRef<'w> {
    inner: bevy_ecs::world::EntityRef<'w>,
}
impl EntityRef<'_> {
    pub fn id(&self) -> Entity {
        Entity::from_backend(self.inner.id())
    }
    pub fn contains<T: ComponentType, S: Storage>(&self) -> bool {
        self.inner.contains::<Component<T, S>>()
    }
    pub fn get<T: ComponentType, S: Storage>(&self) -> Option<&T> {
        self.inner.get::<Component<T, S>>().map(Component::as_inner)
    }
}

/// A checked mutable view of one entity.
pub struct EntityMut<'w> {
    inner: bevy_ecs::world::EntityWorldMut<'w>,
}
impl EntityMut<'_> {
    pub fn id(&self) -> Entity {
        Entity::from_backend(self.inner.id())
    }
    pub fn contains<T: ComponentType, S: Storage>(&self) -> bool {
        self.inner.contains::<Component<T, S>>()
    }
    pub fn get<T: ComponentType, S: Storage>(&self) -> Option<&T> {
        self.inner.get::<Component<T, S>>().map(Component::as_inner)
    }
    pub fn get_mut<T: ComponentType, S: Storage>(&mut self) -> Option<ComponentMut<'_, T, S>> {
        self.inner
            .get_mut::<Component<T, S>>()
            .map(ComponentMut::new)
    }
    pub fn insert<T: ComponentType>(&mut self, value: T) -> &mut Self {
        self.insert_component(Component::<T, TableStorage>::new(value))
    }
    /// Insert a component carrier with an explicit storage strategy.
    pub fn insert_component<T: ComponentType, S: Storage>(
        &mut self,
        value: Component<T, S>,
    ) -> &mut Self {
        self.inner.insert(value);
        self
    }
    pub fn remove<T: ComponentType, S: Storage>(&mut self) -> Option<T> {
        self.inner
            .take::<Component<T, S>>()
            .map(Component::into_inner)
    }
    pub fn despawn(self) {
        self.inner.despawn();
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
