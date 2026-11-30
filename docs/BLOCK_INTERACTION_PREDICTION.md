# Responsive block placement and breaking

Updated 6 November 2026 against the local RetroMCP Beta 1.7.3 references:
`PlayerControllerMP`, `PlayerController.sendBlockRemoved`, `ItemBlock`,
`WorldClient`, and `WorldBlockPositionType`.

Completed mining removes the block locally when the completion packet is sent.
Valid placement plans likewise update local terrain when the use packet is sent.
Picking, collision, lighting, signs, and subsequent placement checks see that
terrain immediately. The existing placement checks still enforce loaded terrain,
block support, orientation, and player clearance. Multi-block plans place both
halves together.

The interaction frame invalidates affected chunk meshes and starts available
workers immediately. The edited chunk and any neighbor with changed faces take
priority over ordinary streaming for mesh generation and GPU upload. A
successful local break prediction allows retries after the normal mining
cooldown if the server restores the block.
Debris for completed mining also appears locally, without a duplicate burst on
confirmation. Inventory contents, tool wear, drops, and server-side block
callbacks remain authoritative server results.

Each cell retains its last confirmed state and an ordered queue of local edits.
Older placement echoes cannot resurrect a block that was already mined locally.
Rejections replace predicted terrain with the server's state. Rejecting one part
of a multi-block placement rolls back its still-pending companion edits too.
Unconfirmed edits expire after four seconds, matching WorldClient's 80-tick
fallback at 20 Hz. Sign text and displaced liquid metadata are retained for
rollback. Chunk updates, unloads, explosions, and respawns clear affected pending
state so old predictions cannot resurrect terrain later.

Validation: 216 regular tests pass. Added coverage verifies placement before any
server reply, acceptance, protected placement rejection, multi-block rollback,
metadata restoration, unloads, ordered place/break echoes, and mesh-worker output
with no server confirmation. The worker test also starts an obsolete job before
the edit and verifies that only the updated mesh reaches the upload queue.

These are deterministic state and mesh-pipeline checks; no new live-server
latency benchmark was run for this change.

7 November 2026: fast single clicks (150 ms apart) placed only 2 of 3 blocks on
a local vanilla server. Presses inside the 5-tick held repeat were dropped, and
a press still held when the window ended placed late, wherever the crosshair had
moved by then. Each press now uses at once (see INTERACTIONS.md), and the run
placed 3 of 3 with no rollbacks. Placement checks now also use the player's
real feet and refuse cells occupied by other entities, as Beta's client does.
