use crate::{Commands, Component, ComponentType, Entity, Storage, WorldMut};

/// A group of USF component carriers that can be spawned or inserted together.
/// Implementations are provided for a single carrier and tuples of carriers.
pub trait Bundle {
    /// Spawn a sequence through this bundle's internal backend conversion.
    /// Implementations may use a native batch path without exposing its type.
    fn spawn_many_into<I>(bundles: I, world: &mut WorldMut<'_>) -> Vec<Entity>
    where
        I: IntoIterator<Item = Self>,
        Self: Sized,
    {
        bundles
            .into_iter()
            .map(|bundle| bundle.spawn_into(world))
            .collect()
    }
    #[doc(hidden)]
    fn spawn_into(self, world: &mut WorldMut<'_>) -> Entity;
    #[doc(hidden)]
    fn insert_into(self, world: &mut WorldMut<'_>, entity: Entity) -> bool;
    #[doc(hidden)]
    fn command_spawn(self, commands: &mut Commands<'_, '_>) -> Entity;
    #[doc(hidden)]
    fn command_insert(self, commands: &mut Commands<'_, '_>, entity: Entity);
}

impl<T: ComponentType, S: Storage> Bundle for Component<T, S> {
    fn spawn_many_into<I>(bundles: I, world: &mut WorldMut<'_>) -> Vec<Entity>
    where
        I: IntoIterator<Item = Self>,
    {
        world
            .inner
            .spawn_batch(bundles)
            .map(Entity::from_backend)
            .collect()
    }
    fn spawn_into(self, world: &mut WorldMut<'_>) -> Entity {
        Entity::from_backend(world.inner.spawn(self).id())
    }
    fn insert_into(self, world: &mut WorldMut<'_>, entity: Entity) -> bool {
        match world.inner.get_entity_mut(entity.backend()) {
            Ok(mut target) => {
                target.insert(self);
                true
            }
            Err(_) => false,
        }
    }
    fn command_spawn(self, commands: &mut Commands<'_, '_>) -> Entity {
        Entity::from_backend(commands.inner.spawn(self).id())
    }
    fn command_insert(self, commands: &mut Commands<'_, '_>, entity: Entity) {
        commands.inner.entity(entity.backend()).insert(self);
    }
}

macro_rules! tuple_bundle {
    ($($value:ident : $storage:ident),+ $(,)?) => {
        impl<$($value: ComponentType, $storage: Storage),+> Bundle
            for ($(Component<$value, $storage>,)+) {
            fn spawn_many_into<I>(bundles: I, world: &mut WorldMut<'_>) -> Vec<Entity>
            where I: IntoIterator<Item = Self> {
                world.inner.spawn_batch(bundles).map(Entity::from_backend).collect()
            }
            fn spawn_into(self, world: &mut WorldMut<'_>) -> Entity {
                Entity::from_backend(world.inner.spawn(self).id())
            }
            fn insert_into(self, world: &mut WorldMut<'_>, entity: Entity) -> bool {
                match world.inner.get_entity_mut(entity.backend()) {
                    Ok(mut target) => { target.insert(self); true }
                    Err(_) => false,
                }
            }
            fn command_spawn(self, commands: &mut Commands<'_, '_>) -> Entity {
                Entity::from_backend(commands.inner.spawn(self).id())
            }
            fn command_insert(self, commands: &mut Commands<'_, '_>, entity: Entity) {
                commands.inner.entity(entity.backend()).insert(self);
            }
        }
    };
}

tuple_bundle!(A: SA, B: SB);
tuple_bundle!(A: SA, B: SB, C: SC);
tuple_bundle!(A: SA, B: SB, C: SC, D: SD);
tuple_bundle!(A: SA, B: SB, C: SC, D: SD, E: SE);
tuple_bundle!(A: SA, B: SB, C: SC, D: SD, E: SE, F: SF);
tuple_bundle!(A: SA, B: SB, C: SC, D: SD, E: SE, F: SF, G: SG);
tuple_bundle!(A: SA, B: SB, C: SC, D: SD, E: SE, F: SF, G: SG, H: SH);
