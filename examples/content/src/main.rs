use std::{cell::Cell, rc::Rc};
use usf_app::prelude::*;

mod definitions {
    use usf_ecs::Entity;

    #[derive(usf_ecs::Component)]
    #[component(on_add = crate::position_added)]
    pub(super) struct Position(pub(super) f32);
    #[derive(usf_ecs::Component)]
    pub(super) struct Velocity(pub(super) f32);
    #[derive(usf_ecs::Component)]
    pub(super) struct Primary;
    #[derive(usf_ecs::Bundle)]
    pub(super) struct Body {
        pub(super) position: Position,
        pub(super) velocity: Velocity,
    }
    pub(super) struct TickCount(pub(super) u32);
    pub(super) struct HookAdds(pub(super) u32);
    pub(super) struct Observed(pub(super) u32);
    pub(super) struct Step(pub(super) u32);
    pub(super) struct Pulse(pub(super) u32);
    pub(super) struct PulseSeen(pub(super) u32);
    pub(super) struct ManualCount(pub(super) u32);
    pub(super) struct SubTicks(pub(super) u32);
    pub(super) struct Spawned(pub(super) Option<Entity>);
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

fn manual_step(mut count: ResourceMut<definitions::ManualCount>) {
    count.0 += 1;
}
fn sub_app_step(mut count: ResourceMut<definitions::SubTicks>) {
    count.0 += 1;
}
fn enabled() -> bool {
    true
}
fn conditional_noop() {}
fn inspect_conflicting_access(
    mut accesses: ParamSet<'_, '_, Query<definitions::Position>, QueryMut<definitions::Position>>,
) {
    let _read_count = accesses.p0().len();
    let _mutable_count = accesses.p1().len();
}
fn inspect_exactly_one(primary: Single<definitions::Primary>) {
    let _primary = primary.into_inner();
}
fn inspect_non_empty(mut positions: Populated<definitions::Position>) {
    let _position_count = positions.len();
}
fn inspect_any_of(values: Query<AnyOf<(definitions::Position, definitions::Primary)>>) {
    for (position, primary) in values.iter() {
        let _present = (position.is_some(), primary.is_some());
    }
}
fn observe_removed(mut removed: RemovedComponents<definitions::Position>) {
    let _removed_count = removed.read().count();
}

fn tick_thread_affine(count: LocalResourceMut<Rc<Cell<u32>>>) {
    count.set(count.get() + 1);
}

fn setup(mut commands: Commands, mut spawned: ResourceMut<definitions::Spawned>) {
    spawned.0 = Some(commands.spawn(definitions::Body {
        position: definitions::Position(10.0),
        velocity: definitions::Velocity(1.0),
    }));
    commands.spawn_batch([
        (
            Component::new(definitions::Position(20.0)),
            Component::new(definitions::Velocity(0.0)),
        ),
        (
            Component::new(definitions::Position(30.0)),
            Component::new(definitions::Velocity(0.0)),
        ),
    ]);
}

fn advance(
    mut bodies: QueryMut<
        (Write<definitions::Position>, Read<definitions::Velocity>),
        TableStorage,
        With<definitions::Velocity>,
    >,
    mut ticks: ResourceMut<definitions::TickCount>,
    mut messages: MessageWriter<definitions::Step>,
    mut commands: Commands,
) {
    for (mut position, velocity) in bodies.iter_mut() {
        position.0 += velocity.0;
    }
    ticks.0 += 1;
    messages.write(definitions::Step(ticks.0));
    commands.trigger(definitions::Pulse(ticks.0));
}

struct RecordPulse(u32);
impl Command for RecordPulse {
    fn apply(self, world: &mut WorldMut<'_>) {
        world.insert_resource(Resource::new(definitions::PulseSeen(self.0)));
    }
}

fn observe_pulse(pulse: &mut definitions::Pulse, mut commands: Commands<'_, '_>) {
    commands.queue(RecordPulse(pulse.0));
}

fn observe(
    mut messages: MessageReader<definitions::Step>,
    mut observed: ResourceMut<definitions::Observed>,
) {
    for step in messages.read() {
        observed.0 = step.0;
    }
}

struct Content;
impl Plugin for Content {
    fn build(&self, app: &mut App) {
        let mut world = app.world_mut();
        world.insert_resource(Resource::new(definitions::TickCount(0)));
        world.insert_resource(Resource::new(definitions::HookAdds(0)));
        world.insert_resource(Resource::new(definitions::Observed(0)));
        world.insert_resource(Resource::new(definitions::Spawned(None)));
        world.insert_resource(Resource::new(definitions::PulseSeen(0)));
        world.insert_resource(Resource::new(definitions::ManualCount(0)));
        world.insert_local_resource(Rc::new(Cell::new(0u32)));
        assert!(world.get_local_resource::<Rc<Cell<u32>>>().is_some());
        drop(world);

        app.add_message::<definitions::Step>()
            .add_observer::<definitions::Pulse, _>(observe_pulse)
            .add_systems(Schedule::Startup, setup)
            .add_chained_systems(Schedule::Update, (advance, observe))
            .add_systems(Schedule::Update, inspect_conflicting_access)
            .add_systems(Schedule::Update, (inspect_exactly_one, inspect_non_empty))
            .add_systems(Schedule::Update, inspect_any_of)
            .add_systems(Schedule::Update, tick_thread_affine)
            .add_systems(Schedule::Update, observe_removed)
            .add_systems_if(Schedule::Update, conditional_noop, enabled)
            .init_schedule(ManualSchedule)
            .add_systems_to_set(ManualSchedule, ManualStep, manual_step)
            .add_systems_to_set_if(ManualSchedule, ManualStep, conditional_noop, enabled);
    }
}

struct ContentPlugins;
impl PluginGroup for ContentPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::new().add(Content)
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugins(ContentPlugins);
    app.configure_schedules(ScheduleBuildSettings {
        ambiguity_detection: LogLevel::Warn,
        ..Default::default()
    });
    let mut observer = SubApp::new();
    observer
        .world_mut()
        .insert_resource(Resource::new(definitions::SubTicks(0)));
    observer.add_systems(ManualSchedule, sub_app_step);
    observer.add_systems_if(ManualSchedule, conditional_noop, enabled);
    observer.add_systems_to_set_if(ManualSchedule, ManualStep, conditional_noop, enabled);
    observer.set_update_schedule(ManualSchedule);
    app.insert_sub_app("observer", observer);
    let entity = app.world_mut().spawn((
        Component::new(definitions::Position(0.0)),
        Component::new(definitions::Velocity(0.5)),
    ));
    let batch = app
        .world_mut()
        .spawn_batch([
            Component::new(definitions::Position(-1.0)),
            Component::new(definitions::Position(1.0)),
        ])
        .count();
    assert_eq!(batch, 2);
    assert!(
        app.world_mut()
            .insert(entity, Component::new(definitions::Primary))
    );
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
    let parent = app.world_mut().spawn_empty();
    let child = app.world_mut().spawn_empty();
    assert!(app.world_mut().add_child(parent, child));
    assert_eq!(app.world().parent_of(child), Some(parent));
    assert_eq!(app.world().children_of(parent).collect::<Vec<_>>(), [child]);
    app.update();
    app.update();
    app.run_schedule(ManualSchedule);
    let mut world = app.world_mut();
    let mut read_positions = ReadQueryState::<definitions::Position>::new(&mut world);
    drop(world);
    let read_world = app.world();
    let position_count = read_positions.len(&read_world);
    assert_eq!(position_count, 8);
    let repeated = read_positions
        .get_many(&read_world, [entity, entity])
        .unwrap();
    assert_eq!(repeated[0].0, repeated[1].0);
    assert!(matches!(
        read_positions.get(&read_world, parent),
        Err(QueryEntityError::QueryDoesNotMatch(found)) if found == parent
    ));

    let mut world = app.world_mut();
    let mut manual_state = SystemState::<ResourceMut<definitions::ManualCount>>::new(&mut world);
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
    let mut positions = QueryState::<definitions::Position>::new(&mut world);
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
    assert_eq!(position_count, 8);
    drop(world);
    assert_eq!(
        app.sub_app_world("observer")
            .unwrap()
            .get_resource::<definitions::SubTicks>()
            .unwrap()
            .0,
        2
    );

    let world = app.world();
    assert_eq!(world.get_resource::<definitions::HookAdds>().unwrap().0, 8);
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
}
