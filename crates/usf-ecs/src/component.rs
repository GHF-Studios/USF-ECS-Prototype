use core::{
    marker::PhantomData,
    ops::{Deref, DerefMut},
};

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

impl<T: Send + Sync + 'static, S: Storage> bevy_ecs::component::Component for Component<T, S> {
    const STORAGE_TYPE: bevy_ecs::component::StorageType = match S::KIND {
        StorageKind::Table => bevy_ecs::component::StorageType::Table,
        StorageKind::Sparse => bevy_ecs::component::StorageType::SparseSet,
    };
    type Mutability = bevy_ecs::component::Mutable;
}

/// A resource stored by the ECS. The wrapped value itself is not a backend resource.
#[repr(transparent)]
// The backend derive installs its resource marker and lifecycle hooks on this
// carrier. A plain marker-trait implementation is insufficient for lookup.
#[derive(bevy_ecs::resource::Resource)]
pub struct Resource<T>(pub(crate) T);

impl<T> Resource<T> {
    pub fn new(value: T) -> Self {
        Self(value)
    }
    pub fn into_inner(self) -> T {
        self.0
    }
    pub fn as_inner(&self) -> &T {
        &self.0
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

/// Read access to a wrapped resource.
#[derive(bevy_ecs::system::SystemParam)]
pub struct ResourceRef<'w, T: Send + Sync + 'static> {
    pub(crate) inner: bevy_ecs::system::Res<'w, Resource<T>>,
}
impl<T: Send + Sync + 'static> Deref for ResourceRef<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.inner.as_ref().0
    }
}

/// Mutable access to a wrapped resource.
#[derive(bevy_ecs::system::SystemParam)]
pub struct ResourceMut<'w, T: Send + Sync + 'static> {
    pub(crate) inner: bevy_ecs::system::ResMut<'w, Resource<T>>,
}
impl<T: Send + Sync + 'static> Deref for ResourceMut<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.inner.as_ref().0
    }
}
impl<T: Send + Sync + 'static> DerefMut for ResourceMut<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.inner.as_mut().0
    }
}

/// Mutable resource access returned by a world view.
pub struct WorldResourceMut<'w, T> {
    inner: bevy_ecs::change_detection::Mut<'w, Resource<T>>,
}
impl<'w, T> WorldResourceMut<'w, T> {
    pub(crate) fn new(inner: bevy_ecs::change_detection::Mut<'w, Resource<T>>) -> Self {
        Self { inner }
    }
}
impl<T> Deref for WorldResourceMut<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.inner.0
    }
}
impl<T> DerefMut for WorldResourceMut<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.inner.0
    }
}
