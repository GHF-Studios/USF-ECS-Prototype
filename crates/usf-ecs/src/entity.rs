/// Opaque identity for an entity in a USF ECS world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entity(bevy_ecs::entity::Entity);

/// A collection of entity identities with duplicates removed.
///
/// Iteration follows entity ordering, not insertion order. Use this when a
/// query operation needs to visit each requested entity at most once.
#[derive(Debug, Clone, Default)]
pub struct UniqueEntities(std::collections::BTreeSet<bevy_ecs::entity::Entity>);

impl UniqueEntities {
    pub fn new(entities: impl IntoIterator<Item = Entity>) -> Self {
        Self(entities.into_iter().map(Entity::backend).collect())
    }

    pub fn insert(&mut self, entity: Entity) -> bool {
        self.0.insert(entity.backend())
    }

    pub fn contains(&self, entity: Entity) -> bool {
        self.0.contains(&entity.backend())
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = Entity> + '_ {
        self.0.iter().copied().map(Entity::from_backend)
    }

    pub(crate) fn backend(&self) -> &std::collections::BTreeSet<bevy_ecs::entity::Entity> {
        &self.0
    }
}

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
