//! Common schedule conditions expressed through USF system parameters.

use usf_ecs::{
    ComponentType, Local, MessageReader, Query, QueryFilter, RemovedComponents, Res, With,
};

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

/// Runs when the specified resource was added during the current
/// change-detection interval.
pub fn resource_added<T: Send + Sync + 'static>(resource: Option<Res<T>>) -> bool {
    resource.is_some_and(|resource| resource.is_added())
}

/// Generates a condition that is true when the resource equals the captured
/// value. This condition requires the resource to exist.
pub fn resource_equals<T: Send + Sync + PartialEq + 'static>(
    value: T,
) -> impl FnMut(Res<T>) -> bool {
    move |resource| *resource == value
}

/// Generates a condition that is true when the resource exists and equals
/// the captured value.
pub fn resource_exists_and_equals<T: Send + Sync + PartialEq + 'static>(
    value: T,
) -> impl FnMut(Option<Res<T>>) -> bool {
    move |resource| resource.is_some_and(|resource| *resource == value)
}

/// Generates a condition that is true when the resource exists and satisfies
/// the predicate.
pub fn resource_exists_and<T: Send + Sync + 'static>(
    condition: impl Fn(&T) -> bool,
) -> impl FnMut(Option<Res<T>>) -> bool {
    move |resource| resource.is_some_and(|resource| condition(&resource))
}

/// Runs when the specified resource was added or changed since the previous
/// change-detection tick. The condition is skipped if the resource is absent.
pub fn resource_changed<T: Send + Sync + 'static>(resource: Res<T>) -> bool {
    resource.is_changed()
}

/// Runs when the specified resource exists and was added or changed since the
/// previous change-detection tick.
pub fn resource_exists_and_changed<T: Send + Sync + 'static>(resource: Option<Res<T>>) -> bool {
    resource.is_some_and(|resource| resource.is_changed())
}

/// Runs when the specified resource was changed, added, or removed since the
/// previous condition evaluation.
pub fn resource_changed_or_removed<T: Send + Sync + 'static>(
    resource: Option<Res<T>>,
    mut existed: Local<bool>,
) -> bool {
    match resource {
        Some(resource) => {
            *existed = true;
            resource.is_changed()
        }
        None if *existed => {
            *existed = false;
            true
        }
        None => false,
    }
}

/// Runs when the specified resource has been removed since the previous
/// condition evaluation.
pub fn resource_removed<T: Send + Sync + 'static>(
    resource: Option<Res<T>>,
    mut existed: Local<bool>,
) -> bool {
    match resource {
        Some(_) => {
            *existed = true;
            false
        }
        None if *existed => {
            *existed = false;
            true
        }
        None => false,
    }
}

/// Runs when the message reader has unread messages of the specified type.
pub fn on_message<T: Send + Sync + 'static>(mut messages: MessageReader<T>) -> bool {
    messages.read().count() > 0
}

/// Runs when one or more components of the specified type were removed since
/// this condition last ran.
pub fn any_component_removed<T: ComponentType>(mut removed: RemovedComponents<T>) -> bool {
    removed.read().count() > 0
}

/// Runs while at least one entity has the specified component.
pub fn any_with_component<T: ComponentType>(query: Query<(), With<T>>) -> bool {
    !query.is_empty()
}

/// Runs when at least one entity matches the supplied query filter.
pub fn any_match_filter<F: QueryFilter>(query: Query<(), F>) -> bool {
    !query.is_empty()
}
