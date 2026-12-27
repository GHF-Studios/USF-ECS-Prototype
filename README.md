# USF ECS Prototype

This repository develops a USF-owned authoring surface over Bevy ECS/App
0.20.1. Bevy is the implementation substrate. Content depends on `usf-ecs` and
`usf-app`; it does not name or directly depend on a Bevy crate.

## Current authoring surface

- Components are ordinary Rust data explicitly marked with `#[derive(Component)]`.
  USF carriers choose table or sparse storage without making the payload itself
  implement a backend trait. App worlds exclude the USF `Disabled` marker by
  default, while queries can name it to inspect disabled entities.
  `#[component(on_add = path)]` and the matching
  insert/discard/remove/despawn attributes register USF-facing lifecycle hooks.
- `#[derive(Bundle)]` composes component payloads into a spawn/insert unit.
- Typed `Query` and `QueryMut` support component tuples, mixed `Read<T>` /
  `Write<T>` access, optional values, presence checks, and
  `AnyOf`, `With`/`Without`/`Added`/`Changed`/`Or` shapes. They
  also provide unique combinations and parallel visitation without exposing
  backend query iterators. `QueryState` supports the same authored query data
  in manual world access; `Single` and `Populated` add exact-one and nonempty
  system query parameters. `PopulatedMessageReader<T>` also skips its system
  when that reader has no unread messages.
- `Resource<T>` and `LocalResource<T>` cover thread-safe and thread-affine
  world state. Both have typed system access; local resources stay on the main
  thread.
- `Commands` supports deferred entity/component/resource changes, typed
  messages and events, entity-scoped operations, batch spawning, and authored
  custom commands. It also registers and queues typed system execution, and
  entity command handles can clear components while preserving the entity.
  `ParallelCommands` exposes this API to parallel system workers. `WorldMut`
  has an immediate batch-spawn path as well.
- `WorldRef`/`WorldMut` and checked `EntityRef`/`EntityMut` provide immediate
  typed world access when a host or authored command already has exclusive
  world access. Entity mutation can insert either the default table component
  or an explicitly selected component carrier.
- `ParamSet` allows conflicting system accesses to be sequenced explicitly;
  `SystemState` supports fetching and applying system parameters manually
  against a USF world view.
- `WorldMut::resource_scope` provides simultaneous scoped access to a resource
  and the rest of the world. World cleanup and change-tracker operations are
  available explicitly.
- The built-in entity hierarchy supports parent/child attachment, detachment,
  and read-only relationship inspection through USF entity identities.
- Authored one-to-many relations use USF derives and the private carrier's
  native Bevy relationship traits, with lifecycle maintenance and USF
  `add_related` / `related` operations.
- Lifecycle hooks receive a `DeferredWorld` and a USF entity context, so their
  callback code stays on the USF side of the Bevy boundary.
- `RemovedComponents<T>` gives each system an independent removal cursor;
  component and resource mutable access expose added/changed state and an
  explicit `set_changed` operation.
- Buffered messages and triggered observer events have distinct typed APIs.
- Component add/insert/discard/remove/despawn lifecycle observers use USF
  component patterns and return affected entities as USF `Entity` values.
- `App` owns plugin lifecycle, plugin groups, app runners and exit requests.
  Standard app phases and authored schedules/system sets are available through
  USF labels and host methods, including system-set assignment and run
  conditions composed together. System tuples can be added with strict,
  deferred-command-ignoring, or weak chain ordering. Whole-world systems use
  `exclusive_system` and receive a USF `WorldMut` while remaining schedulable.
- Query parameters support parallel whole-query and selected-entity visits,
  with USF batching controls and per-task initialization. Mutable selected-
  entity visits require a deduplicated `UniqueEntities` collection.
- App and sub-app schedule inspection returns a USF-owned snapshot with system
  count, initialized execution order, graph edge counts, and detected conflict
  count, without exposing backend graph IDs.

The example under `examples/content` exercises the semantic import surface
without importing Bevy directly. It installs two typed Phenomenon realizations
with independent physical components, samples analytical Mass and Gravity
Fields, runs a stateful orbital Classifier and a Gravity Kernel, and commits
their results through one content-owned transition. In this example, that
system is the sole writer for the participating state; the API does not yet
enforce that authority rule for arbitrary content. Generic ECS mechanics
remain available through `usf_ecs::substrate::prelude`.

## Coverage status

This is a broad, working facade, not yet complete parity with every public
Bevy ECS/App mechanism. Remaining areas include deeper relationship
traversal/propagation, advanced query builders and parallel scheduling
controls, reflective/dynamic world operations, reusable templates, some
system-parameter builders/registries, and the complete schedule configuration
vocabulary. Several app startup/shutdown and error-handling facilities are
also not represented yet.
The inventory in
[`docs/architecture/usf-ecs-bevy-surface.md`](docs/architecture/usf-ecs-bevy-surface.md)
tracks each family and its current status.
The actionable checklist is in
[`docs/architecture/usf-ecs-todo.md`](docs/architecture/usf-ecs-todo.md).

## Local validation

```sh
cargo check --workspace --locked
cargo doc --workspace --no-deps
cargo run -p usf-content-example
```
