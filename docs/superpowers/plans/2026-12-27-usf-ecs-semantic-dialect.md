# USF ECS Semantic Dialect Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [x]`) syntax for tracking.

**Goal:** Add a minimal, content-facing USF semantic authoring layer over the existing ECS substrate and prove it with a compact Scale 0 universe example.

**Architecture:** Keep `usf-core` independent and Bevy private; make `usf-ecs` depend on the exact Core revision and reuse its backend-neutral contracts rather than copy them. Add typed ECS realizations and accepted-state storage around those contracts, with explicit low-level substrate access retained for integration. One typed Universe composition owns its content declarations and installation function, avoiding a second registry or graph. The example demonstrates independently composed Phenomenon properties and a sampled analytical Field without adding gravity behavior to `usf-ecs`.

**Tech Stack:** Rust 2024, `usf-ecs`, `usf-app`, private Bevy ECS/App 0.20.1.

**Spec:** `docs/superpowers/specs/2026-12-27-usf-ecs-semantic-dialect-design.md`

## Global Constraints

- Keep `usf-core` ECS-independent and Bevy private behind USF ECS/App.
- Keep gravity, orbit, and POC-specific rules out of `usf-ecs` and `usf-app`.
- Keep Phenomenon identity independent from ECS `Entity` identity.
- Allow Phenomenon properties to be independent typed components.
- Do not impose a Field grid or storage model.
- Keep Classifier working memory distinct from accepted Semantic State.
- Do not add a generic participant type, dynamic registry, graph DSL, or speculative effect pipeline.
- Preserve existing user files and unrelated working-tree changes.
- Do not grow the test suite casually; use a focused compile/run example as the slice’s evidence.

## Review Focus

- Identity survives loss or replacement of a runtime realization: demonstrate that the semantic ID is stored separately from the ECS handle.
- A Phenomenon does not own all physical properties: attach and query position, velocity, extent, and density as separate component payloads.
- Composition cannot list content differently from what it installs: have one composition value call one typed installation path.
- Field semantics do not force sampling storage: use an analytical example with arbitrary-address sampling and no raster/grid type.
- Generic ECS remains available without becoming the semantic default: keep it in a clearly named substrate module/prelude.

---

## Files and responsibilities

- `crates/usf-ecs/src/semantic/phenomenon.rs`: Phenomenon kind/realization markers using Core `PhenomenonId`.
- `crates/usf-ecs/src/semantic/field.rs`: Core Field contract exports and ECS storage adapter.
- `crates/usf-ecs/src/semantic/semantic_state.rs`: ECS component wrapper for Core accepted Semantic State.
- `crates/usf-ecs/src/semantic/universe.rs`: typed composition contract and installation entrypoint.
- `crates/usf-ecs/src/semantic/mod.rs`: semantic public exports.
- `crates/usf-ecs/src/lib.rs`: expose `semantic` and move current broad convenience exports behind `substrate::prelude` while preserving current root exports during the prototype transition.
- `crates/usf-ecs/src/substrate.rs`: explicit low-level ECS prelude; no duplicated implementations.
- `examples/content/src/main.rs`: replace the broad API tour with a compact semantic two-body composition showing independent properties, a sampled analytical Field, and installation through one Universe composition.
- `examples/content/Cargo.toml`: retain only dependencies/features used by the semantic example.
- `docs/architecture/usf-ecs-semantic-dialect.md`: explain the semantic/substrate boundary, identity mapping, installation ownership, and current limits.

## Tasks

### Task 1: Establish Core-backed semantic identity and Phenomenon realization

**Files:** create `semantic/phenomenon.rs`; modify `semantic/mod.rs` and `lib.rs`.

**Produces:**

- Reuse `usf_core::PhenomenonId`, avoiding a duplicate semantic identity type.
- `PhenomenonKind` as a marker trait for content-defined kinds.
- `Phenomenon<K>` as an ECS component payload containing only the stable identity and kind marker; physical properties remain separate payload components.
- A clearly named `substrate::prelude` for the existing general ECS imports, while preserving direct root exports during this slice.

- [x] Implement the semantic module and explicit substrate prelude.
- [x] Add rustdoc explaining the distinction between semantic identity and world-local entity identity, and between a Phenomenon kind and its independently attached properties.
- [x] Confirm the crate builds with `cargo check -p usf-ecs`.

### Task 2: Integrate Field identity and storage-independent sampling

**Files:** create `crates/usf-ecs/src/semantic/field.rs`; modify semantic exports.

**Produces:**

- Public USF ECS semantic exports for Core `FieldId`, `FieldInstance`, and `FieldRead`.
- `FieldRead` retains the Core contract: associated address/value/error types and `sample(&self, address: &Address) -> Result<Option<Value>, Error>`.
- No mandatory procedure, contribution, grid, entity, resource, or storage requirement on the trait.

- [x] Implement the smallest typed Field contract and document absent versus invalid/error semantics.
- [x] Confirm the crate builds with `cargo check -p usf-ecs`.

### Task 3: Store accepted Semantic State and make Universe composition own installation

**Files:** create `crates/usf-ecs/src/semantic/universe.rs`; modify semantic exports.

**Produces:**

- `AcceptedSemanticState<T, Subject>` component payload wrapping Core `SemanticState<T, Subject>` without changing the Core value type or authority.
- Re-export Core `Classifier` and `Kernel` contracts; their working memory/output remains content-authored.
- `UniverseComposition` with typed `Scale` domains and one `install(&self, seed: u64, world: &mut WorldMut<'_>) -> Result<(), Self::InstallError>` entrypoint. It is not forced to implement Core `UniverseDefinition` until the state/transition seam is defined.
- No independent metadata list plus installer registry; content’s composition value itself is installed.
- Installation error is typed and returned to the content owner; no silent partial success policy is implied.

- [x] Implement only the composition contract needed by the example; do not add registration, reflection, or dynamic dispatch.
- [x] Confirm the crate builds with `cargo check -p usf-ecs`.

### Task 4: Prove the semantic path in the content example

**Files:** replace `examples/content/src/main.rs`; adjust `examples/content/Cargo.toml`.

**Produces:** a short Scale 0 example with two PointMass-kind Phenomena, separate position/velocity/spherical-extent/average-density components, an analytical mass Field sampled at arbitrary positions, and one POC Universe composition that installs the content. The example must use the semantic vocabulary for domain concepts and low-level substrate APIs only where the composition installs or observes them.

- [x] Replace the broad ECS feature tour with the focused example and a short run output showing both stable identities and separate property values.
- [x] Compile and run with `cargo run -p usf-content-example`.
- [x] Review the example for gravity-specific implementation accidentally placed in `usf-ecs`; keep all such content in the example.

### Task 5: Record the boundary and update completion evidence

**Files:** create `docs/architecture/usf-ecs-semantic-dialect.md`.

- [x] Document what the new semantic API owns, what remains substrate-level, how identity maps to a realization, and what is deliberately not solved yet (Field procedure introspection and classifier/kernel authority).
- [x] Run `cargo fmt --check` and `cargo check --workspace`.
- [x] Inspect the final diff and confirm `rust_out` remains untouched.

## Self-review

- The first slice directly addresses Core-backed semantic vocabulary, stable identity, independent properties, Field sampling, accepted-state storage, and one composition/install path.
- It does not claim to finish the full design: Field procedure access, mechanism state/authority, transition validation/publication, and a complete host-to-workbench observation model remain follow-on work.
- The example is the acceptance evidence; no new tests are added.
- The Core git dependency is pinned to commit `ba5ed60b54710ade9740299de05dc56b56390887`; updating it requires a deliberate API compatibility review.
