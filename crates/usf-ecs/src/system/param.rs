use crate::{WorldMut, WorldRef};
use core::ops::{Deref, DerefMut};

/// A value accepted as a system parameter by the USF scheduling surface.
/// Implementations use the private ECS substrate's access analysis.
pub trait SystemParam: crate::__private::SystemParam {}
impl<P: crate::__private::SystemParam> SystemParam for P {}

/// A builder that initializes a system parameter's state and access contract.
pub trait SystemParamBuilder<P: SystemParam>: crate::__private::SystemParamBuilder<P> {}
impl<P: SystemParam, B: crate::__private::SystemParamBuilder<P>> SystemParamBuilder<P> for B {}

/// Uses each parameter's default state initialization when building a
/// configured system parameter.
#[derive(Debug, Clone, Copy, Default)]
pub struct ParamBuilder;

impl ParamBuilder {
    /// Builds a system parameter with its ordinary initialization behavior.
    /// This is useful as a field builder inside a derived
    /// `#[system_param(builder)]` builder.
    pub fn of<P: SystemParam>() -> impl SystemParamBuilder<P> {
        Self
    }
}

#[allow(unsafe_code)]
// SAFETY: this delegates to Bevy's default builder, which initializes the
// requested parameter through its own safe `SystemParam` contract.
unsafe impl<P: crate::__private::SystemParam> crate::__private::SystemParamBuilder<P>
    for ParamBuilder
{
    fn build(self, world: &mut bevy_ecs::world::World) -> P::State {
        crate::__private::ParamBuilder::of::<P>().build(world)
    }
}

/// A system parameter that can be fetched without mutable world access.
pub trait ReadOnlySystemParam: SystemParam + crate::__private::ReadOnlySystemParam {}
impl<P: SystemParam + crate::__private::ReadOnlySystemParam> ReadOnlySystemParam for P {}

/// Explicit opt-in to a parameter whose access is scoped independently from
/// the surrounding system's world borrow.
#[derive(bevy_ecs::system::SystemParam)]
pub struct StaticSystemParam<'w, 's, P: SystemParam + 'static> {
    inner: bevy_ecs::system::StaticSystemParam<'w, 's, P>,
}
impl<'w, 's, P: SystemParam + 'static> Deref for StaticSystemParam<'w, 's, P> {
    type Target = <P as bevy_ecs::system::SystemParam>::Item<'w, 's>;
    fn deref(&self) -> &Self::Target {
        &*self.inner
    }
}
impl<'w, 's, P: SystemParam + 'static> DerefMut for StaticSystemParam<'w, 's, P> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut *self.inner
    }
}

/// Persistent state for manually fetching a system parameter outside a
/// scheduled system. The state is tied to the world used at construction.
pub struct SystemState<P: SystemParam + 'static> {
    inner: bevy_ecs::system::SystemState<P>,
}

impl<P: SystemParam + 'static> SystemState<P> {
    pub fn new(world: &mut WorldMut<'_>) -> Self {
        Self {
            inner: bevy_ecs::system::SystemState::new(world.inner),
        }
    }

    /// Builds parameter state from an explicit USF system-parameter builder.
    pub fn from_builder<B: SystemParamBuilder<P>>(world: &mut WorldMut<'_>, builder: B) -> Self {
        Self {
            inner: crate::__private::SystemParamBuilder::build_state(builder, world.inner),
        }
    }

    pub fn get<'w, 's>(
        &'s mut self,
        world: &'w WorldRef<'_>,
    ) -> Result<P::Item<'w, 's>, SystemParamError>
    where
        P: ReadOnlySystemParam,
    {
        self.inner
            .get(world.inner)
            .map_err(SystemParamError::from_backend)
    }

    pub fn get_mut<'w, 's>(
        &'s mut self,
        world: &'w mut WorldMut<'_>,
    ) -> Result<P::Item<'w, 's>, SystemParamError> {
        self.inner
            .get_mut(world.inner)
            .map_err(SystemParamError::from_backend)
    }

    /// Apply deferred work accumulated by fetched parameters, such as
    /// commands, after the fetched parameter values have been dropped.
    pub fn apply(&mut self, world: &mut WorldMut<'_>) {
        self.inner.apply(world.inner);
    }
}

/// Validation failure while manually fetching a system parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemParamError {
    parameter: String,
    message: String,
    skipped: bool,
}

impl SystemParamError {
    fn from_backend(error: bevy_ecs::system::SystemParamValidationError) -> Self {
        Self {
            parameter: error.param.to_string(),
            message: error.message.into_owned(),
            skipped: error.skipped,
        }
    }

    pub fn parameter(&self) -> &str {
        &self.parameter
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn is_skippable(&self) -> bool {
        self.skipped
    }
}

impl core::fmt::Display for SystemParamError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(formatter, "{}: {}", self.parameter, self.message)
    }
}

impl std::error::Error for SystemParamError {}

/// A set of potentially conflicting parameters that are fetched one at a
/// time. Use this when one system genuinely needs both access patterns.
#[derive(bevy_ecs::system::SystemParam)]
pub struct ParamSet<
    'w,
    's,
    P0: SystemParam + 'static,
    P1: SystemParam + 'static = (),
    P2: SystemParam + 'static = (),
    P3: SystemParam + 'static = (),
    P4: SystemParam + 'static = (),
    P5: SystemParam + 'static = (),
    P6: SystemParam + 'static = (),
    P7: SystemParam + 'static = (),
> {
    inner: bevy_ecs::system::ParamSet<'w, 's, (P0, P1, P2, P3, P4, P5, P6, P7)>,
}

impl<
    'w,
    's,
    P0: SystemParam + 'static,
    P1: SystemParam + 'static,
    P2: SystemParam + 'static,
    P3: SystemParam + 'static,
    P4: SystemParam + 'static,
    P5: SystemParam + 'static,
    P6: SystemParam + 'static,
    P7: SystemParam + 'static,
> ParamSet<'w, 's, P0, P1, P2, P3, P4, P5, P6, P7>
{
    pub fn p0<'a>(&'a mut self) -> P0::Item<'a, 'a> {
        self.inner.p0()
    }
    pub fn p1<'a>(&'a mut self) -> P1::Item<'a, 'a> {
        self.inner.p1()
    }
    pub fn p2<'a>(&'a mut self) -> P2::Item<'a, 'a> {
        self.inner.p2()
    }
    pub fn p3<'a>(&'a mut self) -> P3::Item<'a, 'a> {
        self.inner.p3()
    }
    pub fn p4<'a>(&'a mut self) -> P4::Item<'a, 'a> {
        self.inner.p4()
    }
    pub fn p5<'a>(&'a mut self) -> P5::Item<'a, 'a> {
        self.inner.p5()
    }
    pub fn p6<'a>(&'a mut self) -> P6::Item<'a, 'a> {
        self.inner.p6()
    }
    pub fn p7<'a>(&'a mut self) -> P7::Item<'a, 'a> {
        self.inner.p7()
    }
}
