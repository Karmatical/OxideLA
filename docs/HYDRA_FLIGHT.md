# Hydra flight

The supplied Java Hydra jar mod was inspected using javap on 2026-11-12.
SHA-256: `c802a4f55f431cb0ba0c2d684a78152eb96b4d705aab906a296eeba32ac5e6ef`. Bytecode listings remain in ignored
`.local/hydra-flight/`; no reference code or assets were added to the crate.

The reference gate is the exact `staff_menu` perk in the JSON `perks` array from
`https://micro.os-mc.net/profile_service/perks/of/<username>`. This is a Hydra
profile-service entitlement, not a protocol-14 server permission packet. Rust
uses the validated launch username and one asynchronous lookup at startup;
pending, malformed, missing or failed responses deny flight. No cached grant or
local bypass is used. The game server remains authoritative over positions,
collisions and damage. Live staff-account/server acceptance has not been tested.

R toggles flight, Tab+wheel changes saved speed through 1, 2, 3, 4, 5, then 10, 15 and so on
to 100 (default 10); scrolling down reverses this sequence, Space ascends, and the normal Sneak binding descends. Toggle flight and
Flight speed replace the old Fly down/Fly fast entries in Controls. Old saved
bindings 10/11 migrate to R/Tab once; subsequently rebound keys persist. The
normal movement bindings also apply during flight. While active, speed scrolling
consumes the wheel instead of changing hotbar slots. The yellow bottom-left
indicator reports the active multiplier. Flight shuts off when leaving a world,
sleeping, dying or riding. Its active state is not persisted.

Movement was checked against the jar's local-player movement override and
living-entity gravity branch: fixed 20 Hz movement, vertical motion adds/subtracts
0.15 per tick (Sneak takes precedence), no vertical input resets vertical motion
to zero, horizontal displacement is multiplied by speed, vertical displacement
by integer speed/2 (with a minimum of 1 so ascent/descent remain usable at
the custom speed 1), and the normal air gravity subtraction is omitted. Vanilla
horizontal acceleration, friction, vertical drag, fluid behavior and collision
clipping remain active. The optional Java Slow Smooth Cam mode is not exposed;
these are the default flight rules. F4, --fly, and render-frame camera flight
have been removed.

Oxide deliberately fixes Beta's footstep backlog: after emitting a step, the next
threshold is the integer part of the current walking distance plus one, rather
than the previous threshold plus one. Airborne distance still contributes to the
walking/bobbing accumulator, but landing cannot replay skipped thresholds while
standing still. A fast tick emits at most one walking sound. This is an Oxide
behavior change, not a claim of Java parity.

Regression tests check exact permission parsing and denial, saved binding
migration, speed persistence, the complete speed sequence in both directions, low-speed persistence,
numerical movement at speeds 1/2/3/4/5/10/100, hover,
Sneak precedence, gravity on exit, and wall collision. The jar was inspected
statically; these tests are not an executed Java/Rust differential trace.

Validation: 380 workspace tests passed. GPU checks passed 51/52, with the same
pre-existing entity-camera retained/rebuilt mesh comparison failure. The updated
Controls capture was visually inspected. Formatting and strict Clippy remain
blocked by existing repository findings.
