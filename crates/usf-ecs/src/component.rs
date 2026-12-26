use bevy_ecs::change_detection::{DetectChanges as _, DetectChangesMut as _};
use core::{
    marker::PhantomData,
    ops::{Deref, DerefMut},
};

/// A Rust data type that can be stored as a USF component.
pub trait ComponentType: Send + Sync + 'static {}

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
