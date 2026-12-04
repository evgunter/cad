# Review: PR 8189, `embedcorner/arc-overlap-tie` (frozen head `c421de8cca`), single FULL

**Verdict: NOT-MERGEABLE-AS-IS.** One MAJOR, DEMONSTRATED. A wrong-side body whose two
coincident arcs carry a truthful, complete record certifies at tiers 3 and 3′, and `∖` builds it
through public doors. Main refuses it at tier 3. The PR's subset claim holds; the blocker is
CENSUSREAD's P3, which this PR reopens.

Probes are on `embedcorner/review-arc-overlap-tie` (never merge), dev profile:
- `crates/sweep/tests/review_arc_overlap_tie.rs` (own `[[test]]`);
- a coaxial row in `tied_vertex.rs`;
- probe toggles in `settle`: `MAINSETTLE` refuses every curved `HigherOrder` (main), `PRE8097`
  passes every one, `REVIEWLOG` logs each `OneCurve`.

## MAJOR-1 (DEMONSTRATED): a wrong-side coincident-arc body certifies; main refuses it

The body: the curved-keel slit half (`a_curved_keel_in_the_plane.rs` `keeled(0, turn)`, split
at `y = 1`), grafted reversed into a brick (`test_support::grafted_reverted_unrefused`, the line
keel's twin). Each keel arc then bounds 2π less its own wedge, so the two wedges overlap.

At all six slit poses (turn −20°, 160°, −160°; normal ±y):
- tier 3 is `Ok`;
- tier 3′ unrecorded gives `UnrecordedContact { EdgeEdgeOverlap }` alone, on the two tied edges;
- tier 3′ with that one true record is **`Ok`**.

Under `MAINSETTLE` the same bodies refuse at tier 3, e.g. `TiedVertexUnread { 19v1, [30v1, 31v1],
HigherOrder }`. The line twin refuses `CoincidentWedgesOverlap`. Nothing downstream catches the
curved one:
- check 7's volume is box minus cavity;
- arm 2 has one solid;
- `pair_curved_edge_edge` returns at `ee_recorded` without reading a side.

**A public door builds it.** `Body::revert` refuses the line slit (`CoincidentEdges`) but
reverts all 12 curved halves. `subtract(brick, slit half)` builds the cavity body at all 6 slit
poses, with the same edge keys and witness as the graft. It ships 0 records; tier 3 is `Ok`;
tier 3′ is `Ok` once the true record is added. On main the half is no finished operand
(`NotFinished { TiedVertexUnread HigherOrder }`).

**P3 `tier-3-prime-reads-no-side-between-coincident-curved-edges` → P1.** It is a demonstrated
false `Embedded`, reachable through `∖`, and after this PR it is the only check on those wedges.
Either land the curved `ee_overlap_sides` with or before this PR, or get Ev's ruling accepting
pre-8097 parity with the hole open.

## MINOR-1 (DEMONSTRATED): an unlisted move

`a_curved_keel_in_the_plane::…splits_sound_and_sections_with_no_spur` (slow) fails under
`MAINSETTLE`: the split refuses `ResultNotAtRest { TiedVertexUnread HigherOrder }` at every
pose. It passes here. It was silently red on main since 8097, and the PR's move list and sweep
pattern miss it. The split's tier-3-only gate now ships these ties unread by any census
(heldrecords `the-splits-at-rest-gate-reads-tier-3…`).

My sweep, shaped differently from the PR's: 608 `sweep::all` rows matching
`keel|slit|revert|void|graft|lune|lens|tang|kiss|crescent|double|osculat|ellipse|conic|arc_`,
less the PR's pattern, logging each `OneCurve`, 240 s cap.
- Only the keel row logs any.
- Four rows fail with none, so they behave as on main: `germ_coplanar_conic::every_op…`, two
  `pi_seam_and_kiss…`, and `quad_frame_remeasure::row4…`.
- Nine hit the cap with none logged (batteries and four `self_intersection_proves_injectivity`
  rows), so coverage there is partial.

## MINOR-2 (BY-INSPECTION + arithmetic): claim 6's "no row can red the overlap flag" is false

The argument holds for circle–circle pairs. For an ellipse and its osculating circle at a
non-vertex point it fails: they meet with multiplicity 3 there and cross once more. For a = 2,
b = 1 at θ = π/4, the second meeting is θ = 5π/4. Their bends are equal, so the tie reads
`HigherOrder` at any arm, and arms past that point meet on both interiors. For NURBS (`meet`)
nothing bounds re-meetings. The guard needs a row, and its doc should drop "no row can red".

## Claims

1. **One predicate. HOLDS.**
   - `OneCurve` requires `curved_overlap` = `ends_on_carrier` ×2 ∧ `interiors_meeting` read
     `overlap: true`. Pass 5′ runs the same reading on every pair whose padded boxes meet, and a
     shared vertex guarantees that.
   - Executed: in every keel body, the pair `MAINSETTLE` refuses (29v3/31v3, 33v1/34v1, …) is
     the pair pass 5′ reports.
   - Caveat: "read" only where the census runs. Tier-3-only gates now ship such ties read by
     nothing (MINOR-1), as `StraightPair` already does.
   - Reverse direction: I found nothing pass 5′ reads cleanly that `settle` refuses. A corner
     whose normal escalates would refuse with its own cause; not built.
2. **Coincidence. HOLDS** where built.
   - The PR's rows: one carrier overlapping, one carrier touching only at the vertex, equal radii
     on tilted carriers, radii `δ` apart at the ulp.
   - Mine: coaxial circles `δ` apart in height flip at 9.999964472863194e-10 / …196e-10 (the
     band zero). Tier 3 passes below and refuses `HigherOrder` above.
   - At δ ≥ 1.5 zero, `mev` refuses to build the pair.
   - Ellipse against an osculating circle: not built (no wire ellipse door found). UNSURE.
3. **Witness. HOLDS.**
   - Passes here; fails under `MAINSETTLE` at `:1580` with the row's message.
   - `probe.yml` green at all three ε (two of the runs on `0a01b0e4f`, whose diff to head is one
     `work/` file).
   - The record owed is the hole's shared arc against the boss rim's two edges, as in the
     heldrecords TANGRIM section.
4. **Territory. HOLDS.**
   - Dated notes on the CENSUSREAD, HELDRECORDS, CIW and LATHE logs. None on ATREST or ONEDOOR;
     the `census.rs` change is additive.
   - No row of the owning programs reds.
5. **Nothing passes that should refuse. FALSIFIED.** MAJOR-1 moves from a tier-3 refusal to
   `Embedded`; MINOR-1 is unlisted. The PR's listed moves reproduce.
6. **Mutants. HOLDS.**
   - M1 (pass every curved `HigherOrder`) reds the PR's three rows and my coaxial row.
   - M3 (any non-escalated reading) reds `…touching_only_at_the_vertex…`.
   - M5 (`ends_on_carrier` dropped) panics the all-pending prism.
   - M3+M5 reds both.
   - The overlap-flag mutant is green, as the PR says (MINOR-2).
   - M2 and M4 not re-run.
7. **CI. HOLDS.** Gate run 47305949836: kernel red only on the cone-legs row (`30 / 29`, main's),
   at all three ε. The witness is not in the gate (NOTE-1).

**The new P1 (`a-rim-fifteen-zeros-off-a-node-…`).** Its witness reproduces, both here and
under `MAINSETTLE`: four `HigherOrder` at 9v1, 11v1, 15v1 and 17v1, as `ResultInvalid`. But it
is **incomplete**. Under `PRE8097` the row clears 15 zeros and fails at "one cap, 30000 zeros
off" with `TiedVertexUnread { InBand(tied_vertex_parting, 1.8e-9) }`. Clearing `HigherOrder`
alone does not make it pass; the row's question should name that refusal (NOTE-2).

## Findings

- **MAJOR-1** (DEMONSTRATED), **MINOR-1** (DEMONSTRATED), **MINOR-2** (BY-INSPECTION): above.
- **NOTE-1:** the per-PR gate did not run the witness (its name is only under `work/`); only
  `probe.yml` did.
- **NOTE-2:** the new P1 omits the `InBand` refusal.
- **NOTE-3:** `Body::revert`'s coincident-edge refusal is line-only, and that is how `∖`
  reaches MAJOR-1. The P3 should name this sibling.

## Style

Exercised: Q1, Q2, Q4 and Q5 over the diff; Q3 through the mutants. Q8 not done.

- `census.rs` `curved_overlap` doc ("every pair it passes is one this pass reads") and the
  `tied_vertex.rs` module doc hold only where the census runs. The split's and the boolean's
  gates are tier 3 only. (Q4/Q5; sure.)
- Those docs say pass 5′ checks "its record, or a declared face pair". They never say it reads
  no side, which is the fact a reader of `settle` needs. (Q5; sure.)
- `curved.rs` `ends_on_carrier`'s `is_none_or` passes a distance with no point value as
  on-carrier: the guard fails open. (Q7; unsure.)
- `interiors_meeting` runs once per tie at tier 3 and again in pass 5′: two call sites kept one
  predicate by the ulp row. (Q1; unsure.)
- The overlap flag's justification lives only in the PR body, not at `curved_overlap`. (Q6;
  sure.)
- Process: this probe branch's first commit carries a model-naming trailer, against the
  dispatch. It is left as is, since history is never rewritten.
