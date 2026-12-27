use bevy_ecs::change_detection::{DetectChanges as _, DetectChangesMut as _};
use core::{
    marker::PhantomData,
    ops::{Deref, DerefMut},
};

/// A Rust data type that can be stored as a USF component.
pub trait ComponentType: Send + Sync + 'static {
    const CLONE_BEHAVIOR: PayloadCloneBehavior = PayloadCloneBehavior::Default;
    const ON_ADD: Option<ComponentHook> = None;
    const ON_INSERT: Option<ComponentHook> = None;
    const ON_DISCARD: Option<ComponentHook> = None;
    const ON_REMOVE: Option<ComponentHook> = None;
    const ON_DESPAWN: Option<ComponentHook> = None;

    /// Register components automatically inserted when this component is added.
    #[doc(hidden)]
    fn register_required_components<S: Storage>(
        _builder: &mut RequiredComponentsBuilder<'_, '_, '_>,
    ) {
    }

    /// Clone this payload when `CLONE_BEHAVIOR` is `Clone`.
    #[doc(hidden)]
    fn clone_payload(_value: &Self) -> Option<Self>
    where
        Self: Sized,
    {
        None
    }

    /// Remap entity references explicitly marked by the component derive.
    #[doc(hidden)]
    fn map_entities<M: crate::EntityMapper>(&mut self, _mapper: &mut M) {}
}

/// Marker component excluded by default from queries in USF app worlds.
/// Include it explicitly with [`crate::With`] or [`crate::Has`] to inspect
/// disabled entities.
#[derive(crate::Component)]
pub struct Disabled;

/// Clone policy selected by a component payload's derive metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PayloadCloneBehavior {
    /// Leave cloning to reflection or the world's configured default handler.
    #[default]
    Default,
    /// Do not clone the payload.
    Ignore,
    /// Clone through the payload's `Clone` implementation.
    Clone,
}

struct EntityMapperAdapter<'a, M>(&'a mut M);
impl<M: bevy_ecs::entity::EntityMapper> crate::EntityMapper for EntityMapperAdapter<'_, M> {
    fn get_mapped(&mut self, source: crate::Entity) -> crate::Entity {
        crate::Entity::from_backend(self.0.get_mapped(source.backend()))
    }

    fn set_mapped(&mut self, source: crate::Entity, target: crate::Entity) {
        self.0.set_mapped(source.backend(), target.backend());
    }
}

fn clone_component_payload<T: ComponentType, S: Storage>(
    source: &bevy_ecs::entity::SourceComponent,
    context: &mut bevy_ecs::entity::ComponentCloneCtx,
) {
    if let Some(component) = source.read::<Component<T, S>>() {
        if let Some(value) = T::clone_payload(component.as_inner()) {
            context.write_target_component(Component::<T, S>::with_storage(value));
        }
    }
}

/// A component lifecycle callback authored against USF world and entity types.
pub type ComponentHook = for<'w> fn(crate::DeferredWorld<'w>, crate::ComponentHookContext);

/// Safe authoring surface for registering components required by a component
/// carrier. The builder is only available while the ECS registers that type.
#[doc(hidden)]
pub struct RequiredComponentsBuilder<'a, 'b, 'w> {
    inner: &'a mut bevy_ecs::component::RequiredComponentsRegistrator<'b, 'w>,
}

impl<'a, 'b, 'w> RequiredComponentsBuilder<'a, 'b, 'w> {
    pub(crate) fn new(
        inner: &'a mut bevy_ecs::component::RequiredComponentsRegistrator<'b, 'w>,
    ) -> Self {
        Self { inner }
    }

    /// Require a component constructed with its `Default` implementation.
    pub fn register<T: ComponentType + Default, S: Storage>(&mut self) {
        self.inner
            .register_required::<Component<T, S>>(|| Component::<T, S>::with_storage(T::default()));
    }

    /// Require a component constructed by a content-authored factory.
    pub fn register_with<T: ComponentType, S: Storage>(
        &mut self,
        constructor: impl Fn() -> T + 'static,
    ) {
        self.inner.register_required::<Component<T, S>>(move || {
            Component::<T, S>::with_storage(constructor())
        });
    }
}

/// Storage strategy selected for a USF component carrier.
pub trait Storage: private::Sealed + Send + Sync + 'static {
    #[doc(hidden)]
    const KIND: StorageKind;
}

/// Storage choices understood by the USF component carrier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[doc(hidden)]
pub enum StorageKind {
    Table,
    Sparse,
}

/// Table storage, optimized for iteration.
#[derive(Debug, Clone, Copy, Default)]
pub struct TableStorage;

/// Sparse storage, optimized for frequent insertion and removal.
#[derive(Debug, Clone, Copy, Default)]
pub struct SparseStorage;

impl Storage for TableStorage {
    const KIND: StorageKind = StorageKind::Table;
}

impl Storage for SparseStorage {
    const KIND: StorageKind = StorageKind::Sparse;
}

mod private {
    pub trait Sealed {}
    impl Sealed for super::TableStorage {}
    impl Sealed for super::SparseStorage {}
}

/// A typed component stored by the ECS. `T` is ordinary Rust data and does not
/// implement any backend trait; the carrier is the ECS component.
#[repr(transparent)]
pub struct Component<T, S: Storage = TableStorage>(pub(crate) T, PhantomData<S>);

impl<T, S: Storage> Component<T, S> {
    pub fn with_storage(value: T) -> Self {
        Self(value, PhantomData)
    }
    pub fn into_inner(self) -> T {
        self.0
    }
    pub fn as_inner(&self) -> &T {
        &self.0
    }
}
impl<T> Component<T, TableStorage> {
    pub fn new(value: T) -> Self {
        Self(value, PhantomData)
    }
}

impl<T: core::fmt::Debug, S: Storage> core::fmt::Debug for Component<T, S> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.0.fmt(f)
    }
}

impl<T: ComponentType, S: Storage> bevy_ecs::component::Component for Component<T, S> {
    const STORAGE_TYPE: bevy_ecs::component::StorageType = match S::KIND {
        StorageKind::Table => bevy_ecs::component::StorageType::Table,
        StorageKind::Sparse => bevy_ecs::component::StorageType::SparseSet,
    };
    type Mutability = bevy_ecs::component::Mutable;

    fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior {
        match T::CLONE_BEHAVIOR {
            PayloadCloneBehavior::Default => bevy_ecs::component::ComponentCloneBehavior::Default,
            PayloadCloneBehavior::Ignore => bevy_ecs::component::ComponentCloneBehavior::Ignore,
            PayloadCloneBehavior::Clone => {
                bevy_ecs::component::ComponentCloneBehavior::Custom(clone_component_payload::<T, S>)
            }
        }
    }

    fn map_entities<E: bevy_ecs::entity::EntityMapper>(this: &mut Self, mapper: &mut E) {
        T::map_entities(&mut this.0, &mut EntityMapperAdapter(mapper));
    }

    fn on_add() -> Option<bevy_ecs::lifecycle::ComponentHook> {
        <AddHook as HookKind<T>>::HOOK.map(|_| invoke_component_hook::<T, AddHook> as _)
    }
    fn on_insert() -> Option<bevy_ecs::lifecycle::ComponentHook> {
        <InsertHook as HookKind<T>>::HOOK.map(|_| invoke_component_hook::<T, InsertHook> as _)
    }
    fn on_discard() -> Option<bevy_ecs::lifecycle::ComponentHook> {
        <DiscardHook as HookKind<T>>::HOOK.map(|_| invoke_component_hook::<T, DiscardHook> as _)
    }
    fn on_remove() -> Option<bevy_ecs::lifecycle::ComponentHook> {
        <RemoveHook as HookKind<T>>::HOOK.map(|_| invoke_component_hook::<T, RemoveHook> as _)
    }
    fn on_despawn() -> Option<bevy_ecs::lifecycle::ComponentHook> {
        <DespawnHook as HookKind<T>>::HOOK.map(|_| invoke_component_hook::<T, DespawnHook> as _)
    }

    fn register_required_components(
        _component_id: bevy_ecs::component::ComponentId,
        registrator: &mut bevy_ecs::component::RequiredComponentsRegistrator<'_, '_>,
    ) {
        T::register_required_components::<S>(&mut RequiredComponentsBuilder::new(registrator));
    }
}

struct AddHook;
struct InsertHook;
struct DiscardHook;
struct RemoveHook;
struct DespawnHook;

trait HookKind<T: ComponentType> {
    const HOOK: Option<ComponentHook>;
}
impl<T: ComponentType> HookKind<T> for AddHook {
    const HOOK: Option<ComponentHook> = T::ON_ADD;
}
impl<T: ComponentType> HookKind<T> for InsertHook {
    const HOOK: Option<ComponentHook> = T::ON_INSERT;
}
impl<T: ComponentType> HookKind<T> for DiscardHook {
    const HOOK: Option<ComponentHook> = T::ON_DISCARD;
}
impl<T: ComponentType> HookKind<T> for RemoveHook {
    const HOOK: Option<ComponentHook> = T::ON_REMOVE;
}
impl<T: ComponentType> HookKind<T> for DespawnHook {
    const HOOK: Option<ComponentHook> = T::ON_DESPAWN;
}

fn invoke_component_hook<T: ComponentType, K: HookKind<T>>(
    world: bevy_ecs::world::DeferredWorld<'_>,
    context: bevy_ecs::lifecycle::HookContext,
) {
    if let Some(hook) = K::HOOK {
        hook(
            crate::DeferredWorld::new(world),
            crate::ComponentHookContext::new(crate::Entity::from_backend(context.entity)),
        );
    }
}

/// Mutable component access returned by USF queries and world views.
pub struct ComponentMut<'w, T, S: Storage = TableStorage> {
    inner: bevy_ecs::change_detection::Mut<'w, Component<T, S>>,
}
impl<'w, T, S: Storage> ComponentMut<'w, T, S> {
    pub(crate) fn new(inner: bevy_ecs::change_detection::Mut<'w, Component<T, S>>) -> Self {
        Self { inner }
    }

    /// Whether this component was added since change detection last ran.
    pub fn is_added(&self) -> bool {
        self.inner.is_added()
    }

    /// Whether this component was added or mutably accessed since change detection last ran.
    pub fn is_changed(&self) -> bool {
        self.inner.is_changed()
    }

    /// Tick of the most recent insertion or mutable access.
    pub fn last_changed(&self) -> crate::ChangeTick {
        crate::ChangeTick::from_backend(self.inner.last_changed())
    }

    /// Mark this component changed without requiring a mutable dereference.
    pub fn set_changed(&mut self) {
        self.inner.set_changed();
    }
}
impl<T, S: Storage> Deref for ComponentMut<'_, T, S> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.inner.0
    }
}
impl<T, S: Storage> DerefMut for ComponentMut<'_, T, S> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.inner.0
    }
}
