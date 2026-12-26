use usf_app::prelude::*;
use usf_ecs::prelude::*;

// Bevy's derive macros resolve the substrate crate name at the content call
// site. This aliases the USF seam, not a direct Bevy dependency; content's
// Cargo.toml intentionally names only usf-ecs and usf-app.
extern crate usf_ecs as bevy_ecs;

#[derive(Component)]
struct Position(f32);

#[derive(Resource, Default)]
struct TickCount(u32);

fn advance(mut positions: Query<&mut Position>, mut ticks: ResMut<TickCount>) {
    for mut position in &mut positions {
        position.0 += 1.0;
    }
    ticks.0 += 1;
}

struct Content;

impl Plugin for Content {
    fn build(&self, app: &mut App) {
        app.insert_resource(TickCount::default())
            .add_systems(Update, advance);
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugins(Content);
    app.world_mut().spawn(Position(0.0));
    app.update();
}
