use crate::{Component, ComponentMut, ComponentType, Entity, Storage, TableStorage};
use core::marker::PhantomData;

/// A safe query predicate. Content names these USF filters; the backend filter
/// type is an implementation detail.
pub trait QueryFilter: Send + Sync + 'static {
    #[doc(hidden)]
    type Backend: bevy_ecs::query::QueryFilter;
}
impl QueryFilter for () {
    type Backend = ();
}

pub struct With<T, S: Storage = TableStorage>(PhantomData<(T, S)>);
pub struct Without<T, S: Storage = TableStorage>(PhantomData<(T, S)>);
pub struct Added<T, S: Storage = TableStorage>(PhantomData<(T, S)>);
pub struct Changed<T, S: Storage = TableStorage>(PhantomData<(T, S)>);
pub struct Or<F>(PhantomData<F>);
/// Optional component access that does not exclude entities lacking `T`.
pub struct Maybe<T>(PhantomData<T>);
/// Presence of a component on the current match without borrowing its data.
pub struct Has<T>(PhantomData<T>);

impl<T: ComponentType, S: Storage> QueryFilter for With<T, S> {
    type Backend = bevy_ecs::query::With<Component<T, S>>;
}
impl<T: ComponentType, S: Storage> QueryFilter for Without<T, S> {
    type Backend = bevy_ecs::query::Without<Component<T, S>>;
}
impl<T: ComponentType, S: Storage> QueryFilter for Added<T, S> {
    type Backend = bevy_ecs::query::Added<Component<T, S>>;
}
impl<T: ComponentType, S: Storage> QueryFilter for Changed<T, S> {
    type Backend = bevy_ecs::query::Changed<Component<T, S>>;
}
impl<A: QueryFilter, B: QueryFilter> QueryFilter for Or<(A, B)> {
    type Backend = bevy_ecs::query::Or<(A::Backend, B::Backend)>;
}
macro_rules! or_filter {
    ($($filter:ident),+) => { impl<$($filter: QueryFilter),+> QueryFilter for Or<($($filter,)+)> {
        type Backend = bevy_ecs::query::Or<($($filter::Backend,)+)>;
    } };
}
or_filter!(A, B, C);
or_filter!(A, B, C, D);
or_filter!(A, B, C, D, E);
or_filter!(A, B, C, D, E, F);
or_filter!(A, B, C, D, E, F, G);
or_filter!(A, B, C, D, E, F, G, H);
macro_rules! and_filter {
    ($($filter:ident),+) => { impl<$($filter: QueryFilter),+> QueryFilter for ($($filter,)+) { type Backend = ($($filter::Backend,)+); } };
}
and_filter!(A, B);
and_filter!(A, B, C);
and_filter!(A, B, C, D);
and_filter!(A, B, C, D, E);
and_filter!(A, B, C, D, E, F);
and_filter!(A, B, C, D, E, F, G);
and_filter!(A, B, C, D, E, F, G, H);

/// Readable query shapes. The type parameter names component data types, and
/// tuples request several component values from the same matching entity.
pub trait ReadQueryData<S: Storage>: Send + Sync + 'static {
    #[doc(hidden)]
    type Backend: bevy_ecs::query::ReadOnlyQueryData + bevy_ecs::query::IterQueryData;
    type Item<'w>;
    #[doc(hidden)]
    fn map<'w, 's>(
        item: <Self::Backend as bevy_ecs::query::QueryData>::Item<'w, 's>,
    ) -> Self::Item<'w>
    where
        Self::Backend: 'w + 's;
}

/// Mutable query shapes. Reads may be mixed into tuples with mutable entries
/// in a later API extension; each current shape is wholly read-only or mutable.
pub trait WriteQueryData<S: Storage>: Send + Sync + 'static {
    #[doc(hidden)]
    type Backend: bevy_ecs::query::IterQueryData;
    type Item<'w>;
    #[doc(hidden)]
    fn map<'w, 's>(
        item: <Self::Backend as bevy_ecs::query::QueryData>::Item<'w, 's>,
    ) -> Self::Item<'w>
    where
        Self::Backend: 'w + 's;
}

impl<T: ComponentType, S: Storage> ReadQueryData<S> for T {
    type Backend = &'static Component<T, S>;
    type Item<'w> = &'w T;
    fn map<'w, 's>(item: &'w Component<T, S>) -> &'w T
    where
        Self::Backend: 'w + 's,
    {
        item.as_inner()
    }
}
impl<T: ComponentType, S: Storage> WriteQueryData<S> for T {
    type Backend = &'static mut Component<T, S>;
    type Item<'w> = ComponentMut<'w, T, S>;
    fn map<'w, 's>(
        item: bevy_ecs::change_detection::Mut<'w, Component<T, S>>,
    ) -> ComponentMut<'w, T, S>
    where
        Self::Backend: 'w + 's,
    {
        ComponentMut::new(item)
    }
}
impl<S: Storage> ReadQueryData<S> for Entity {
    type Backend = bevy_ecs::entity::Entity;
    type Item<'w> = Entity;
    fn map<'w, 's>(item: bevy_ecs::entity::Entity) -> Entity
    where
        Self::Backend: 'w + 's,
    {
        Entity::from_backend(item)
    }
}
impl<T: ComponentType, S: Storage> ReadQueryData<S> for Maybe<T> {
    type Backend = Option<&'static Component<T, S>>;
    type Item<'w> = Option<&'w T>;
    fn map<'w, 's>(item: Option<&'w Component<T, S>>) -> Option<&'w T>
    where
        Self::Backend: 'w + 's,
    {
        item.map(Component::as_inner)
    }
}
impl<T: ComponentType, S: Storage> WriteQueryData<S> for Maybe<T> {
    type Backend = Option<&'static mut Component<T, S>>;
    type Item<'w> = Option<ComponentMut<'w, T, S>>;
    fn map<'w, 's>(
        item: Option<bevy_ecs::change_detection::Mut<'w, Component<T, S>>>,
    ) -> Option<ComponentMut<'w, T, S>>
    where
        Self::Backend: 'w + 's,
    {
        item.map(ComponentMut::new)
    }
}
impl<T: ComponentType, S: Storage> ReadQueryData<S> for Has<T> {
    type Backend = bevy_ecs::query::Has<Component<T, S>>;
    type Item<'w> = bool;
    fn map<'w, 's>(item: bool) -> bool
    where
        Self::Backend: 'w + 's,
    {
        item
    }
}

macro_rules! tuple_data {
    ($($type:ident : $item:ident),+) => {
        impl<S: Storage, $($type: ComponentType),+> ReadQueryData<S> for ($($type,)+) {
            type Backend = ($(&'static Component<$type, S>,)+);
            type Item<'w> = ($(&'w $type,)+);
            fn map<'w, 's>(item: <Self::Backend as bevy_ecs::query::QueryData>::Item<'w, 's>) -> Self::Item<'w> where Self::Backend: 'w + 's {
                let ($($item,)+) = item;
                ($($item.as_inner(),)+)
            }
        }
        impl<S: Storage, $($type: ComponentType),+> WriteQueryData<S> for ($($type,)+) {
            type Backend = ($(&'static mut Component<$type, S>,)+);
            type Item<'w> = ($(ComponentMut<'w, $type, S>,)+);
            fn map<'w, 's>(item: <Self::Backend as bevy_ecs::query::QueryData>::Item<'w, 's>) -> Self::Item<'w> where Self::Backend: 'w + 's {
                let ($($item,)+) = item;
                ($(ComponentMut::new($item),)+)
            }
        }
    };
}
tuple_data!(A: a, B: b);
tuple_data!(A: a, B: b, C: c);
tuple_data!(A: a, B: b, C: c, D: d);
tuple_data!(A: a, B: b, C: c, D: d, E: e);
tuple_data!(A: a, B: b, C: c, D: d, E: e, F: f);
tuple_data!(A: a, B: b, C: c, D: d, E: e, F: f, G: g);
tuple_data!(A: a, B: b, C: c, D: d, E: e, F: f, G: g, H: h);

/// Read-only query over one component type or a tuple of types.
#[derive(bevy_ecs::system::SystemParam)]
pub struct Query<'w, 's, D, S: Storage = TableStorage, F: QueryFilter = ()>
where
    D: ReadQueryData<S>,
{
    inner: bevy_ecs::system::Query<
        'w,
        's,
        <D as ReadQueryData<S>>::Backend,
        <F as QueryFilter>::Backend,
    >,
}
impl<'w, 's, D: ReadQueryData<S>, S: Storage, F: QueryFilter> Query<'w, 's, D, S, F> {
    pub fn iter(&self) -> impl Iterator<Item = D::Item<'_>> + '_ {
        self.inner.iter().map(D::map)
    }
    pub fn get(&self, entity: Entity) -> Option<D::Item<'_>> {
        self.inner.get(entity.backend()).ok().map(D::map)
    }
    pub fn contains(&self, entity: Entity) -> bool {
        self.inner.contains(entity.backend())
    }
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
    pub fn len(&self) -> usize {
        self.inner.iter().count()
    }
    pub fn single(&self) -> Result<D::Item<'_>, QueryCardinalityError> {
        self.inner
            .single()
            .map(D::map)
            .map_err(|error| match error {
                bevy_ecs::query::QuerySingleError::NoEntities(_) => QueryCardinalityError::Empty,
                bevy_ecs::query::QuerySingleError::MultipleEntities(_) => {
                    QueryCardinalityError::Multiple
                }
            })
    }
    pub fn iter_many<'a>(
        &'a self,
        entities: &'a [Entity],
    ) -> impl Iterator<Item = D::Item<'a>> + 'a {
        self.inner
            .iter_many(entities.iter().copied().map(Entity::backend))
            .filter_map(Result::ok)
            .map(D::map)
    }
}

/// Mutable query over one component type or a tuple of types.
#[derive(bevy_ecs::system::SystemParam)]
pub struct QueryMut<'w, 's, D, S: Storage = TableStorage, F: QueryFilter = ()>
where
    D: WriteQueryData<S>,
{
    inner: bevy_ecs::system::Query<
        'w,
        's,
        <D as WriteQueryData<S>>::Backend,
        <F as QueryFilter>::Backend,
    >,
}
impl<'w, 's, D: WriteQueryData<S>, S: Storage, F: QueryFilter> QueryMut<'w, 's, D, S, F> {
    pub fn iter_mut(&mut self) -> impl Iterator<Item = D::Item<'_>> + '_ {
        self.inner.iter_mut().map(D::map)
    }
    pub fn get_mut(&mut self, entity: Entity) -> Option<D::Item<'_>> {
        self.inner.get_mut(entity.backend()).ok().map(D::map)
    }
    pub fn contains(&self, entity: Entity) -> bool {
        self.inner.contains(entity.backend())
    }
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
    pub fn len(&mut self) -> usize {
        self.inner.iter_mut().count()
    }
    pub fn single_mut(&mut self) -> Result<D::Item<'_>, QueryCardinalityError> {
        self.inner
            .single_mut()
            .map(D::map)
            .map_err(|error| match error {
                bevy_ecs::query::QuerySingleError::NoEntities(_) => QueryCardinalityError::Empty,
                bevy_ecs::query::QuerySingleError::MultipleEntities(_) => {
                    QueryCardinalityError::Multiple
                }
            })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueryCardinalityError {
    Empty,
    Multiple,
}
