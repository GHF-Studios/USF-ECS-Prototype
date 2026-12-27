# USF ECS and App TODO

This is a coverage checklist, not an implementation sequence. A checked item means the content-facing mechanism exists in the current `usf-ecs` / `usf-app` surface. The small content example covers representative use, not every checked method. Open items are still to be designed and implemented. Backend memory-management internals remain private unless a safe content-facing need is identified.

## Working today

- [x] Pin Bevy ECS and App internally at 0.20.1; content depends on USF crates, not Bevy crates.
- [x] Keep Bevy types out of public re-export lists; wrap core component, resource, entity, world, query, command, event, message, app, and plugin concepts.
- [x] Register a USF `Disabled` marker as the default query exclusion in `App` and `SubApp` worlds; explicitly mentioning it in a query makes disabled entities inspectable, and content can register another disabling marker on a world.
- [x] Mark payloads with `#[derive(Component)]`, choose table or sparse storage through a USF component carrier, and register add/insert/discard/remove/despawn hooks.
- [x] Compose tuple and struct bundles with `#[derive(Bundle)]`; immediate spawn returns a mutable entity handle, and deferred spawn returns a chainable entity command handle.
- [x] Read and mutate typed components and resources through systems, world access, checked entity views, and scoped resource access.
- [x] Use opaque entity identities with bits and index access; spawn, batch-spawn, insert, remove, and despawn entities.
- [x] Use Bevy-shaped query syntax (`Query<&T>` / `Query<&mut T>`) for one or several component types, mixed tuples, optional/presence data, `AnyOf`, and `With`, `Without`, `Added`, `Changed`, and `Or` filters.
- [x] Use exact-one and non-empty query parameters, read/write combinations, ordered many-entity access with structured errors, fixed-size many-fetches, read-only and mutable persistent query states, and parallel whole-query visits. Mutable many-entity iteration is a borrow-shrinking cursor because the backend does not expose it as an ordinary iterator.
- [x] Access thread-safe resources and thread-affine local resources from systems.
- [x] Use optional `Option<P>` parameters, skipped-system `If<P>`, and system name/change-tick metadata through USF imports.
- [x] Define custom deferred system buffers through `SystemBuffer` and `Deferred<T>`, initialized with the USF `FromWorld` contract and applied through USF `WorldMut` / `DeferredWorld`.
- [x] Queue common entity/component/resource changes, custom commands, batch spawns, hierarchy changes, messages, and triggered events. `Commands::spawn(...).insert(...).id()` and checked `Commands::get_entity` are supported; deferred batch spawn still returns no per-entity handles.
- [x] Register typed buffered messages, global and entity-targeted triggered events, and app-level observer callbacks. Readers expose unread length/emptiness and cursor clearing; writers support batches.
- [x] Track added/changed component and resource state, read component removals with independent per-system cursors, and explicitly mark values changed. System and world resource handles expose last-change ticks through USF `ChangeTick` values.
- [x] Use the built-in parent/child hierarchy for attach, detach, and observation.
- [x] Define schedules and system-set labels with USF derives; use generic `add_systems`, `init_schedule`, and `run_schedule` paths for built-in or authored labels; expose Bevy-shaped built-in label values such as `Update`; compose strict/weak/deferred-ignoring chains, assign sets, add before/after ordering and run conditions, and configure schedules and sets in apps and sub-apps. Include Bevy's common run-once, resource, message, removal, and query-presence conditions. Removed duplicate “add chained / add to set / add if” methods in favor of fluent composition.
- [x] Use `ParamSet`, `SystemState`, and `StaticSystemParam` for current conflict sequencing and manual parameter access.
- [x] Build USF apps and plugins/plugin groups, access their USF world, update/run schedules, request exit, install a runner, and create/update named sub-apps.
- [x] Compile, document, and run a small content example using only USF imports; it defines a bundle, inserts a resource, advances two bodies through a query, and directly invokes schedules for a deterministic run.

## Still to do

### Close the Bevy boundary

- [x] Remove ordinary authoring requirements that force content to name or implement Bevy traits. Authored system parameters use the USF derive; `SystemParam` retains a hidden backend supertrait in its Rust bound because the chosen scheduler requires it, but ordinary source neither names nor implements it manually.
- [x] Add a USF-owned `#[derive(SystemParam)]` for custom composed parameters. It generates access/state/fetch delegation through the hidden backend path without a direct content dependency on `bevy_ecs`, and `#[system_param(builder)]` delegates custom builder state through its fields. `ParamBuilder::of` supports ordinary field initialization.
- [x] Give `Local<T>` a USF-owned `LocalState` initialization contract. `Default` is automatic and custom initialization receives `WorldMut`.
- [x] Match Bevy's `SystemInput` associated types and wrapping contract, with USF forms of `In`, `InRef`, `InMut`, `StaticSystemInput`, optional/tuple inputs, and a derive for single-field custom input wrappers.
- [x] Expose stateful system conversion, input/output piping, output mapping, pre-supplied mutable input, initialization, execution, and read-only execution through USF-facing traits and `WorldMut`/`WorldRef`.
- [x] Run fresh one-shot systems with or without caller input through `WorldMut`; system-local state is initialized for that call and then discarded, separate from registered systems whose state persists.
- [x] Add `FromInput` conversion authoring for input-bearing systems. Content implements the USF conversion contract and derives the hidden backend bridge with `#[from_input(SourceInput)]`; the example converts a caller's `usize` into a typed function input. `with_input_from` separately uses a USF `FromWorld` contract and derive-generated backend bridge, preserving Bevy's initialization timing. Runtime query filter builders for custom `SystemParam` fields are available through a fixed, statically typed query data shape.
- [x] Derive named query views by composing supported USF query fields. `#[derive(QueryData)]` emits the read mapping, and `#[query_data(mutable)]` also emits mutable item mapping; content does not name backend traits.
- [x] Keep backend-associated types off the ordinary `QueryData`/`MutableQueryData` marker traits. The derive and built-in shapes implement explicitly hidden bridge traits; advanced custom fetch/access semantics still require that bridge and its substrate types.
- [x] Audit the ordinary authoring and derive boundary for backend types. The complete `bevy_ecs` crate is no longer re-exported; only named backend items required by proc-macro expansion remain in the `#[doc(hidden)]` support module. The content example compiles and runs using only USF imports. This hidden bridge is compile-time support, not a security boundary or an engine-independent abstraction.
- [x] Keep the distinction explicit: Bevy is the chosen substrate; no promise of swapping engines is being made. This is stated in the repository README and the surface boundary contract.

### Components, resources, and identity

- [x] Support Bevy-style `#[require(Type)]` and `#[require(Type = expression)]` metadata for payload components, including default and custom constructors.
- [ ] Expose safe runtime composition and inspection of component hooks beyond the derive-authored hooks already supported. The five lifecycle hook points are available through `ComponentType` and `#[component(...)]`; reflection and hook-configuration inspection remain separate gaps.
- [ ] Decide whether payload-as-USF-carrier adequately covers component identity, registration, reflection, and storage semantics; document the invariants and close any demonstrated gaps.
- [ ] Add the missing safe entity lifecycle operations that content needs, including entity remapping/cloning and reserved-entity workflows where they are useful through USF types. Same-world single-entity cloning and explicit payload remapping now work; worlds can reserve IDs and later materialize them with a bundle or empty entity; entity component clearing and filtered bulk despawning are available. On app-owned worlds, bulk despawn must use a content filter because the backend also stores internal entities there. Graph/linked cloning and cross-world remapping remain open.
- [x] Clone one live entity into the same world with explicit component clone policy and marked entity-reference remapping. References not included in the clone map remain unchanged; this is not cross-world cloning.
- [ ] Cover safe typed component/resource registration and inspection without exposing component IDs or other backend internals. World views can explicitly register component and resource types and report registration state; hook/configuration inspection remains open.
- [x] Review local-resource semantics, including non-send access and explicit initialization, through only USF contracts. World, app, and sub-app surfaces support default and world-dependent closure initialization without replacement; no custom `FromWorld` trait is needed for this baseline.

### Queries and change detection

- [x] Add structured per-entity query errors and fixed-size read/write many-fetches; read many-iteration preserves request order and reports each missing or non-matching entity.
- [x] Add ordered read/write many-entity access and fixed-size many-fetches. Mutable many-entity access is available through a safe borrow-shrinking cursor, not a standard iterator.
- [x] Add parallel visits over explicitly requested entity collections. Read-only queries support arbitrary entity slices and deduplicated sets; mutable queries require a deduplicated set to rule out aliasing. All parallel query iterators expose USF-owned batching strategies and per-task initialization; per-entity failures remain structured results.
- [x] Add sorted query iteration where the semantics can be represented without exposing backend iterator types. System queries and persistent read-only states can sort authored items with `iter_sorted_by` or `iter_sorted_by_key`; these methods collect a temporary vector, which keeps the public API entirely in USF types.
- [ ] Add direct contiguous query access if it can be represented without exposing backend iterator types or relying on payload layout guarantees. The current storage wrapper cannot expose payload slices safely as a direct backend slice.
- [x] Add separate persistent read-only and mutable query states, with basic many-entity and individual access.
- [ ] Complete `QueryState` manual-tick and access-introspection operations needed for queries outside ordinary system parameters. Read-only state now supports manual shared-borrow iteration and lookup after explicit archetype refresh; mutable state still uses auto-refreshing exclusive access.
- [x] Add an authored query builder for runtime filter composition on a fixed statically typed query data shape. The builder only exposes USF component/filter types; it cannot change the query item's data shape or accept component IDs.
- [x] Expose `Ref<T>` / `Mut<T>`-shaped component query items and USF-owned `ChangeTick` values; component, resource, and local-resource handles expose added/changed checks and last-changed ticks.
- [x] Expose world-issued periodic change-tick maintenance tokens and pass them to manually managed systems without exposing backend tick internals. Query-state manual-tick behavior remains open.

### Commands, events, messages, and relationships

- [x] Place observer registration and hierarchy/relationship operations in dedicated concept-owned modules while retaining convenient `App`, `World`, and command methods.
- [ ] Cover safe command-queue operations and common deferred entity operations beyond the current convenience set. Checked deferred entity lookup, batch insert/removal, and chainable entity clearing are available; commands can register and queue execution of typed systems, including cached zero-sized systems. Deferred result handles and additional operations remain open.
- [ ] Preserve deferred semantics while adding try/return-value variants for queued operations where callers need success information.
- [ ] Add event/observer conditions and supported trigger-target patterns. World, app, and sub-app APIs register global or targeted observers and return a world-scoped `ObserverId` that can be removed; EntityMut and deferred EntityCommands also attach payload callbacks to targeted entity events. Observer conditions and broader trigger patterns remain open.
- [x] Complete common message cursor operations, read-with-ID access, typed write IDs, and explicit queue clearing. Readers expose unread length/emptiness and cursor clearing; writers support batches and default values.
- [x] Establish the first authored one-to-many relationship contract: source and target payloads are ordinary USF components, lifecycle hooks maintain their reverse association, and the private carrier implements Bevy's native relationship traits.
- [ ] Expand relationship traversal and propagation beyond direct source/target lookup; define their behavior on reparenting, despawn, and stale targets.
- [x] Mirror common relationship composition and lookup through USF `add_related` and `related` APIs, including deferred entity commands and explicit storage variants.
- [ ] Keep events, buffered messages, commands, and relationships distinct in ownership and lifecycle semantics.

### Systems and schedules

- [ ] Cover authored system adapters/combinators beyond fluent scheduling. `exclusive_system` adapts a `fn(&mut WorldMut)` into a normal configurable schedule system; worlds, apps, and sub-apps can register typed systems; worlds can run them repeatedly with typed USF inputs/results and persistent local state, then unregister and keep running the removed system with that state. Fresh one-shot runs with/without input are also available. Per-world cached registration/run/unregister now works for zero-sized system types, and commands can queue cached runs/removal. Tracked registration returns a USF-owned strong `SystemHandle` with automatic app cleanup and explicit standalone-world cleanup.
- [ ] Complete system-parameter families and conflict control without putting every mechanism into one `system/param.rs` owner.
- [x] Add schedule build settings for ambiguity/hierarchy reporting, deferred insertion policy, short names, and set reporting. Apps and sub-apps apply them only to schedules present at configuration time.
- [ ] Add equivalent retained/default controls for schedules created later, if a concrete content use case needs that behavior.
- [ ] Expose executor selection and schedule stepping where supported, with feature-aware single-threaded and multi-threaded behavior. Apps and sub-apps can select single-threaded or (when enabled) multi-threaded execution for schedules already present; stepping controls remain open.
- [x] Remove systems from an authored set in a built-in or custom App/SubApp schedule using Bevy's cleanup policies and USF-owned errors.
- [x] Support fluent system and set configuration for strict, deferred-ignoring, and weak before/after ordering, per-set ambiguity allowances, pairwise schedule ambiguity suppression, shared run conditions, and distributive run conditions.
- [x] Add Bevy-shaped boolean run-condition composition (`and_then`, eager/short-circuiting AND/OR/NAND/NOR, XOR/XNOR), negation, and changed-result conditions. Common component-presence/removal conditions cover both table and sparse storage.
- [ ] Expose supported schedule graph diagnostics and execution-order inspection through USF-owned output types. Apps/sub-apps can copy out system count, initialized execution order, hierarchy/dependency edge counts, and detected conflict-pair count; named graph edges, set membership, per-system access detail, and build reports remain open.
- [x] Document fixed-update timing and direct schedule execution in `usf-app` without leaking backend labels or schedule objects. `App::update` runs the main schedule once, whose fixed loop can run `FixedUpdate` zero or more times; direct `run_schedule(FixedUpdate)` runs exactly once outside that accumulator. Sub-app update and direct schedule execution are distinguished too.

### World and app facilities

- [ ] Finish the safe `WorldRef` / `WorldMut` surface: complete entity maps/remapping and world lifecycle operations that content can justify. Entity lookup/reservation, typed component/resource operations and resource change inspection, required-component registration, entity maps/remapping, world clear operations, and targeted entity payload access with change-aware `get_ref`, closure-scoped reborrowing, read-only conversion, and `insert_if_new` are present.
- [x] Match the core immediate-spawn handle shape: `WorldMut::spawn` and `spawn_empty` return a mutable entity handle, and `get_entity_mut` reports stale identities through a USF-owned error.
- [ ] Cover app lifecycle and host controls still absent from `App`: startup/shutdown behavior and sub-app extraction/ownership. Task-pool setup is exposed by USF-owned `TaskPoolPlugin`, `TaskPoolOptions`, and `TaskPoolThreadAssignmentPolicy`; app/sub-app component and resource ambiguity controls, pairwise schedule ambiguity suppression, and required-component registration with explicit storage choices are exposed over authored payloads; sub-app extraction is configurable with read-only source and mutable target world views; app and sub-app resource insertion/default/world-dependent initialization helpers are now exposed.
- [x] Select a built-in error policy for fallible systems, run conditions, commands, and observers. Custom per-error callbacks remain open.
- [x] Review plugin readiness, finish, and cleanup behavior against the backend lifecycle; expose explicit status/results instead of relying on hidden or surprising timing. `lifecycle_state` reports waiting/ready/finished/cleaned, and the runner calls cleanup after it returns (including the default one-update runner) while cleanup callbacks receive the live USF app.
- [x] Forward supported Bevy ECS/App feature flags through USF crate features and document defaults: `usf-ecs` enables `std`, reflection, async executor, backtrace, and multithreading by default; `usf-app` enables those plus its error panic hook. Other supported flags are opt-in.

### Reflection and reusable data

- [ ] Implement a USF reflection/type-registration contract rather than treating the forwarded `reflection` feature as surface coverage.
- [ ] Add safe dynamic component/resource inspection and operations if reflection is enabled; keep backend type registries and IDs private.
- [ ] Decide whether reusable entity/component templates are needed; if so, expose them as USF-authored templates with explicit clone/remap behavior.
- [ ] Review serialization, dynamic registration, async execution, tracing, hotpatching, and debug features individually; either expose a useful USF contract or mark the backend capability intentionally private with a reason.

### Content example and coverage record

- [x] Keep a compact executable example demonstrating the current authoring surface, including direct payload bundles/resources and Bevy-shaped built-in query data.
- [x] Keep broad API inventory out of the runnable example; the example is an import-boundary proof for everyday component, bundle, resource, query, system, and schedule composition, not a test suite.
- [ ] For each open item above, either implement it, close it with a concrete backend-private rationale, or record the specific unmet content use case. Do not equate feature forwarding or successful compilation with API coverage.
- [x] Re-run scoped formatting, compilation, docs, and the example after each coherent batch; avoid adding tests unless a specific invariant warrants one.
- [x] Keep this checklist and `usf-ecs-bevy-surface.md` synchronized with the actual public API. The task-pool host seam is now represented in both documents; the remaining unchecked items describe current gaps.
