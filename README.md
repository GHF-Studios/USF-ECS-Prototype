# USF ECS Prototype

This repository prototypes a USF-owned authoring surface over Bevy ECS 0.20.1.
Bevy is the private implementation substrate: neither crate re-exports its API,
and the content example names no Bevy type, trait, macro, module, or crate.

## Authoring surface

- Content values are ordinary Rust structs. `Component<T, Storage>` and
  `Resource<T>` are the stored ECS carriers; `T` itself implements no backend
  trait.
- `TableStorage` and `SparseStorage` choose the carrier's backend storage.
- `Query<T>`, `QueryMut<T>`, `ResourceRef<T>`, `ResourceMut<T>`, `Commands`,
  `MessageReader<T>`, and `MessageWriter<T>` are system parameters defined by
  `usf-ecs`.
- `App`, `Plugin`, `Schedule`, and system registration are defined by
  `usf-app`. `App::world` and `App::world_mut` provide USF world views.

The current surface supports typed component carriers with single-component and
tuple-bundle spawn/insert, remove and despawn; single-component typed queries;
typed resources and buffered messages; plugins; and Startup, Update, FixedUpdate,
and PostUpdate schedule registration. Deferred system commands support component
bundle changes and resource insertion/removal. Component and resource payloads
require `Send + Sync + 'static` data.

This is a real wrapper boundary, not full parity with Bevy. Arbitrary query
tuples and filters, reflection, relationships, observers, custom schedule graphs,
sub-apps, app runner control, and advanced scheduling composition are not
included yet. Those facilities need USF-owned contracts before content can use
them. There is no unsafe layout conversion or transmute.

## Example

The nested `definitions` module in `examples/content` contains plain data. The
example composes it using USF carriers, systems, messages, a plugin, and app
schedules, then prints accepted values after two updates.

```sh
cargo check --workspace --locked
cargo run -p usf-content-example
```

The Bevy pin and feature wiring live in the two implementation crate manifests.
The example's manifest depends only on `usf-ecs` and `usf-app`.
