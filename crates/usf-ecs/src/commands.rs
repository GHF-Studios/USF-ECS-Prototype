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

struct SpawnBatch<B>(Vec<B>);
impl<B: Bundle + Send + 'static> Command for SpawnBatch<B> {
    fn apply(self, world: &mut WorldMut<'_>) {
        world.spawn_batch(self.0).count();
    }
}

/// Deferred structural changes available inside systems.
#[derive(bevy_ecs::system::SystemParam)]
pub struct Commands<'w, 's> {
    pub(crate) inner: bevy_ecs::system::Commands<'w, 's>,
}
impl<'w, 's> Commands<'w, 's> {
    pub fn spawn_empty(&mut self) -> EntityCommands<'_, 'w, 's> {
        let entity = Entity::from_backend(self.inner.spawn_empty().id());
        self.entity(entity)
    }
    pub fn spawn<B: Bundle>(&mut self, bundle: B) -> EntityCommands<'_, 'w, 's> {
        let entity = bundle.command_spawn(self);
        self.entity(entity)
    }
    /// Queue authored bundles for deferred spawning, in iteration order.
    pub fn spawn_batch<I, B>(&mut self, bundles: I)
    where
        I: IntoIterator<Item = B>,
        B: Bundle + Send + 'static,
    {
        self.queue(SpawnBatch(bundles.into_iter().collect()));
    }
    pub fn insert<B: Bundle>(&mut self, entity: Entity, bundle: B) {
        bundle.command_insert(self, entity);
    }
    pub fn despawn(&mut self, entity: Entity) {
        self.inner.entity(entity.backend()).despawn();
    }
    /// Queue a parent-child relationship; the target entity becomes parent.
    pub fn add_child(&mut self, parent: Entity, child: Entity) {
        self.inner
            .entity(parent.backend())
            .add_child(child.backend());
    }
    /// Queue removal of a parent-child relationship without despawning either
    /// entity.
    pub fn detach_child(&mut self, parent: Entity, child: Entity) {
        self.inner
            .entity(parent.backend())
            .detach_child(child.backend());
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
    pub fn insert_resource<T: Send + Sync + 'static>(&mut self, resource: T) {
        self.inner.insert_resource(Resource::new(resource));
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
    pub fn insert<B: Bundle>(&mut self, bundle: B) -> &mut Self {
        bundle.command_insert(self.commands, self.entity);
        self
    }
    pub fn remove<T: ComponentType, S: Storage>(&mut self) -> &mut Self {
        self.commands
            .inner
            .entity(self.entity.backend())
            .remove::<Component<T, S>>();
        self
    }
    pub fn despawn(&mut self) -> &mut Self {
        self.commands.despawn(self.entity);
        self
    }
    pub fn add_child(&mut self, child: Entity) -> &mut Self {
        self.commands.add_child(self.entity, child);
        self
    }
    pub fn detach_child(&mut self, child: Entity) -> &mut Self {
        self.commands.detach_child(self.entity, child);
        self
    }
    pub fn trigger<T: Send + Sync + 'static>(&mut self, value: T) -> &mut Self {
        self.commands.trigger_for(self.entity, value);
        self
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
