use crate::{BackendCommandsExt, Commands, Entity, WorldMut};

/// Observer system input for a globally triggered USF [`crate::Event<T>`].
///
/// This keeps the event payload in the normal USF system parameter list, so
/// observer functions can also request queries, resources, local state, and
/// other supported parameters.
pub type On<'w, 't, T> = bevy_ecs::observer::On<'w, 't, crate::Event<T>>;

/// Observer system input for a USF [`crate::EntityEvent<T>`].
///
/// The event payload exposes its target through [`crate::EntityEvent::target`]
/// and participates in the same USF system parameter list as [`On`].
pub type OnEntity<'w, 't, T> = bevy_ecs::observer::On<'w, 't, crate::EntityEvent<T>>;

/// Conversion accepted by [`WorldMut::add_observer_system`].
///
/// Observer functions use [`On<T>`] as their first parameter and may request
/// any other USF system parameters after it.
pub trait IntoObserverSystem<T: Send + Sync + 'static, Marker>:
    crate::__private::IntoObserverSystem<crate::Event<T>, Marker>
{
}

impl<T: Send + Sync + 'static, Marker, S> IntoObserverSystem<T, Marker> for S where
    S: crate::__private::IntoObserverSystem<crate::Event<T>, Marker>
{
}

/// Conversion accepted by [`WorldMut::add_entity_observer_system`].
///
/// Entity-event observer functions use [`OnEntity<T>`] as their first
/// parameter and may request any other USF system parameters after it.
pub trait IntoEntityObserverSystem<T: Send + Sync + 'static, Marker>:
    crate::__private::IntoObserverSystem<crate::EntityEvent<T>, Marker>
{
}

/// A read-only Boolean system that gates an observer invocation.
///
/// Conditions use the same USF system parameters as scheduled systems. They
/// are checked for every matching trigger and may keep local system state.
pub trait ObserverRunCondition<Marker>: crate::IntoSystem<(), bool, Marker>
where
    <Self as crate::__private::IntoSystem<(), bool, Marker>>::System:
        crate::__private::ReadOnlySystem,
{
}

impl<C, Marker> ObserverRunCondition<Marker> for C
where
    C: crate::IntoSystem<(), bool, Marker>,
    <C as crate::__private::IntoSystem<(), bool, Marker>>::System: crate::__private::ReadOnlySystem,
{
}

/// A global observer system with a run condition.
#[must_use]
pub struct ObserverWithCondition<T: Send + Sync + 'static, Marker, S: IntoObserverSystem<T, Marker>>
{
    inner: bevy_ecs::observer::ObserverWithCondition<crate::Event<T>, Marker, S>,
}

impl<T, Marker, S> ObserverWithCondition<T, Marker, S>
where
    T: Send + Sync + 'static,
    S: IntoObserverSystem<T, Marker>,
{
    /// Add another condition. All conditions must return `true` for the
    /// observer to run.
    pub fn run_if<C, ConditionMarker>(self, condition: C) -> Self
    where
        C: ObserverRunCondition<ConditionMarker>,
        <C as crate::__private::IntoSystem<(), bool, ConditionMarker>>::System:
            crate::__private::ReadOnlySystem,
    {
        Self {
            inner: bevy_ecs::observer::ObserverWithCondition::run_if(self.inner, condition),
        }
    }
}

/// An entity-event observer system with a run condition.
#[must_use]
pub struct EntityObserverWithCondition<
    T: Send + Sync + 'static,
    Marker,
    S: IntoEntityObserverSystem<T, Marker>,
> {
    inner: bevy_ecs::observer::ObserverWithCondition<crate::EntityEvent<T>, Marker, S>,
}

impl<T, Marker, S> EntityObserverWithCondition<T, Marker, S>
where
    T: Send + Sync + 'static,
    S: IntoEntityObserverSystem<T, Marker>,
{
    /// Add another condition. All conditions must return `true` for the
    /// observer to run.
    pub fn run_if<C, ConditionMarker>(self, condition: C) -> Self
    where
        C: ObserverRunCondition<ConditionMarker>,
        <C as crate::__private::IntoSystem<(), bool, ConditionMarker>>::System:
            crate::__private::ReadOnlySystem,
    {
        Self {
            inner: bevy_ecs::observer::ObserverWithCondition::run_if(self.inner, condition),
        }
    }
}

/// Adds run conditions to a global-event observer system.
pub trait ObserverSystemExt<T: Send + Sync + 'static, Marker>:
    IntoObserverSystem<T, Marker> + Sized
{
    /// Run this observer only when the condition returns `true`.
    fn run_if<C, ConditionMarker>(self, condition: C) -> ObserverWithCondition<T, Marker, Self>
    where
        C: ObserverRunCondition<ConditionMarker>,
        <C as crate::__private::IntoSystem<(), bool, ConditionMarker>>::System:
            crate::__private::ReadOnlySystem,
    {
        ObserverWithCondition {
            inner: bevy_ecs::observer::ObserverSystemExt::run_if(self, condition),
        }
    }
}

impl<T, Marker, S> ObserverSystemExt<T, Marker> for S
where
    T: Send + Sync + 'static,
    S: IntoObserverSystem<T, Marker>,
{
}

/// Adds run conditions to an entity-event observer system.
pub trait EntityObserverSystemExt<T: Send + Sync + 'static, Marker>:
    IntoEntityObserverSystem<T, Marker> + Sized
{
    /// Run this observer only when the condition returns `true`.
    fn run_if<C, ConditionMarker>(
        self,
        condition: C,
    ) -> EntityObserverWithCondition<T, Marker, Self>
    where
        C: ObserverRunCondition<ConditionMarker>,
        <C as crate::__private::IntoSystem<(), bool, ConditionMarker>>::System:
            crate::__private::ReadOnlySystem,
    {
        EntityObserverWithCondition {
            inner: bevy_ecs::observer::ObserverSystemExt::run_if(self, condition),
        }
    }
}

impl<T, Marker, S> EntityObserverSystemExt<T, Marker> for S
where
    T: Send + Sync + 'static,
    S: IntoEntityObserverSystem<T, Marker>,
{
}

/// Internal registration conversion shared by raw and conditioned handlers.
#[doc(hidden)]
pub struct ObserverRegistration {
    inner: bevy_ecs::observer::Observer,
}

/// Internal conversion accepted by observer registration methods.
#[doc(hidden)]
pub trait IntoObserverRegistration<T: Send + Sync + 'static, Marker> {
    fn into_observer_registration(self) -> ObserverRegistration;
}

impl<T, Marker, S> IntoObserverRegistration<T, Marker> for S
where
    T: Send + Sync + 'static,
    S: IntoObserverSystem<T, Marker> + bevy_ecs::observer::IntoObserver<(crate::Event<T>, Marker)>,
{
    fn into_observer_registration(self) -> ObserverRegistration {
        ObserverRegistration {
            inner: bevy_ecs::observer::IntoObserver::into_observer(self),
        }
    }
}

impl<T, HandlerMarker, S> IntoObserverRegistration<T, ()>
    for ObserverWithCondition<T, HandlerMarker, S>
where
    T: Send + Sync + 'static,
    S: IntoObserverSystem<T, HandlerMarker>,
    bevy_ecs::observer::ObserverWithCondition<crate::Event<T>, HandlerMarker, S>:
        bevy_ecs::observer::IntoObserver<bevy_ecs::observer::ObserverWithConditionMarker>,
{
    fn into_observer_registration(self) -> ObserverRegistration {
        ObserverRegistration {
            inner: bevy_ecs::observer::IntoObserver::into_observer(self.inner),
        }
    }
}

pub trait IntoEntityObserverRegistration<T: Send + Sync + 'static, Marker> {
    fn into_observer_registration(self) -> ObserverRegistration;
}

impl<T, Marker, S> IntoEntityObserverRegistration<T, Marker> for S
where
    T: Send + Sync + 'static,
    S: IntoEntityObserverSystem<T, Marker>
        + bevy_ecs::observer::IntoObserver<(crate::EntityEvent<T>, Marker)>,
{
    fn into_observer_registration(self) -> ObserverRegistration {
        ObserverRegistration {
            inner: bevy_ecs::observer::IntoObserver::into_observer(self),
        }
    }
}

impl<T, HandlerMarker, S> IntoEntityObserverRegistration<T, ()>
    for EntityObserverWithCondition<T, HandlerMarker, S>
where
    T: Send + Sync + 'static,
    S: IntoEntityObserverSystem<T, HandlerMarker>,
    bevy_ecs::observer::ObserverWithCondition<crate::EntityEvent<T>, HandlerMarker, S>:
        bevy_ecs::observer::IntoObserver<bevy_ecs::observer::ObserverWithConditionMarker>,
{
    fn into_observer_registration(self) -> ObserverRegistration {
        ObserverRegistration {
            inner: bevy_ecs::observer::IntoObserver::into_observer(self.inner),
        }
    }
}

impl<T: Send + Sync + 'static, Marker, S> IntoEntityObserverSystem<T, Marker> for S where
    S: crate::__private::IntoObserverSystem<crate::EntityEvent<T>, Marker>
{
}

/// Identity of a world-registered observer. It is valid only in the world
/// that created it and becomes stale when the observer is removed or its
/// world is dropped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ObserverId {
    world: bevy_ecs::world::WorldId,
    entity: Entity,
}

impl WorldMut<'_> {
    /// Register a system that observes every globally triggered event payload
    /// of type `T`.
    ///
    /// The observer system takes [`On<T>`] first, followed by any supported
    /// USF system parameters. Use [`WorldMut::add_observer`] for the smaller
    /// callback form that only needs the payload and deferred commands.
    pub fn add_observer_system<T, Marker, S>(&mut self, observer: S) -> ObserverId
    where
        T: Send + Sync + 'static,
        S: IntoObserverRegistration<T, Marker>,
    {
        let entity = self
            .inner
            .spawn(observer.into_observer_registration().inner)
            .id();
        ObserverId {
            world: self.inner.id(),
            entity: Entity::from_backend(entity),
        }
    }

    /// Register a system that observes every entity-targeted event payload of
    /// type `T`.
    ///
    /// The observer system takes [`OnEntity<T>`] first, followed by any
    /// supported USF system parameters. `OnEntity<T>` exposes the event's
    /// target through its event payload.
    pub fn add_entity_observer_system<T, Marker, S>(&mut self, observer: S) -> ObserverId
    where
        T: Send + Sync + 'static,
        S: IntoEntityObserverRegistration<T, Marker>,
    {
        let entity = self
            .inner
            .spawn(observer.into_observer_registration().inner)
            .id();
        ObserverId {
            world: self.inner.id(),
            entity: Entity::from_backend(entity),
        }
    }

    /// Register a callback for a globally triggered event payload.
    pub fn add_observer<T, F>(&mut self, observer: F) -> ObserverId
    where
        T: Send + Sync + 'static,
        F: FnMut(&mut T, Commands<'_, '_>) + Send + Sync + 'static,
    {
        self.add_observer_if(|_| true, observer)
    }

    /// Register a callback for a global event only when its payload matches a
    /// content-authored predicate.
    ///
    /// The predicate runs for each trigger before the callback. It is useful
    /// for event-local filtering; conditions that depend on world state belong
    /// in an authored observer system instead.
    pub fn add_observer_if<T, F, C>(&mut self, mut condition: C, mut observer: F) -> ObserverId
    where
        T: Send + Sync + 'static,
        F: FnMut(&mut T, Commands<'_, '_>) + Send + Sync + 'static,
        C: FnMut(&T) -> bool + Send + Sync + 'static,
    {
        let entity = self
            .inner
            .add_observer(
                move |mut event: bevy_ecs::observer::On<crate::Event<T>>,
                      commands: bevy_ecs::system::Commands| {
                    if condition(event.event().as_inner()) {
                        observer(event.event_mut().as_inner_mut(), commands.usf_commands());
                    }
                },
            )
            .id();
        ObserverId {
            world: self.inner.id(),
            entity: Entity::from_backend(entity),
        }
    }

    /// Register a callback for an event targeted at a USF entity.
    pub fn add_entity_observer<T, F>(&mut self, observer: F) -> ObserverId
    where
        T: Send + Sync + 'static,
        F: FnMut(Entity, &mut T, Commands<'_, '_>) + Send + Sync + 'static,
    {
        self.add_entity_observer_if(|_, _| true, observer)
    }

    /// Register a callback for an entity-targeted event only when its target
    /// and payload match a content-authored predicate.
    ///
    /// The predicate runs for each trigger before the callback. It is useful
    /// for event-local filtering; conditions that depend on world state belong
    /// in an authored observer system instead.
    pub fn add_entity_observer_if<T, F, C>(
        &mut self,
        mut condition: C,
        mut observer: F,
    ) -> ObserverId
    where
        T: Send + Sync + 'static,
        F: FnMut(Entity, &mut T, Commands<'_, '_>) + Send + Sync + 'static,
        C: FnMut(Entity, &T) -> bool + Send + Sync + 'static,
    {
        let entity = self
            .inner
            .add_observer(
                move |mut event: bevy_ecs::observer::On<crate::EntityEvent<T>>,
                      commands: bevy_ecs::system::Commands| {
                    let target = event.event().target();
                    if condition(target, event.event().as_inner()) {
                        observer(
                            target,
                            event.event_mut().as_inner_mut(),
                            commands.usf_commands(),
                        );
                    }
                },
            )
            .id();
        ObserverId {
            world: self.inner.id(),
            entity: Entity::from_backend(entity),
        }
    }

    /// Remove an observer previously returned by [`WorldMut::add_observer`].
    /// Returns false if the observer belongs to another world or is already gone.
    pub fn remove_observer(&mut self, observer: ObserverId) -> bool {
        observer.world == self.inner.id() && self.inner.despawn(observer.entity.backend())
    }
}
