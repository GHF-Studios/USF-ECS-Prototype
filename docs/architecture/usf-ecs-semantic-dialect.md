# USF ECS semantic dialect

`usf-ecs` is both the private Bevy ECS substrate and the ECS integration for
USF Core. It depends on a pinned Core revision; Core does not depend on ECS.
`usf_ecs::prelude` is the semantic import surface. General ECS operations stay
available under `usf_ecs::substrate::prelude` for integrations and content
whose job is explicitly low-level.

## The meanings carried by this layer

- **Phenomenon:** `usf_core::PhenomenonId` is the content identity.
  `semantic::Phenomenon<K>` places that identity and a content kind marker on
  one ECS realization. The local ECS `Entity` is only the handle for that
  realization. Property payloads such as position, velocity, extent, and
  density stay separately authored components.
- **Field:** Core owns `FieldId`, `FieldInstance<R>`, and `FieldRead`. A Field
  can therefore have arbitrary-address sampling without a storage promise.
  `semantic::FieldRepresentation<R>` is an optional ECS component adapter for
  a chosen representation; a content Field may instead be stored elsewhere.
  Its concrete representation can expose procedural contributions directly.
- **Semantic State:** Core owns the accepted state value, ID, and subject.
  `semantic::AcceptedSemanticState<T, Subject>` is one ECS component
  manifestation. Classifier working memory stays a distinct content-authored
  value, commonly a resource or mechanism state component.
- **Classifier and Kernel:** `Classifier` and `Kernel` are the Core contracts,
  re-exported by the semantic prelude. They describe recognition and
  evaluation. An ECS system or schedule is an execution location, not the
  definition of either concept.
- **Universe:** Core owns backend-neutral `UniverseDefinition` and
  `UniverseState` contracts. `UniverseComposition` owns the Scale domains and
  ECS installation operation for one concrete runtime content value, so the
  caller installs that value itself instead of maintaining an independent
  inventory. The two contracts are re-exported side by side, but the example
  does not force the Core `UniverseState::step` API to pretend it is the ECS
  transition authority.

The API avoids a universal ECS entity for every USF concept. The example uses
Phenomenon realization entities, Field representation entities, and an
accepted Semantic State entity because each is independently inspectable in
that content. A different Field representation can use a resource or other
storage without changing the Core sampling contract.

## Transition ownership in the example

The example's `PocUniverse` produces one `PocState`; installation uses that
state to create its ECS manifestations, Field procedures, classifier working
memory, and initial classification through an explicit
`AcceptLatestObservation` content policy. Its `transition` system is the only
writer in this example for the participating Phenomenon properties, Field
representations, classifier memory, accepted Semantic State, and tick state.
It verifies exact Phenomenon IDs, Field IDs, and Semantic State ID/subject;
samples the installed Gravity Field; prepares next values; and checks
numerical validity before committing them. The example keeps gravity and
orbital rules in content; `usf-ecs` only supplies semantic contracts and ECS
storage bridges.

The classifier produces an observation, while the named content policy decides
which observation becomes accepted Semantic State. This example policy accepts
every latest observation immediately; it is deliberately simple, not a generic
acceptance or hysteresis mechanism.

This establishes a working shape, not a universal transaction framework.
`UniverseComposition` documents the no-partial-install-on-error contract,
but Rust's type system does not currently enforce it. The example validates
its two body definitions before installation. A later content case should
determine whether composition needs a reusable prepare/commit mechanism.

## Current limits

- A Field's procedural contributions are content-owned. This layer does not
  yet define a common procedure-enumeration contract for heterogeneous
  contributions.
- The example's Gravity Field owns a copy of the Mass Field's sphere
  contributions. Its composition and transition update the two together, but
  the Field relation is not yet a live procedural dependency. The transition
  also silently declines to advance if a required ECS query is missing or
  non-unique; it does not yet publish a diagnostic for that malformed state.
- The Core contracts do not yet define shared mechanism identity, storage, or
  authority. The example stores stateful classifier memory as an ordinary
  typed resource and uses one content-owned transition system as authority.
- The Core `UniverseDefinition` / `UniverseState` lifecycle is not yet unified
  with the ECS-owned transition and observation path. The current Core state
  contract has no ECS authority or projection interface; this integration
  needs an explicit design instead of silently treating `step()` and a
  scheduled ECS transition as equivalent.
- Semantic mutation authority is a content convention at this stage. The
  example has one scheduled writer, but `substrate` access and mutable wrapper
  methods let other systems bypass that convention. A future authority
  contract must prevent bypass while allowing integration and presentation
  systems to read or request changes.
- The example's `Vec3` is local demonstration math. A shared USF-facing math
  value contract remains open and is not inferred from Bevy's re-exports.
- FieldRepresentation and AcceptedSemanticState are one ECS mapping each,
  not mandatory universal storage choices.
- No dynamic catalog, reflection layer, graph authoring, scale scheduler, or
  generic effect pipeline is introduced.
- The import prelude now means semantic USF content. The old ECS vocabulary is
  still directly available from crate root and through `substrate::prelude`.

## Build provenance

The dependency on `usf-core` is pinned to commit
`ba5ed60b54710ade9740299de05dc56b56390887`. This prevents a moving branch from
silently changing the Core/ECS contract during prototype work; update it only
after reviewing the Core API changes alongside this integration.
