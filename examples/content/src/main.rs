use std::{
    cell::Cell,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};
use usf_app::prelude::*;

mod definitions {
    use std::sync::{Arc, atomic::AtomicUsize};
    use usf_ecs::Entity;

    #[derive(usf_ecs::Component)]
    #[component(on_add = crate::position_added)]
    pub(super) struct Position(pub(super) f32);
    #[derive(usf_ecs::Component)]
    pub(super) struct Velocity(pub(super) f32);
    #[derive(usf_ecs::Component)]
    pub(super) struct Primary;
    #[derive(usf_ecs::Component)]
    pub(super) struct BatchMarker;
    #[derive(Clone, usf_ecs::Component)]
    #[component(clone_behavior = "clone")]
    pub(super) struct EntityReferences {
        #[entities]
        pub(super) targets: Vec<Entity>,
    }
    #[derive(usf_ecs::Component)]
    pub(super) struct SparseMarker;
    #[derive(usf_ecs::Component, Default)]
    pub(super) struct RequiredMarker;
    #[derive(usf_ecs::Component)]
    pub(super) struct ConfiguredMarker(pub(super) u32);
    #[derive(usf_ecs::Component)]
    #[require(RequiredMarker, ConfiguredMarker = ConfiguredMarker(7))]
    pub(super) struct RequiresMarkers;
    #[derive(usf_ecs::Bundle)]
    pub(super) struct Body {
        pub(super) position: Position,
        pub(super) velocity: Velocity,
    }
    #[derive(Default, PartialEq)]
    pub(super) struct TickCount(pub(super) u32);
    pub(super) struct HookAdds(pub(super) u32);
    pub(super) struct Observed(pub(super) u32);
    pub(super) struct Step(pub(super) u32);
    pub(super) struct Pulse(pub(super) u32);
    pub(super) struct Contact(pub(super) u32);
    pub(super) struct ContactObservations(pub(super) Arc<AtomicUsize>);
    pub(super) struct SystemCommandCount(pub(super) u32);
    pub(super) struct CachedSystemCount(pub(super) u32);
    pub(super) struct PulseSeen(pub(super) u32);
    pub(super) struct ManualCount(pub(super) u32);
    pub(super) struct SubTicks(pub(super) u32);
    pub(super) struct ExtractedTicks(pub(super) u32);
    pub(super) struct Spawned(pub(super) Option<Entity>);
}

#[derive(QueryData)]
#[query_data(mutable)]
#[allow(dead_code)] // The fields declare query access; runtime items are generated separately.
struct BodyMotion {
    position: &'static mut definitions::Position,
    velocity: &'static definitions::Velocity,
}

fn position_added(mut world: DeferredWorld<'_>, _context: ComponentHookContext) {
    if let Some(mut count) = world.get_resource_mut::<definitions::HookAdds>() {
        count.0 += 1;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, ScheduleLabel)]
struct ManualSchedule;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, SystemSet)]
struct ManualStep;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, SystemSet)]
struct ManualFinish;

#[derive(SystemParam)]
#[system_param(builder)]
struct PrimaryPositions<'w, 's> {
    positions: Query<'w, 's, &'static mut definitions::Position>,
}

impl PrimaryPositions<'static, 'static> {
    fn builder() -> impl SystemParamBuilder<Self> {
        PrimaryPositionsBuilder {
            positions: Query::<&'static mut definitions::Position>::with_builder(
                QueryParamBuilder::<&'static mut definitions::Position, TableStorage, (), _>::new(
                    |query| {
                        query.with::<definitions::Primary>();
                    },
                ),
            ),
        }
    }
}

fn manual_step(mut count: ResMut<definitions::ManualCount>) {
    count.0 += 1;
}
fn sub_app_step(mut count: ResMut<definitions::SubTicks>) {
    count.0 += 1;
}
fn enabled() -> bool {
    true
}
fn conditional_noop() {}
fn produce_system_input() -> u32 {
    40
}
fn consume_system_input(In(value): In<u32>) {
    assert_eq!(value, 40);
}
#[derive(SystemInput)]
struct Amount(u32);
fn consume_custom_input(Amount(value): Amount) {
    assert_eq!(value, 17);
}
fn inspect_borrowed_input(InRef(value): InRef<'_, u32>) -> u32 {
    *value + 1
}
fn discard_system_output() -> usize {
    1
}
fn use_mutable_input(InMut(value): InMut<u32>) {
    assert_eq!(*value, 42);
}
fn cached_system_add(In(amount): In<u32>, mut count: ResMut<definitions::CachedSystemCount>) {
    count.0 += amount;
}
fn advance_primary(mut primary: PrimaryPositions<'_, '_>) {
    for mut position in primary.positions.iter_mut() {
        position.0 += 1.0;
    }
}
fn inspect_conflicting_access(
    mut accesses: ParamSet<
        '_,
        '_,
        Query<&'static definitions::Position>,
        Query<&'static mut definitions::Position>,
    >,
) {
    let _read_count = accesses.p0().len();
    let _mutable_count = accesses.p1().len();
}
fn inspect_exactly_one(primary: Single<&'static definitions::Primary>) {
    let _primary = primary.into_inner();
}
fn inspect_non_empty(mut positions: Populated<&'static mut definitions::Position>) {
    let _position_count = positions.len();
}
fn inspect_any_of(
    values: Query<
        AnyOf<(
            &'static definitions::Position,
            &'static definitions::Primary,
        )>,
    >,
) {
    for (position, primary) in values.iter() {
        let _present = (position.is_some(), primary.is_some());
    }
}
fn inspect_change_detection(values: Query<Ref<'static, definitions::Position>>) {
    for value in values.iter() {
        let _changed = (
            value.is_added(),
            value.is_changed(),
            value.last_changed().get(),
        );
    }
}
fn observe_removed(mut removed: RemovedComponents<definitions::Position>) {
    let _removed_count = removed.read().count();
}

fn tick_thread_affine(count: NonSendMut<Rc<Cell<u32>>>) {
    count.set(count.get() + 1);
}

fn setup(mut commands: Commands, mut spawned: ResMut<definitions::Spawned>) {
    let primary = commands
        .spawn((definitions::Position(10.0), definitions::Velocity(1.0)))
        .insert(definitions::Primary)
        .id();
    spawned.0 = Some(primary);
    commands.insert_batch([(primary, definitions::BatchMarker)]);
    commands.spawn_batch([
        (definitions::Position(20.0), definitions::Velocity(0.0)),
        (definitions::Position(30.0), definitions::Velocity(0.0)),
    ]);
    commands.spawn(
        Component::<definitions::SparseMarker, SparseStorage>::with_storage(
            definitions::SparseMarker,
        ),
    );
    let registered = commands.register_system(
        |In(amount): In<u32>, mut count: ResMut<definitions::SystemCommandCount>| {
            count.0 += amount;
        },
    );
    commands.run_system_with(registered, 2);
    commands.run_system_cached_with(cached_system_add, 2);
    commands.run_system_cached_with(cached_system_add, 3);
}

fn advance(
    mut bodies: Query<BodyMotion, With<definitions::Velocity>>,
    mut ticks: ResMut<definitions::TickCount>,
    spawned: Res<definitions::Spawned>,
    mut messages: MessageWriter<definitions::Step>,
    mut commands: Commands,
) {
    for mut body in bodies.iter_mut() {
        body.position.0 += body.velocity.0;
    }
    let selected = UniqueEntities::new(spawned.0.into_iter().chain(spawned.0));
    assert_eq!(selected.len(), if spawned.0.is_some() { 1 } else { 0 });
    assert_eq!(
        bodies.iter_many_unique_mut(&selected).flatten().count(),
        selected.len()
    );
    ticks.0 += 1;
    if let Some(entity) = spawned.0 {
        assert_eq!(commands.get_entity(entity).unwrap().id(), entity);
    }
    messages.write(definitions::Step(ticks.0));
    commands.trigger(definitions::Pulse(ticks.0));
}

struct RecordPulse(u32);
impl Command for RecordPulse {
    fn apply(self, world: &mut WorldMut<'_>) {
        world.insert_resource(definitions::PulseSeen(self.0));
    }
}

fn observe_pulse(pulse: &mut definitions::Pulse, mut commands: Commands<'_, '_>) {
    commands.queue(RecordPulse(pulse.0));
}

fn install_entity_observer(
    mut commands: Commands,
    spawned: Res<definitions::Spawned>,
    observations: Res<definitions::ContactObservations>,
) {
    let target = spawned.0.expect("startup setup spawned the target");
    let observations = Arc::clone(&observations.0);
    commands.entity(target).observe(
        move |event: &mut definitions::Contact, _commands: Commands<'_, '_>| {
            observations.fetch_add(event.0 as usize, Ordering::SeqCst);
        },
    );
    commands.entity(target).trigger(definitions::Contact(2));
}

fn observe(
    mut messages: MessageReader<definitions::Step>,
    mut observed: ResMut<definitions::Observed>,
) {
    let _pending_messages = messages.len();
    if messages.is_empty() {
        return;
    }
    for (step, id) in messages.read_with_id() {
        observed.0 = step.0;
        let _sequence = id.sequence();
    }
}

struct Content;
impl Plugin for Content {
    fn build(&self, app: &mut App) {
        let mut world = app.world_mut();
        assert!(!world.is_component_registered::<definitions::BatchMarker, TableStorage>());
        world.register_component::<definitions::BatchMarker, TableStorage>();
        assert!(world.is_component_registered::<definitions::BatchMarker, TableStorage>());
        world.init_resource::<definitions::TickCount>();
        world.init_resource::<definitions::TickCount>();
        assert!(world.is_resource_registered::<definitions::TickCount>());
        world.insert_resource(definitions::HookAdds(0));
        world.insert_resource(definitions::Observed(0));
        world.insert_resource(definitions::Spawned(None));
        world.insert_resource(definitions::ContactObservations(Arc::new(
            AtomicUsize::new(0),
        )));
        world.insert_resource(definitions::SystemCommandCount(0));
        world.insert_resource(definitions::CachedSystemCount(0));
        world.insert_resource(definitions::PulseSeen(0));
        world.insert_resource(definitions::ManualCount(0));
        world.insert_local_resource(Rc::new(Cell::new(0u32)));
        assert!(world.get_local_resource::<Rc<Cell<u32>>>().is_some());
        drop(world);

        app.add_message::<definitions::Step>()
            .add_observer::<definitions::Pulse, _>(observe_pulse)
            .add_systems(Startup, (setup, install_entity_observer).chain())
            .add_systems(Update, (advance, observe).chain())
            .add_systems(Update, use_mutable_input.with_input(42u32))
            .add_systems(Update, produce_system_input.pipe(consume_system_input))
            .add_systems(Update, (|| 17u32).pipe(consume_custom_input))
            .add_systems(Update, discard_system_output.map(drop))
            .add_systems(Update, advance_primary)
            .add_systems(Update, inspect_conflicting_access)
            .add_systems(Update, (inspect_exactly_one, inspect_non_empty))
            .add_systems(Update, inspect_any_of)
            .add_systems(Update, inspect_change_detection)
            .add_systems(Update, tick_thread_affine)
            .add_systems(Update, observe_removed)
            .add_systems(Update, conditional_noop.run_if(enabled))
            .add_systems(Update, conditional_noop.run_if(not(enabled)))
            .add_systems(Update, conditional_noop.run_if(condition_changed(enabled)))
            .add_systems(
                Update,
                conditional_noop
                    .run_if(enabled.and_then(resource_exists::<definitions::TickCount>)),
            )
            .add_systems(
                Update,
                conditional_noop.run_if(condition_changed_to(true, enabled)),
            )
            .add_systems(Update, conditional_noop.run_if(run_once))
            .add_systems(
                Update,
                conditional_noop.run_if(resource_exists::<definitions::TickCount>),
            )
            .add_systems(
                Update,
                conditional_noop.run_if(resource_changed::<definitions::TickCount>),
            )
            .add_systems(
                Update,
                conditional_noop.run_if(resource_added::<definitions::TickCount>),
            )
            .add_systems(
                Update,
                conditional_noop.run_if(resource_equals(definitions::TickCount(0))),
            )
            .add_systems(
                Update,
                conditional_noop.run_if(resource_exists_and_equals(definitions::TickCount(0))),
            )
            .add_systems(
                Update,
                conditional_noop.run_if(resource_exists_and(|count: &definitions::TickCount| {
                    count.0 > 0
                })),
            )
            .add_systems(
                Update,
                conditional_noop.run_if(resource_exists_and_changed::<definitions::TickCount>),
            )
            .add_systems(
                Update,
                conditional_noop.run_if(resource_changed_or_removed::<definitions::TickCount>),
            )
            .add_systems(
                Update,
                conditional_noop.run_if(resource_removed::<definitions::TickCount>),
            )
            .add_systems(
                Update,
                conditional_noop.run_if(any_with_component::<definitions::Primary>),
            )
            .add_systems(
                Update,
                conditional_noop.run_if(any_with_component::<definitions::SparseMarker>),
            )
            .add_systems(
                Update,
                conditional_noop.run_if(any_match_filter::<With<definitions::Primary>>),
            )
            .add_systems(
                Update,
                conditional_noop.run_if(any_component_removed::<definitions::Position>),
            )
            .add_systems(
                Update,
                conditional_noop.run_if(on_message::<definitions::Step>),
            )
            .init_schedule(ManualSchedule)
            .add_systems(ManualSchedule, manual_step.in_set(ManualStep))
            .add_systems(
                ManualSchedule,
                conditional_noop.in_set(ManualStep).run_if(enabled),
            )
            .configure_sets(
                ManualSchedule,
                ManualStep.before(ManualFinish).run_if(enabled),
            );
    }
}

struct ContentPlugins;
impl PluginGroup for ContentPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::new().add(Content)
    }
}

struct CleanupProbe(Arc<AtomicUsize>);
impl Plugin for CleanupProbe {
    fn build(&self, _app: &mut App) {}

    fn cleanup(&self, _app: &mut App) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugins(ContentPlugins);
    let disabled_entity = app
        .world_mut()
        .spawn((definitions::Position(1000.0), Disabled))
        .id();
    let cached = app.world_mut().register_system_cached(cached_system_add);
    assert_eq!(
        cached,
        app.world_mut().register_system_cached(cached_system_add)
    );
    app.configure_schedules(ScheduleBuildSettings {
        ambiguity_detection: LogLevel::Warn,
        ..Default::default()
    });
    app.set_schedule_executor(Update, ScheduleExecutor::SingleThreaded)
        .expect("single-threaded execution is always available");
    let mut observer = SubApp::new();
    observer.insert_resource(definitions::SubTicks(0));
    observer.set_extract(|source, target| {
        let ticks = source
            .get_resource::<definitions::TickCount>()
            .map_or(0, |ticks| ticks.0);
        target.insert_resource(definitions::ExtractedTicks(ticks));
    });
    observer.add_systems(ManualSchedule, sub_app_step);
    observer.add_systems(
        ManualSchedule,
        conditional_noop.in_set(ManualStep).run_if(enabled),
    );
    observer
        .set_schedule_executor(ManualSchedule, ScheduleExecutor::SingleThreaded)
        .expect("single-threaded execution is always available");
    observer.set_update_schedule(ManualSchedule);
    app.insert_sub_app("observer", observer);
    let entity = app
        .world_mut()
        .spawn((definitions::Position(0.0), definitions::Velocity(0.5)))
        .id();
    let reserved = app.world_mut().reserve_entity();
    assert!(!app.world().contains_entity(reserved));
    let materialized = app
        .world_mut()
        .spawn_at(reserved, definitions::Position(-2.0))
        .unwrap()
        .id();
    assert_eq!(materialized, reserved);
    assert!(matches!(
        app.world_mut().spawn_empty_at(reserved),
        Err(EntitySpawnError::AlreadySpawned)
    ));
    let direct_observer_calls = Arc::new(AtomicUsize::new(0));
    let direct_target = app.world_mut().spawn_empty().id();
    let direct_calls = Arc::clone(&direct_observer_calls);
    app.world_mut().entity_mut(direct_target).observe(
        move |event: &mut definitions::Contact, _commands: Commands<'_, '_>| {
            direct_calls.fetch_add(event.0 as usize, Ordering::SeqCst);
        },
    );
    app.world_mut()
        .trigger_for(direct_target, definitions::Contact(3));
    assert_eq!(direct_observer_calls.load(Ordering::SeqCst), 3);
    let batch = app
        .world_mut()
        .spawn_batch([definitions::Position(-1.0), definitions::Position(1.0)])
        .count();
    assert_eq!(batch, 2);
    {
        let mut world = app.world_mut();
        let source = world.spawn_empty().id();
        world.insert(
            source,
            Component::new(definitions::EntityReferences {
                targets: vec![source],
            }),
        );
        let clone = world.clone_entity(source).unwrap();
        assert_eq!(
            world
                .get::<definitions::EntityReferences, TableStorage>(clone)
                .unwrap()
                .targets,
            vec![clone]
        );
    }
    assert!(app.world_mut().insert(entity, definitions::Primary));
    let derived_batch = app
        .world_mut()
        .spawn_batch([
            definitions::Body {
                position: definitions::Position(40.0),
                velocity: definitions::Velocity(0.0),
            },
            definitions::Body {
                position: definitions::Position(50.0),
                velocity: definitions::Velocity(0.0),
            },
        ])
        .count();
    assert_eq!(derived_batch, 2);
    let parent = app.world_mut().spawn_empty().id();
    let child = app.world_mut().spawn_empty().id();
    let required = app.world_mut().spawn(definitions::RequiresMarkers).id();
    assert!(
        app.world()
            .get::<definitions::RequiredMarker, TableStorage>(required)
            .is_some()
    );
    assert_eq!(
        app.world()
            .get::<definitions::ConfiguredMarker, TableStorage>(required)
            .unwrap()
            .0,
        7
    );
    assert!(app.world_mut().add_child(parent, child));
    assert_eq!(app.world().parent_of(child), Some(parent));
    assert_eq!(app.world().children_of(parent).collect::<Vec<_>>(), [child]);
    app.update();
    app.update();
    assert_eq!(
        app.world()
            .get_resource::<definitions::SystemCommandCount>()
            .unwrap()
            .0,
        2
    );
    assert_eq!(
        app.world()
            .get_resource::<definitions::CachedSystemCount>()
            .unwrap()
            .0,
        5
    );
    app.world_mut().run_system_with(cached, 7).unwrap();
    assert_eq!(
        app.world()
            .get_resource::<definitions::CachedSystemCount>()
            .unwrap()
            .0,
        12
    );
    let mut uncached = app
        .world_mut()
        .unregister_system_cached(cached_system_add)
        .unwrap();
    {
        let mut world = app.world_mut();
        uncached.run(4, &mut world).unwrap();
    }
    assert_eq!(
        app.world()
            .get_resource::<definitions::CachedSystemCount>()
            .unwrap()
            .0,
        16
    );
    assert_eq!(
        app.world()
            .get_resource::<definitions::ContactObservations>()
            .unwrap()
            .0
            .load(Ordering::SeqCst),
        2
    );
    app.run_schedule(ManualSchedule);
    let inspected = app.inspect_schedule(ManualSchedule).unwrap();
    assert_eq!(inspected.system_count, 2);
    assert_eq!(inspected.execution_order.as_ref().map(Vec::len), Some(2));
    let mut disabled_query =
        ReadQueryState::<&'static definitions::Position, TableStorage, With<Disabled>>::new(
            &mut app.world_mut(),
        );
    assert_eq!(
        disabled_query.get(&app.world(), disabled_entity).unwrap().0,
        1000.0
    );
    let mut world = app.world_mut();
    let mut read_positions = ReadQueryState::<&'static definitions::Position>::new(&mut world);
    drop(world);
    let read_world = app.world();
    let position_count = read_positions.len(&read_world);
    assert_eq!(position_count, 9);
    assert!(matches!(
        read_positions.get_manual(&read_world, disabled_entity),
        Err(QueryEntityError::QueryDoesNotMatch(_))
    ));
    read_positions.update_archetypes(&read_world);
    let first_read = read_positions.iter_manual(&read_world);
    let second_read = read_positions.iter_manual(&read_world);
    assert_eq!(
        first_read
            .zip(second_read)
            .filter(|(left, right)| left.0 == right.0)
            .count(),
        9
    );
    assert_eq!(
        read_positions.get_manual(&read_world, entity).unwrap().0,
        3.0
    );
    let repeated = read_positions
        .get_many(&read_world, [entity, entity])
        .unwrap();
    assert_eq!(repeated[0].0, repeated[1].0);
    assert!(matches!(
        read_positions.get(&read_world, parent),
        Err(QueryEntityError::QueryDoesNotMatch(found)) if found == parent
    ));

    let mut world = app.world_mut();
    let mut manual_state = SystemState::<ResMut<definitions::ManualCount>>::new(&mut world);
    {
        let mut count = manual_state.get_mut(&mut world).unwrap();
        count.0 += 1;
    }
    manual_state.apply(&mut world);
    let scoped_count = world.resource_scope(
        |world, mut count: WorldResourceMut<'_, definitions::ManualCount>| {
            count.0 += 1;
            world.get_resource_mut::<definitions::Observed>().unwrap().0 = count.0;
            count.0
        },
    );
    assert_eq!(scoped_count, Some(3));
    assert_eq!(
        world.get_resource::<definitions::ManualCount>().unwrap().0,
        3
    );
    let mut positions = QueryState::<&'static mut definitions::Position>::new(&mut world);
    let [mut selected_position] = positions.get_many_mut(&mut world, [entity]).unwrap();
    selected_position.0 += 0.0;
    let requested = [entity, parent];
    let mut selected = positions.iter_many_mut(&mut world, &requested);
    assert!(selected.fetch_next().unwrap().is_ok());
    assert!(matches!(
        selected.fetch_next().unwrap(),
        Err(QueryEntityError::QueryDoesNotMatch(found)) if found == parent
    ));
    assert!(selected.fetch_next().is_none());
    let position_count = positions.iter_mut(&mut world).count();
    assert_eq!(position_count, 9);
    drop(world);
    assert_eq!(
        app.sub_app_world("observer")
            .unwrap()
            .get_resource::<definitions::SubTicks>()
            .unwrap()
            .0,
        2
    );
    assert_eq!(
        app.sub_app_world("observer")
            .unwrap()
            .get_resource::<definitions::ExtractedTicks>()
            .unwrap()
            .0,
        2
    );

    let mut system = IntoSystem::into_system(inspect_borrowed_input);
    let mut world_mut = app.world_mut();
    system.initialize(&mut world_mut);
    assert_eq!(system.run(&12, &mut world_mut).unwrap(), 13);
    let mut primary_state = SystemState::<PrimaryPositions<'static, 'static>>::from_builder(
        &mut world_mut,
        PrimaryPositions::builder(),
    );
    let primary = primary_state.get_mut(&mut world_mut).unwrap();
    assert_eq!(primary.positions.iter().count(), 2);
    drop(primary);
    primary_state.apply(&mut world_mut);
    drop(world_mut);
    let world = app.world();
    assert_eq!(world.get_resource::<definitions::HookAdds>().unwrap().0, 10);
    let position = world
        .get::<definitions::Position, TableStorage>(entity)
        .unwrap();
    let velocity = world
        .get::<definitions::Velocity, TableStorage>(entity)
        .unwrap();
    let observed = world.get_resource::<definitions::Observed>().unwrap();
    let pulse_seen = world.get_resource::<definitions::PulseSeen>().unwrap();
    let spawned = world
        .get_resource::<definitions::Spawned>()
        .unwrap()
        .0
        .unwrap();
    let spawned_position = world
        .get::<definitions::Position, TableStorage>(spawned)
        .unwrap();
    println!(
        "position={:.1}, velocity={:.1}, command-spawned position={:.1}, observed message={}, observed event={}",
        position.0, velocity.0, spawned_position.0, observed.0, pulse_seen.0
    );
    assert!(app.world_mut().clear_messages::<definitions::Step>());
    assert!(!app.world_mut().clear_messages::<definitions::Pulse>());

    let cleanup_count = Arc::new(AtomicUsize::new(0));
    let mut lifecycle_app = App::new();
    lifecycle_app.insert_resource(definitions::Observed(9));
    lifecycle_app.init_resource_with(|world| {
        definitions::TickCount(world.get_resource::<definitions::Observed>().unwrap().0)
    });
    lifecycle_app.init_resource::<definitions::TickCount>();
    assert_eq!(
        lifecycle_app
            .world()
            .get_resource::<definitions::TickCount>()
            .unwrap()
            .0,
        9
    );
    let registered = lifecycle_app.register_system(|In(step): In<u32>, mut local: Local<u32>| {
        *local += step;
        *local
    });
    assert_eq!(
        lifecycle_app
            .world_mut()
            .run_system_with(registered, 3)
            .unwrap(),
        3
    );
    assert_eq!(
        lifecycle_app
            .world_mut()
            .run_system_with(registered, 5)
            .unwrap(),
        8
    );
    let mut removed = lifecycle_app
        .world_mut()
        .unregister_system(registered)
        .unwrap();
    assert!(removed.initialized());
    let continued = removed.run(4, &mut lifecycle_app.world_mut()).unwrap();
    assert_eq!(continued, 12);
    lifecycle_app
        .add_plugin(CleanupProbe(Arc::clone(&cleanup_count)))
        .set_error_policy(ErrorPolicy::MatchSeverity)
        .set_runner(|mut app| {
            app.update();
            AppExit::Success
        });
    assert_eq!(lifecycle_app.lifecycle_state(), AppLifecycleState::Ready);
    assert_eq!(lifecycle_app.run(), AppExit::Success);
    assert_eq!(cleanup_count.load(Ordering::SeqCst), 1);

    let cleared = lifecycle_app
        .world_mut()
        .spawn(definitions::Position(21.0))
        .id();
    lifecycle_app.world_mut().entity_mut(cleared).clear();
    assert!(lifecycle_app.world().contains_entity(cleared));
    assert!(
        lifecycle_app
            .world()
            .get::<definitions::Position, TableStorage>(cleared)
            .is_none()
    );
}
