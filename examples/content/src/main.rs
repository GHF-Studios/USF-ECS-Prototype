use usf_app::prelude::*;

#[derive(Component)]
struct Position(f64);

#[derive(Component)]
struct Velocity(f64);

#[derive(Bundle)]
struct Body {
    position: Position,
    velocity: Velocity,
}

#[derive(Default)]
struct Tick(u32);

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
    for (mut position, velocity) in bodies.iter_mut() {
        position.0 += velocity.0;
    }
    tick.0 += 1;
}

fn report(bodies: Query<&'static Position>, tick: Res<Tick>) {
    let positions: Vec<_> = bodies.iter().map(|position| position.0).collect();
    println!("tick {}: positions {positions:?}", tick.0);
}

fn main() {
    let mut app = App::new();
    app.insert_resource(Tick::default())
        .add_systems(Startup, spawn_bodies)
        .add_systems(FixedUpdate, advance)
        .add_systems(Update, report);

    // Direct schedule calls are useful for a deterministic content example.
    // A real host normally calls app.update(), which runs the main schedule
    // and its fixed-step accumulator.
    app.run_schedule(Startup);
    for _ in 0..4 {
        app.run_schedule(FixedUpdate);
        app.run_schedule(Update);
    }

    if let Some(schedule) = app.inspect_schedule(FixedUpdate) {
        println!("FixedUpdate system order: {:?}", schedule.execution_order);
    }
}
