# Review: PR 8189, `embedcorner/arc-overlap-tie` (frozen head `c421de8cca`), single FULL

**Verdict: NOT-MERGEABLE-AS-IS.** One MAJOR, DEMONSTRATED: with this PR, a wrong-side body
whose two coincident arcs carry a truthful, complete record certifies at tier 3 and tier 3′.
Main refuses the same body at tier 3. The code does what the PR says; the subset claim holds.
The blocker is the hole CENSUSREAD's P3 describes, which this PR reopens.

Probes are on `embedcorner/review-arc-overlap-tie` (never merge):
`crates/sweep/tests/review_arc_overlap_tie.rs` (own `[[test]]` target), and
`tied_vertex.rs` (the row `review_coaxial_circles_apart_in_height_flip_with_the_census`, plus
probe toggles in `settle`: `MAINSETTLE` = main, refusing every curved `HigherOrder`; `PRE8097` =
passing every one). Dev profile throughout.

## MAJOR-1 (DEMONSTRATED): a wrong-side coincident-arc body certifies; main refuses it

The curved-keel slit body is `a_curved_keel_in_the_plane.rs`'s `keeled(0, turn)` split at `y = 1`.
I took its slit half and grafted it reversed into a brick with `test_support::grafted_reverted_unrefused`.
That is the curved twin of `a_doubled_line_does_not_revert.rs`'s line keel. Each keel arc then
bounds 2π less its own wedge, so the two wedges overlap.

Results at turns −20°, 160° and −160°, with the normal ±y (6 bodies):
- Tier 3 (`validate_geometric`) is `Ok`.
- Tier 3′ with no records gives `UnrecordedContact { EdgeEdgeOverlap }` alone, on exactly the
  two tied keel edges.
- Tier 3′ with that one truthful record (the two edges do coincide) is **`Ok`**.

The same six bodies under main's `settle` (`MAINSETTLE`, in process) refuse at tier 3, at the
keel's closed-end vertex, for example
`TiedVertexUnread { 19v1, [30v1, 31v1], HigherOrder }`.

The line twin refuses `CoincidentWedgesOverlap` at tier 3′ (`ee_overlap_sides`). Nothing
downstream refuses the curved one:
- check 7's volume is box minus cavity;
- arm 2 does not apply, since there is one solid;
- pass 5′ returns at `declared.ee_recorded` (`census.rs` `pair_curved_edge_edge`) without
  reading a side.

So the P3's "would pass both tiers (by reading; not built)" is now built. It is reachable on this
branch and refused on main.

**Priority of `tier-3-prime-reads-no-side-between-coincident-curved-edges`:** P3 → **P1**. It is
a demonstrated false `Embedded` certificate, and after this PR it is the only check on those
wedges. Either land its side reading (the curved `ee_overlap_sides`) before or with this PR, or
get an explicit ruling that pre-8097 parity is accepted with the hole open.

Can a public door build it? The test door bypasses `insert_void`'s revert refusal. Whether
`revert` refuses the curved slit as it does the line slit: see *revert* below. Either way the
validator certifies a false body, which is a fault of the validator.

## MINOR-1 (DEMONSTRATED): an unlisted move, the curved keel split

`a_curved_keel_in_the_plane::a_curved_keel_in_the_plane_splits_sound_and_sections_with_no_spur`
(slow set):
- Under `MAINSETTLE` it fails at `bores.rs:99`: the split refuses `ResultNotAtRest { TiedVertexUnread HigherOrder }` at all six poses.
- On this branch it passes. The halves ship tier-3-clean, and tier 3′ on them is the unrecorded
  overlap of `heldrecords/a-curved-slit-fails-tier-3-prime-on-its-two-coincident-arcs`.

So the row was red on main since 8097, silently, and this PR turns it green. The PR's move list
and its §5 sweep pattern (`rim|boss|coaxial|…`) miss keel and slit shapes. The PR should list
this move, and the split door's tier-3-only gate
(`heldrecords/the-splits-at-rest-gate-reads-tier-3-where-a-finished-body-owes-tier-3-prime`)
now ships these ties unread by any census.

SWEEP_PLACEHOLDER

## Claims

1. **One predicate. HOLDS** (by inspection and execution).
   - `settle`'s `OneCurve` arm requires `curved_overlap`: `ends_on_carrier` ×2, then
     `interiors_meeting` read as `Interior { overlap: true }`.
   - `sweep_curved_edge_edge` calls the same `interiors_meeting` on every curved×(line|later
     curved) pair whose padded boxes meet. A shared vertex guarantees they meet, and
     `absorb` always runs the lane.
   - Execution: in every keel body, the tied pair under `MAINSETTLE` (29v3/31v3, 33v1/34v1, …)
     is exactly the pair pass 5′ reports `EdgeEdgeOverlap` on.
   - I found no pair passed and unread at the census door.
   - Caveat: "read" holds only where the census runs. Tier-3-only doors (the split's at-rest
     gate, the boolean finish) now ship such ties read by nothing (MINOR-1). That has the same
     shape as `StraightPair`.
   - Reverse direction: I found no overlap pass 5′ reads cleanly that `settle` refuses. In-band
     readings escalate in both (bool5r1's band case). Not exhausted: a corner whose normal
     escalates refuses with its own cause even where `curved_overlap` holds. Not built.
2. **Coincidence. HOLDS** for every case I could build.
   - The PR's rows cover: one carrier overlapping (passes); one carrier touching only at the
     vertex (no tie); equal radii on tilted carriers (`HigherOrder`); radii `δ` apart (the flip
     inside the band, with tier 3 agreeing at the ulp).
   - Mine covers coaxial circles `δ` apart in height. The census flips at δ = 9.999964472863194e-10
     → …196e-10, which is the band zero. Tier 3 passes at the lower and refuses `HigherOrder` at
     the upper.
   - Above about 1.5 zero, `mev` refuses to build the tied pair (`carrier_endpoint_start`
     escalates), so nothing larger reaches tier 3 this way.
   - Ellipse against an osculating circle: not built. I found no ellipse edge door for a wire
     fixture, and the PR has no row for it either; it rests on argument. UNSURE for that case.
3. **Witness. HOLDS.**
   - Locally: passes here and fails under `MAINSETTLE` at `:1580` (the row's message).
   - CI: `probe.yml` green at the default ε, 1e-6 and 1e-12. The first two ran on `0a01b0e4f`,
     whose diff to `c421de8cc` is one `work/` file.
   - The test asserts `EdgeEdgeOverlap` alone. The record owed is the hole's shared arc against
     the boss rim's two edges there, which matches the heldrecords row's TANGRIM section
     (witnesses at ±θ/2). The row is still live: only its record is missing.
   - Note: the per-PR gate did not run the witness, since its name is only under `work/`. The
     PR says so.
4. **Territory. HOLDS.**
   - Dated notes are on the CENSUSREAD, HELDRECORDS, CIW and LATHE logs. None on ATREST or
     ONEDOOR, but the change in `census.rs` is additive and pass 5′ is unchanged.
   - No CENSUSREAD row reds. The P3's priority is wrong after this PR (MAJOR-1).
5. **Nothing passes that should refuse. FALSIFIED.**
   - MAJOR-1's bodies move from a tier-3 refusal to `Embedded`.
   - MINOR-1 is an unlisted move.
   - The PR's own listed moves reproduce.
6. **Mutants. HOLDS**, with one correction.
   - M1 (`settle` passes every curved `HigherOrder`) reds the PR's three rows and my coaxial row.
   - M3 (any non-escalated reading) reds `…touching_only_at_the_vertex…`.
   - M5 (`ends_on_carrier` dropped) panics `no_door_panics_on_an_all_pending_prism`.
     M3+M5 reds both.
   - M2 and M4 not re-run.
   - The overlap-flag mutant (any interior meeting) is green everywhere, as the PR says.
   - **The lane's argument for it is false for conics in general.** It holds for circle–circle:
     coplanar tangent circles meet once, and tilted ones meet only on the tangent line. But an
     ellipse and its osculating circle at a non-vertex point meet with multiplicity 3 there and
     **cross once more**. For example, a = 2, b = 1 at θ = π/4 meets again at θ = 5π/4,
     (−√2, −√2/2). Their bends at P are equal, so the tie reads `HigherOrder` at any arm, and
     arms past Q give an interior crossing. Under the mutant that tie passes, and only the
     crossing at Q is checked.
   - For NURBS, which `meet` also reads, nothing bounds the re-meetings.
   - A row can be written (an ellipse edge in the fixture). The guard needs one; the doc should
     drop "no row can red". MINOR-2.
7. **CI on the frozen head. HOLDS.**
   - Run 47305949836: test (kernel) has one red, the cone-legs row
     `a_cones_circle_legs_read_no_chart_frame_at_the_escalation`, at all three ε. That is
     main's (`30 / 29`).
   - The rest of the gate is green.
   - The witness is not in the gate (item 3).

**The P1 the lane filed** (`a-rim-fifteen-zeros-off-a-node-…`). Its description holds.
- `bisector_nodes::a_rim_near_a_node_answers_alike_in_either_operand_order` fails with the
  quoted message, both on this branch and under `MAINSETTLE`: four `TiedVertexUnread HigherOrder`
  at 9v1, 11v1, 15v1 and 17v1, as `ResultInvalid`.
- Cause: PRE8097_PLACEHOLDER

**Revert.** REVERT_PLACEHOLDER

## Findings

- **MAJOR-1** (DEMONSTRATED): above.
- **MINOR-1** (DEMONSTRATED): the keel move is unlisted.
- **MINOR-2** (BY-INSPECTION + arithmetic): claim 6's "no row can red the overlap flag" is false
  for an ellipse against its osculating circle, and for NURBS. The guard has no row.
- **NOTE-1:** the witness ran only in `probe.yml`, not in the gate, and two of its three ε runs
  were on `0a01b0e4f`. That commit's code is identical to the head's.

## Style

Exercised: Q1, Q2, Q4 and Q5 over the diff. Q3 through the mutants. Q8 not done: I did not read
`tied_vertex.rs` end to end.

- `census.rs` `curved_overlap` doc: "every pair it passes is one this pass reads". The sentence
  is true only where the census runs. Its premise does not hold at the split's and the boolean's
  tier-3-only gates. `tied_vertex.rs` module doc "a coincidence the census reads against the
  body's records at tier 3′" is the same sentence. (Q4/Q5; sure.)
- The same docs say the pass checks "its record, or a declared face pair". They never say it
  reads no side. That is the one thing a reader of `settle` needs to know, and only the PR body
  and the CENSUSREAD row carry it. (Q5; sure.)
- `curved.rs` `ends_on_carrier` is `.is_none_or(|off| off <= band.escalate())`. A distance with
  no point value counts as on-carrier, so the guard opens on the unreadable case, in a fail-loud
  codebase. Whether `interiors_meeting` then panics as the all-pending prism did, I could not
  tell. (Q7; unsure.)
- `curved_overlap` re-runs `interiors_meeting`, which pass 5′ runs again on the same pair at
  tier 3′: one reading computed twice per tie, and two call sites that must stay one predicate.
  The PR's ulp row guards the agreement, so this is taste. (Q1/Q7; unsure.)
- The overlap-flag guard's justification lives only in the PR body, not at the claim site
  (`curved_overlap`). Per Q6, a guard with no row owes either a row or a reason at the site.
  (Q6; sure.)
