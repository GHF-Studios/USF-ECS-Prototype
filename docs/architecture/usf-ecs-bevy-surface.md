# USF ECS and App Surface

For the current implementation checklist, see
[`usf-ecs-todo.md`](usf-ecs-todo.md).

## Boundary promise

Ordinary built-in content uses USF-owned names, traits, derives, types, and functions. `usf-ecs` and `usf-app` implement that surface with the pinned Bevy 0.20.1 crates. Their normal preludes do not re-export Bevy APIs; a `#[doc(hidden)]` support path remains public where proc-macro expansion needs backend trait and type paths. The common component, bundle, resource, query, entity-command, and schedule composition shapes now follow Bevy closely: payloads spawn directly, immediate and deferred spawn return mutable entity handles, resources insert directly, systems use `Query<&T, F>` / `Query<&mut T, F>`, and one generic `add_systems` path accepts built-in and authored schedule labels with fluent chain/set/order/condition configuration. Built-in schedule values such as `Update` and the common resource, message, removal, and query-presence conditions are available directly from the USF app prelude. Conditions cover table and sparse component storage and include Bevy-shaped boolean composition, negation, and condition-result change detection. System authoring includes input associated types, common value/reference inputs, custom input derives and conversion bridges, fluent input/output adapters, and manual system initialization/execution against USF world handles. A custom `SystemParam` derive delegates the backend fetch/access contract and custom builder state without requiring content to name its trait path; `ParamBuilder::of` covers ordinary field initialization. Query authoring includes named composed views through `#[derive(QueryData)]` and optional mutable mapping; its ordinary marker traits no longer expose backend-associated types. Custom fetch/access semantics and configurable query-builder helpers remain gaps. Query change inspection is available through USF `Ref<T>`, `Mut<T>`, and `ChangeTick` types, with a world-issued maintenance token for manually managed systems. App task-pool setup is available through USF-owned configuration and plugin types, so content does not import `bevy_app` or `bevy_tasks`. Several lifecycle, relationship, reflection, and app APIs also remain open as listed in the checklist. The example covers custom parameters, named query data, a custom input conversion, change-aware query items, condition composition, piping, mapping, and manual borrowed-input execution; it remains a compact sample, not exhaustive parity proof. The boundary is maintained against this exact backend version and reviewed when the pin changes.

The goal is mechanism coverage, not copying backend implementation types whose purpose is internal bookkeeping. The inventory below names the public mechanism families to design against. It is not a claim that every family is implemented yet; the status table distinguishes working coverage from open areas so omissions stay visible. Optional parameters work through `Option<P>` when `P` is a USF system parameter; `If<P>` marks a parameter failure as a system skip. `SystemName` and `SystemChangeTick` expose system diagnostics through USF strings and ticks without exposing backend metadata types; `SystemName` may return a placeholder while the opt-in `debug` feature is disabled. Custom deferred buffers implement `SystemBuffer` and receive only USF world views. These parameter paths are exercised in the content example.

### Deferred-buffer ownership invariant

Each `Deferred<T>` parameter owns one system-local `T` buffer initialized through `FromWorld`. Systems mutate that buffer while running; its `queue` callback runs at the backend's deferred synchronization point with USF `DeferredWorld`, and its `apply` callback runs when deferred work is explicitly applied with exclusive USF `WorldMut`. Implementations must keep work in the buffer until their callback processes it and should keep synchronization-time work short.

### Entity clone and remap contract

`WorldMut::clone_entity` clones one live entity into the same world. A payload component is skipped by default unless its `ComponentType::CLONE_BEHAVIOR` opts into a supported policy; `#[component(clone_behavior = "clone")]` delegates to that payload's `Clone` implementation. Entity references are never guessed from arbitrary payload data: component authors mark fields with `#[entities]`, and the field type must implement `MapEntities`. The clone operation maps the source entity to its new identity before writing cloned component payloads, so marked self-references point to the clone. Other references are preserved unless the same mapper already knows their destination. This contract does not promise cloning an entity graph or remapping between worlds.

## Authoring concepts and ownership

### System-input conversion invariant

The system function's first parameter is its accepted input shape; the caller's `System::run` input can be a different `SystemInput`. `FromInput<Source>` converts the source's inner value into the function input's inner value. Content owns that conversion implementation. `#[derive(FromInput)]` with one `#[from_input(SourceInput)]` attribute emits only the hidden substrate bridge, so the public implementation stays in USF terms while ordinary function-system construction retains Bevy's conversion behavior.

### Derived query-data invariant

`#[derive(QueryData)]` treats a named struct as a zero-value query descriptor: each field type is an existing USF query-data shape, and each field declares one part of the composed access. The derive generates separate `NameItem<'w, ...>` and, with `#[query_data(mutable)]`, `NameMutItem<'w, ...>` values for fetched data. `QueryData` and `MutableQueryData` are marker traits without backend-associated types. Generated and built-in implementations use explicitly hidden bridge traits; custom fetch/access implementations remain an advanced substrate-facing extension and are not part of ordinary content authoring.

`QueryParamBuilder` keeps the descriptor's data shape fixed and adds runtime `with`, `without`, and typed filter constraints during parameter-state construction. This supports reusable system parameters whose target subset is configured at composition time while leaving the fetched Rust item type statically known. It does not accept component IDs or dynamically add data fields.

| USF module | Owns |
| --- | --- |
| `component` | Partial: explicit payload marker, storage selection, typed carrier, lifecycle hooks, Bevy-style required-component registration with default or authored constructors, typed registration-state inspection, and the USF `Disabled` marker; hook/configuration inspection and reflection remain open |
| `resource` | Implemented baseline: shared and local resources, typed system access, direct insertion, and default or world-dependent closure initialization that preserves existing values; optional `FromWorld` trait parity is not provided |
| `entity` | Partial: opaque identity, round-trip bits and index, unique entity collection for safe targeted query visits, entity maps/remappers and explicit field mapping; same-world single-entity cloning, component clearing, and world-issued reserved identities with explicit materialization are available, while linked graphs and cross-world mapping remain open |
| `bundle` | Partial: direct component payloads and tuples, explicit carrier tuples, plus `#[derive(Bundle)]` for authored structs |
| `query` | Partial: Bevy-shaped reference data and filters, `AnyOf`, optional/presence data, exact-one/nonempty parameters, derived named query views over supported fields, runtime typed filter builders for a fixed query-data shape, combinations, structured entity errors, fixed-size many-fetches, duplicate-safe many cursors and unique-many visits through `UniqueEntities` in systems and persistent read/mutable states, read-only/mutable persistent query state with explicit archetype refresh, shared-borrow manual iteration and lookup for read-only state, sorted system and read-state results through USF items (using a temporary vector), and parallel whole-query visitation; custom fetch/access authoring, direct contiguous/sorted entity-slice access, and parallel targeted scheduling controls remain open |
| `commands` | Partial: deferred common mutations, checked deferred entity lookup, chainable entity-scoped spawn/clear helpers, batch spawning/insertion/removal, custom commands, entity-local observer registration, and typed registered-system registration/execution; deferred batch handles and advanced command APIs remain open |
| `message` | Partial: typed buffered messages, typed queue-local IDs, read-with-ID cursors, unread length/emptiness, cursor clearing, batch/default writes, explicit queue clearing, and reader/writer system parameters; broader queue lifecycle controls remain open |
| `event` | Partial: typed global and targeted triggered events |
| `observer` | Partial: world/app/sub-app registration for global and targeted authored events returns world-scoped observer IDs with removal; immediate/deferred entity-local callbacks are also available for targeted events. Observer conditions and broader trigger-target patterns remain open |
| `relationship` | Partial: the built-in parent/child hierarchy supports immediate and deferred attach/detach plus parent/child observation; authored relationship types, traversal and propagation remain open |
| `change_detection` | Partial: `Added`/`Changed` filters, change-aware `Ref`/`Mut` accessors, USF `ChangeTick`, world-issued periodic maintenance tokens, explicit marking and per-system removal cursors; manual tick-based query-state control remains open |
| `world` | Partial: typed entity/component/resource access and mutation, mutable spawn handles, scoped resource access, typed registration and registration-state inspection, custom disabling-component registration, tracking windows, checked entity views, and filtered bulk despawning; dynamic registration and many world operations remain open |
| `schedule` | Partial: standard phases, authored labels/sets, one generic App/SubApp registration and stepping surface, set-based removal with Bevy cleanup policies, strict/weak/deferred chain modes, fluent strict/weak/deferred-ignoring before/after ordering, ambiguity allowances, shared/distributive run conditions, boolean condition composition, negation, condition-result change detection, and read-only schedule snapshots with system counts, initialized execution order, hierarchy/dependency edge counts, and detected conflict-pair counts; build diagnostics/deferred synchronization apply to schedules currently present, and existing schedules support feature-aware single-/multi-thread executor selection; stepping controls, named graph/access detail, and retained future-schedule defaults remain open |
| `system` | Partial: value/reference/custom inputs, USF-authored `FromInput` conversions with a derived backend bridge, `IntoSystem` conversion and adapters, world-created mutable input through a USF `FromWorld` contract, fresh one-shot and manual execution, USF-initialized local state, custom composed parameters and delegated builders through USF derives, typed query-filter configuration within custom parameter builders, sequenced conflicting parameters and manually fetched system state, plus typed world-registered system IDs with persistent state, explicit execution and unregister/recovery (also forwarded by App/SubApp); zero-sized cached registration/run/unregister and deferred cached execution/removal are available. Tracked registration and exclusive-world systems remain open |
| `reflection` | Open: backend feature forwarding exists, but no USF reflection contract is implemented |
| `template` | Open: no USF-owned reusable template contract yet |
| `app` (`usf-app`) | Partial: lifecycle state, plugins/groups, runners with post-run cleanup callbacks, exit requests, named sub-apps, typed extraction callbacks, resource insertion/default initialization, system-set cleanup with USF errors, built-in error policies, and task-pool setup with USF-owned thread-allocation options; custom error callbacks, extraction ownership, startup/shutdown parity, and broader app services remain open |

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
- USF-owned derives may generate implementations through a `#[doc(hidden)]` support path in `usf-ecs`; authored source does not name Bevy. The hidden path supports generated code and is not a security boundary.
- Keep backend paths centralized in implementation modules. Public app method signatures, authored source, and generated source refer only to USF types; backend machinery may still appear in hidden trait metadata required by Rust's type system.
- Preserve Bevy's scheduling, access validation, deferred command, and change-detection semantics wherever the USF surface claims equivalence.
- Maintain this capability matrix against Bevy 0.20.1 and update it whenever the backend version changes. “Complete” is not claimed while an author-facing capability is unimplemented or lacks an explicit private/internal rationale.

## Feature selection

Workspace Bevy dependencies are declared without default features so they do not silently override the USF feature boundary. `usf-ecs` defaults to `std`, reflection, async executor, backtrace, and multithreading. `usf-app` defaults to `std`, reflection, error panic hook, async executor, backtrace, and multithreading. The two USF manifests forward the supported Bevy feature flags; features outside those default sets are opt-in. The content example opts into the defaults explicitly so workspace feature unification does not mask a crate's `--no-default-features` behavior.

## Validation

The content example must compile using only USF imports. It demonstrates the ordinary path from component and bundle definitions through app/resource setup, query-driven system execution, and direct schedule inspection. `cargo check --workspace --locked`, `cargo doc --workspace --no-deps`, and the example run are the project-level validation commands. The project does not add a large suite of tests by default; non-obvious invariants belong beside the contract, and focused compiler/example checks should protect only the behavior they actually demonstrate. The example is an import-boundary proof for those exercised paths, not a claim of full Bevy API parity.
