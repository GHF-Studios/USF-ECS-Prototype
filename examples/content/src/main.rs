use usf_app::prelude::*;

#[derive(Component)]
struct Position(f64);

#[derive(Component)]
struct Velocity(f64);

#[derive(Component, Default)]
struct RequiredMarker;

#[derive(Component)]
#[require(RequiredMarker)]
struct RequiresMarker;

#[derive(Default)]
struct TotalImpact(f64);

struct Impact(f64);

struct TargetedImpact(f64);

struct TaggedNotice(f64);

#[derive(Default)]
struct RuntimeHookLog(usize);

#[derive(Component)]
#[component(runtime_hooks)]
struct RuntimeHookProbe;

#[derive(Default)]
struct ObserverEnabled(bool);

#[derive(Debug, Default)]
struct LifecycleLog {
    added: usize,
    inserted: usize,
    discarded: usize,
    removed: usize,
    despawned: usize,
    bundle_added: usize,
}

#[derive(Component, Clone)]
#[component(clone_behavior = "clone")]
#[relationship(relationship_target = Children)]
struct ChildOf(#[entities] Entity);

#[derive(Component, Clone)]
#[component(clone_behavior = "clone")]
#[relationship_target(relationship = ChildOf, linked_spawn)]
struct Children(RelationshipSources);

#[derive(Bundle)]
struct Body {
    position: Position,
    velocity: Velocity,
}

#[derive(Default)]
struct Tick(u32);

struct OptionalReport;

#[derive(Default)]
struct PendingReport(bool);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, ScheduleLabel)]
struct Inspection;

#[derive(AppLabel)]
struct RenderApp;

impl FromWorld for PendingReport {
    fn from_world(_: &mut WorldMut<'_>) -> Self {
        Self::default()
    }
}

impl SystemBuffer for PendingReport {
    fn queue(&mut self, _: &mut DeferredWorld<'_>) {
        if self.0 {
            println!("custom deferred buffer applied");
            self.0 = false;
        }
    }
}

#[derive(FromWorld)]
struct PositionThreshold {
    minimum: f64,
}

impl FromWorld for PositionThreshold {
    fn from_world(world: &mut WorldMut<'_>) -> Self {
        Self {
            minimum: world
                .get_resource::<Tick>()
                .map_or(0.0, |tick| tick.0 as f64),
        }
    }
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct MotionSet;

fn spawn_bodies(mut commands: Commands) {
    commands.spawn(Body {
        position: Position(-2.0),
        velocity: Velocity(0.5),
    });
    commands.spawn(Body {
        position: Position(2.0),
        velocity: Velocity(-0.5),
    });
}

fn advance(mut bodies: Query<(&'static mut Position, &'static Velocity)>, mut tick: ResMut<Tick>) {
    bodies
        .par_iter_mut()
        .batching_strategy(BatchingStrategy::fixed(1))
        .for_each(|(mut position, velocity)| {
            position.0 += velocity.0;
        });
    tick.0 += 1;
}

fn observe_impact(
    impact: On<Impact>,
    mut total: ResMut<TotalImpact>,
    mut positions: Query<&'static mut Position>,
) {
    total.0 += impact.as_inner().0;
    for mut position in positions.iter_mut() {
        position.0 += impact.as_inner().0;
    }
}

fn observe_targeted_impact(
    impact: OnEntity<TargetedImpact>,
    mut positions: Query<&'static mut Position>,
) {
    if let Ok(mut position) = positions.get_mut(impact.target()) {
        position.0 += impact.as_inner().0;
    }
}

fn observe_tagged_notice(
    notice: OnEntityComponents<TaggedNotice, (Position, Velocity)>,
    mut total: ResMut<TotalImpact>,
) {
    let _target = notice.event().target();
    total.0 += notice.event().as_inner().0;
}

fn record_runtime_add(mut world: DeferredWorld<'_>, _: ComponentHookContext) {
    if let Some(mut log) = world.get_resource_mut::<RuntimeHookLog>() {
        log.0 += 1;
    }
}

fn observe_position_added(
    added: OnComponentLifecycle<ComponentAdded<Position>>,
    mut log: ResMut<LifecycleLog>,
) {
    let _entity = added.entity();
    log.added += 1;
}

fn observe_position_inserted(
    _: OnComponentLifecycle<ComponentInserted<Position>>,
    mut log: ResMut<LifecycleLog>,
) {
    log.inserted += 1;
}

fn observe_position_discarded(
    _: OnComponentLifecycle<ComponentDiscarded<Position>>,
    mut log: ResMut<LifecycleLog>,
) {
    log.discarded += 1;
}

fn observe_position_removed(
    _: OnComponentLifecycle<ComponentRemoved<Position>>,
    mut log: ResMut<LifecycleLog>,
) {
    log.removed += 1;
}

fn observe_position_despawned(
    _: OnComponentLifecycle<ComponentDespawned<Position>>,
    mut log: ResMut<LifecycleLog>,
) {
    log.despawned += 1;
}

fn observe_motion_bundle_added(
    _: OnComponentLifecycle<ComponentsAdded<(Position, Velocity)>>,
    mut log: ResMut<LifecycleLog>,
) {
    log.bundle_added += 1;
}

fn accept_impacts(enabled: Res<ObserverEnabled>) -> bool {
    enabled.0
}

fn report(
    mut bodies: Query<(&'static Position, &'static Velocity)>,
    tick: Res<Tick>,
    optional_report: Option<Res<OptionalReport>>,
    run: SystemChangeTick,
    _name: SystemName,
) {
    let positions = {
        let lens = bodies.transmute_lens::<&'static Position>();
        collect_positions(&lens)
    };
    println!(
        "at {:?} (previous {:?}): tick {} positions {positions:?}",
        run.this_run(),
        run.last_run(),
        tick.0,
    );
    if optional_report.is_some() {
        println!("optional report is enabled");
    }
}

fn collect_positions(lens: &QueryLens<&'static Position>) -> Vec<f64> {
    lens.query_inner()
        .iter_sorted_by(|left, right| left.0.total_cmp(&right.0))
        .map(|position| position.0)
        .collect()
}

// `If` preserves Bevy's skipped-system behavior using only USF imports.
fn report_when_configured(report: If<Res<OptionalReport>>) {
    let _ = report;
    println!("optional report is enabled");
}

fn request_report(mut pending: Deferred<PendingReport>) {
    pending.0 = true;
}

fn report_world_entity_count(world: &mut WorldMut<'_>) {
    println!("exclusive world entity count: {}", world.entity_count());
}

#[derive(SystemInput, FromInput)]
#[from_input(In<usize>)]
struct TypedPositionThreshold(f64);

impl FromInput<In<usize>> for TypedPositionThreshold {
    fn from_inner<'i>(
        minimum: <In<usize> as SystemInput>::Inner<'i>,
    ) -> <TypedPositionThreshold as SystemInput>::Inner<'i> {
        minimum as f64
    }
}

fn count_at_least(
    TypedPositionThreshold(minimum): TypedPositionThreshold,
    positions: Query<&'static Position>,
) -> usize {
    positions
        .iter()
        .filter(|position| position.0 >= minimum)
        .count()
}

fn count_above_world_threshold(
    InMut(threshold): InMut<PositionThreshold>,
    positions: Query<&'static Position>,
) -> usize {
    positions
        .iter()
        .filter(|position| position.0 >= threshold.minimum)
        .count()
}

fn demonstrate_relationship_lifecycle_and_observers() {
    let mut app = App::new();
    app.init_resource::<TotalImpact>()
        .init_resource::<ObserverEnabled>()
        .init_resource::<LifecycleLog>();
    app.add_component_lifecycle_observer_with_condition(ComponentLifecycleObserverSystemExt::<
        ComponentAdded<Position>,
        _,
    >::run_if_lifecycle(
        observe_position_added, accept_impacts
    ));
    app.add_component_inserted_observer(observe_position_inserted)
        .add_component_discarded_observer(observe_position_discarded)
        .add_component_removed_observer(observe_position_removed)
        .add_component_despawned_observer(observe_position_despawned)
        .add_components_added_observer::<(Position, Velocity), _, _>(observe_motion_bundle_added)
        .add_observer_system(observe_impact.run_if(accept_impacts))
        .add_entity_observer_system(observe_targeted_impact.run_if(accept_impacts))
        .add_entity_component_observer_system(observe_tagged_notice);
    let impact_target = app.world_mut().spawn(Position(0.0)).id();
    app.world_mut()
        .get_resource_mut::<ObserverEnabled>()
        .expect("observer condition is initialized")
        .0 = true;
    let lifecycle_target = app.world_mut().spawn(Position(0.5)).id();
    app.world_mut().insert(lifecycle_target, Position(1.0));
    app.world_mut()
        .remove::<Position, TableStorage>(lifecycle_target);
    let despawned_target = app.world_mut().spawn(Position(2.0)).id();
    app.world_mut().despawn(despawned_target);
    app.world_mut().spawn((Position(3.0), Velocity(4.0)));
    app.world_mut()
        .get_resource_mut::<ObserverEnabled>()
        .expect("observer condition is initialized")
        .0 = false;
    println!(
        "component lifecycle observers: {:#?}",
        app.world()
            .get_resource::<LifecycleLog>()
            .expect("lifecycle log is initialized"),
    );
    // Both handlers are skipped until their read-only world condition is true.
    app.world_mut().trigger(Impact(0.25));
    app.world_mut()
        .trigger_for(impact_target, TargetedImpact(0.5));
    app.world_mut()
        .trigger_for_components::<TaggedNotice, (Position, Velocity)>(
            impact_target,
            TaggedNotice(0.125),
        );
    app.world_mut()
        .get_resource_mut::<ObserverEnabled>()
        .expect("observer condition is initialized")
        .0 = true;
    app.world_mut().trigger(Impact(0.25));
    app.world_mut()
        .trigger_for(impact_target, TargetedImpact(0.5));
    app.world_mut()
        .trigger_for_components::<TaggedNotice, (Position, Velocity)>(
            impact_target,
            TaggedNotice(0.125),
        );
    println!(
        "observer results: global total={}, targeted position={}",
        app.world()
            .get_resource::<TotalImpact>()
            .expect("observer resource is initialized")
            .0,
        app.world()
            .get::<Position, TableStorage>(impact_target)
            .expect("observer target remains alive")
            .0,
    );
    let mut hook_world = app.world_mut();
    hook_world.insert_resource(RuntimeHookLog::default());
    hook_world
        .register_component_hook::<RuntimeHookProbe, TableStorage>(
            usf_ecs::ComponentHookKind::Add,
            record_runtime_add,
        )
        .expect("runtime hook opt-in is declared by the component");
    hook_world.spawn(RuntimeHookProbe);
    println!(
        "runtime component hook: registered={}, add callbacks={}",
        hook_world
            .as_ref()
            .component_hooks::<RuntimeHookProbe, TableStorage>()
            .component_registered,
        hook_world
            .as_ref()
            .component_hooks::<RuntimeHookProbe, TableStorage>()
            .on_add
            .runtime_registered,
    );
    println!(
        "runtime component hook calls: {}",
        hook_world
            .get_resource::<RuntimeHookLog>()
            .expect("hook log is present")
            .0
    );
    let first_target = app.world_mut().spawn_empty().id();
    let second_target = app.world_mut().spawn_empty().id();
    let source = app.world_mut().spawn_empty().id();

    app.world_mut().insert(source, ChildOf(first_target));
    app.world_mut().flush();
    println!(
        "relationship after insert: {:?}",
        app.world()
            .related::<ChildOf>(first_target)
            .collect::<Vec<_>>()
    );

    // Replacement runs discard on the old relationship and insert on the new.
    app.world_mut().insert(source, ChildOf(second_target));
    app.world_mut().flush();
    println!(
        "relationship after replacement: old={:?}, new={:?}",
        app.world()
            .related::<ChildOf>(first_target)
            .collect::<Vec<_>>(),
        app.world()
            .related::<ChildOf>(second_target)
            .collect::<Vec<_>>()
    );

    app.world_mut().remove::<ChildOf, TableStorage>(source);
    app.world_mut().flush();
    println!(
        "target after source removal: {:?}",
        app.world()
            .related::<ChildOf>(second_target)
            .collect::<Vec<_>>()
    );

    // A linked target owns source lifetime when the target entity is despawned.
    let linked_target = app.world_mut().spawn_empty().id();
    let linked_source = app.world_mut().spawn_empty().id();
    app.world_mut()
        .insert(linked_source, ChildOf(linked_target));
    app.world_mut().flush();
    app.world_mut().despawn(linked_target);
    app.world_mut().flush();
    println!(
        "linked source exists after target despawn: {}",
        app.world().contains_entity(linked_source)
    );

    let linked_root = app.world_mut().spawn_empty().id();
    let linked_child = app.world_mut().spawn_empty().id();
    app.world_mut()
        .add_related::<ChildOf>(linked_root, &[linked_child]);
    let cloned_root = app
        .world_mut()
        .clone_linked_entity(linked_root)
        .expect("linked root exists");
    let cloned_children: Vec<_> = app.world().related::<ChildOf>(cloned_root).collect();
    println!(
        "linked clone: root distinct={}, cloned children={}",
        cloned_root != linked_root,
        cloned_children.len()
    );

    let group_map = app
        .world_mut()
        .clone_entities([linked_root, linked_child])
        .expect("both selected entities are alive");
    let group_root = group_map.get(linked_root).expect("root was mapped");
    let group_child = group_map.get(linked_child).expect("child was mapped");
    println!(
        "selected relationship group clone: internal edge remapped={}, original edge retained={}",
        app.world()
            .related::<ChildOf>(group_root)
            .collect::<Vec<_>>()
            == vec![group_child],
        app.world()
            .related::<ChildOf>(linked_root)
            .collect::<Vec<_>>()
            == vec![linked_child],
    );
}

fn demonstrate_entity_component_access(app: &mut App) {
    let mut world = app.world_mut();
    let mut entity = world.spawn((Position(1.0), Velocity(2.0)));
    let (position, velocity) = entity
        .get_components::<(&'static Position, &'static Velocity)>()
        .expect("new entity has both components");
    println!(
        "entity grouped read: position={}, velocity={}",
        position.0, velocity.0
    );

    let (mut position, mut velocity) = entity
        .get_components_mut::<(&'static mut Position, &'static mut Velocity)>()
        .expect("distinct components permit grouped mutable access");
    position.0 += velocity.0;
    velocity.0 = 0.0;
    let updated = (Position(position.0), Velocity(velocity.0));
    drop((position, velocity));

    entity.insert(updated);
    entity.remove::<Body>();
    println!(
        "entity bundle removed: position={}, velocity={}",
        entity.contains::<Position, TableStorage>(),
        entity.contains::<Velocity, TableStorage>()
    );

    let cleanup = world.spawn((Position(-1.0), Velocity(0.0))).id();
    world.despawn_all_where::<&'static Position, With<Position>>(|position| position.0 < 0.0);
    println!(
        "predicate-matched entity remains: {}",
        world.contains_entity(cleanup)
    );

    let mut required = world.spawn(RequiresMarker);
    println!(
        "required component initially present: {}",
        required.contains::<RequiredMarker, TableStorage>()
    );
    required.remove_with_requires::<RequiresMarker>();
    println!(
        "required component after removal: {}",
        required.contains::<RequiredMarker, TableStorage>()
    );
}

fn initialize_tick(app: &mut App) {
    app.init_resource::<Tick>();
}

plugin_group! {
    struct ExamplePlugins {
        :TaskPoolPlugin,
    }
}

fn main() {
    demonstrate_relationship_lifecycle_and_observers();
    let mut app = App::new();
    demonstrate_entity_component_access(&mut app);
    app.insert_sub_app(RenderApp, SubApp::new())
        .insert_sub_app("tools", SubApp::new());
    println!(
        "typed render sub-app registered: {}",
        app.sub_app_world(RenderApp).is_some()
    );
    app.sub_app_mut(RenderApp)
        .expect("the render sub-app was just inserted")
        .set_update_schedule(Update)
        .init_resource::<Tick>()
        .add_systems(Update, report)
        .run_schedule(Update);
    let mut inspection = Schedule::new(Inspection);
    inspection
        .set_build_settings(usf_ecs::ScheduleBuildSettings::default())
        .add_systems(report);
    app.add_plugins((ExamplePlugins, initialize_tick))
        .add_schedule(inspection)
        .init_resource::<Stepping>()
        .add_systems(Startup, spawn_bodies)
        .add_systems(FixedUpdate, advance.in_set(MotionSet))
        .add_systems(Update, report)
        .add_systems(Update, report_when_configured)
        .add_systems(Update, request_report)
        .add_systems(Last, exclusive_system(report_world_entity_count));
    app.world_mut()
        .resource_mut::<Stepping>()
        .add_schedule(FixedUpdate)
        .always_run(FixedUpdate, report);

    let parent = app.world_mut().spawn_empty().id();
    let child = app.world_mut().spawn_empty().id();
    app.world_mut().add_related::<ChildOf>(parent, &[child]);
    let world = app.world();
    println!(
        "authored relationship sources: {:?}",
        world.related::<ChildOf>(parent).collect::<Vec<_>>()
    );

    // Direct schedule calls are useful for a deterministic content example.
    // A real host normally calls app.update(), which runs the main schedule
    // and its fixed-step accumulator.
    app.run_schedule(Startup);
    for _ in 0..4 {
        app.run_schedule(FixedUpdate);
        app.run_schedule(Update);
    }
    app.run_schedule(Inspection);

    let mut positions = app.world_mut().query::<&Position>();
    println!(
        "manual query positions: {:?}",
        positions
            .iter(&app.world())
            .map(|position| position.0)
            .collect::<Vec<_>>()
    );

    let mut positions = app.world_mut().query::<&mut Position>();
    positions
        .par_iter_mut(&mut app.world_mut())
        .batching_strategy(BatchingStrategy::fixed(1))
        .for_each(|mut position| position.0 += 0.25);
    println!(
        "persistent query state parallel update: {:?}",
        positions
            .iter(&app.world())
            .map(|position| position.0)
            .collect::<Vec<_>>()
    );

    if let Some(schedule) = app.inspect_schedule(FixedUpdate) {
        println!("FixedUpdate inspection: {schedule:?}");
        for system in schedule.system_access.unwrap_or_default() {
            println!(
                "system access: {} unbounded={} types={:?}",
                system.system_name, system.unbounded, system.accesses,
            );
        }
    }

    let count = app
        .world_mut()
        .run_system_once_with::<In<usize>, _, _, _>(count_at_least, 0)
        .expect("one-shot query system runs");
    println!("one-shot query result: {count}");

    let count = app
        .world_mut()
        .run_system_once(count_above_world_threshold.with_input_from::<PositionThreshold>())
        .expect("world-initialized system input runs");
    println!("world-initialized input result: {count}");

    let tracked = app.register_tracked_system::<In<usize>, _, _>(count_at_least);
    let count = app
        .world_mut()
        .run_system_with(tracked.id(), 0)
        .expect("tracked system runs while its handle is alive");
    println!("tracked system result: {count}");
    drop(tracked);
    app.update();

    let removed = app
        .remove_systems_in_set(
            FixedUpdate,
            MotionSet,
            ScheduleCleanupPolicy::RemoveSystemsOnly,
        )
        .expect("initialized schedule set can be edited");
    println!("removed systems: {removed}");
}
