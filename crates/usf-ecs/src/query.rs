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
/// Query-data shape that matches entities with any listed component and
/// returns an `Option` for each value.
pub struct AnyOf<D>(PhantomData<D>);
/// Presence of a component on the current match without borrowing its data.
pub struct Has<T>(PhantomData<T>);
/// Read-only access marker for composing mixed read/write query tuples, such
/// as `QueryMut<(Write<Position>, Read<Velocity>)>`.
pub struct Read<T>(PhantomData<T>);
/// Mutable access marker for composing mixed read/write query tuples.
pub struct Write<T>(PhantomData<T>);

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

/// Readable query shapes. Raw component types request read access for `Query`;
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

/// Mutable query shapes. `Read<T>` and `Write<T>` make mixed access explicit in
/// one entity query; a raw component type continues to mean mutable access in
/// `QueryMut`.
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
impl<T: ComponentType, S: Storage> ReadQueryData<S> for Read<T> {
    type Backend = &'static Component<T, S>;
    type Item<'w> = &'w T;
    fn map<'w, 's>(item: &'w Component<T, S>) -> &'w T
    where
        Self::Backend: 'w + 's,
    {
        item.as_inner()
    }
}
impl<T: ComponentType, S: Storage> WriteQueryData<S> for Read<T> {
    type Backend = &'static Component<T, S>;
    type Item<'w> = &'w T;
    fn map<'w, 's>(item: &'w Component<T, S>) -> &'w T
    where
        Self::Backend: 'w + 's,
    {
        item.as_inner()
    }
}
impl<T: ComponentType, S: Storage> ReadQueryData<S> for Write<T> {
    type Backend = &'static Component<T, S>;
    type Item<'w> = &'w T;
    fn map<'w, 's>(item: &'w Component<T, S>) -> &'w T
    where
        Self::Backend: 'w + 's,
    {
        item.as_inner()
    }
}
impl<T: ComponentType, S: Storage> WriteQueryData<S> for Write<T> {
    type Backend = &'static mut Component<T, S>;
    type Item<'w> = ComponentMut<'w, T, S>;
    fn map<'w, 's>(item: bevy_ecs::change_detection::Mut<'w, Component<T, S>>) -> Self::Item<'w>
    where
        Self::Backend: 'w + 's,
    {
        ComponentMut::new(item)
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
        impl<S: Storage, $($type: ReadQueryData<S>),+> ReadQueryData<S> for ($($type,)+) {
            type Backend = ($($type::Backend,)+);
            type Item<'w> = ($($type::Item<'w>,)+);
            fn map<'w, 's>(item: <Self::Backend as bevy_ecs::query::QueryData>::Item<'w, 's>) -> Self::Item<'w> where Self::Backend: 'w + 's {
                let ($($item,)+) = item;
                ($($type::map($item),)+)
            }
        }
        impl<S: Storage, $($type: WriteQueryData<S>),+> WriteQueryData<S> for ($($type,)+) {
            type Backend = ($($type::Backend,)+);
            type Item<'w> = ($($type::Item<'w>,)+);
            fn map<'w, 's>(item: <Self::Backend as bevy_ecs::query::QueryData>::Item<'w, 's>) -> Self::Item<'w> where Self::Backend: 'w + 's {
                let ($($item,)+) = item;
                ($($type::map($item),)+)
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

macro_rules! any_of_data {
    ($($type:ident : $item:ident),+) => {
        impl<S: Storage, $($type: ReadQueryData<S>),+> ReadQueryData<S> for AnyOf<($($type,)+)> {
            type Backend = bevy_ecs::query::AnyOf<($($type::Backend,)+)>;
            type Item<'w> = ($(Option<$type::Item<'w>>,)+);
            fn map<'w, 's>(item: <Self::Backend as bevy_ecs::query::QueryData>::Item<'w, 's>) -> Self::Item<'w>
            where Self::Backend: 'w + 's {
                let ($($item,)+) = item;
                ($($item.map($type::map),)+)
            }
        }
        impl<S: Storage, $($type: WriteQueryData<S>),+> WriteQueryData<S> for AnyOf<($($type,)+)> {
            type Backend = bevy_ecs::query::AnyOf<($($type::Backend,)+)>;
            type Item<'w> = ($(Option<$type::Item<'w>>,)+);
            fn map<'w, 's>(item: <Self::Backend as bevy_ecs::query::QueryData>::Item<'w, 's>) -> Self::Item<'w>
            where Self::Backend: 'w + 's {
                let ($($item,)+) = item;
                ($($item.map($type::map),)+)
            }
        }
    };
}
any_of_data!(A: a);
any_of_data!(A: a, B: b);
any_of_data!(A: a, B: b, C: c);
any_of_data!(A: a, B: b, C: c, D: d);
any_of_data!(A: a, B: b, C: c, D: d, E: e);
any_of_data!(A: a, B: b, C: c, D: d, E: e, F: f);
any_of_data!(A: a, B: b, C: c, D: d, E: e, F: f, G: g);
any_of_data!(A: a, B: b, C: c, D: d, E: e, F: f, G: g, H: h);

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
    /// Iterate over every unique combination of `K` matching entities.
    /// Combinations are not returned in a stable order. `K` must be greater
    /// than zero; zero-sized combinations are rejected by the ECS backend.
    pub fn iter_combinations<const K: usize>(&self) -> impl Iterator<Item = [D::Item<'_>; K]> + '_ {
        self.inner
            .iter_combinations::<K>()
            .map(|items| items.map(D::map))
    }
    /// Visit read-only query results in parallel. Work distribution and
    /// iteration order are unspecified; the operation remains sequential when
    /// the ECS crate is built without its multithreaded feature.
    pub fn par_for_each(&self, func: impl Fn(D::Item<'_>) + Send + Sync) {
        self.inner.par_iter().for_each(|item| func(D::map(item)));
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
    /// Iterate over every unique mutable combination of `K` matching
    /// entities. Combinations are not returned in a stable order. `K` must be
    /// greater than zero; zero-sized combinations are rejected by the ECS
    /// backend.
    pub fn iter_combinations_mut<const K: usize>(
        &mut self,
    ) -> QueryCombinationsMut<'_, 's, D, S, F, K> {
        QueryCombinationsMut {
            inner: self.inner.iter_combinations_mut::<K>(),
            marker: PhantomData,
        }
    }
    /// Visit mutable query results in parallel. Work distribution and
    /// iteration order are unspecified; the operation remains sequential when
    /// the ECS crate is built without its multithreaded feature.
    pub fn par_for_each_mut(&mut self, func: impl Fn(D::Item<'_>) + Send + Sync) {
        self.inner
            .par_iter_mut()
            .for_each(|item| func(D::map(item)));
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

/// Mutable unique-combination cursor. `fetch_next` borrows the cursor so the
/// yielded mutable component references cannot outlive or alias the fetch.
pub struct QueryCombinationsMut<'q, 's, D, S: Storage, F: QueryFilter, const K: usize>
where
    D: WriteQueryData<S>,
{
    inner: bevy_ecs::query::QueryCombinationIter<
        'q,
        's,
        <D as WriteQueryData<S>>::Backend,
        <F as QueryFilter>::Backend,
        K,
    >,
    marker: PhantomData<(D, S, F)>,
}
impl<D, S: Storage, F: QueryFilter, const K: usize> QueryCombinationsMut<'_, '_, D, S, F, K>
where
    D: WriteQueryData<S>,
{
    pub fn fetch_next(&mut self) -> Option<[D::Item<'_>; K]> {
        self.inner.fetch_next().map(|items| items.map(D::map))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueryCardinalityError {
    Empty,
    Multiple,
}
