# USF ECS private API implementation plan

## Files and ownership

- `crates/usf-ecs/src/component.rs`: USF component/resource carriers and storage markers.
- `crates/usf-ecs/src/bundle.rs`: sealed USF component bundle contract.
- `crates/usf-ecs/src/entity.rs`: opaque public entity handle and internal conversion.
- `crates/usf-ecs/src/system_param.rs`: wrapped resource/query/command/message parameters.
- `crates/usf-ecs/src/message.rs`: message payload carrier and typed reader/writer surface.
- `crates/usf-ecs/src/world.rs`: typed world views and component/resource operations.
- `crates/usf-ecs/src/lib.rs`: only USF exports and prelude; private backend imports.
- `crates/usf-app/src/schedule.rs`: public schedule vocabulary and internal label mapping.
- `crates/usf-app/src/app.rs`: public app wrapper and private system registration bridge.
- `crates/usf-app/src/lib.rs`: app-owned public API, with no Bevy re-exports.
- `examples/content/src/main.rs`: plain Rust content data plus USF-only app/ECS authoring.
- `README.md`: actual supported API and explicit coverage boundary.

## Tasks

1. Replace the ECS facade exports with USF-owned `Component<T, Storage>`,
   `Resource<T>`, storage markers, and opaque `Entity`; keep all Bevy imports private.
2. Add USF system parameters for component iteration/mutation, resource reads/writes,
   command-based bundle spawn/insert/despawn, and typed messages.
3. Replace App forwarding with custom `App`, `World`, `Plugin`, `Schedule`, and
   `SystemFunction` APIs backed internally by Bevy App/ECS. Keep Bevy types out of
   every public signature.
4. Rewrite the example with nested plain-data definitions, USF component/resource
   carriers, multi-parameter systems, a plugin, message transport, world spawn, and updates.
5. Update README to report the actual wrapper contract and name the not-yet-covered
   Bevy facilities without claiming parity.
6. Run `cargo check --workspace --locked --offline`, run the example, search the
   content package for Bevy references, and check the diff. No tests are added or run.

## Expected result

The content example compiles and runs using only public USF APIs. Neither public
USF crate re-exports Bevy, and no content source or manifest names Bevy.
