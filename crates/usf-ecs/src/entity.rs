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
    /// Reconstructs an entity identity previously captured with `to_bits`.
    /// The result is only useful for the same running world/session.
    pub fn from_bits(bits: u64) -> Self {
        Self(bevy_ecs::entity::Entity::from_bits(bits))
    }
    /// Compact index within the current world. Reused after an entity is removed.
    pub fn index(self) -> u32 {
        self.0.index_u32()
    }
}
