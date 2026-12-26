# Review of PR 11443 at a86c3d2c, `shell/review-11443-r1`

**Verdict: NOT-MERGEABLE-AS-IS.**

The idea holds, and where the recut works the bodies are right: I found no wrong
body. But the head aborts the process on ordinary round bodies, one of which
main shells, and it refuses read-back bodies that main shells. Both come from
`crates/topo/src/cuts.rs`.

Probes: `crates/step-import/examples/r1p.rs` (`r1p specs < file`), with spec
generators in `review-11443/`. Each shelled body was held to the volume and the
cell counts of the body cut directly at the inset sizes, to tier 3, to a closed
mesh, to 120 winding points and to its records. "Main" is the merge base,
4e3bb727fd. Lengths are in mm, t = 1 unless said.

## Findings

### MAJOR 1. `topo::shell` panics where two lines of one wall come off. DEMONSTRATED, sure
`cuts.rs:391` (`extent`, called by `TakenOff::lay`): "entered unreachable code:
face 8v1 ... does not resolve". The lines come off nested. The inner line's
`kef` kills a face that the outer line's `standing_for` points at. The inner
`lay` mints that face again under a new key and tells the trace. The outer `lay`
then uses its old key without asking the trace.

- **A body that main shells** (`d.py`, `mixA`): a rod r 10, half length 35,
  drawn as three arcs (rulings at 0, 120 and 240 deg), with branches r 6 at
  144.8 deg (z -17) and 335.2 deg (z +17). Main: OK, F22 E54 V36, right by every
  check, closed, opened and read back. Head: panic in all three. No ruling of
  this cavity changes what it meets: both lines are taken off for nothing
  (MAJOR 2).
- **Plain bodies that main refuses with a typed error** (`c.py`): the same rod,
  half length 30, with one through hole r 4.5 at 30 or 32 deg. Head: panic. Read
  back from STEP, the 30 deg body shells right (F14 E36 V24), so it can be built.
  A four-arc rod with branches r 5.5 at -32 and 122 deg panics native and read
  back. So does a six-arc rod spun 30 deg with one branch r 5.3 (native).
- **A document of the app**: an extruded circle split in three, less an extruded
  4.5 mm hole, shelled by 1. Evaluating it panics (`crates/editor-core/tests/r1_names.rs`,
  `r1_document_of_a_three_arc_rod`, seam at -30 deg; the other seven angles build).
- Random draws hit it too: `swap 21 2` (native and opened), `swap 31 1` (read back), `three 31 0` (native).

It needs a wall of three or more faces and two adjacent rulings coming off. No
committed row has such a wall.

### MAJOR 2. Bodies that main shells and the head refuses. DEMONSTRATED, sure
The PR says "No body that main shells is known to refuse now". `cuts::displaced`
counts where the cut's line meets the *whole infinite surface* of each wall
beside its faces. A branch that leaves the **back** of the rod therefore changes
the count of a seam on the front that it never touches. The seam comes off for
nothing. On a read-back body, the arcs that it parted on another branch's loop
then do not join, and the shell refuses.

`b.py`, `farA*`: a rod r 10 with one seam at 0 deg, branch A r 6 at 0 deg
(z -13), branch B r 6 at 180 + d deg (z +13), d between asin(5/9) and asin(.6),
through STEP and back. Main: OK, F18 E36 V24, 4 poses of 4. Head: refused, 4 of
4, with `Escalated`: "whether the offset face and its edges land where they
should is undecided: margin 1.049e-9 ... Recourse: move the geometry, or tighten
the tolerance". Nothing of the solid is in the band, so that sentence misleads.
With a hole r 2.5 in place of A (`farH2.0`), head refuses 2 poses of 2 and main
shells them. Turning B well away makes the head shell again.

The same false choice reaches MAJOR 1 through `mixA`. The PR says of it "a cut
that it takes off for nothing is laid as it was", and ledger row F98 says it
"gets the cells it had". Neither holds.

### MAJOR 3. Names change on a cavity where nothing changed. DEMONSTRATED, sure
The native `farA` bodies build right on both sides, with the same cells. Main's
record is all `Inner(edge)`. The head gives branch A's four loop arcs `PartOf`
origins, so they are named as `Merged` sets with fragments. `d.py` `back2` and
`mir2` do the same to two arcs. `moved_cells.rs` (`Trace::edges`) matches old
arcs to new ones by their pair of faces, and on these walls both arcs of a loop
have the same pair. The PR says "A cavity whose seams all stay as they were keeps
every name". A reference to such an edge in a saved document would be lost on
this change. That last step is BY-INSPECTION (likely): I did not run it through
editor-core.

### MINOR 4. `OtherFaces` is common, and its sentence replaces a better one. DEMONSTRATED, sure
The PR and
`work/shell/a-wall-face-that-an-inset-uses-up-beside-a-cut-refuses.md` say that
no body is known to reach it. These do: a four-arc rod r 10 with seams at 40 or
45 deg to a hole r 6; `swap 21 5`; `swap 31 1` and `31 2`; `peanut 31 0`.
On `peanut 31 0` main says "a wall this thick leaves the cylindrical face,
0.0012078382 m across, no width ... Recourse: use a thinner wall", which is true
and enough. The head says to turn the wall "or use a thinner or thicker wall".
By inspection, neither turning it nor thickening it helps there.

### MINOR 5. Poses that still refuse and are not listed. DEMONSTRATED, sure
"A pipe tee or a cross-drilled rod now shells wherever its seams are" is too
strong. `slant 11 2` (a four-arc rod with a slanted hole r 1.517, t 1.81) refuses
`MovedCornersPass { cause: Seam }` native, opened and read back. It is a
cross-drilled rod, and the inset builds as (8, 24, 16).

It may be the edge that "the wider ball misses too" which the PR names under
"What is least sure"; its list of what still refuses does not have it.

### MINOR 6. The rows do not hold the correspondence record. DEMONSTRATED, sure
Five one-line faults in what the unit writes pass every row that takes a cut off
(26 of the 28 in `shell_pipe_tee.rs`, the names row, and the four
read-back rows): the two faces beside a cut swapped (7), the vertex map reversed (8), a
moved sketch record left where it was (10), a crossing's `starts` flipped (12),
the sketch record of a laid cut dropped (19). Each changes the record or the names
of real bodies in my probe, but for 8 and 12, which my probe does not read either.
The names row asserts that a seam has one `Enters` and one `Leaves`, and not
which corner is which. So a face or a corner could take another's name unseen.

### NOTES
- **7.** A seam 20 eps inside the moved hole refuses `Touches`, "without crossing
  it", at both eps. It crosses, and the inset builds. (`thr.py`; DEMONSTRATED, sure)
- **8.** At +20 eps past a passing pair of seams the refusal is a raw
  `Op { DescriptionUncertified }`. (`thr.py`; DEMONSTRATED, sure)
- **9.** Within 0.5 eps of two seams passing, two corners become one and an arc
  goes. `VertexOrigin` has no merged form, so the record names one old corner and
  drops the other in silence. (DEMONSTRATED, sure)
- **10.** `cuts.rs` `landings` refuses `MovedEdgesUnread { edge, other: edge }`, so
  a two-edge sentence names one edge twice. (BY-INSPECTION, sure)
- **11.** `MovedCells::state` states an edge made whole from several as
  `Divided` with one piece. `lineage.rs` gives `Held` for a cell that a join took
  in. (BY-INSPECTION, likely)

## The claims

| # | Claim | Result |
|---|---|---|
| 1 | Bodies right | **Held**, where a body is built. 120 seeded bodies, 272 good shells (tee, bore, blind, slanted, cone, two and three pipes, near-equal pipes, bosses across a seam) at 1e-9 and 39 at 1e-6, native, and most also opened or read back. Every one passed volume, tier 3, mesh, winding and cell counts. |
| 2 | No pose silently wrong | **Held** in what I tried. With `displaced` or `passed` switched off, every body that needed the recut refused typed, and the others were unchanged. |
| 3 | A cut taken off for nothing comes back the same | **Fell**: MAJOR 1 (panic), 2 (refusal), 3 (names). With `displaced` forced to take every line, 4 of 10 seeded bodies panic and the record or the keys of 5 more change. |
| 4 | Several cuts at once build or refuse truly | **Fell**: MAJOR 1, MINOR 4, NOTE 7. |
| 5 | Near the thresholds | **Held.** Seams put at 0.1 to 2000 eps on each side of entering a hole, leaving a loop and passing each other, eps 1e-9 and 1e-6: the right cells or a typed refusal, 42 poses at each eps. NOTES 7 to 9 are on wording. |
| 6 | `MovedCells` right, every caller compiles | Records **held** (every row's edge lies where its source does, moved), but for NOTE 9. By grep nothing in demos, viewer or the Python binding uses the changed signatures. Compiling them is **not settled**: the demos and Python jobs were skipped on this head. |
| 7 | Names | **Fell** for cavities where nothing changed (MAJOR 3). Where no line comes off, the naming record equals main's. In documents (rod or tee, 6 thicknesses from 0.1 to 1.2 mm, 5 seam poses that build) no surviving name moves to another edge or corner. |
| 8 | Records afterwards | **Held.** Shelling again, uniting, cutting and a STEP round trip pass on recut bodies, but for STEP imports undecided in the band (a limit of import). Some later cuts refuse `JoinCarrierUnsupported`, also on bodies with no recut. |
| 9 | Read-back bodies | Those that shell are right. **Fell** on MAJOR 1 and 2. |
| 10 | Nothing that main shells refuses now | **Fell**: MAJOR 1 (`mixA`), MAJOR 2. In the seeded survey alone (seed 31, 8 kinds) there was no such body. |
| 11 | `past_the_loops_tip` | No failure seen, but I did not isolate it. With it off, my 24 seeded bodies do not change, but `two_seams_that_pass_on_a_slanted_loop_shell` goes red, so a row holds it. |
| 12 | Rows go red | **Partly.** See the table and MINOR 6. |
| 13 | Cost | **Held.** Release, median ms, main / head, two alternating runs: rod 4.6 / 4.4; box and boss 7.1 / 7.3; box and four bosses 23.6 / 23.2; tee whose seams stay 1562 / 1506. The machine was building at the time. |

The commits of PR 11538 that this branch contains: I found nothing that this unit
wrongly relies on.

## Claim 12: which rows catch which fault

`R1_MUT=n` in a local worktree. SW: `shell_pipe_tee.rs` without its two slowest
rows; NM: the names row; RB: the read-back rows. "-" is a pass.

| Fault | SW | NM | RB |
|---|---|---|---|
| `displaced` off (1) | 4 red | - | 2 red |
| `passed` off (2) | 2 red | - | 2 red |
| `displaced` only if the count grows (17) | 2 red | - | 1 red |
| only if it shrinks (18) | 4 red | - | 1 red |
| every line taken off (4) | 2 red | - | 1 red |
| pieces not sorted (6) | 5 red | 1 red | 4 red |
| rings on the other side (13) | 3 red | - | 1 red |
| sketch record reversed (11) | 7 red | 1 red | 4 red |
| a piece called a whole edge (9) | - | 1 red | - |
| `past_the_loops_tip` off (16) | 1 red | - | 1 red |
| faces beside a cut swapped (7) | - | - | - |
| vertex map reversed (8) | - | - | - |
| sketch record not moved (10) | - | - | - |
| `starts` flipped (12) | - | - | - |
| sketch record dropped (19) | - | - | - |
| undecided side counts as unchanged (15) | - | - | - |
| `moved_edges_apart` not asked of laid cuts (14) | - | - | - |
| "alone" ignored (20) | - | - | - |

The random row's re-draw above eps 1e-7 discards any `Indeterminate` from the
shell. Its only bound is that one draw in five is read, so a false refusal of
MAJOR 2's form would be hidden there. At 1e-9 it allows none.

## Deviations from the PR and tracker

- Silent: three sentences are false as they stand, on lost bodies, on the kept
  names and on the taken-off cut (MAJOR 2 and 3); so is "no body is known" (MINOR 4).
- Silent: the head replaces main's `UsedUp` sentence on such walls (MINOR 4).
- Reported: the STEP joins, the keyway door and the grazing cut refuse as the PR
  says. Its named read-back refusals are bodies whose seam really leaves a loop.
  Those of MAJOR 2 are not.

## Rubric

- **Idiom and structure: 3/5.** The take-off, move, lay shape is clear and small,
  but keys of a nested level are used raw across levels (MAJOR 1).
- **Test quality: 3/5.** Volumes are closed forms and faults in the geometry go red,
  but faults in the record do not (MINOR 6). No row has a wall of three or more faces with two cuts off, or a cut
  that comes off for nothing, which are the cases that fail.
- **Doc and comment honesty: 2/5.** The PR lists much of what it is unsure of, but
  its two safety sentences, and F98's, are false.

## Style

Exercised: Q1 to Q7; Q8 only for the PR body and the unit's tracker rows. The ones that matter most are marked **\***.

- **\* Q7, `cuts.rs:592-670` (sure).** A key taken at one level is held while
  deeper levels kill and mint faces, and `Trace` holds the correction, which
  `standing_for` never asks. Nothing in the types says that a stored `FaceKey` may
  be stale. The class is every key in `TakenOff`: `dead`, `freed`, `joined`,
  `line.pieces[..].sides`. `standing_for` is the one that I saw fail.
- **\* Q1, `cuts.rs:1001` `in_wedge` with `wedge`, `outward`, `leaving` (likely).** It
  asks what `validate.rs:12073` `wedge_holds_named` asks: whether a direction is in
  the wedge between two others about a normal. The answers can differ. That one
  levers each sign at a side's length and "a side the turn does not need refuses
  nothing"; this one levers at the distance to the axis and reads all three signs
  first, so it can escalate on one that it does not need. That function's doc
  already tracks a second reading (`star::corner::corner_holds`) as an open
  question. This makes a third, and nothing says so.
- **\* Q5, ledger F98 `docs/predicate-dimension-audit.md:3987` (sure).** It licenses
  an unrecorded search because "a line laid again where nothing had changed gets
  the cells it had". That is the premise that MAJOR 1 to 3 break, so the ground
  for keeping `displaced` and `passed` off the record is gone as written.
- **\* Q3, `shell_pipe_tee.rs:406` (sure).** The random row draws rods of two arcs
  only, two draws at the default scale, so it cannot reach a wall of three faces. Above eps 1e-7
  it throws away any draw whose *shell* answers `Indeterminate`, which is the very
  form of MAJOR 2's false refusal, and lets four draws in five go that way.
- **Q4, `shell.rs:1520`, `1602`, `1643`, `1649`, `1709` (likely).** The docs of the
  ring rows and of `row_mints` still speak of a row whose "two columns are equal".
  The source column there is now an `EdgeOrigin` or a `VertexOrigin`, so the two
  columns are of different types and the sentence has to be read as "a plain
  origin with the same key".
- **Q1, `cuts.rs:251` `on_one_line` (likely).** `boolean/join.rs:2581` has a private
  function of the same name that decides the same distance under another predicate.
  A reader who greps the name gets two answers to one question.
- **Q7, `cuts.rs:711` `join` (sure).** It takes eight arguments, with three of them
  packed as tuples, under `#[allow(clippy::too_many_arguments)]`. The other lint
  exemption in the file is an `#[expect]` with a reason.
- **Q7, `cuts.rs:54` `CutTrouble::Unread(&'static str)` (likely).** Every case
  not built is told apart by prose, so a caller or a test can match them only by
  their wording.
- **Q2, `cuts.rs:13-17` (likely).** The module page explains one line's life and not
  the nesting: that lines come off one inside another, and lie down in the reverse
  order, is told nowhere in the file whose keys depend on it.

## What ran, and what did not

- Ran, on the head and mostly on main beside it: the seeded surveys, the pose
  files a to d, `thr`, `slot`, a survey at eps 1e-6, timings in release, the names
  probe through documents, 18 faults against the rows above, and the unit's own
  sweep (28), names (1) and read-back (4) rows, which all pass at 1e-9.
- CI on this head: 10,945 tests pass at 1e-9. The kernel job is red on the time
  bar alone, for `shell_side_turn_rows` (0.260 s), a row of another unit. The three
  probe runs that the PR names (1e-9, 1e-6, 1.37e-12) were still pending at 15:53,
  so the shell rows have no CI result at 1e-6 on this head.
- Not reached: the unit's rows at eps 1e-6 and below here; compiling demos and
  the Python binding; editor-core on main; MAJOR 3 as a saved document; eps
  1.37e-12.
- Isolation: I read no other review branch, log or transcript. I did not touch
  the unit's branch or post on GitHub. My faults and slim test targets stayed in
  a local worktree.
- Start 13:43 UTC, end 16:03 UTC, 2026-12-26. Tokens, from this session's
  transcript, each message once: input 266, output 117649, cache write 491031, cache read 30242394 (up to the writing of this line).
