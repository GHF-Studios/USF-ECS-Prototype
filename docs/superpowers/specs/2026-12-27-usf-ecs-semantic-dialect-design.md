# USF ECS Semantic Dialect — Proposed Design

**Status:** Proposed for review. No implementation is authorized by this document yet.

## Intent

Evolve the current USF-owned Bevy ECS/App surface into an authoring surface where USF concepts are first-class and ordinary content is expressed in USF terms. Bevy remains the chosen execution substrate, and the USF Core remains independent of ECS. The goal is not to rename Bevy's API or reproduce every backend detail. It is to give authored USF content clear meanings, relationships, and authority while using ECS entities, components, resources, systems, schedules, and related mechanisms where they fit.

The current `usf-ecs` / `usf-app` implementation provides a broad, mostly Bevy-shaped substrate. This proposal adds a semantic layer above it and makes that layer the default path for USF content. It does not remove useful low-level ECS tools merely to make the vocabulary look purer.

## Goals

- Make Phenomena, Fields, Semantic State, Classifiers, Kernels, and Universe composition explicit content-facing concepts.
- Preserve distinct meanings and identities for those concepts while allowing typed relationships between them.
- Keep USF identity and semantic meaning independent of world-local ECS `Entity` identity.
- Let Phenomenon properties be independent components when content wants that composition; a Phenomenon kind does not own every physical property as one monolithic state value.
- Represent Fields by their authored sampling/procedure semantics, not by a mandatory grid or storage layout. A Field may use analytical procedures, stored values, chunks, or another implementation.
- Keep classifier working memory distinct from accepted classification-shaped Semantic State.
- Give Kernels and Classifiers explicit USF contracts where they add meaning beyond ordinary scheduled functions.
- Make one Universe composition path own the relationship between selected content and what is installed, so a separate handwritten inventory and installer cannot quietly drift.
- Reuse Bevy's storage, query access checking, scheduling, deferred mutation, relationships, change detection, and lifecycle mechanisms where they satisfy the contract.
- Organize code by ownership and integration responsibility. General data/logic and ECS integration may sit in separate modules where that boundary clarifies responsibility; no fixed `types.rs` / `functions.rs` / `systems.rs` layout is required.

## Non-goals

- Move Bevy or any ECS concept into `usf-core`.
- Make Bevy `Entity`, hierarchy, schedules, or transforms the canonical USF ontology.
- Put gravity, orbit, or other POC-specific rules into `usf-ecs` or `usf-app`.
- Require every USF concept to have one ECS entity, one component, or one universal `Participant` supertype.
- Treat Field chunks as Phenomena unless a chunk independently has Phenomenon meaning.
- Make every Kernel or Classifier a Bevy system by definition, or introduce a universal intent/effect/event pipeline without a demonstrated contract.
- Add reflection, a dynamic registry, graph authoring, or a new general-purpose composition DSL as part of this design.
- Require a fixed module/file naming template.

## Approaches considered

### 1. Keep the current broad ECS facade as the authoring model

Content continues to use components, queries, systems, resources, and schedules directly. This preserves current capability and does not add another layer, but it does not address the missing USF vocabulary or clarify domain identity, Field semantics, classification, or authority. The repo remains a Bevy-shaped wrapper.

### 2. Replace the generic ECS authoring surface with only USF-specific APIs

Content can only use USF-specific concepts and cannot reach general ECS mechanics. This makes the default vocabulary clear, but risks reimplementing useful Bevy mechanisms and constraining content whenever a valid ECS operation does not fit the first semantic API.

### 3. Add a semantic-first layer over a clearly identified ECS substrate — recommended

USF concepts and their typed contracts form the default content-facing layer. The existing component/query/system/schedule machinery remains available as an explicitly lower-level substrate for implementation, adapters, tools, and cases not yet expressed by a USF contract. The semantic layer maps to substrate mechanics; it does not duplicate their storage or scheduling engines.

This is the selected direction from the conversation. The crucial distinction is that the concepts are peers in the USF architecture but do different jobs: a Phenomenon is not an Entity, a Field is not a component collection, a Kernel is not merely a renamed system, and an accepted classification is not the Classifier's working memory.

## Domain model and ECS mapping

### Constituents of represented reality

Fields, Phenomena, and Semantic State remain distinct domains. They can have independent logical identities, representations, relationships, and state. A content-authored relation connects them when needed. Domain membership gives meaning; it does not imply isolation.

- **Phenomenon:** a logical actor/materialization with stable USF identity. A current ECS entity may host one realization, several independently typed property components, and links to other USF concepts. That entity is a runtime handle, not the Phenomenon's identity.
- **Field:** a logical Field identity paired with an implementation that satisfies the Field sampling contract. Its procedures/contributions, source relationships, caches, and storage are implementation choices. Field contributions are not automatically “contributors”; source Phenomena remain separate from Field procedures. A discretized implementation may use ECS entities or components for chunks without making those chunks Phenomena by default.
- **Semantic State:** accepted, persistent semantic information, shaped as a classification/result and associated with a content-defined subject (a Phenomenon, relation, collection, region, or other scope). Its storage may be an ECS entity or component according to the subject and authority model. Classifier evidence is not accepted Semantic State.

The Core's existing `PhenomenonId`, `FieldId`, `SemanticStateId`, `Phenomenon<T>`, `FieldInstance<R>`, and `SemanticState<T, Subject>` remain backend-neutral contracts. The ECS layer maps these values to one or more current ECS manifestations without changing their meaning.

### Mechanisms of represented reality

- **Classifier:** a process that reads content-defined inputs, may retain working memory, and produces observations/candidates that can be accepted, revised, or invalidated. It does not become the accepted Semantic State merely because it produced a candidate, and it does not implicitly choose or own a numerical evolution model.
- **Kernel:** a process over typed content-defined inputs that produces a typed result/candidate. It may be stateless or hold its own mechanism state. Evaluation alone does not grant authority to publish changes.

Systems, system parameters, schedules, and plugins are implementation/registration mechanisms for these processes. A USF Kernel or Classifier contract must state a meaningful invariant beyond “this function is in a schedule”; otherwise the ordinary system API is sufficient. Mechanisms may have ECS state/entities when that state has a real runtime identity or lifecycle, but they do not have to be domain constituents.

### Relationships and authority

Typed relationships are persistent content-authored links. They do not imply generic recursive traversal, propagation, or common semantics. Messages, triggered events, deferred commands, and relationships remain different mechanisms; none grants state-transition authority by itself.

An authored Universe owns a coherent composition and its state-transition boundary. Kernels and Classifiers can read and propose results according to typed contracts. The composition determines how applicable mechanisms interact, validates a candidate transition, and publishes accepted Phenomenon properties, Field representations, and Semantic State coherently. The first design should retain content-owned transition policy rather than move gravity-specific policy into ECS infrastructure. A generic effect schema is not assumed until more than one content scenario earns it.

## Representative POC target

The existing Scale 0 two-body gravity POC is the validation case. The names below describe roles, not committed Rust APIs or module names.

```text
POC Universe composition
├── Phenomena
│   ├── PointMass kind + stable Phenomenon identity A
│   │   ├── Position component
│   │   ├── Velocity component
│   │   ├── Spherical extent component
│   │   └── Average density component
│   └── PointMass kind + stable Phenomenon identity B
│       └── same independently composed property types
├── Relation: which Phenomena supply the Mass Field's procedures
├── Mass Field: analytical scalar density sampled from spherical procedures
├── Gravity Field: computed vector acceleration derived from Mass procedures
├── Gravity Kernel: evaluates the typed Field relationship and prepares evolution
├── Orbital Classifier: retains candidate/evidence working memory
└── Accepted orbital Semantic State: classification associated with the pair
```

At runtime, ECS integration installs typed identities, property data, Field representations/procedure data, classifier memory, and accepted Semantic State using substrate mechanisms. The authored composition is the one registration/installation entrypoint for its selected concepts. A transition prepares candidate changes without mutating accepted state, validates the relevant participants, then publishes them through its one POC authority. ECS systems and scheduling implement that path; they do not define its authority semantics.

This arrangement must preserve the existing POC distinction between mass-Field source selection and evolution targets. It must not manufacture a canonical sample grid merely to render the Field. A viewer may sample the Field on demand or use an implementation's available representation.

## Code ownership and organization

The organization should make these ownership boundaries easy to see without prescribing a tree:

1. **USF Core:** backend-independent identities and contracts only.
2. **USF ECS/App:** generic ECS-hosted mappings and semantic authoring/execution contracts that are genuinely shared; no gravity or orbit behavior.
3. **POC content:** authored Phenomenon types/properties, Field procedures, relationships, Classifier and Kernel logic, Semantic State types, and Universe composition.
4. **Integration code:** the code that crosses one of those boundaries, named for its actual source and destination responsibilities. It may sit next to a concept or in an integration module when that makes the ownership clearer.
5. **Workbench/UI:** downstream observation and commands over accepted state, outside the semantic definitions and transition authority.

Concept data and pure logic can be colocated when that makes a content unit easier to understand. ECS component/system/resource wiring can be separated when it is an integration concern rather than the concept itself. Module names should express responsibilities and ownership, not mechanically classify every item as a type, function, or system.

## Open design questions for the implementation plan

These are not silently resolved by the semantic-layer decision:

- What is the smallest typed bridge from Core identity/value contracts to ECS manifestations, especially when one logical identity has multiple or zero current realizations?
- Which common semantic access patterns deserve dedicated system parameters/builders, and which should remain ordinary typed substrate queries?
- How should one composition bind each authored unit's declaration, runtime installation, and any inspection metadata without creating a second registry?
- What exact capability prevents ordinary semantic mechanisms from bypassing the composition's publication authority while still permitting substrate systems for realization, diagnostics, and presentation?
- How do Fields expose authored procedures/contributions to compatible mechanisms without requiring every Field to use one storage model?
- Which participant/domain entities are warranted by current Scale 0 content, and which are just storage details?

The first implementation slice should answer these questions with the two-mass case and the fewest new mechanisms that provide enforceable value. It should not implement future electrostatics or multiscale machinery preemptively.

## Acceptance evidence

- Content imports the USF semantic vocabulary for the two-mass POC; no POC gravity concepts enter `usf-ecs`.
- Position, velocity, extent, and density can be authored as separate component values attached to a Phenomenon realization.
- A Mass Field can be sampled at arbitrary addresses, and compatible computation can access its actual typed procedures/contributions without rasterizing and rereading a visualization grid.
- Classifier working memory and accepted classification-shaped Semantic State are distinct and independently inspectable.
- The composition and installation path cannot silently disagree about which authored concepts are active.
- One transition authority validates and publishes the accepted state coherently; direct substrate access does not accidentally become the semantic happy path.
- Core remains ECS-independent; Bevy stays the selected private implementation substrate behind USF ECS/App.
- The module organization makes concept ownership and integration crossings legible and avoids new speculative registries or universal participant abstractions.

## Evidence consulted

- `USF-Living-Research-Map.md`, especially P46/R28.5, the latest ECS comparison reopening, and the foundation audit follow-ups on identity, content composition, Field procedures, and semantic/classifier distinction.
- `USF-Proposed-Changeset.md`, particularly §§1–9 and the progressive Scenario A/B validation requirements.
- Current `usf-ecs-prototype` API and capability inventory: `README.md`, `docs/architecture/usf-ecs-bevy-surface.md`, `docs/architecture/usf-ecs-todo.md`, and `crates/usf-ecs` / `crates/usf-app` public surfaces.
- Current USF POC content and runtime integration, including `usf-content/universes/POC.universe.rs`, Field/Kernel/Classifier/Semantic-State modules, `src/bevy_integration.rs`, and `src/runtime/transition.rs`.
