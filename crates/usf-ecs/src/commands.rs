use crate::{
    BackendWorldExt, Bundle, Component, ComponentType, Entity, EntityEvent, Event, Resource,
    Storage, TableStorage, WorldMut,
};

/// A deferred operation with exclusive access to a world when its command
/// queue is applied. Custom commands preserve normal deferred timing.
pub trait Command: Send + 'static {
    fn apply(self, world: &mut WorldMut<'_>);
}
impl<F> Command for F
where
    F: for<'w> FnOnce(&mut WorldMut<'w>) + Send + 'static,
{
    fn apply(self, world: &mut WorldMut<'_>) {
        self(world);
    }
}

struct BackendCommand<C>(C);
impl<C: Command> bevy_ecs::system::Command for BackendCommand<C> {
    type Out = ();
    fn apply(self, world: &mut bevy_ecs::world::World) {
        self.0.apply(&mut world.usf_view_mut());
    }
}

/// Deferred structural changes available inside systems.
#[derive(bevy_ecs::system::SystemParam)]
pub struct Commands<'w, 's> {
    pub(crate) inner: bevy_ecs::system::Commands<'w, 's>,
}
impl<'w, 's> Commands<'w, 's> {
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
    /// Queue a global event. Observers run when the command queue is applied.
    pub fn trigger<T: Send + Sync + 'static>(&mut self, value: T) {
        self.inner.trigger(Event::new(value));
    }
    /// Queue an event targeted at one entity.
    pub fn trigger_for<T: Send + Sync + 'static>(&mut self, target: Entity, value: T) {
        self.inner.trigger(EntityEvent::new(target, value));
    }
    pub fn write_message<T: Send + Sync + 'static>(&mut self, value: T) {
        self.inner.write_message(crate::Message::new(value));
    }
    pub fn insert_component<T: ComponentType>(&mut self, entity: Entity, value: T) {
        self.inner
            .entity(entity.backend())
            .insert(Component::<T, TableStorage>::new(value));
    }
    pub fn remove_component<T: ComponentType, S: Storage>(&mut self, entity: Entity) {
        self.inner
            .entity(entity.backend())
            .remove::<Component<T, S>>();
    }
    pub fn insert_resource<T: Send + Sync + 'static>(&mut self, resource: Resource<T>) {
        self.inner.insert_resource(resource);
    }
    pub fn remove_resource<T: Send + Sync + 'static>(&mut self) {
        self.inner.remove_resource::<Resource<T>>();
    }

    pub fn queue<C: Command>(&mut self, command: C) {
        self.inner.queue(BackendCommand(command));
    }

    pub fn entity<'a>(&'a mut self, entity: Entity) -> EntityCommands<'a, 'w, 's> {
        EntityCommands {
            commands: self,
            entity,
        }
    }
}

/// Scoped deferred operations for one entity.
pub struct EntityCommands<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    entity: Entity,
}
impl EntityCommands<'_, '_, '_> {
    pub fn id(&self) -> Entity {
        self.entity
    }
    pub fn insert<B: Bundle>(&mut self, bundle: B) {
        bundle.command_insert(self.commands, self.entity);
    }
    pub fn remove<T: ComponentType, S: Storage>(&mut self) {
        self.commands
            .inner
            .entity(self.entity.backend())
            .remove::<Component<T, S>>();
    }
    pub fn despawn(&mut self) {
        self.commands.despawn(self.entity);
    }
    pub fn trigger<T: Send + Sync + 'static>(&mut self, value: T) {
        self.commands.trigger_for(self.entity, value);
    }
}

/// Internal bridge used by `usf-app` to adapt backend observer parameters.
#[doc(hidden)]
pub trait BackendCommandsExt<'w, 's> {
    fn usf_commands(self) -> Commands<'w, 's>;
}
impl<'w, 's> BackendCommandsExt<'w, 's> for bevy_ecs::system::Commands<'w, 's> {
    fn usf_commands(self) -> Commands<'w, 's> {
        Commands { inner: self }
    }
}
