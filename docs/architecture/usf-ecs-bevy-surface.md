# USF ECS and App Surface

For the current implementation checklist, see
[`usf-ecs-todo.md`](usf-ecs-todo.md).

## Boundary promise

Ordinary built-in content uses USF-owned names, traits, derives, types, and functions. `usf-ecs` and `usf-app` implement that surface with the pinned Bevy 0.20.1 crates, and neither crate publicly re-exports a Bevy type, trait, macro, module, or crate. This is not yet a complete Bevy-independent extension seam: some public traits expose hidden backend-associated types or directly require backend traits, so custom system parameters and a few initialization/extension cases still require Bevy knowledge. The example proves the built-in authoring path is Bevy-free; it does not prove all extensions are. The boundary is maintained against this exact backend version and reviewed when the pin changes.

The goal is mechanism coverage, not copying backend implementation types whose purpose is internal bookkeeping. The inventory below names the public mechanism families to design against. It is not a claim that every family is implemented yet; the status table distinguishes working coverage from open areas so omissions stay visible.

## Authoring concepts and ownership

| USF module | Owns |
| --- | --- |
| `component` | Implemented: explicit payload marker, storage selection, typed carrier and add/insert/discard/remove/despawn hooks |
| `resource` | Implemented: shared resources, local resources and typed system access |
| `entity` | Implemented: opaque identity, round-trip bits and index |
| `bundle` | Implemented: tuples plus `#[derive(Bundle)]` for authored structs |
| `query` | Partial: mixed read/write tuples, `AnyOf` and common filters, optional/presence data, exact-one/nonempty parameters, combinations, structured entity errors, fixed-size many-fetches, borrow-checked mutable many cursor, read-only/mutable persistent query state and parallel whole-query visitation; unique-many, builders, contiguous/sorted and parallel scheduling controls remain open |
| `commands` | Partial: deferred common mutations, entity-scoped helpers, batch spawning and custom commands; advanced command APIs remain open |
| `message` | Partial: typed buffered messages and reader/writer system parameters |
| `event` | Partial: typed global and targeted triggered events |
| `observer` | Partial: app-level callbacks for global and targeted authored events; observer conditions and entity-local registration remain open |
| `relationship` | Partial: the built-in parent/child hierarchy supports immediate and deferred attach/detach plus parent/child observation; authored relationship types, traversal and propagation remain open |
| `change_detection` | Partial: `Added`/`Changed` filters, added/changed accessors, explicit marking and per-system removal cursors; explicit ticks remain open |
| `world` | Partial: typed entity/component/resource access and mutation, scoped resource access, tracking windows, cleanup and checked entity views; dynamic registration and many world operations remain open |
| `schedule` | Partial: standard phases, authored labels/sets, strict/weak/deferred chain modes, run conditions and set/condition composition, plus build diagnostics/deferred synchronization configured on schedules currently in apps and sub-apps; executors, stepping, runtime diagnostics, and retained defaults for future schedules remain open |
| `system` | Partial: system input, local state, sequenced conflicting parameters and manually fetched system state; custom parameter builders and advanced system control remain open |
| `reflection` | Open: backend feature forwarding exists, but no USF reflection contract is implemented |
| `template` | Open: no USF-owned reusable template contract yet |
| `app` (`usf-app`) | Partial: lifecycle, plugins/groups, runners, exit requests and named sub-apps; extraction and broader app services remain open |

These are API ownership boundaries, not claims that each backend feature maps one-to-one to a new USF abstraction. System-parameter injection is an implementation mechanism: `Query`, `Commands`, message access, removal tracking, and other public parameter types are defined beside their concepts and privately implement the backend parameter contract.

## Backend capability inventory

### `bevy_ecs`

- **World and storage:** worlds, entity allocation/identity, component/resource registration and access, bundles, spawning, batch spawning, entity disabling, archetype and storage internals, deferred world access, filtered resources, world/entity errors, cloning and entity remapping.
- **Data and lifecycle:** components, storage strategies, required components, component lifecycle, resources, change detection, names, bundle operations, templates, typed entity sets/maps, labels and interning.
- **Query:** arbitrary query data, filters, access conflict checking, builders, query state, normal/contiguous/sorted/many/combination/parallel iteration, query errors, and world-query extension points.
- **Mutation and communication:** commands, custom entity commands, command queues, buffered messages and their readers/writers/cursors/maintenance, triggered events, event patterns and targets.
- **Reaction and relation:** observers and observer conditions, relationships and relationship queries, hierarchy, traversal, propagation, and entity cloning/remapping.
- **Execution:** systems and system parameters, inputs, local state, adapters/combinators, system registry, run conditions, schedules, sets, ordering/configuration, executors, stepping, deferred application, ambiguity/error reporting, and schedule labels.
- **Optional integrations:** reflection and dynamic operations; async execution, multithreading, tracing, hotpatching, serialization, debug support, location tracking, and critical-section support.
- **Backend-only machinery:** unsafe cells, raw pointers, archetype/table/sparse-set memory layout, component IDs, and other bookkeeping remain private unless a safe content-facing need is identified. Their capabilities still have an explicit owner above.

### `bevy_app`

Apps, plugins and plugin groups, main schedule labels, startup/shutdown and lifecycle, schedules and sub-apps, runners, task-pool setup, panic/error handlers, terminal control, hierarchy propagation, hotpatching, and supported app feature flags.

## Implementation rules

- Replace `system_param.rs` with concept-owned modules; no public authoring concept is placed in a module solely because Bevy calls it a system parameter.
- Separate `Resource` from `Component` and expose complete query data/filter behavior rather than a single-component special case.
- Add a `usf-ecs-macros` proc-macro crate for USF-owned derives. Macro expansions may use a documented hidden support module in `usf-ecs`; authored source does not name Bevy.
- Keep backend paths centralized in implementation modules. Public app method signatures, authored source, and generated source refer only to USF types; backend machinery may still appear in hidden trait metadata required by Rust's type system.
- Preserve Bevy's scheduling, access validation, deferred command, and change-detection semantics wherever the USF surface claims equivalence.
- Maintain this capability matrix against Bevy 0.20.1 and update it whenever the backend version changes. “Complete” is not claimed while an author-facing capability is unimplemented or lacks an explicit private/internal rationale.

## Validation

The content example must compile using only USF imports and exercise representative items from each author-facing family. `cargo check --workspace --locked`, `cargo doc --workspace --no-deps`, and the example run are required after the surface change. The project does not add a large suite of tests by default; each non-obvious invariant is documented beside the contract and validated through focused executable examples or compiler checks.
