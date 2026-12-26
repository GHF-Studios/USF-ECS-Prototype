use usf_app::prelude::*;

mod definitions {
    use usf_ecs::Entity;

    pub(super) struct Position(pub(super) f32);
    pub(super) struct Velocity(pub(super) f32);
    pub(super) struct TickCount(pub(super) u32);
    pub(super) struct Observed(pub(super) u32);
    pub(super) struct Step(pub(super) u32);
    pub(super) struct Spawned(pub(super) Option<Entity>);
}

fn setup(mut commands: Commands, mut spawned: ResourceMut<definitions::Spawned>) {
    spawned.0 = Some(commands.spawn((
        Component::new(definitions::Position(10.0)),
        Component::new(definitions::Velocity(1.0)),
    )));
}

fn advance(
    mut positions: QueryMut<definitions::Position>,
    mut ticks: ResourceMut<definitions::TickCount>,
    mut messages: MessageWriter<definitions::Step>,
) {
    for mut position in positions.iter_mut() {
        position.0 += 1.0;
    }
    ticks.0 += 1;
    messages.write(definitions::Step(ticks.0));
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
        world.insert_resource(Resource::new(definitions::Observed(0)));
        world.insert_resource(Resource::new(definitions::Spawned(None)));
        drop(world);

        app.add_message::<definitions::Step>()
            .add_systems(Schedule::Startup, setup)
            .add_systems(Schedule::Update, (advance, observe));
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugin(Content);
    let entity = app.world_mut().spawn((
        Component::new(definitions::Position(0.0)),
        Component::new(definitions::Velocity(0.5)),
    ));
    app.update();
    app.update();

    let world = app.world();
    let position = world
        .get::<definitions::Position, TableStorage>(entity)
        .unwrap();
    let velocity = world
        .get::<definitions::Velocity, TableStorage>(entity)
        .unwrap();
    let observed = world.get_resource::<definitions::Observed>().unwrap();
    let spawned = world
        .get_resource::<definitions::Spawned>()
        .unwrap()
        .0
        .unwrap();
    let spawned_position = world
        .get::<definitions::Position, TableStorage>(spawned)
        .unwrap();
    println!(
        "position={:.1}, velocity={:.1}, command-spawned position={:.1}, observed step={}",
        position.0, velocity.0, spawned_position.0, observed.0
    );
}
