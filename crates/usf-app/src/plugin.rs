use core::any::TypeId;

use crate::App;

/// A named unit that configures an application with systems, resources,
/// messages, observers, or other plugins.
pub trait Plugin: Send + Sync + 'static {
    fn build(&self, app: &mut App);
    fn name(&self) -> &'static str {
        core::any::type_name::<Self>()
    }
    fn is_unique(&self) -> bool {
        true
    }
    fn ready(&self, _app: &App) -> bool {
        true
    }
    fn finish(&self, _app: &mut App) {}
    fn cleanup(&self, _app: &mut App) {}
    #[doc(hidden)]
    fn plugin_type_id(&self) -> TypeId {
        TypeId::of::<Self>()
    }
}

impl<F> Plugin for F
where
    F: Fn(&mut App) + Send + Sync + 'static,
{
    fn build(&self, app: &mut App) {
        self(app);
    }
}

/// Ordered plugin composition. Groups are configured as Rust values and
/// applied once to an application; they are not ECS entities or schedules.
pub trait PluginGroup: Sized + 'static {
    fn build(self) -> PluginGroupBuilder;
}

type Install = Box<dyn FnOnce(&mut App)>;

/// Builder for an ordered set of plugins. Adding a plugin type replaces its
/// earlier entry, so a group has at most one configured instance of each type.
#[derive(Default)]
pub struct PluginGroupBuilder {
    entries: Vec<(TypeId, Install)>,
}

impl PluginGroupBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add<P: Plugin>(mut self, plugin: P) -> Self {
        let id = TypeId::of::<P>();
        self.entries.retain(|(existing, _)| *existing != id);
        self.entries.push((
            id,
            Box::new(move |app| {
                app.add_plugin(plugin);
            }),
        ));
        self
    }

    pub fn disable<P: Plugin>(mut self) -> Self {
        let id = TypeId::of::<P>();
        self.entries.retain(|(existing, _)| *existing != id);
        self
    }

    pub fn finish(self, app: &mut App) {
        for (_, install) in self.entries {
            install(app);
        }
    }
}
