//! Common schedule conditions expressed through USF system parameters.

use usf_ecs::{ComponentType, Local, Query, Res, With};

/// Returns true only on the first evaluation of this condition.
pub fn run_once(mut has_run: Local<bool>) -> bool {
    if *has_run {
        false
    } else {
        *has_run = true;
        true
    }
}

/// Runs while the specified resource exists.
pub fn resource_exists<T: Send + Sync + 'static>(resource: Option<Res<T>>) -> bool {
    resource.is_some()
}

/// Runs when the specified resource was added or changed since the previous
/// change-detection tick.
pub fn resource_changed<T: Send + Sync + 'static>(resource: Option<Res<T>>) -> bool {
    resource.is_some_and(|resource| resource.is_changed())
}

/// Runs when the specified resource was added during the current change-
/// detection interval.
pub fn resource_added<T: Send + Sync + 'static>(resource: Option<Res<T>>) -> bool {
    resource.is_some_and(|resource| resource.is_added())
}

/// Runs while at least one entity has the specified component.
pub fn any_with_component<T: ComponentType>(query: Query<(), With<T>>) -> bool {
    !query.is_empty()
}
