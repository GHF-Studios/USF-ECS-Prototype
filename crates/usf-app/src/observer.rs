use usf_ecs::__private::{IntoEntityObserverRegistration, IntoObserverRegistration};
use usf_ecs::{Commands, Entity, ObserverId};

use crate::{App, SubApp};

impl App {
    /// Register a system for globally triggered event payloads of type `T`.
    /// The system takes `usf_ecs::On<T>` first, then any supported USF system
    /// parameters.
    pub fn add_observer_system<T, Marker, S>(&mut self, observer: S) -> &mut Self
    where
        T: Send + Sync + 'static,
        S: IntoObserverRegistration<T, Marker> + 'static,
    {
        self.add_observer_system_with_id(observer);
        self
    }

    /// Register a global observer system and return its identity for removal.
    pub fn add_observer_system_with_id<T, Marker, S>(&mut self, observer: S) -> ObserverId
    where
        T: Send + Sync + 'static,
        S: IntoObserverRegistration<T, Marker> + 'static,
    {
        self.world_mut().add_observer_system(observer)
    }

    /// Register a system for entity-targeted event payloads of type `T`.
    /// The system takes `usf_ecs::OnEntity<T>` first, then any supported USF
    /// system parameters.
    pub fn add_entity_observer_system<T, Marker, S>(&mut self, observer: S) -> &mut Self
    where
        T: Send + Sync + 'static,
        S: IntoEntityObserverRegistration<T, Marker> + 'static,
    {
        self.add_entity_observer_system_with_id(observer);
        self
    }

    /// Register an entity-event observer system and return its identity for
    /// removal.
    pub fn add_entity_observer_system_with_id<T, Marker, S>(&mut self, observer: S) -> ObserverId
    where
        T: Send + Sync + 'static,
        S: IntoEntityObserverRegistration<T, Marker> + 'static,
    {
        self.world_mut().add_entity_observer_system(observer)
    }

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
    /// Register a system for globally triggered event payloads of type `T`.
    /// The system takes `usf_ecs::On<T>` first, then any supported USF system
    /// parameters.
    pub fn add_observer_system<T, Marker, S>(&mut self, observer: S) -> &mut Self
    where
        T: Send + Sync + 'static,
        S: IntoObserverRegistration<T, Marker> + 'static,
    {
        self.add_observer_system_with_id(observer);
        self
    }

    /// Register a global observer system and return its identity for removal.
    pub fn add_observer_system_with_id<T, Marker, S>(&mut self, observer: S) -> ObserverId
    where
        T: Send + Sync + 'static,
        S: IntoObserverRegistration<T, Marker> + 'static,
    {
        self.world_mut().add_observer_system(observer)
    }

    /// Register a system for entity-targeted event payloads of type `T`.
    /// The system takes `usf_ecs::OnEntity<T>` first, then any supported USF
    /// system parameters.
    pub fn add_entity_observer_system<T, Marker, S>(&mut self, observer: S) -> &mut Self
    where
        T: Send + Sync + 'static,
        S: IntoEntityObserverRegistration<T, Marker> + 'static,
    {
        self.add_entity_observer_system_with_id(observer);
        self
    }

    /// Register an entity-event observer system and return its identity for
    /// removal.
    pub fn add_entity_observer_system_with_id<T, Marker, S>(&mut self, observer: S) -> ObserverId
    where
        T: Send + Sync + 'static,
        S: IntoEntityObserverRegistration<T, Marker> + 'static,
    {
        self.world_mut().add_entity_observer_system(observer)
    }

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
