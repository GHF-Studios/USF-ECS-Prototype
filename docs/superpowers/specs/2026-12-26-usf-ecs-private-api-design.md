# USF ECS private API design

## Intent

`usf-ecs` and `usf-app` must be the authoring surface for ECS and app behavior.
Bevy remains the private execution substrate. Content code and public signatures
must not depend on or name Bevy types, traits, macros, modules, or crates.

## Approaches

1. **Public forwarding facade:** rejected. It gives up the requested seam.
2. **Native content types implementing Bevy traits through a hidden path:** rejected
   for this prototype. It still makes Bevy traits reachable in generated downstream
   code and couples content structs to Bevy's component contract.
3. **USF-owned typed carriers and wrappers:** selected. Plain data values are stored
   inside USF `Component<T, Storage>` and `Resource<T>` carriers. USF wrappers own
   entity identity, world access, query access, commands, scheduling, and app
   lifecycle. Bevy types and derives are only used inside USF crate implementations.

## API promise

- Content defines ordinary Rust data types.
- `Component<T, Storage>` and `Resource<T>` are the actual ECS storage values.
  The inner `T` is not itself a Bevy Component or Resource.
- Component carriers are transparent over `T`; storage choice is an explicit USF
  marker and maps internally to the corresponding ECS storage.
- Systems remain ordinary Rust functions using USF system parameters such as
  `Query<T>`, `QueryMut<T>`, `ResourceRef<T>`, `ResourceMut<T>`, and `Commands`.
- `usf-ecs` owns typed world views and ECS operations. `usf-app` owns app lifecycle,
  built-in schedule names, plugin registration, and the app-to-world bridge.
- Messages are wrapped by USF and registered/read/written through USF types.
- Public API signatures contain only USF-owned types, standard library types, and
  content-owned types. No Bevy module or type is publicly re-exported.
- No unsafe layout conversion or transmute is used.

Illustrative authoring shape:

```rust,ignore
struct Position(f32);
struct TickCount(u32);

fn advance(mut positions: QueryMut<Position>, mut ticks: ResourceMut<TickCount>) {
    for mut position in positions.iter_mut() {
        position.0 += 1.0;
    }
    ticks.0 += 1;
}

app.world_mut().spawn(Component::new(Position(0.0)));
app.add_systems(Schedule::Update, advance);
```

The snippet is the supported authoring shape for this prototype.

## Scope

This pass replaces the forwarding facade with real wrappers for component and
resource storage, entity handles, typed world operations, read/write component
queries, resource system parameters, command-based component bundle structural
changes, typed message transport, application lifecycle, plugin installation,
and built-in schedule registration. The example uses multi-parameter systems,
messages, nested plain-data definitions, and the app/world APIs.

This pass does not promise complete one-for-one parity with every Bevy ECS
facility. Arbitrary custom query data and filters, reflection, relationships,
observers, custom schedule graphs, sub-apps, app
runner control, and advanced system-configuration combinators remain follow-up
coverage. They may be added only through USF-owned contracts, not public Bevy
re-exports.

## Boundaries

- `usf-ecs` owns typed carriers, opaque entity identity, typed world views,
  system parameters, message wrappers, and its own prelude.
- `usf-app` owns app lifecycle, the app/world bridge, system registration,
  plugin contract, and schedule vocabulary.
- `bevy_ecs` and `bevy_app` remain private dependencies of these implementations.
- Content uses only `usf-ecs`, `usf-app`, and normal Rust types.

## Verification

Compile the workspace and run the content example. Do not add a test suite in this
pass; the example is the authored API demonstration and the user has asked to keep
the bar for new tests high.
