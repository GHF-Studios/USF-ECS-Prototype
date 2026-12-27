# USF TODO — Cross-Prototype Research Draft

**Status:** Candidate research and discussion checklist, 27 December 2026. This is not an approved architecture or implementation sequence. It is intentionally broader than `usf-ecs-todo.md`: that file tracks ordinary ECS/App authoring coverage, while this one tracks whether the USF concepts, content surface, composition, runtime, and neighboring GHF systems fit together.

**Progress calibration:** the user’s rough estimate is that the Bevy-facing work is about 95% done and the USF work about 15% done. These are directional judgments, not metrics. The important implication is that substrate coverage is no longer a useful proxy for USF completeness; the remaining center of effort is meaning, authoring, composition, and coherent runtime behavior.

**Scope calibration:** the near-term simulation work can stay within one active Scale, one timeline, and flat spacetime geometry. Those are operating limits for the proof, not permission to bake them in as universal Core truths. Scale remains a day-one design concern: identity, Field addresses, hierarchy, relation scope, validity, and representation must be examined for what a later multi-scale Universe would require, while actual multi-scale execution can wait. Deep single-scale capability is itself a major goal and may support complex games without portals, branching time, or relativistic geometry.

An item is complete only when its meaning is explicit, the relevant current code and research have been checked, and the user has accepted the resulting decision where it changes USF meaning. A working implementation alone does not close an ontology question. Do not treat later-stage ideas as a mandate to build them now.

## Research basis and current status

- [x] Read the current USF-ECS checklist, semantic dialect, and public-surface boundary contract. The substrate has broad Bevy ECS/App coverage and a semantic example; its remaining reflection items are not a measure of whole-USF completeness.
- [x] Cross-check the current USF-Core/POC code and the Living Research Map / Proposed Changeset. The current POC composition groups Phenomena, relations, Kernel settings, Classifier configuration, and initial Semantic State, while its inventory and host installation paths remain separately authored. The POC has no explicit Field group in its composition value.
- [x] Record that the current POC Field route is procedural at its source: a Mass Field exposes sphere procedures and the Gravity Kernel copies their mathematical contribution into a Gravity Field. No fixed visualization grid is part of the Field contract. The general relationship, heterogeneous contribution, dependency, and freshness contracts remain open.
- [x] Record that current Classifier/Core contracts do not by themselves establish accepted semantic reality: the Core Classifier can retain evidence and emit a result, while POC content owns acceptance, invalidation, persistence, and coordinated publication.
- [x] Record that the current POC’s one-writer transition is concrete evidence for coherent publication, but it is a content convention, not a Core-wide or USF-ECS-enforced authority guarantee.
- [x] Inspect the USF-ECS example. It proves a viable authoring direction with typed ECS realizations, separate body-property components, procedural Fields, classifier memory, accepted state, and one transition system. It still hand-wires runtime systems after `UniverseComposition::install`; the semantic wrappers do not yet define the complete USF mechanism lifecycle.
- [x] Inspect current Loo Cast and Vapor composition from their manifests and source. Vapor’s graph describes versioned software/content artifacts and slots; the USF Universe graph describes participants and mechanisms inside a simulated reality. Those graphs must not be conflated.
- [x] Record the direct integration mismatch: USF-ECS pins Bevy 0.20.1; Spacetime Engine currently uses Bevy 0.19.1. They cannot directly share Bevy ECS/App types in one Rust process without an explicit version alignment or boundary.
- [x] Record the current neighboring use of “USF”: Spacetime Engine’s `usf` module owns canonical spatial-number algebra and a fixed S-35…S+35 range; its `spatial` module owns runtime projection and scale-slice realization. USF-Core/POC uses USF for a broader simulation ontology and leaves the Universe scale domain associated and content-defined. This may be a useful layering, a naming collision, or both; do not silently assume either.
- [x] Record Vapor’s identity distinction: `VaporId` is stable across versions; `ContentVersionId` identifies an exact artifact version; `ContentReference` may be an unresolved selector. A Vapor dependency edge therefore selects/version-binds software content, not a participant or relation inside a USF Universe.
- [x] Record that Loo Cast presently has both Cargo crate edges and Vapor content edges: Game depends on Engine as Rust code, while the Packagepack composes exact Engine and Game Vapor identities. These are different graphs even when they refer to the same artifacts.
- [x] Record a content-ownership question in Loo Cast: the public `loo-cast-game` crate installs game plugins, while a large `spacetime-engine::game` module currently contains game systems and domains. Decide whether this is intended Engine-owned reusable gameplay machinery, misplaced Game content, or a staged structure before assigning USF content to either artifact.
- [ ] Reconcile the current facts and APIs with the dated Living Map / Stage 1 documents, marking stale descriptions without erasing their research history.

### Coverage map to the Proposed Changeset

| Changeset area | Candidate TODO coverage |
| --- | --- |
| Core boundaries / ECS foundation | 1, 6, 9, 13 |
| Phenomena | 2, 4 |
| Fields | 3 |
| Kernels | 6 |
| Classifiers | 5 |
| Semantic State | 1, 5 |
| Authority and ownership | 2, 6, 9 |
| Scale | 8 |
| Composition and execution | 6, 7, 9 |
| Progressive POC validation | 10 |

This map is a completeness check, not a claim that the Proposed Changeset captures every research question. The long-range map and cross-repository questions add work beyond those ten headings.

## 1. USF meaning and invariants

*Priority: Critical — discuss before designing a broad authoring API.*

- [ ] Define the minimum meaning of a Universe, Universe Definition, Universe State, and a Universe instance. Separate authored law/content, mutable accepted state, runtime realization, and an observer’s projection.
- [ ] Define identity scope and continuity for a Universe, Phenomenon, Field, Semantic State, Classifier, Kernel, relationship, and representation. State which identities survive replacement, reclassification, re-instantiation, scale changes, and history revision.
- [ ] Define what “accepted reality” means and where acceptance authority lives. Distinguish a measurement, candidate, prediction, request, accepted fact, derived view, and diagnostic.
- [ ] Decide whether every Semantic State is classification-shaped, and distinguish classifier process, classifier working memory, candidate output, accepted classification, and persisted Semantic State.
- [ ] Define which Semantic State can be authoritative, derived, descriptive, provisional, stale, invalidated, revised, or historical; specify how observers can tell.
- [ ] Define whether a classification can apply to one Phenomenon, a relation, a set, a Field region, a whole Universe, or multiple subjects; define stable subject identity when membership changes.
- [ ] Define when accepted Semantic State may materialize, modify, or remove Phenomena, and how this avoids identity loss or two authorities claiming the same manifestation.
- [ ] Define “Field,” “Phenomenon,” “Semantic State,” “Classifier,” and “Kernel” by their distinct responsibilities and interaction points. Keep shared technical infrastructure from erasing their different meanings.
- [ ] Define what counts as a USF-wide guarantee versus a content-owned rule. Require a shared contract only for a shared invariant or behavior that must be enforceable across independently authored content.
- [ ] Write counterexamples for boundary cases: a derived but never accepted fact; an accepted classification with no Phenomenon; one Phenomenon represented in multiple ways; a field value with no physical actor; a relation that is descriptive but has no causal effect.

## 2. Identity, realization, and relationships

*Priority: Critical.*

- [ ] Distinguish logical identity from ECS entity identity, storage address, field sample address, representation identity, and visualization identity.
- [ ] Define whether one logical Phenomenon may have several simultaneous ECS realizations, partial scale-local realizations, or branch-specific manifestations, and how they map back to one identity.
- [ ] Define the relationship families the first content model needs: hierarchical membership, other intra-domain relations, and inter-domain relations. A relation’s domain membership should add meaning, not forbid cross-domain links.
- [ ] Define authored relation identity, direction, cardinality, ownership, lifecycle, replacement/removal, stale endpoints, cycles, and whether a relation is state, law, an event, or some combination.
- [ ] Separate relations from causal influence. A stored association must not imply physical interaction, information propagation, authority, or execution ordering unless the content contract says so.
- [ ] Define participant communication forms and timing: request, response, event, message, observation, command, and direct read/write. Clarify which are durable, buffered, immediate, retryable, or lossy.
- [ ] Define their meanings independently of Bevy transport names. Test candidate distinctions such as event-as-occurrence, request-as-possible-action, response-as-resolution, message-as-delivery mechanism, and command-as-authorized state-change request; keep or revise each distinction only if it helps the content contract.
- [ ] Define how participants can request or influence a transition without being granted authority to publish it. Decide how arbitration, rejection, conflict, and failure are represented.
- [ ] Define whether accepted relation changes participate in the same coherent transition as Phenomena, Fields, Semantic State, and mechanism memory.
- [ ] Establish a minimal authored example where independently authored participants communicate through the agreed contracts without knowing each other’s internals.

## 3. Fields and procedural mathematics

*Priority: Critical.*

- [ ] Define the Field contract from address type, value type, sampling cardinality, domain, and failure/absence semantics. Decide what single-address, structured-address, and batched sampling mean without assuming a storage format.
- [ ] Distinguish zero, absent, undefined, unavailable, invalid, outside-domain, and failed evaluation. Specify which states may be composed or cached.
- [ ] Define whether and how a Field exposes its current mathematical/procedural composition for reuse, transformation, inspection, and alternate evaluation, independently of sampling a raster or grid.
- [ ] Define a contribution as a first-class procedural object where needed, while avoiding a universal “contributor owns the Field” model. Clarify identity, state, composition order, scope, activation, and removal for persistent and transient contributions.
- [ ] Decide how homogeneous and heterogeneous procedures compose, including typed tuples/static composition and any necessary dynamic content boundary. Do not add a dynamic registry merely to anticipate one.
- [ ] Define Field-to-Field, Phenomenon-to-Field, and Semantic-State-to-Field dependencies, including required/optional/conditional relationships, invalidation, and freshness.
- [ ] Define which side owns a dependency and how cycles, recursive evaluation, and feedback are discovered or rejected.
- [ ] Keep sampling algorithms independent from storage/acceleration choices. Establish when a dense grid, sparse grid, tree, cache, or direct procedure evaluator is a representation detail and what behavior it may change.
- [ ] Define how procedural changes propagate into a derived Field without resampling an image, while specifying how snapshots/caches become coherent after source changes.
- [ ] Give Field domains, units, coordinate/frame interpretation, scale applicability, temporal evaluation, and precision/approximation explicit content-facing meaning where the example needs them.
- [ ] Rebuild the POC Mass and Gravity Field example from the agreed contract: physical Phenomena are not stored inside a Field; the mass distribution is derived from their authored properties; gravity is a computed Field with inspectable procedures.
- [ ] Separate the Field authoring/model contract from display methods. A visualization can request samples at its chosen resolution without turning that sample layout into Field ontology.
- [ ] Research a USF-facing mathematical/value layer: vectors and coordinate values, units/dimensions, numeric precision, conversions, and reusable mathematical procedures. Decide what should be a Core contract, POC content, an ECS substrate utility, or a wrapped external dependency; do not make `Vec3`/glam/Bevy the default meaning by accident.
- [ ] Test whether one authored procedure can be reused across Field evaluation, Field contribution transfer, Phenomenon behavior, and classification without forcing those domains into one universal “function node” abstraction.

## 4. Phenomena and physical properties

*Priority: Critical.*

- [ ] Define a Phenomenon type as authored identity/kind and behavior contract, not as a mandatory bundle of all physical quantities.
- [ ] Decide the intended ECS mapping for a Phenomenon: identity marker, independent property components, associated entities, relations, resources, or a demonstrated mix. Specify when property components should themselves be entities.
- [ ] Define how position, velocity, extent, density, mass, collision, charge, and other properties become available to a Phenomenon without treating them as inherently embedded in `PointMass`.
- [ ] Define “point mass” versus a spherical body with extent, density, and an average mass classification. Clarify whether “PointMass” remains the name once a nonzero sphere is modeled.
- [ ] Define how physical properties produce quantitative Field effects and how Fields can expose more precise local values than a Phenomenon’s aggregate property.
- [ ] Define creation/materialization and removal semantics, including what happens when the source Semantic State is revised or invalidated.
- [ ] Keep the POC’s content deliberately small: two body Phenomena at Scale 0, with only the minimum properties required to expose the architecture.

## 5. Classifiers and Semantic State

*Priority: Critical.*

- [ ] Specify the Classifier as a process with declared observations/dependencies, optional persistent working memory, candidate output, and explicit failure/uncertainty behavior.
- [ ] Specify how a classifier result becomes an accepted classification, including who accepts it, what evidence is retained, and what can cause revision, expiration, or invalidation.
- [ ] Define whether classifications are stored as Semantic State values, entities, components, relations, or content-specific combinations. Keep the definition independent from the display/inspector representation.
- [ ] Define classifier scope and concurrency: subsets, overlapping classifications, multiple classifiers, competing candidates, and classifications that coexist or contradict.
- [ ] Define how downstream Kernels and Fields consume accepted versus candidate classifications and how stale classifications are prevented from silently controlling evolution.
- [ ] Define classifier cadence separately from simulation cadence and display refresh. Specify whether a classifier may be incremental, event-triggered, continuous, or explicitly scheduled by content.
- [ ] Revisit orbital behavior with actual state evidence: classification must preserve the current body state; model selection and orbit visualization must not imply an unperformed teleport; unsupported cases remain truthful gravitational trajectories.
- [ ] Decide whether the POC mass classifier is purely derived quantitative interpretation or accepted Semantic State, and use that to exercise the distinction instead of assuming every named classifier behaves alike.

## 6. Kernels, transition authority, and execution

*Priority: Critical.*

- [ ] Define a Kernel beyond a label or function: its inputs, state, applicability, proposed effects, scope, and relationship to accepted state.
- [ ] Separate interaction/effect evaluation, candidate generation, conflict resolution, and authoritative state advancement. Define which steps are required and which may be composed by content.
- [ ] Establish one authored composition as the explicit owner of a coherent transition, without making one Kernel the owner of all participating concepts.
- [ ] Specify read/write and dependency declarations needed for correctness; distinguish data dependencies, execution ordering, causal ordering, and authority.
- [ ] Define how overlapping Kernels contribute, compose, substitute, or conflict when they affect the same underlying state.
- [ ] Define prepare/validate/commit behavior, including failure atomicity and what observers see when a required participant or Field is missing or invalid.
- [ ] Define transfer between alternative evolution models: identity/state continuity, handoff point, continuity/error budget, buffering, and fallback when a replacement model is not ready.
- [ ] Clarify whether Core `UniverseState::step()` remains the authoritative lifecycle or whether the ECS-hosted transition is authoritative; document a non-duplicated relation between the two.
- [ ] Decide which scheduling semantics USF-ECS provides versus which remain Bevy scheduling mechanics, and make the common content path install the whole authored runtime rather than hand-wire every system.
- [ ] Demonstrate the same stable content definitions with two possible Kernel strategies without allowing either strategy to claim exclusive ownership of the Phenomena.

## 7. Universe composition and content authoring

*Priority: Critical.*

- [ ] Define the Universe composition as an authored structure of homogeneous, named collections or nested organization (including optional scale buckets), rather than an untyped heterogeneous “content unit” list.
- [ ] Decide exactly what the Universe Definition must authoritatively include: concept definitions, instances/initial data, relationships, Fields, mechanisms, schedules, scale domain, and policy. State what is discoverable or derived instead.
- [ ] Make one registration/reference of a Universe composition transitively identify its included content while avoiding a second hand-maintained inventory that can disagree.
- [ ] Preserve the focused-file authoring goal (`Name.phenomenon.rs`, `Name.field.rs`, `Name.semantic_state.rs`, `Name.classifier.rs`, `Name.kernel.rs`) with regular Rust tooling, diagnostics, navigation, and completion. Validate the build approach against LSP and readable compiler errors.
- [ ] Define how authored modules enter a Universe: explicit nested references, a typed collection, derive metadata, or another reviewed mechanism. Avoid runtime magic registration and hidden `build.rs` discovery unless the authoring benefit outweighs tooling costs.
- [ ] Settle the intended content-pack shape: ordinary integrated crate code under `src/`, focused authored concept modules under `usf-content/`, and one Universe composition that nests/references homogeneous collections. Confirm the layout works with ordinary Rust module compilation, LSP navigation, diagnostics, and autocomplete without a separate content crate.
- [ ] Prototype the least opaque Rust inclusion mechanism for files outside `src/` and inspect actual IDE/compiler diagnostics before choosing it. Reject code generation or procedural macros if they make common errors point away from the authored file or hide ordinary Rust semantics.
- [ ] Define the minimal authoring interface for pure data definitions and for behavior/stateful closures or objects. Do not force all concepts into one function signature or one trait shape.
- [ ] Ensure concepts can be added in focused source files and included by composition without editing unrelated runtime/host code or recreating a parallel inventory.
- [ ] Define how authored content is versioned, selected, seeded, and instantiated, keeping content identity separate from an instance’s mutable Universe State.
- [ ] Keep POC identity neutral: the composition is the POC Universe, not “Gravity Universe”; gravity is one current content domain.
- [ ] Produce a “copy this example, add one concept” authoring walkthrough and verify it against the real compiler/LSP experience before calling the API ergonomic.

## 8. Scale and spatial/temporal assumptions

*Priority: High; foundations should not preclude the long-range vision.*

- [ ] Confirm the near-term operating boundary: one active Scale, one timeline, and flat spacetime geometry. State this as the POC model’s choice, not as the meaning of all USF Universes.
- [ ] Define Scale’s minimum meaning and keep it separate from iteration order, schedule order, storage level, display zoom, and simulation cadence.
- [ ] Keep the immediate POC at Scale 0 while making every Universe Definition declare its own supported scale domain/range; validate the declared domain without assuming every Universe uses the same fixed range.
- [ ] For each Core and content contract, perform a “future scale pressure” review: identify what can extend across scales, what would need to change, and which constraints are real invariants versus current single-scale choices. Record real blockers, but do not build speculative scale machinery.
- [ ] Define how Fields, Phenomena, and Semantic State each express scale applicability, nesting, cross-scale relations, and correspondence without forcing identical hierarchies.
- [ ] Protect identity and consistency when one underlying reality has multiple scale representations or when a representation is absent and reconstructed.
- [ ] Distinguish canonical position/address, coordinates/charts, metric geometry, topology/connectivity, runtime projection, and visualization.
- [ ] Distinguish execution step/cadence, represented temporal coordinates/duration, causal order, propagation, and observer-perceived time.
- [ ] Specify which future-facing guarantees are needed for time travel, history revision/branching, non-Euclidean geometry, and causal loops, without implementing speculative physics as current Core machinery.
- [ ] Compare the broad USF scale contract with Spacetime Engine’s fixed S-35…S+35 canonical spatial number algebra and 71 runtime slices; decide whether it is one spatial subsystem inside the broader USF or a distinct, overlapping use of “USF.”
- [ ] Decide whether Spacetime Engine’s `SpatialScale`/position types can be a future authored spatial domain for USF content, and identify the semantic mapping required before any code-level integration.

## 9. Bevy substrate and USF-ECS integration

*Priority: High.*

- [ ] Keep USF-Core independent of ECS and Bevy. Keep Bevy substrate ownership in USF-ECS/App or another explicitly downstream host boundary.
- [ ] Clarify the public content authoring promise: use USF semantic names for USF work, with raw ECS access available only as an explicit lower-level escape hatch.
- [ ] Define whether semantic types are required to become ECS components/resources/systems or whether each semantic concept may have alternative realization forms.
- [ ] Give Classifiers and Kernels an authored runtime/install path as clear as the existing Phenomenon, Field, and Accepted Semantic State mappings, while preserving the distinction between their ontology and their ECS implementation.
- [ ] Make composition install state and all authored runtime behavior through one coherent entrypoint, or explicitly justify a second entrypoint. Remove example-only manual wiring where it contradicts the intended authoring promise.
- [ ] State the authority boundary in API terms: what observation systems can read, what UI commands can request, and which transition path may mutate accepted state.
- [ ] Define and enforce diagnostic behavior for invalid/missing/non-unique participants instead of silently skipping the POC transition.
- [ ] Reconcile the pinned `usf-core` revision, USF-ECS version, and expected upgrade policy. Avoid drifting interfaces or using an unreviewed newer Core API.
- [ ] Decide integration compatibility with Loo Cast’s Bevy 0.19.1 versus USF-ECS’s 0.20.1: align versions, use a deliberate process/package boundary, or defer same-App integration. Do not imply those types can currently share one ECS world.
- [ ] Keep the existing detailed Bevy coverage checklist as the substrate inventory; link from this TODO instead of duplicating its mechanism-by-mechanism API matrix.

## 10. POC validation ladder

*Priority: Progressive; settle the gate before calling broader architecture complete.*

- [ ] Decide what “Stage 1” means by reconciling Proposed Changeset Scenario A/B with the separate Stage 1 proposal and USF-ECS 95%-authoring target. These describe different kinds of evidence today.
- [ ] Define “deep single-scale proof” separately from “multi-scale proof.” A rich single-scale content model may validate complex simulation/game authorship; cross-scale execution is not required for that claim.
- [ ] **A — Gravity:** independently authored body Phenomena produce Mass Field procedures; a Gravity Field composes/evaluates them; a Kernel evaluates interaction and one composition commits coherent motion.
- [ ] **B — Field and motion semantics:** a Classifier turns Field state (for example, a meaningful spatial region/property) into accepted Semantic State; separately, a stateful orbital Classifier observes actual gravitational motion and proposes an accepted/revised orbital classification without teleporting bodies or confusing observation with authoritative evolution. Decide whether both belong in the first semantic proof or are successive subcases.
- [ ] **C — Independent interaction:** gravity and a second authored interaction affect shared Phenomena without editing the Universe runtime or giving either mechanism exclusive ownership.
- [ ] **Single-scale depth challenge:** after the small A/B content remains clear, identify a deliberately richer one-scale scenario that exercises multiple Phenomenon kinds, Fields, classifications, relationships, and interactions like a real game simulation would. Keep it a later proof decision, not an immediate expansion of the two-body POC.
- [ ] **D — Multiscale representation:** coarser Phenomenon/Field/Semantic representations remain coherent with finer reality and do not become an independently evolving duplicate.
- [ ] For each scenario, specify the architectural invariant it proves, the intentionally omitted capabilities, the observable evidence, and which checklist items it closes.
- [ ] Keep A/B as a candidate near-term single-scale proof; decide whether C or the later single-scale depth challenge is required for the first “USF authoring is demonstrated” claim rather than assuming the two-body case is sufficient.
- [ ] Treat D as a future multi-scale proof gate. Scale-awareness begins now; multi-scale behavior does not need to be implemented to claim meaningful progress on a sophisticated single-scale USF.
- [ ] Define demonstration evidence that does not depend on the workbench: concise authored content, state/Field observations, transition traces, and documented invariants.
- [ ] Maintain the rule against casual test growth. Add a test only when the invariant is explicit and the test proves that invariant; otherwise use focused compiler/example checks and documentation.

## 11. Spacetime Engine, Loo Cast, and Vapor boundary

*Priority: Research now; integration only after semantic mappings and runtime compatibility are clear.*

- [ ] Map the distinct graphs: Rust crate dependencies, Vapor artifact dependencies/roles, USF Universe composition, and in-Universe relationships. Specify which layer owns each edge and identity.
- [ ] Keep source-authored Vapor manifests, provider candidate catalogs, exact resolved artifact graphs, and host acquisition/installation separate from compiled USF content definitions and instantiated Universe state. Define only the bridges each layer actually needs.
- [ ] Define whether USF content is an Engine/Game/Mod crate, another Vapor artifact role, a nested content pack, or simply Rust content within an artifact. Do not add a Vapor content kind before an actual packaging need is established.
- [ ] Define how a Vapor `ContentVersionId`/`VaporId` maps, if at all, to a USF Universe Definition identity and how exact dependency versions select executable simulation content.
- [ ] Audit whether `spacetime-engine::game` owns reusable engine services or Loo Cast-specific content currently located under the Engine crate; use the answer to place any future USF-authored game concepts.
- [ ] Establish which simulation concepts belong in USF content, which belong in Spacetime Engine runtime services, and which belong in Loo Cast Game content. Use explicit examples: celestial bodies, gravity, orbits, player/ship, controls, rendering, scale navigation.
- [ ] Define whether Loo Cast’s spatial USF can act as an address/geometry provider for a broader USF Universe, or whether the two concepts stay independent. Keep canonical algebra and simulation ontology distinguishable.
- [ ] Resolve Bevy version alignment before any in-process USF-ECS/Loo Cast integration prototype.
- [ ] Sketch a no-code end-to-end packaging path: Vapor resolves an Engine and Game artifact; the selected Game’s Rust content composes a USF Universe; the Engine host installs/runs it; presentation observes and commands it through agreed contracts.
- [ ] Identify what existing Vapor semantics already solve (artifact identity, exact version bindings, composition slots) and what USF must still define (Universe identity, authored participant composition, accepted state, execution authority).

## 12. Runtime observation and workbench boundary

*Priority: Downstream of the simulation contract.*

- [ ] Define a stable read model for accepted Universe State, Field procedures/samples, Phenomenon hierarchy/relations, classifications, and runtime diagnostics.
- [ ] Define command semantics for user edits: target identity, expected state/version, validation, authority, failure result, and whether the command is immediate or queued.
- [ ] Ensure view refresh and field rendering cannot mutate or define simulation reality. Visualization chooses sampling density and rendering representation; the Field stays the source of truth.
- [ ] Ensure selecting a Phenomenon, relation, or semantic object routes to the corresponding typed subject without cross-tab selection leaking into another ontology.
- [ ] Separate inspection of definitions/content from inspection of current runtime state and history; show their provenance and authority clearly.
- [ ] Revisit the runtime workbench only after the stable observation/command contracts exist; remove app-specific gravity knowledge from generic UI paths.

## 13. Code organization and quality

*Priority: High; architecture must be readable in the actual tree.*

- [ ] Map each Core, POC, ECS/host, and UI module to one responsibility, one owner, and one authority. Find files and folders that describe overlapping perspectives (for example `runtime/`, `orbit/`, and `gravity_runtime`) and decide a single ownership axis for each.
- [ ] Keep USF Core small and intentional; put USF-specific definitions and behavior in POC content; keep Bevy hosting and UI downstream. Do not solve unclear ownership by adding a generic framework layer.
- [ ] Audit every POC type/function for duplicated definition inventories, state projections, hidden side effects, plumbing ceremony, and domain code stranded in integration modules.
- [ ] Make the copyable authored-content example readable end to end. Use the user’s rough “under about 2,500 lines of core POC content” as a bloat signal, not a LOC optimization target; explain any code that remains large by an actual responsibility.
- [ ] Review long/complex functions and module-level dependency direction after the end-to-end content path is concrete. Shorten only where responsibilities become clearer, not by fragmenting code into meaningless files.
- [ ] Preserve the test constraint: remove/avoid tests without clear authored invariants. Put important invariants beside the API contract and add only focused checks that protect a named invariant or compiler-facing authoring promise.
- [ ] Keep changes reviewable and reversible. Commit only scoped, described changes; preserve unrelated local artifacts and report when network policy prevents pushing.

## 14. Research discipline and completion record

- [ ] Keep the Living Research Map as the source for open questions, evidence, and rejected alternatives; cross-link decisions rather than copying the entire map into this checklist.
- [ ] Keep the Proposed Changeset as requirements intent and this TODO as a candidate work/evidence inventory. Do not convert every hypothesis into an implementation task.
- [ ] For each major decision, record: question, current code evidence, cross-repo constraints, alternatives, user decision, resulting invariant, and affected files/contracts.
- [ ] Review each accepted decision against the full changeset and long-range time/geometry requirements so one local choice does not silently close a different question.
- [ ] Revisit the checklist after each discussion batch. Mark a task done only with evidence and user confirmation for semantic decisions; keep implementation and discussion statuses distinct.
- [ ] Produce a short, explicit approved implementation TODO only after the missing decisions are discussed and the user chooses the proof gate.

## Cross-repository references

- USF-ECS substrate checklist: [`usf-ecs-todo.md`](usf-ecs-todo.md)
- USF-ECS semantic boundary: [`usf-ecs-semantic-dialect.md`](usf-ecs-semantic-dialect.md)
- USF-ECS Bevy surface: [`usf-ecs-bevy-surface.md`](usf-ecs-bevy-surface.md)
- USF-Prototype Living Research Map: <https://github.com/GHF-Studios/USF-Prototype/blob/main/docs/USF-Living-Research-Map.md>
- USF-Prototype Proposed Changeset: <https://github.com/GHF-Studios/USF-Prototype/blob/main/docs/USF-Proposed-Changeset.md>
- Loo Cast workspace: <https://github.com/GHF-Studios/Loo-Cast>
- Loo Cast canonical spatial algebra: <https://github.com/GHF-Studios/Loo-Cast/blob/main/spacetime-engine/src/usf/mod.rs>
- Loo Cast runtime spatial projection: <https://github.com/GHF-Studios/Loo-Cast/blob/main/spacetime-engine/src/spatial/mod.rs>
- Loo Cast Game artifact entrypoint: <https://github.com/GHF-Studios/Loo-Cast/blob/main/loo-cast-game/src/lib.rs>
- Vapor content vocabulary: <https://github.com/GHF-Studios/Vapor/blob/main/crates/vapor_content/src/content.rs>
- Vapor resolved content graph: <https://github.com/GHF-Studios/Vapor/blob/main/crates/vapor_content/src/resolution.rs>
