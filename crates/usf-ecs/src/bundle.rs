use crate::{Commands, Component, Entity, Storage, WorldMut};

/// A group of USF component carriers that can be spawned or inserted together.
/// Implementations are provided for a single carrier and tuples of carriers.
pub trait Bundle: private::Sealed {
    #[doc(hidden)]
    fn spawn_into(self, world: &mut WorldMut<'_>) -> Entity;
    #[doc(hidden)]
    fn insert_into(self, world: &mut WorldMut<'_>, entity: Entity) -> bool;
    #[doc(hidden)]
    fn command_spawn(self, commands: &mut Commands<'_, '_>) -> Entity;
    #[doc(hidden)]
    fn command_insert(self, commands: &mut Commands<'_, '_>, entity: Entity);
}

mod private {
    pub trait Sealed {}
}

impl<T: Send + Sync + 'static, S: Storage> private::Sealed for Component<T, S> {}
impl<T: Send + Sync + 'static, S: Storage> Bundle for Component<T, S> {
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
        impl<$($value: Send + Sync + 'static, $storage: Storage),+> private::Sealed
            for ($(Component<$value, $storage>,)+) {}
        impl<$($value: Send + Sync + 'static, $storage: Storage),+> Bundle
            for ($(Component<$value, $storage>,)+) {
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
