# USF ECS and App TODO

This is a coverage checklist, not an implementation sequence. A checked item means the content-facing mechanism exists in the current `usf-ecs` / `usf-app` surface. The small content example covers representative use, not every checked method. Open items are still to be designed and implemented. Backend memory-management internals remain private unless a safe content-facing need is identified.

## Working today

- [x] Pin Bevy ECS and App internally at 0.20.1; content depends on USF crates, not Bevy crates.
- [x] Keep Bevy types out of public re-export lists; wrap core component, resource, entity, world, query, command, event, message, app, and plugin concepts.
- [x] Mark payloads with `#[derive(Component)]`, choose table or sparse storage through a USF component carrier, and register add/insert/discard/remove/despawn hooks.
- [x] Compose tuple and struct bundles with `#[derive(Bundle)]`; spawn one or many through immediate and deferred APIs.
- [x] Read and mutate typed components and resources through systems, world access, checked entity views, and scoped resource access.
- [x] Use opaque entity identities with bits and index access; spawn, batch-spawn, insert, remove, and despawn entities.
- [x] Query one or several component types with mixed read/write access, optional/presence data, `AnyOf`, and the `With`, `Without`, `Added`, `Changed`, and `Or` filters.
- [x] Use exact-one and non-empty query system parameters, combinations, many-entity read iteration, structured entity errors, fixed-size many-fetches, read-only and mutable persistent query state, and parallel whole-query visits.
- [x] Access thread-safe resources and thread-affine local resources from systems.
- [x] Queue common entity/component/resource changes, custom commands, batch spawns, hierarchy changes, messages, and triggered events.
- [x] Register typed buffered messages, global and entity-targeted triggered events, and app-level observer callbacks.
- [x] Track added/changed component and resource state, read component removals with independent per-system cursors, and explicitly mark values changed.
- [x] Use the built-in parent/child hierarchy for attach, detach, and observation.
- [x] Define schedules and system-set labels with USF derives; register systems in standard or authored schedules, compose strict/weak/deferred-ignoring chains, assign sets, attach basic run conditions, and configure current schedules' build diagnostics and deferred synchronization in apps and sub-apps.
- [x] Use `ParamSet`, `SystemState`, and `StaticSystemParam` for current conflict sequencing and manual parameter access.
- [x] Build USF apps and plugins/plugin groups, access their USF world, update/run schedules, request exit, install a runner, and create/update named sub-apps.
- [x] Compile, document, and run a content example using only USF imports. The latest committed addition is `AnyOf` query data (`1762f0c`, pushed to `main`).

## Still to do

### Close the Bevy boundary

- [ ] Remove public authoring requirements that force content to name or implement Bevy traits. In particular, `SystemParam` currently has Bevy `SystemParam` as a public supertrait, and `Local<T>` requires Bevy `FromWorld`.
- [ ] Decide and implement the USF-owned contract for custom system parameters and their initialization. A custom derive/builder must generate only USF-facing code at the use site.
- [ ] Decide and implement USF-owned initialization for `Local<T>` rather than requiring backend `FromWorld` for custom initialization.
- [ ] Audit every public trait, generic bound, associated type, derive expansion, and rustdoc signature for backend types. Keep necessary backend bridges private or explicitly hidden and prove content can use the mechanism without a Bevy path.
- [ ] Keep the distinction explicit: Bevy is the chosen substrate; no promise of swapping engines is being made.

### Components, resources, and identity

- [ ] Expose required-component behavior and other safe component registration/lifecycle mechanisms Bevy 0.20.1 supports.
- [ ] Decide whether payload-as-USF-carrier adequately covers component identity, registration, reflection, and storage semantics; document the invariants and close any demonstrated gaps.
- [ ] Add the missing safe entity lifecycle operations that content needs, including entity remapping/cloning and reserved-entity workflows where they are useful through USF types.
- [ ] Cover safe typed component/resource registration and inspection without exposing component IDs or other backend internals.
- [ ] Review local-resource semantics, including non-send access and explicit initialization, through only USF contracts.

### Queries and change detection

- [x] Add structured per-entity query errors and fixed-size read/write many-fetches; read many-iteration preserves request order and reports each missing or non-matching entity.
- [ ] Add the remaining useful read/write query operations: unique-many access, parallel many-entity visits, batching controls, and a safe mutable many-entity cursor (Bevy exposes this as a borrow-shrinking cursor, not a standard iterator).
- [ ] Add sorted/contiguous query iteration where the backend offers it and the semantics can be represented without exposing backend iterator types.
- [x] Add separate persistent read-only and mutable query states, with basic many-entity and individual access.
- [ ] Complete `QueryState` manual-tick, refresh/access operations needed for queries outside ordinary system parameters.
- [ ] Add an authored query builder for runtime-composed query shapes if it can remain typed enough to preserve access checking; otherwise record the specific dynamic use case that needs another contract.
- [ ] Expose change-detection details content needs (for example last-changed information and explicit tick behavior) through USF-owned wrappers.
- [ ] Decide whether generic `Ref<T>`/change-detection wrappers are part of the promised public surface and implement them consistently for components and resources.

### Commands, events, messages, and relationships

- [ ] Give observers and relationships their own concept-owned module surfaces; observer registration currently lives on `usf_app::App`, while hierarchy operations are mixed into `world` and `commands`.
- [ ] Cover safe command-queue operations and common deferred entity operations beyond the current convenience set.
- [ ] Preserve deferred semantics while adding try/return-value variants for queued operations where callers need success information.
- [ ] Add event/observer conditions, direct entity-scoped observer registration/removal, observer identity, and supported trigger-target patterns.
- [ ] Complete message cursor management and explicit message maintenance/clearing operations.
- [ ] Decide and implement general authored relationship types; current hierarchy helpers only cover the built-in parent/child relationship.
- [ ] Add relationship traversal and propagation contracts and define their behavior on reparenting, despawn, and stale targets.
- [ ] Keep events, buffered messages, commands, and relationships distinct in ownership and lifecycle semantics.

### Systems and schedules

- [ ] Cover authored system adapters/combinators, exclusive-world systems, reusable system registration/handles, and explicit system execution with USF inputs/results.
- [ ] Complete system-parameter families and conflict control without putting every mechanism into one `system/param.rs` owner.
- [x] Add schedule build settings for ambiguity/hierarchy reporting, deferred insertion policy, short names, and set reporting. Apps and sub-apps apply them only to schedules present at configuration time.
- [ ] Add equivalent retained/default controls for schedules created later, if a concrete content use case needs that behavior.
- [ ] Expose executor selection and schedule stepping where supported, with feature-aware single-threaded and multi-threaded behavior.
- [ ] Complete set-level before/after/ambiguous-access configuration and condition composition for all schedule/system configuration forms.
- [ ] Expose supported schedule graph diagnostics and execution-order inspection through USF-owned output types.
- [ ] Cover fixed-update timing and schedule lifecycle/control in `usf-app` without leaking backend labels or schedule objects.

### World and app facilities

- [ ] Finish the safe `WorldRef` / `WorldMut` surface: entity lookup/reservation, component/resource operations, entity maps/remapping, and world lifecycle operations that content can justify.
- [ ] Cover app lifecycle and host controls still absent from `App`: task-pool setup, panic/error policy, schedule configuration, startup/shutdown behavior, and sub-app extraction/ownership.
- [ ] Review plugin readiness, finish, and cleanup behavior against the backend lifecycle; expose explicit status/results instead of relying on hidden or surprising timing.
- [ ] Cover supported app feature flags consistently and document which backend features are enabled by default versus opt-in.

### Reflection and reusable data

- [ ] Implement a USF reflection/type-registration contract rather than treating the forwarded `reflection` feature as surface coverage.
- [ ] Add safe dynamic component/resource inspection and operations if reflection is enabled; keep backend type registries and IDs private.
- [ ] Decide whether reusable entity/component templates are needed; if so, expose them as USF-authored templates with explicit clone/remap behavior.
- [ ] Review serialization, dynamic registration, async execution, tracing, hotpatching, and debug features individually; either expose a useful USF contract or mark the backend capability intentionally private with a reason.

### Content example and coverage record

- [ ] Expand the example to demonstrate each newly supported mechanism family while keeping it small enough to read as authored content.
- [ ] For each open item above, either implement it, close it with a concrete backend-private rationale, or record the specific unmet content use case. Do not equate feature forwarding or successful compilation with API coverage.
- [ ] Re-run workspace formatting, compilation, docs, and the example after each coherent batch; avoid adding tests unless a specific invariant warrants one.
- [ ] Keep this checklist and `usf-ecs-bevy-surface.md` synchronized with the actual public API.
