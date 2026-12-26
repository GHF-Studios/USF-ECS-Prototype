/// Opaque identity for an entity in a USF ECS world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entity(bevy_ecs::entity::Entity);

impl Entity {
    pub(crate) fn from_backend(entity: bevy_ecs::entity::Entity) -> Self {
        Self(entity)
    }
    pub(crate) fn backend(self) -> bevy_ecs::entity::Entity {
        self.0
    }
    pub fn to_bits(self) -> u64 {
        self.0.to_bits()
    }
}
