# Complete USF ECS and App Surface Implementation Plan

> **For agentic workers:** Implement the plan on `main`; no feature branch. Preserve any unrelated local work. User explicitly prefers few, meaningful tests; prioritize compiler and example validation and document invariants.

**Goal:** Provide a concept-organized, Bevy 0.20.1-complete USF-facing ECS and app surface without public Bevy re-exports or source-level Bevy references in content.

**Architecture:** `usf-ecs` and `usf-app` own public API concepts. Private backend adapters implement those APIs using Bevy. A companion proc-macro crate emits USF hidden-support paths, never Bevy paths. The capability inventory in `docs/architecture/usf-ecs-bevy-surface.md` is the coverage contract.

**Tech Stack:** Rust 2024, Bevy ECS/App 0.20.1, Rust procedural macros.

**Spec:** `docs/architecture/usf-ecs-bevy-surface.md`

## Global Constraints

- No public re-export of Bevy APIs.
- Content source and manifests depend only on USF crates.
- Public files are grouped by USF concept; backend system-parameter plumbing is not an authoring module.
- Match Bevy 0.20.1 semantics for any capability advertised as supported.
- Do not add a broad, low-value test pile.

## Review Focus

- Macro-generated implementations must compile in downstream content without Bevy paths.
- Query and command adapters must preserve backend access validation and deferred-application behavior.
- Event and message systems must remain distinct.
- Relationship/hierarchy updates must preserve backend lifecycle behavior.
- Optional backend features must be available through USF-owned feature flags without accidental default-feature drift.

### Task 1: Concept module boundaries

**Files:** `crates/usf-ecs/src/{component,resource,entity,bundle,query,commands,message,event,observer,relationship,change_detection,world,system,schedule,reflection,template}.rs`, `lib.rs`.

- [ ] Move definitions out of `system_param.rs` into concept modules.
- [ ] Split resource contracts from component contracts.
- [ ] Keep common private adapter helpers under a clearly private `backend` module.
- [ ] Make every public module's exports and backend references explicit.

### Task 2: USF derive and authoring macros

**Files:** workspace manifest, `crates/usf-ecs-macros/**`, hidden support in `usf-ecs`.

- [ ] Add USF-owned derives for component, resource, message, event/entity-event, query data/filter, system parameter, labels/sets, and reflection where the backend supports them.
- [ ] Resolve generated paths to `usf-ecs`/`usf-app` hidden support; generated source must not mention Bevy.
- [ ] Make generated diagnostics identify authored source spans and invalid attributes.

### Task 3: ECS mechanisms

**Files:** concept modules under `crates/usf-ecs/src/`.

- [ ] Cover the inventory's world/storage, data/lifecycle, query, mutation/communication, reaction/relation, execution, and optional integration families.
- [ ] Add safe USF wrappers for backend public mechanisms; keep unsafe/internal memory internals private with documented reasons.
- [ ] Ensure representative generic composition works without content-side Bevy names.

### Task 4: App mechanisms

**Files:** `crates/usf-app/src/{app,plugin,schedule,runner,sub_app,lifecycle,lib}.rs` and its manifest.

- [ ] Cover app lifecycle, plugins/groups, schedules, runners, sub-apps, task-pool, panic/error handling, hierarchy propagation, and app feature flags.
- [ ] Keep Bevy types private to `usf-app` implementation.

### Task 5: Content demonstration and coverage record

**Files:** `examples/content/**`, capability inventory and README.

- [ ] Rebuild the example around the complete concept-organized surface.
- [ ] Mark every inventory capability implemented, intentionally backend-private with rationale, or still missing; do not call the result complete while any user-facing item is missing.
- [ ] Remove stale claims and update import/use examples.

### Task 6: Verification

- [ ] Run `cargo check --workspace --locked`.
- [ ] Run `cargo doc --workspace --no-deps`.
- [ ] Run the content example and inspect its output.
- [ ] Inspect public API/source for Bevy leaks and inspect example source/manifests for direct Bevy references.
- [ ] Commit the coherent completed work on `main`; push if the remote is reachable.
