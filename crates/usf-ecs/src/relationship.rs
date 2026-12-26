use crate::{Commands, Entity, EntityCommands, EntityMut, WorldMut, WorldRef};

impl WorldRef<'_> {
    /// Return the parent assigned to an entity in the built-in hierarchy.
    pub fn parent_of(&self, child: Entity) -> Option<Entity> {
        self.inner
            .get::<bevy_ecs::hierarchy::ChildOf>(child.backend())
            .map(|parent| Entity::from_backend(parent.parent()))
    }

    /// Iterate over the children of an entity in the built-in hierarchy.
    pub fn children_of(&self, parent: Entity) -> impl Iterator<Item = Entity> + '_ {
        self.inner
            .get::<bevy_ecs::hierarchy::Children>(parent.backend())
            .into_iter()
            .flat_map(|children| children.iter().copied())
            .map(Entity::from_backend)
    }
}

impl WorldMut<'_> {
    /// Attach an existing entity as a child. Returns false if either identity
    /// is not present in this world. Despawning a parent also despawns its
    /// hierarchy descendants, matching the built-in relationship semantics.
    pub fn add_child(&mut self, parent: Entity, child: Entity) -> bool {
        if !self.contains_entity(parent) || !self.contains_entity(child) {
            return false;
        }
        self.inner
            .entity_mut(parent.backend())
            .add_child(child.backend());
        true
    }

    /// Detach an entity from its parent without despawning it.
    pub fn detach_child(&mut self, parent: Entity, child: Entity) -> bool {
        if !self.contains_entity(parent) || !self.contains_entity(child) {
            return false;
        }
        self.inner
            .entity_mut(parent.backend())
            .detach_child(child.backend());
        true
    }
}

impl EntityMut<'_> {
    pub fn add_child(&mut self, child: Entity) -> &mut Self {
        self.inner.add_child(child.backend());
        self
    }

    pub fn detach_child(&mut self, child: Entity) -> &mut Self {
        self.inner.detach_child(child.backend());
        self
    }
}

impl Commands<'_, '_> {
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
}

impl EntityCommands<'_, '_, '_> {
    pub fn add_child(&mut self, child: Entity) -> &mut Self {
        self.commands.add_child(self.entity, child);
        self
    }

    pub fn detach_child(&mut self, child: Entity) -> &mut Self {
        self.commands.detach_child(self.entity, child);
        self
    }
}
