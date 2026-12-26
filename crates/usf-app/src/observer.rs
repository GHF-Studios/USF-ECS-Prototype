use usf_ecs::{BackendCommandsExt, Commands};

use crate::App;

impl App {
    /// Register a callback for a globally triggered event payload.
    pub fn add_observer<T, F>(&mut self, mut observer: F) -> &mut Self
    where
        T: Send + Sync + 'static,
        F: FnMut(&mut T, Commands<'_, '_>) + Send + Sync + 'static,
    {
        self.inner.add_observer(
            move |mut event: bevy_ecs::observer::On<usf_ecs::Event<T>>,
                  commands: bevy_ecs::system::Commands| {
                observer(event.event_mut().as_inner_mut(), commands.usf_commands());
            },
        );
        self
    }

    /// Register a callback for an event targeted at a USF entity.
    pub fn add_entity_observer<T, F>(&mut self, mut observer: F) -> &mut Self
    where
        T: Send + Sync + 'static,
        F: FnMut(usf_ecs::Entity, &mut T, Commands<'_, '_>) + Send + Sync + 'static,
    {
        self.inner.add_observer(
            move |mut event: bevy_ecs::observer::On<usf_ecs::EntityEvent<T>>,
                  commands: bevy_ecs::system::Commands| {
                let target = event.event().target();
                observer(
                    target,
                    event.event_mut().as_inner_mut(),
                    commands.usf_commands(),
                );
            },
        );
        self
    }
}
