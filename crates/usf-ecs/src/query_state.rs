use crate::{Entity, QueryFilter, WorldMut, WriteQueryData};
use core::marker::PhantomData;

/// A persistent query shape for manual world access outside a scheduled
/// system. The state should be created against the world it will query.
pub struct QueryState<D, S: crate::Storage = crate::TableStorage, F: QueryFilter = ()>
where
    D: WriteQueryData<S>,
{
    inner: bevy_ecs::query::QueryState<D::Backend, F::Backend>,
    marker: PhantomData<(D, S, F)>,
}

impl<D: WriteQueryData<S>, S: crate::Storage, F: QueryFilter> QueryState<D, S, F> {
    pub fn new(world: &mut WorldMut<'_>) -> Self {
        Self {
            inner: world.inner.query_filtered::<D::Backend, F::Backend>(),
            marker: PhantomData,
        }
    }

    pub fn iter_mut<'w, 's>(
        &'s mut self,
        world: &'w mut WorldMut<'_>,
    ) -> impl Iterator<Item = D::Item<'w>> + 's
    where
        'w: 's,
    {
        self.inner.iter_mut(world.inner).map(D::map)
    }

    pub fn get_mut<'w, 's>(
        &'s mut self,
        world: &'w mut WorldMut<'_>,
        entity: Entity,
    ) -> Option<D::Item<'w>>
    where
        'w: 's,
    {
        self.inner
            .get_mut(world.inner, entity.backend())
            .ok()
            .map(D::map)
    }

    pub fn contains(&mut self, world: &mut WorldMut<'_>, entity: Entity) -> bool {
        self.inner.get_mut(world.inner, entity.backend()).is_ok()
    }

    pub fn is_empty(&mut self, world: &mut WorldMut<'_>) -> bool {
        self.inner.iter_mut(world.inner).next().is_none()
    }

    pub fn len(&mut self, world: &mut WorldMut<'_>) -> usize {
        self.inner.iter_mut(world.inner).count()
    }
}
