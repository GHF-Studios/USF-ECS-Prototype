# USF ECS Prototype

This repository develops a USF-owned authoring surface over Bevy ECS/App
0.20.1. Bevy is the implementation substrate. Content depends on `usf-ecs` and
`usf-app`; it does not name or directly depend on a Bevy crate.

## Current authoring surface

- Components are ordinary Rust data explicitly marked with `#[derive(Component)]`.
  USF carriers choose table or sparse storage without making the payload itself
  implement a backend trait.
- `#[derive(Bundle)]` composes component payloads into a spawn/insert unit.
- Typed `Query` and `QueryMut` support component tuples, optional values,
  presence checks, and `With`/`Without`/`Added`/`Changed`/`Or` filters.
- `Resource<T>` and `LocalResource<T>` cover thread-safe and thread-affine
  world state. Both have typed system access; local resources stay on the main
  thread.
- `Commands` supports deferred entity/component/resource changes, typed
  messages and events, entity-scoped operations, and authored custom commands.
- `WorldRef`/`WorldMut` and checked `EntityRef`/`EntityMut` provide immediate
  typed world access when a host or authored command already has exclusive
  world access. Entity mutation can insert either the default table component
  or an explicitly selected component carrier.
- `RemovedComponents<T>` gives each system an independent removal cursor;
  component and resource mutable access expose added/changed state and an
  explicit `set_changed` operation.
- Buffered messages and triggered observer events have distinct typed APIs.
- `App` owns plugin lifecycle, plugin groups, app runners and exit requests.
  Standard app phases and authored schedules/system sets are available through
  USF labels and host methods, including system-set assignment and run
  conditions composed together.

The example under `examples/content` exercises these surfaces without importing
Bevy. It intentionally stays small so changes to the content-facing contract
are easy to review.

## Coverage status

This is a broad, working facade, not yet complete parity with every public
Bevy ECS/App mechanism. Remaining areas include relationship/hierarchy APIs,
advanced query combinations and parallel iteration, component lifecycle
observers beyond removal tracking, reflective/dynamic world operations,
reusable templates, manual system state/registries, and the complete schedule
configuration vocabulary. Several app startup/shutdown and error-handling
facilities are also not represented yet.
The inventory in
[`docs/architecture/usf-ecs-bevy-surface.md`](docs/architecture/usf-ecs-bevy-surface.md)
tracks each family and its current status.

## Local validation

```sh
cargo check --workspace --locked
cargo doc --workspace --no-deps
cargo run -p usf-content-example
```
