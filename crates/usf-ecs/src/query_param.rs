use crate::{MutableQueryData, QueryFilter};
use core::marker::PhantomData;

/// A query parameter that requires exactly one match. A cardinality failure
/// follows the scheduler's normal system-parameter validation behavior.
#[derive(bevy_ecs::system::SystemParam)]
pub struct Single<'w, 's, D, S: crate::Storage = crate::TableStorage, F: QueryFilter = ()>
where
    D: MutableQueryData<S>,
{
    inner: bevy_ecs::system::Single<
        'w,
        's,
        <D as crate::__private::QueryDataBackend<S>>::Backend,
        <F as QueryFilter>::Backend,
    >,
    marker: PhantomData<(D, S, F)>,
}

impl<'w, 's, D: MutableQueryData<S>, S: crate::Storage, F: QueryFilter> Single<'w, 's, D, S, F> {
    pub fn into_inner(self) -> D::MutItem<'w>
    where
        D::Backend: 'w + 's,
    {
        D::map_mut(self.inner.into_inner())
    }
}

/// A query parameter that requires at least one match and exposes mutable
/// iteration over its authored query data.
#[derive(bevy_ecs::system::SystemParam)]
pub struct Populated<'w, 's, D, S: crate::Storage = crate::TableStorage, F: QueryFilter = ()>
where
    D: MutableQueryData<S>,
{
    inner: bevy_ecs::system::Populated<
        'w,
        's,
        <D as crate::__private::QueryDataBackend<S>>::Backend,
        <F as QueryFilter>::Backend,
    >,
    marker: PhantomData<(D, S, F)>,
}

impl<'w, 's, D: MutableQueryData<S>, S: crate::Storage, F: QueryFilter> Populated<'w, 's, D, S, F> {
    pub fn iter_mut(&mut self) -> impl Iterator<Item = D::MutItem<'_>> + '_ {
        self.inner.iter_mut().map(D::map_mut)
    }

    pub fn get_mut(&mut self, entity: crate::Entity) -> Option<D::MutItem<'_>> {
        self.inner.get_mut(entity.backend()).ok().map(D::map_mut)
    }

    pub fn len(&mut self) -> usize {
        self.inner.iter_mut().count()
    }
}
