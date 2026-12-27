use usf_ecs::{Commands, Entity, ObserverId};

use crate::{App, SubApp};

impl App {
    /// Register a callback for a globally triggered event payload.
    pub fn add_observer<T, F>(&mut self, observer: F) -> &mut Self
    where
        T: Send + Sync + 'static,
        F: FnMut(&mut T, Commands<'_, '_>) + Send + Sync + 'static,
    {
        self.add_observer_with_id(observer);
        self
    }

    /// Register a callback for a global event only when its payload matches a
    /// content-authored predicate.
    pub fn add_observer_if<T, F, C>(&mut self, condition: C, observer: F) -> &mut Self
    where
        T: Send + Sync + 'static,
        F: FnMut(&mut T, Commands<'_, '_>) + Send + Sync + 'static,
        C: FnMut(&T) -> bool + Send + Sync + 'static,
    {
        self.add_observer_if_with_id(condition, observer);
        self
    }

    /// Register a global observer and return its identity for later removal.
    pub fn add_observer_with_id<T, F>(&mut self, observer: F) -> ObserverId
    where
        T: Send + Sync + 'static,
        F: FnMut(&mut T, Commands<'_, '_>) + Send + Sync + 'static,
    {
        self.world_mut().add_observer(observer)
    }

    /// Register a global observer with a payload predicate and return its
    /// identity for later removal.
    pub fn add_observer_if_with_id<T, F, C>(&mut self, condition: C, observer: F) -> ObserverId
    where
        T: Send + Sync + 'static,
        F: FnMut(&mut T, Commands<'_, '_>) + Send + Sync + 'static,
        C: FnMut(&T) -> bool + Send + Sync + 'static,
    {
        self.world_mut().add_observer_if(condition, observer)
    }

    /// Register a callback for an event targeted at a USF entity.
    pub fn add_entity_observer<T, F>(&mut self, observer: F) -> &mut Self
    where
        T: Send + Sync + 'static,
        F: FnMut(usf_ecs::Entity, &mut T, Commands<'_, '_>) + Send + Sync + 'static,
    {
        self.add_entity_observer_with_id(observer);
        self
    }

    /// Register a callback for a targeted event only when its target and
    /// payload match a content-authored predicate.
    pub fn add_entity_observer_if<T, F, C>(&mut self, condition: C, observer: F) -> &mut Self
    where
        T: Send + Sync + 'static,
        F: FnMut(Entity, &mut T, Commands<'_, '_>) + Send + Sync + 'static,
        C: FnMut(Entity, &T) -> bool + Send + Sync + 'static,
    {
        self.add_entity_observer_if_with_id(condition, observer);
        self
    }

    /// Register a targeted observer and return its identity for later removal.
    pub fn add_entity_observer_with_id<T, F>(&mut self, observer: F) -> ObserverId
    where
        T: Send + Sync + 'static,
        F: FnMut(Entity, &mut T, Commands<'_, '_>) + Send + Sync + 'static,
    {
        self.world_mut().add_entity_observer(observer)
    }

    /// Register a targeted observer with a target and payload predicate and
    /// return its identity for later removal.
    pub fn add_entity_observer_if_with_id<T, F, C>(
        &mut self,
        condition: C,
        observer: F,
    ) -> ObserverId
    where
        T: Send + Sync + 'static,
        F: FnMut(Entity, &mut T, Commands<'_, '_>) + Send + Sync + 'static,
        C: FnMut(Entity, &T) -> bool + Send + Sync + 'static,
    {
        self.world_mut().add_entity_observer_if(condition, observer)
    }

    /// Remove an observer from this app's world. Returns false if its entity
    /// has already been removed.
    pub fn remove_observer(&mut self, observer: ObserverId) -> bool {
        self.world_mut().remove_observer(observer)
    }
}

impl SubApp {
    /// Register a callback for a globally triggered event payload.
    pub fn add_observer<T, F>(&mut self, observer: F) -> &mut Self
    where
        T: Send + Sync + 'static,
        F: FnMut(&mut T, Commands<'_, '_>) + Send + Sync + 'static,
    {
        self.add_observer_with_id(observer);
        self
    }

    /// Register a callback for a global event only when its payload matches a
    /// content-authored predicate.
    pub fn add_observer_if<T, F, C>(&mut self, condition: C, observer: F) -> &mut Self
    where
        T: Send + Sync + 'static,
        F: FnMut(&mut T, Commands<'_, '_>) + Send + Sync + 'static,
        C: FnMut(&T) -> bool + Send + Sync + 'static,
    {
        self.add_observer_if_with_id(condition, observer);
        self
    }

    /// Register a global observer and return its identity for later removal.
    pub fn add_observer_with_id<T, F>(&mut self, observer: F) -> ObserverId
    where
        T: Send + Sync + 'static,
        F: FnMut(&mut T, Commands<'_, '_>) + Send + Sync + 'static,
    {
        self.world_mut().add_observer(observer)
    }

    /// Register a global observer with a payload predicate and return its
    /// identity for later removal.
    pub fn add_observer_if_with_id<T, F, C>(&mut self, condition: C, observer: F) -> ObserverId
    where
        T: Send + Sync + 'static,
        F: FnMut(&mut T, Commands<'_, '_>) + Send + Sync + 'static,
        C: FnMut(&T) -> bool + Send + Sync + 'static,
    {
        self.world_mut().add_observer_if(condition, observer)
    }

    /// Register a callback for an event targeted at a USF entity.
    pub fn add_entity_observer<T, F>(&mut self, observer: F) -> &mut Self
    where
        T: Send + Sync + 'static,
        F: FnMut(Entity, &mut T, Commands<'_, '_>) + Send + Sync + 'static,
    {
        self.add_entity_observer_with_id(observer);
        self
    }

    /// Register a callback for a targeted event only when its target and
    /// payload match a content-authored predicate.
    pub fn add_entity_observer_if<T, F, C>(&mut self, condition: C, observer: F) -> &mut Self
    where
        T: Send + Sync + 'static,
        F: FnMut(Entity, &mut T, Commands<'_, '_>) + Send + Sync + 'static,
        C: FnMut(Entity, &T) -> bool + Send + Sync + 'static,
    {
        self.add_entity_observer_if_with_id(condition, observer);
        self
    }

    /// Register a targeted observer and return its identity for later removal.
    pub fn add_entity_observer_with_id<T, F>(&mut self, observer: F) -> ObserverId
    where
        T: Send + Sync + 'static,
        F: FnMut(Entity, &mut T, Commands<'_, '_>) + Send + Sync + 'static,
    {
        self.world_mut().add_entity_observer(observer)
    }

    /// Register a targeted observer with a target and payload predicate and
    /// return its identity for later removal.
    pub fn add_entity_observer_if_with_id<T, F, C>(
        &mut self,
        condition: C,
        observer: F,
    ) -> ObserverId
    where
        T: Send + Sync + 'static,
        F: FnMut(Entity, &mut T, Commands<'_, '_>) + Send + Sync + 'static,
        C: FnMut(Entity, &T) -> bool + Send + Sync + 'static,
    {
        self.world_mut().add_entity_observer_if(condition, observer)
    }

    /// Remove an observer from this sub-app's world. Returns false if its
    /// entity has already been removed.
    pub fn remove_observer(&mut self, observer: ObserverId) -> bool {
        self.world_mut().remove_observer(observer)
    }
}
