# USF TODO — Object Model and Proof Workstream

**Status:** Proposed revision for human review, 27 December 2026. This is a research-derived candidate TODO, not an approved architecture or implementation order. It is intentionally separate from [`usf-ecs-todo.md`](usf-ecs-todo.md), which tracks Bevy-like ECS/App authoring coverage.

**Progress calibration:** the user’s rough estimate is that the Bevy work is about 95% done and the USF work about 15% done. These are directional judgments, not metrics. The large substrate checklist must not be used as evidence that the object model or authoring experience is nearly complete.

**Scope calibration:** start by making the single-scale USF object model coherent. The near-term Universe can have one active Scale, one timeline, and flat spacetime geometry. Those are current proof boundaries, not universal definitions of USF. Scale must be considered from day one so the object model does not quietly make later multi-scale work impossible; actual multi-scale behavior can come later. A sophisticated single-scale system can itself support complex simulations and games.

Checkboxes under “Current evidence” record inspected facts. Open checkboxes are candidate research or proof work; they are not user-approved implementation tasks.

## Audit of the previous draft

- [x] It covered many real topics, but presented ontology, broad integrations, future spacetime, workbench, code cleanup, and validation as one large flat inventory. That obscured the user’s requested order: object model first, then its interactions, then scale expansion.
- [x] It did not clearly separate the **current single-scale proof boundary** from the **day-one obligation to pressure-check concepts against future scales**.
- [x] It named broad research areas but missed several concrete single-scale proof obligations in the Stage 1 proposal: seeded creation/reproducibility, causal propagation, complementary versus alternative effects, representation replacement, unsupported rules, and bounded computation.
- [x] It failed to call out a material conflict in current evidence: the Living Map records finite causal propagation as the default direction, while the current Newtonian gravity POC evaluates influence without propagation delay. This needs an explicit scope/semantics decision before the demo can stand as proof of field-mediated causality.
- [x] It treated Vapor/Loo Cast and workbench questions as nearly peers of the core object model. They remain relevant, but belong downstream of a clear single-scale content/runtime contract.
- [x] It blurred the difference between requirements, open interpretations, and possible implementation mechanisms. This revision groups them and says which claims are evidence versus proposals.

## Current evidence to keep in view

- [x] **Core/POC boundary:** Core has backend-neutral `UniverseDefinition` / `UniverseState` contracts and Field sampling contracts. POC owns the current gravity content and its transition logic. The current composition has grouped Phenomena, relations, Kernel settings, Classifier configuration, and initial Semantic State, but no explicit Field group; a separate inventory and host installation path can drift.
- [x] **Field path:** the Mass Field exposes sphere procedures and the Gravity Kernel copies their mathematical contribution into a computed Gravity Field. No visualization grid is baked into the Field contract. A general procedure/contribution/dependency/freshness model is still open.
- [x] **Classification path:** Core does not define the complete lifecycle from classifier evidence to accepted Semantic State. POC content owns the current acceptance, persistence, invalidation, and transition coordination.
- [x] **Authority:** the POC and USF-ECS examples have one coherent writer in their demonstrated transition, but this is not yet a general USF-enforced authority contract. The USF-ECS example still installs runtime systems separately after `UniverseComposition::install`.
- [x] **ECS:** USF-ECS has broad Bevy ECS/App authoring coverage. It is a useful implementation substrate and authoring prototype, not proof that the USF ontology is complete.
- [x] **Scale:** current POC content uses Scale 0. Core makes the Universe’s scale type/domain definition-owned rather than prescribing the old fixed 71-scale range. Spacetime Engine’s separate `usf` module still owns canonical spatial-number algebra over S-35…S+35.
- [x] **Integration:** Loo Cast has both Rust dependency edges and Vapor content dependency edges. Vapor identity/version graphs select software artifacts; they are not USF Universe identity or in-Universe relations.
- [x] **Version boundary:** USF-ECS pins Bevy 0.20.1; Spacetime Engine currently uses 0.19.1. Their Bevy ECS/App types cannot directly inhabit one Rust runtime until versions align or a deliberate boundary is chosen.
- [ ] Reconcile the current facts against the dated Living Map and Stage 1 proposal, preserving their research history while correcting stale implementation descriptions (including the old `FieldKey` / `Field<K>` and old host paths).

## Pass 1 — Agree the fundamental single-scale object model

*This is the center of the next discussion and architecture work.*

### The objects and mechanisms

- [ ] State the current candidate ontology plainly: **Fields, Phenomena, and Semantic State are distinct constituents of simulated reality; Classifiers and Kernels are mechanisms that facilitate interaction among them.** Confirm, refine, or reject each part before designing broad APIs.
- [ ] Define what each constituent means in a single-scale Universe: Fields express quantitative or otherwise typed state over an address/domain; Phenomena are identifiable actors or materializations; Semantic State is persistent semantic reality. Preserve their different meanings even if they share ECS storage or code patterns.
- [ ] Decide whether every Semantic State is classification-shaped. Keep classifier process, working memory, evidence, candidate result, accepted classification, and persisted Semantic State separate until their relationships are deliberately defined.
- [ ] Define a Classifier as a mechanism that interprets relevant state and may retain working memory; define what its output means before deciding how it is stored.
- [ ] Define a Kernel as a mechanism that evaluates or advances interactions; specify what it may observe, propose, and mutate without making it the owner of all participating objects.
- [ ] Define whether Fields, Phenomena, and Semantic State may each encapsulate both data and behavior. Do not equate “object” with one Rust struct, one ECS entity, or one storage row.
- [ ] Define a Universe, Universe Definition, Universe State, and runtime instance. Separate authored content/law, mutable accepted state, ECS realization, and observer projection without assuming that each needs a separate framework type.
- [ ] Clarify whether the three constituent domains have distinct identity/hierarchy relationships, and whether Classifiers/Kernels can themselves have persistent identity/state without becoming constituents of those domains.

### Identity, properties, and representation

- [ ] Define logical identity separately from Rust type, source module, Bevy Entity, storage address, Field sample address, representation identity, and visualization identity.
- [ ] Specify what continuity must survive a representation replacement, reclassification, model switch, or re-instantiation. Leave multiple concurrent and branch-specific realizations as a scale/history pressure question unless the single-scale example needs them.
- [ ] Decide how Phenomenon properties are authored and associated. Position, velocity, radius/extent, density, mass, collision, and future properties are not automatically intrinsic fields of one monolithic `PointMass` type.
- [ ] Decide whether a property is a value/component, an independently addressable participant, a relation, or a mixture based on its meaning and interactions—not on a blanket “everything is an entity” rule.
- [ ] Keep the current POC small and single-scale, but make its body definition concrete enough to derive a mass distribution and a gravity Field from physical extent and density if that remains the chosen model.
- [ ] Define state versus definition ownership: which facts are initial content, which can evolve, which can be recomputed, and which must persist because their loss changes the accepted Universe.
- [ ] Define what must be persisted or reconstructible to preserve one shared canonical history. Distinguish state rebuilt from authored definition and accepted state from facts that require recorded causal inputs or effects.

### Semantic state and classification

- [ ] Define the path from quantitative or procedural Field state to classifier evidence, candidate semantic result, acceptance, persistence, revision, invalidation, and downstream effects.
- [ ] Decide what a classification can describe: one Phenomenon, a relation, a set, a Field region, a whole Universe, or multiple subjects. Define how a subject remains identifiable when its membership or representation changes.
- [ ] Distinguish derived labels/diagnostics from accepted semantic facts. Specify whether accepted semantics can influence Fields or Phenomena, and under what authority.
- [ ] Define how Semantic State may exist without a corresponding Phenomenon and when accepted semantic state is allowed to materialize, transform, merge, or remove Phenomena.
- [ ] Exercise two deliberately different classification sources: classification of Field state into Semantic State, and orbital classification of actual motion. Do not assume they share one algorithm just because both are Classifiers.
- [ ] Ensure orbital classification reports the current motion faithfully and does not teleport bodies when selecting a different propagation model. State the continuity/error policy for any handoff.

## Pass 2 — Define relations, interaction, and authority

*Do this against the object model, not as a generic messaging framework.*

- [ ] Distinguish hierarchy, other intra-domain relations, and inter-domain relations. A relation may establish meaning without implying causality, ownership, scheduling order, or authority.
- [ ] Define relation identity, direction, cardinality, ownership, lifecycle, replacement/removal, invalid endpoints, and whether relations are accepted state or derived links.
- [ ] Decide how Fields, Phenomena, and Semantic State can establish required, optional, conditional, and dynamic dependencies without prescribing one universal information-flow direction.
- [ ] Separate an interaction’s applicability from responsibility for calculating it, and from authority to publish resulting state.
- [ ] Distinguish an intent/request, its resolution, an accepted semantic effect, application to current state, and observation. State which boundaries the first POC actually needs; do not make a transport event itself imply a resolved effect or authority.
- [ ] Define what a Kernel and Classifier can read, what they can propose, how multiple mechanisms compose, and how competing/alternative effects are selected without double-counting.
- [ ] Define the single authored composition/transition owner that resolves and publishes a coherent accepted change across participating Phenomena, Fields, Semantic State, relations, and mechanism memory.
- [ ] Define preparation, validation, commit, and failure semantics. A missing/non-unique participant, invalid sample, rejected classification, or failed Kernel must not silently look like a successful no-op unless that is an explicit content outcome.
- [ ] Compare direct typed dependency, request/response, event, message, observer, and command semantics. Keep Bevy delivery mechanisms separate from USF meaning; no event/message primitive should imply simulation causality or authority by itself.
- [ ] Distinguish content-level unsupported behavior or canonical fallback from an engine error and from a resource/compute limit. The Living Map records a canonical fallback direction; its domain behavior remains content-authored.
- [ ] Decide what deterministic/reproducible guarantees the first Universe Definition makes for the same authored content and seed. Do not infer universal determinism from Bevy schedule order.
- [ ] Keep execution order, physical causal order, and represented time distinct. The POC may use one timeline while still needing an explicit meaning for the order and arrival of influences.
- [ ] Keep computational cadence distinct from simulated duration and causal propagation. Decide how much simulated time one host update advances and whether cadence changes may alter semantic results.

## Pass 3 — Make Fields and reusable mathematics work in that model

- [ ] Define the Field contract in terms of address type, value type, domain, and sampling/evaluation result. Decide the meaningful cardinalities (one address, structured address, batch) without tying those semantics to an array or grid.
- [ ] Specify absent, zero, undefined, unavailable, outside-domain, invalid, approximate, and failed values. Avoid collapsing states that imply different behavior for composition or classification.
- [ ] Decide how a Field exposes its procedural composition when callers need to transform, reuse, inspect, or transfer mathematical contributions without rasterizing and rereading samples.
- [ ] Define contribution identity/state/order/scope only to the extent real content needs it. Avoid turning “contributors” into owners of a Field or requiring stored, dense, or heterogeneous contributions in every Field representation.
- [ ] Establish how multiple and heterogeneous procedures combine, and how dependency changes invalidate or refresh derived Fields. Resolve cycles/feedback only where the chosen model permits them.
- [ ] Keep procedure semantics independent from optional storage and acceleration (direct evaluation, dense/sparse structures, trees, caches). State what approximation or freshness each representation is allowed to change.
- [ ] Decide how Mass procedures are derived from Phenomenon properties and how Gravity procedures/values remain coherent through one accepted transition.
- [ ] Research the shared mathematical/value surface: vectors, coordinate values, frames, units/dimensions, precision, conversion, and reusable procedures. Decide whether each piece belongs in Core, POC content, USF-ECS, or an external dependency; don’t make Bevy/glam types canonical by convenience.
- [ ] Ensure viewport or other renderers choose their own sampling strategy. A renderer’s sample lattice is not a fundamental Field representation.

## Pass 4 — Define the content authoring and installation promise

- [ ] Choose a content-pack layout that makes authorship visible: integrated plumbing in `src/`, focused `usf-content/` modules for Phenomena, Fields, Semantic States, Classifiers, Kernels, and Universe composition. Preserve ordinary Rust compiler/LSP support and avoid a separate content crate unless evidence requires one.
- [ ] Decide the least opaque way to include focused Rust content modules outside `src/`. Check real IDE navigation, autocomplete, and diagnostics before committing to macros, generated source, or build-script discovery.
- [ ] Compose one POC Universe as typed/homogeneous collections or nested structures of authored concepts, not a generic heterogeneous unit list or a second hand-maintained inventory.
- [ ] Make one Universe composition transitively identify both definitions/initial data and runtime behavior that belong to it. Resolve whether install/startup is part of that composition or a separate host concern.
- [ ] Define how pure data and executable behavior are authored, including stateful mechanisms, without forcing every unit into one arbitrary closure signature or one heavyweight trait.
- [ ] Keep each authored unit locally readable and independently editable. A content author should be able to add a focused module and include it in the composition without learning host plumbing.
- [ ] Produce a “copy the POC and add one concept” exercise. Check whether a new Field, Classifier, or Kernel requires edits only where a reader expects, and whether compiler errors point to the authored code.
- [ ] Make the POC identity-neutral: it is the POC Universe/Definition; gravity is current content, not the identity or framework name.
- [ ] Keep the Core small and meaningful; move domain rules into POC content and Bevy-specific realization into USF-ECS/host. Extract no abstraction merely because multiple names look similar.

## Pass 5 — Prove the object model in one scale, one timeline, flat geometry

*This is where single-scale depth becomes the goal. The following oracles are adapted from the Stage 1 proposal; they are candidate evidence, not an approved all-at-once feature list.*

- [ ] Reconcile the original POC Scenario A/B with the separate Stage 1 B01–B08 proposal. State which evidence proves the first object model and which later evidence proves broad single-scale capability.
- [ ] **B01 — Creation and seed:** instantiate an authored Universe without a workbench observer; specify what repeat creation with the same seed must reproduce, and what changing the seed is allowed to alter.
- [ ] **B02 — Field causality:** determine whether the near-term POC must implement finite propagation now. The Living Map records finite causal propagation by default, while the present gravity POC is effectively instantaneous. Make the discrepancy explicit; do not silently claim field-mediated causality is fully demonstrated either way.
- [ ] **B03 — Stateful semantic behavior:** exercise classification evidence/hysteresis, accepted Semantic State affecting later behavior, and preservation of that fact through a same-scale representation replacement.
- [ ] **B04 — Multiple effects:** show complementary interactions compose once, while an alternative Kernel or model for the same responsibility is selected/rejected without double-counting.
- [ ] **B05 — Identity continuity:** replace a computational representation at the same scale/time and observe the chosen identity, accepted facts, and field effects remain coherent.
- [ ] **B06 — Constraints and fallback:** decide the outcome for incompatible authored constraints, unsupported domain inputs, and a valid canonical fallback; keep these distinct from engine failure.
- [ ] **B07 — Bounded computation:** define what happens when authored work exceeds a declared budget, including partial-state/rollback behavior. Physical runaway must not imply unbounded host computation.
- [ ] **B08 — Substrate evidence:** preserve Core’s ECS independence and show ordinary content authored through USF-ECS. The Stage 1 draft also proposed a second backend; given the chosen Bevy substrate, treat backend equivalence as optional/unapproved unless a concrete need appears.
- [ ] **Gravity and Fields:** make the two-body case an honest vertical slice: two identifiable body Phenomena, mass distribution and gravity Field procedures, gravity Kernel, one authoritative transition, observations, and no UI-owned physics.
- [ ] **Field-to-semantic case:** classify a meaningful Field-derived property/region into accepted Semantic State, with explicit subject identity and revision/invalidation behavior.
- [ ] **Orbit case:** classify actual multi-body gravitational motion and select a suitable evolution model without changing body identity/state discontinuously or inventing a phantom actor.
- [ ] Decide whether electrostatics (original Scenario C) is needed to show independent interaction composition, or whether another same-scale content case better exposes the authoring boundary.
- [ ] Later, identify a richer single-scale scenario that exercises complex simulation/game-like content. Keep it separate from and later than the deliberately small two-body POC.
- [ ] For each selected oracle, record the invariant, starting state, observable result, accepted approximation, failure outcome, and authoring change required. The workbench may visualize evidence but cannot define it.

## Pass 6 — Keep the later multiscale and spacetime vision visible without implementing it prematurely

### Day-one scale awareness; later cross-scale execution

- [ ] Make each `UniverseDefinition` declare its own supported scale domain/range; the current POC can declare only Scale 0. Do not resurrect a universal 71-scale assumption.
- [ ] Separate Scale from schedule iteration, storage level, display zoom, numeric magnitude, and simulation cadence. Do not decide the complete Scale ontology by picking one integer representation.
- [ ] For each object-model contract, record its scale-pressure result: what extends unchanged, what needs adaptation, and what assumption would block cross-scale correspondence. This is analysis now, not a demand to implement scale traversal.
- [ ] Keep identity, address, relations, Field scope, and Semantic State subject continuity reviewable across potential scale representations. Do not force three conceptual domains into identical hierarchies prematurely.
- [ ] Preserve the research question of parent-first contextual generation and upward feedback; a future child-to-parent aggregation algorithm is not yet chosen.

### Later time, geometry, topology, and history

- [ ] Keep the near-term model to one timeline and flat Euclidean spacetime. Do not require portals, relativistic gravity, time travel, or non-Euclidean geometry to prove a sophisticated single-scale object model.
- [ ] Still distinguish coordinate/chart representation from physical geometry, topology/connectivity, runtime projection, and visualization so “flat today” does not accidentally mean “coordinates are reality forever.”
- [ ] Preserve the distinction between execution step, represented time/duration, causal precedence/propagation, and observer-experienced time; one timeline does not collapse these into one counter.
- [ ] Treat one shared canonical history as the near-term default. Clarify persistence, reconstruction, and correction within that history without requiring branches or time travel in the first proof.
- [ ] Keep long-range research visible for spatial/temporal scale coupling, relativistic observer time, mutable/branching history, causal dependencies and correction, portals/zones, nontrivial topology, non-Euclidean geometry, time travel, and safe temporal catch-up. These remain Living Map research topics, not first-pass implementation demands.
- [ ] Reconcile future-facing requirements with the Living Map before removing them from the TODO; distinguish established principles from candidate mechanisms and competing policies.

## Pass 7 — Place the work in USF-ECS, Spacetime Engine, Loo Cast, Vapor, and the workbench

- [ ] Keep USF-Core ECS-independent. Treat Bevy as the chosen computational substrate implemented by USF-ECS/App/host, not as an engine-neutral promise.
- [ ] Make the public content surface USF-first for USF concepts, while preserving a clearly marked raw ECS escape hatch. Add semantic wrappers only where they define meaningful ownership, validation, or authoring behavior.
- [ ] Give Classifiers and Kernels a clear USF-ECS installation/runtime path; `UniverseComposition::install` and separately hand-wired systems currently leave the intended composition promise incomplete.
- [ ] Define authority and failure in the host path so observers can read accepted state and UI commands can request changes without becoming alternate simulation writers.
- [ ] Resolve the Bevy 0.19.1 / 0.20.1 mismatch before attempting same-App Loo Cast/USF-ECS integration; choose version alignment or an intentional boundary.
- [ ] Distinguish Cargo crate graph, Vapor artifact graph, authored USF content composition, and in-Universe relationships. Map `VaporId` / exact `ContentVersionId` to a Universe Definition only if the product needs that bridge.
- [ ] Decide whether USF content is packaged as Engine/Game/Mod crate content or a separate Vapor artifact role. Do not invent a Vapor kind before a real packaging case.
- [ ] Resolve whether `spacetime-engine::game` is intended to own reusable Engine services or whether Loo Cast-specific content belongs in the `loo-cast-game` artifact. The current Game crate installs plugins while extensive `game` modules are in the Engine crate.
- [ ] Decide whether Spacetime Engine’s spatial USF algebra is a spatial subsystem a broader USF Universe can use, or a separate concept with overlapping naming. Keep its fixed scale stack distinct from the user’s broader USF object model until mapped.
- [ ] Keep the runtime workbench downstream: it observes Definitions and accepted State and submits typed commands. It does not own gravity logic, Field truth, classification acceptance, or the Universe composition.
- [ ] Revisit workbench layout/inspector/browser and visualization only after the stable object-model read and command contracts exist.

## Completion and research discipline

- [ ] Use the Living Research Map as the source for evidence, established principles, hypotheses, and unresolved alternatives; cross-link its stable IDs instead of copying its history into this checklist.
- [ ] Keep the Proposed Changeset as provisional requirements intent, Stage 1 as a set of candidate single-scale system oracles, `usf-ecs-todo.md` as Bevy-surface inventory, and this file as the cross-prototype USF work/evidence checklist.
- [ ] For each concept decision, record the object-model statement, counterexample, current code evidence, alternatives, user judgement, and resulting contract before implementation.
- [ ] Do not mark semantic decisions complete from code alone. Mark them complete only when their meaning and evidence have been reviewed by the user.
- [ ] Do not grow the test pile casually. Put important invariants in documentation and add only focused checks for a named invariant or author-facing compiler promise.
- [ ] After the user reviews this candidate, create a shorter approved implementation TODO from the decisions that survive discussion. Do not implement the whole research checklist as written.

## Cross-repository references

- USF-ECS substrate checklist: [`usf-ecs-todo.md`](usf-ecs-todo.md)
- USF-ECS semantic boundary: [`usf-ecs-semantic-dialect.md`](usf-ecs-semantic-dialect.md)
- USF-ECS Bevy surface: [`usf-ecs-bevy-surface.md`](usf-ecs-bevy-surface.md)
- USF-Prototype Living Research Map: <https://github.com/GHF-Studios/USF-Prototype/blob/main/docs/USF-Living-Research-Map.md>
- USF-Prototype Proposed Changeset: <https://github.com/GHF-Studios/USF-Prototype/blob/main/docs/USF-Proposed-Changeset.md>
- USF-Prototype Stage 1 proposal: <https://github.com/GHF-Studios/USF-Prototype/blob/main/docs/USF-Stage-1-Proposal.md>
- Loo Cast workspace: <https://github.com/GHF-Studios/Loo-Cast>
- Loo Cast canonical spatial algebra: <https://github.com/GHF-Studios/Loo-Cast/blob/main/spacetime-engine/src/usf/mod.rs>
- Loo Cast runtime spatial projection: <https://github.com/GHF-Studios/Loo-Cast/blob/main/spacetime-engine/src/spatial/mod.rs>
- Loo Cast Game artifact entrypoint: <https://github.com/GHF-Studios/Loo-Cast/blob/main/loo-cast-game/src/lib.rs>
- Vapor content vocabulary: <https://github.com/GHF-Studios/Vapor/blob/main/crates/vapor_content/src/content.rs>
- Vapor resolved content graph: <https://github.com/GHF-Studios/Vapor/blob/main/crates/vapor_content/src/resolution.rs>
