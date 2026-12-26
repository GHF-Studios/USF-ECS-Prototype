use crate::{Bundle, Component, ComponentMut, Entity, Storage, TableStorage};

/// Read-only access to one component carrier type.
#[derive(bevy_ecs::system::SystemParam)]
pub struct Query<'w, 's, T: Send + Sync + 'static, S: Storage = TableStorage> {
    inner: bevy_ecs::system::Query<'w, 's, &'static Component<T, S>>,
}
impl<'w, 's, T: Send + Sync + 'static, S: Storage> Query<'w, 's, T, S> {
    pub fn iter(&self) -> impl Iterator<Item = &'_ T> + '_ {
        self.inner.iter().map(|item| &item.0)
    }
    pub fn get(&self, entity: Entity) -> Option<&T> {
        self.inner.get(entity.backend()).ok().map(|item| &item.0)
    }
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
    pub fn len(&self) -> usize {
        self.inner.iter().count()
    }
}

/// Mutable access to one component carrier type.
#[derive(bevy_ecs::system::SystemParam)]
pub struct QueryMut<'w, 's, T: Send + Sync + 'static, S: Storage = TableStorage> {
    inner: bevy_ecs::system::Query<'w, 's, &'static mut Component<T, S>>,
}
impl<'w, 's, T: Send + Sync + 'static, S: Storage> QueryMut<'w, 's, T, S> {
    pub fn iter_mut(&mut self) -> impl Iterator<Item = ComponentMut<'_, T, S>> + '_ {
        self.inner.iter_mut().map(ComponentMut::new)
    }
    pub fn get_mut(&mut self, entity: Entity) -> Option<ComponentMut<'_, T, S>> {
        self.inner
            .get_mut(entity.backend())
            .ok()
            .map(ComponentMut::new)
    }
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
    pub fn len(&self) -> usize {
        self.inner.iter().count()
    }
}

/// Deferred structural changes available inside systems.
#[derive(bevy_ecs::system::SystemParam)]
pub struct Commands<'w, 's> {
    pub(crate) inner: bevy_ecs::system::Commands<'w, 's>,
}
impl Commands<'_, '_> {
    pub fn spawn_empty(&mut self) -> Entity {
        Entity::from_backend(self.inner.spawn_empty().id())
    }
    pub fn spawn<B: Bundle>(&mut self, bundle: B) -> Entity {
        bundle.command_spawn(self)
    }
    pub fn insert<B: Bundle>(&mut self, entity: Entity, bundle: B) {
        bundle.command_insert(self, entity);
    }
    pub fn despawn(&mut self, entity: Entity) {
        self.inner.entity(entity.backend()).despawn();
    }
    pub fn insert_resource<T: Send + Sync + 'static>(&mut self, resource: crate::Resource<T>) {
        self.inner.insert_resource(resource);
    }
    pub fn remove_resource<T: Send + Sync + 'static>(&mut self) {
        self.inner.remove_resource::<crate::Resource<T>>();
    }
}
