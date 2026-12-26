# USF ECS Prototype

An isolated prototype for the USF-facing seam over the newest released Bevy ECS and App APIs.

## Current call

`usf-ecs` and `usf-app` pin Bevy 0.20.1 and forward its public API surface. Authored content depends on the USF crates only. Bevy remains the actual type and runtime implementation: there is no wrapper component storage, adapter closure, or duplicated ECS behavior. This is the literal “same signatures, existing function bodies” seam.

The point of this prototype is to judge whether that boundary is clear and complete enough before the USF-Prototype repo adopts it. The API can later add USF-owned concepts and policy, but this pass does not claim that a namespace facade alone adds those semantics.

## API map

`usf-ecs` mirrors every public `bevy_ecs` module: archetype, batching, bundle, change detection, component, entity, entity disabling, errors, events, hierarchy, interned labels, lifecycle, messages, names, observers, queries, relationships, resources, schedules, spawning, storage, systems, templates, traversal, and world access. It also forwards `ptr` and `utils`. Its prelude matches Bevy ECS 0.20.1's prelude. Reflection remains feature-gated.

`usf-app` mirrors Bevy App's `App`, plugin, plugin-group, sub-app, main-schedule, task-pool, panic-hook, and schedule-runner surface, plus the conditional hotpatch module. It owns no entry point; a host creates and runs the app.

## Derive macro bridge

Bevy's derive macros look for `bevy_ecs` in the downstream package manifest. Content must not add that Bevy dependency. The example uses `extern crate usf_ecs as bevy_ecs;` so those derive expansions resolve through the USF facade. The source imports and Cargo dependencies remain USF-only, but the alias is visible authoring ceremony and a possible leak. This is deliberately exposed for review rather than hidden behind another macro layer prematurely.

## Version and feature policy

The exact Bevy pin is `=0.20.1`; changing it is an explicit seam update. `usf-ecs` forwards the ECS feature switches used by this prototype, and `usf-app` forwards App features. The façade does not claim API parity beyond the version and features declared in the manifests.

## Run

```sh
cargo check --workspace --locked
cargo run -p usf-content-example
```

The example demonstrates authored components, a resource, a query system, a plugin, schedule registration, world spawning, and an app update through the USF crate names.
