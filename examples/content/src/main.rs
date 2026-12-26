use usf_app::prelude::*;
use usf_ecs::prelude::*;
usf_ecs::content_crate!();

mod definitions {
    use usf_ecs::prelude::*;

    #[derive(Component)]
    pub(super) struct Position(pub(super) f32);

    #[derive(Resource, Default)]
    pub(super) struct TickCount(pub(super) u32);
}

fn advance(
    mut positions: Query<&mut definitions::Position>,
    mut ticks: ResMut<definitions::TickCount>,
) {
    for mut position in &mut positions {
        position.0 += 1.0;
    }
    ticks.0 += 1;
}

struct Content;

impl Plugin for Content {
    fn build(&self, app: &mut App) {
        app.insert_resource(definitions::TickCount::default())
            .add_systems(Update, advance);
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugins(Content);
    app.world_mut().spawn(definitions::Position(0.0));
    app.update();
}
