# Reviewer B re-read of PR 11099 at 1561c9be2 — verdict: APPROVE

The fix pass holds. I could make no false statement, my three earlier faults are now caught, and the deleted guard withheld only true proofs as far as I could see. Two things to know before merging: GitHub reports the PR as not mergeable with main (`mergeable: false`, `dirty`; the `merge ref` check fails at this head), and it is still a draft, so no hosted test has run.

## Findings
1. **NOTE, sure — the PR conflicts with main now.** main moved to f616208ef after the author's merge. Whoever merges main in again should re-run the new rows.
2. **MINOR, DEMONSTRATED, sure — the fuzz that guards the statements runs four documents in the suite.** `stated_rows.rs` `SEEDS = 57..61`: 55 statements, 1.5 s. Its strength is in wider runs, which nothing schedules. At 0.35 s a seed there is room for more in the fast set.
3. **NOTE, by inspection, unsure — the argument at `union` assumes one key is one pose.** A role is keyed by its cell's construction, and `Spelled`'s own comment says a split's two halves hold section cells "by one construction" on two sides. A statement about such a key could be wrong in sense. I found no way to a panic or a false proof from it: each copy's `on` key is joined once, so the joins cannot disagree, and a plane is one plane whichever way it faces. `mated.rs` takes `turned` only from flag and pivot keys, which are poses and not cells. Not run: no split is in either fuzz.
4. **NOTE, unsure — "every number moved" may not reach typed literals.** `stated_rows::moved` moves free variables. I did not confirm that a `len(2.0)` in a profile is one. For statements (rigid facts of the mates) it matters little.

## A. Can a false statement still be made?
- **Not that I found.** The author's fuzz on my seeds: 600 documents at the default ε (10,265 statements, each read today and moved), 300 at 1e-6 (5,187) and 300 at 1.37e-12 (5,354). No wrong statement, no `unreachable!`. The ε took effect (the run prints it).
- **Independence: good, with one tie.** Positions come from the solver and `bound_pose`, not from `stated.rs`. `Placed::seen` does call `pose_at` (code under test) to decide which copy's map to drop.
- **Would it have caught the reviews' findings?** For statements, yes, at its four default seeds. Three faults I planted:
  - maps ignored in `alike`: `unreachable!` at once;
  - a role turned over where it has no sense: wrong statements;
  - a cut's turn dropped in `equate`: wrong statements.
- **What it misses:** everything in `mated.rs` and the replay (the rows' and my fuzz's job); `Completed` (the edited document); splits, mirrors, families, picks, instanced parts; slid, spun or named poses and roles of roles; cones and tori. Loops cannot be written (a copy mates only to what stands already), so they are untried, by the fuzz and by me.
- By reading: a pivot's `Axis` and `Point` roles read the same `face_pose`/`edge_pose` fields as `PoseDef::Axis` and `PoseDef::Point` (`eval/wire/pose.rs` `read_off_body`), so the role keys cannot disagree in sense with the plain reads.

## B. The deleted guard
- **No false proof found; by inspection, likely.** A member: `a_member_of_a_row_is_seated_by_its_own_flag` proves the walls by the member's own flag and leaves them a finding by the next member's, so the name does find the right member, and the step between members stays in the forms. A piece: the row shows the piece's walls a finding, never falsely proven. I built no further scene of my own.

## C. My findings
- **1 (cylinder direction): done.** Fault replanted: `a_shaft_off…` red at "a lean" (seen with the `ZeroWord` mask).
- **2 (maps in "written alike"): done.** `one_flag_read_in_two_copies_is_two_flags` red, and the fuzz panics.
- **3 (`whole`): done differently** (guard deleted, two rows). See B.
- **4, 5 (the P1 row): done.** It names the plate's flat top and gives the cause.
- **8, 9 (the two departures): done**, in the row and the module header.
- **Still open, style:** the two assertions that pin filed defects (`[FLUSH]` for the rounded corner, `FLUSH_BY_VALUE` on the section's edge) carry no note that fixing the rows turns them red.
- **My fuzz again on this head:** 55 scenes, 125 rows, 43 proven, all 43 still one after every number moved; 19 unproven parted.

## D. The two faults the author calls unable to change an answer
- **Agreed, both.** Run: with the second plane's `across` dropped (flag and pivot), and with the pivot's facing Zero dropped, all 17 structural rows answer as before (the two red ones masked).
- By reasoning: for unit normals the second `across` follows from the first plus equal leans. The facing along a pivot's axis is ±1 at every value, so it only cross-checks `turned` against the row's sense. That is still worth keeping: a wrong `turned` is exactly what it would catch.

## Held
The new `one_plane` signs, checked case by case for same/opposite × turned/not. The two rows red by main's fault pass with the mask.

## Not checked
The fast set, clippy, rustdoc and the gates (as asked); `Completed`; the base-versus-head census (still not done); the viewer, Python, demos; findings 3 and 4 above by running.

Local patches (fault switches, a seed switch, the mask) were reverted and not committed. `review/11099-y` holds my probes 