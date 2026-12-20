# Review: PR 9642 `embed/placement-at-certified-error` @ `5631090e17` (base `3cee88e99a`) — FULL (claims + style)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. No wrong placement and no `Embedded` on a crossing in anything I ran. The fixes are test gaps on the unit's own subject, and an argument at the site that proves a different bound from the one a line edge needs.
Probe branch: `embed/placement-mend-review-67dc72` @ `b9b43b55f4` (probes in `crates/topo/src/placement_probe_rows.rs`; an env switch `PM_MUTANT` in `cell_region.rs`, inert when unset). Wall clock: about 1 h 05 min.

## Findings

**MINOR 1 (test gap; the unit's subject).** The work row asks: "Pin that a crossing within a band of a trim still refuses." No row does. My probe P4 shows the property holds (below), so this is a missing pin, not a defect. Under the review policy a gap on the row's own subject is fixed before merge. P4 as written costs 798 s (f64) and 866 s (Interval), almost all of it budget-bound refusals, so a pin needs a cut-down case.

**MINOR 2 (test gap; DEMONSTRATED by surviving mutants).** Three parts of the change are pinned by no row, the author's or mine:
- the vertex term (`pinned` returning the bare m, no `max_residual`): 15/15 green;
- step 2's band (`Band(m·1e-6, m)` and `Band(m/4, m/2)`): 15/15 green both;
- the gate (`shares_content_by` skipped): 15/15 green.
So the vertex term, the m/2 bottom, the band's top and the gate could each be changed or removed without a red row.

**MINOR 3 (doc or claim; contract).** The argument at `Trim::of` (`cell_region.rs:452-461`) proves the stored curve lies within m of the face's carrier. For a **line** edge that is not what placement needs. The point door reads a line as the chord between its **vertices** (`containment.rs:1110`, `LoopEdge::Chord`), not as the stored carrier. What step 1 needs there is that the chord lies within m of the stored line, which is check 3's endpoint residual (≤ ε), not limb 2.
- It holds today only because both are decided Zero at the one band, so m = ε ≥ the residual.
- Measured (P2): with the top edge restated 0.99ε in-plane, a decided cell's patch comes to 0.05ε of the chord; at 0.9ε, to 0.10ε. The margin is m minus the endpoint residual.
- DEMONSTRATED by mutant: m halved (or a tenth) with the edge 0.9ε off places cells wrong in P2 at both scalars. That is the shape of the follow-up the PR body names ("the edge's own measured miss is not kept … would need a field"): carrying limb 2's measured miss as m would be unsound for a line edge unless the arc stop also adds the endpoint residual. Nothing at the site says so.

**MINOR 4 (contract; scope the PR body does not state).** A body moved by `transform_rigid` carries each certificate with its pre-move support (`certify.rs:4212`, `carried`), so the gate misses on every edge. P1: described cube 8/8 certified stops as built, **0/8** after a translation, still 0/8 after `geometric()`. Safe direction, but the mend is off for any moved body, and the body's census (12/12, 16/16, 13/15) is as-built fixtures only. The bound itself survives an isometry; the gate is stricter than the fact.

**NOTE 5 (claim).** `slot_rows` is not a pin of this PR: it stays green with the change switched off. Its doc says "Red where placement's margin leaves surface within a band past a trim undecided", which this run contradicts, and "the whole block" is listed but never asked.

**NOTE 6.** At `f64` m is as certified as an `f64` decide: limb 2's reader also passes on stage-1 closed forms (`within_band.rs:215`), which decide constants Zero by round-to-nearest. Immaterial at 1e-9; the accessor's doc states it as a bound.

**NOTE 7.** Hosted `test (kernel)` and `gate ok` are red at the frozen head. Its annotations name the two `side_reader … tilted_cap_rows` rows; both also fail in my run with the change switched off.

## Claims

1. **m bounds what the PR uses it to bound: held, with the correction in MINOR 3.**
   - Limb 2 (`within_band::edge_operand`) reads the stored carrier over its whole interval against each surface of the pair: an enclosure decided Zero at the band at `Interval`; at `f64` an upper bound, a closed-form constant, or a line's two ends against a plane in certification arithmetic. Zero means ≤ `band.zero()`.
   - A patch point more than m (3-D) from every point of the stored curve cannot be the foot of one, since each is within m of the carrier. That is the whole argument, and it covers a conic, which the door reads on its carrier.
   - Stored band = band decided at: `LocusCertificate::derived(…, band, …)` takes the same variable the limbs ran at, and a read requires band equality (`reads`). A query at another ε uses the certificate's m; if m ≥ the query band's top, step 2 falls back. By inspection, not run.
   - Stale: only three doors rebuild an `EdgeCurve` keeping its certificate (key remap, chart mirror, isometry). None changes the curve relative to its surfaces. By inspection.
2. **The vertex term is a bound: held; its need is undemonstrated.** `max_residual` folds check 3's two endpoint distances (`certify.rs:6024-6039`), so it bounds the pinned ends. A shared vertex reads only the edge that starts there; the edge ending there is not read; an edge with no locus puts the vertex at the band. I could not build a vertex past m + max_residual: certification refuses an end more than ε off. P3 (two top edges restated or shrunk by up to 0.9ε, 9 configurations × 2 scalars × 4,802 cells about the corner): 0 wrong. The same sweep is also clean without the term (MINOR 2).
3. **Step 2 at Band(m/2, m): sound in every probe; the bottom has no stated reason.** Nothing in the code says why m/2, and two other bands are indistinguishable (MINOR 2). "Every stop" is checked over the whole face, all loops, not the stops near the cell (`cell_region.rs:252-262`). P5 census: a ring keeps the narrow band (holed block, 16/16); a seam drops it (seamed drum wall 4/6); **a cone cap with its apex inside and a sphere cap over its pole both run the curved door at the narrow band (4/4)**. P6 on those and a seamless drum wall: head decides to 1.1ε of the rim (band: 10.1ε), no cell disagrees with the band reading or with the far side, pole cells identical. Not exercised: a conic restated off its locus.
4. **Who gets `Certified`: held by inspection; gate unpinned.** `shares_content_by` compares the whole frame (origin, axis, reference direction) and the radius by `same_value`, so another parameterisation or sense reads `Band`. A face not in the pair reads `Band`. Not run: a sweep boolean's edge, a tangent edge labelled `Intersection`. I found no `Certified` on an edge farther than m from the carrier.
5. **A crossing is never Embedded: held.** P4, pair (box top, post side), s = 1 cm, d from −9ε to 30ε (12 values), at the top's edge, at a triangle top's slanted edge, and diagonally across a corner; as built and turned 0.7 rad about (1,2,3). f64: 26 Crosses, 46 Refused, 0 Embedded. Interval: the same. The missing row matters (MINOR 1).
6. **Mutants** (rows run: the 3 `margin_rows`, `slot_rows`, my P2, P3, P6; baseline 15/15):
   - `Trim::of` always `Band` (author's): red `placement_decides_…only_there`, `a_trim_off_its_locus_…`. Reproduced.
   - clearance at 0 (author's): red `a_stop_is_cleared_…`, and my P2 at both scalars. Reproduced; a cell row can catch it.
   - m doubled: red the same two author rows (their exact `Certified(eps)` assertion).
   - m halved, m a tenth: red those two, and P2 at both scalars (wrong cells).
   - `Certified` for every edge kind: red `placement_decides_…only_there` only.
   - no `max_residual`; step 2 at `Band(m·1e-6, m)` (`Band(0, m)` does not construct, and would fall back silently); step 2 at `Band(m/4, m/2)`; gate always true: **no row red**.
7. **The table: reproduced** at f64 on my branch merged with `embed/rest-of-an-edge` @ `f8f4659904` (ignored row `rest_rows::at_f64::rows::the_hand_over_under_placement_at_certified_error`): cube 48/48 Clear; pyramid s=1e-3 144/144, head ratio 1.0000, fringe cuts 2,506, rests 2.25 s; s=1e-6 140 Clear + 4 Undecided; neck 100 48/48; neck 0.5 40 + 8 InBand; tongue 84/84. With the change off: ratio 0.7071, fringe cuts 61,260, pyramid 124 Clear. The slot row: see NOTE 5.
8. **Nothing main certifies refuses; nothing slower: held, by a within-binary differential, not a base build.** topo + sweep fast sets (`--profile ci`, gate env, default ε), 8,476 rows each way: head 2 failed (the two `tilted_cap_rows`); with the change off the same 2 plus the 2 author rows that pin it. No other status differs. No row is more than 0.15 s slower; none reaches 1 s (max 0.85 s). New rows alone, 3 passes: 0.012, 0.008, 0.011, 0.020 s. What this leaves out: geom-brep's two accessors, which are additive.
9. **The accessors: more than is decided.** `band()` returns the whole `Band`; only its zero is a decided bound. The support's carrier and interval are not exposed, so a caller cannot check the certificate is about the edge in hand (a moved edge carries the pre-move pair). The check is each caller's by convention.

## Style

Exercised: Q1 (prose and constants greps over the touched files, both clean), Q2, Q3 (by mutants), Q4, Q5, Q6, Q7, Q8 (`cell_region.rs` end to end; `margin_rows` and `slot_rows` in full). Not read: `containment.rs` and `contain.rs` beyond the line chord, the pre-pass and `contfp`; the curved door's body; `certify.rs` outside check 3, the `Intersection` arm and the certificate-keeping constructors.

- `cell_region.rs:452-461` — the proof at the site is about the carrier's distance; a line edge's region is read off its vertices' chord, and the bound that covers that is somewhere else and unnamed. A reader checking the sentence against limb 2 would find it true and still not know why the cell is safe. `sure`
- `cell_region.rs:444`, `spline_trim.rs:639` — two types named `Trim` in one crate with unrelated meanings; the README's neighbouring row lists the other one. `sure`
- `cell_region.rs:505-512, 525, 530` — `clears` is handed `d - ball.reach` and a closure that ignores it and passes `d` to `clear_as`, which subtracts the reach again inside. Two spellings of "distance less reach" side by side; `Trim` reads as a special case bolted beside the band, not the contract of a stop. `sure`
- `cell_region.rs:56-59` — "Only a definite `Positive` clears" and "one row per reading" no longer describe a certified stop, which is cleared by a bare comparison and records no decision on those rows. Whether the missing rows matter to a decision log I could not tell. `likely`
- `cell_region.rs:270-276` — `Ball`'s doc says its readings and `cell_region`'s "are one reading". `injective.rs:1287, 1295, 20097` and `containment.rs:2330` still clear at the band, so for a certified stop they are now two. `likely`
- `cell_region.rs:1-45` — the module header still describes both steps as before; the change is described only on the README row. `sure`
- `cell_region.rs:263-264` — `worst > 0.0 && worst < band.escalate()` and `unwrap_or(band)` are silent fallbacks, and m/2 is a constant with no reason given. `sure`
- `cell_region.rs:421-424` — the vertex takes the residual of the edge that starts at it; the comment argues from "the carrier's end" as if one edge met the vertex. `likely`
- `cell_region.rs:462, 485` — the `// bounds: quadrature — M5 PR 11` tags look carried over from the neighbours; I could not tell whether that ledger entry covers reading a certificate's band. `unsure`
- `cell_region.rs:606-616` — row 1 asserts only the arcs' trims; no row reads a vertex stop's trim. `sure`
- `cell_region.rs:691-752` — row 3 moves the line outward only, the direction where the chord is behind the stored line. The inward move is the one that spends the margin. `likely`
- `slot_rows.rs:73-78` — the doc promises the whole block and a red condition; the row asks two pairs and stays green with the change off. `sure`
- `slot_rows.rs:15-17`, `cell_region.rs:551-557` — `tol()` and `band()` helpers written again; every rows file has its own. One of a class. `sure`
- `locus_certificate.rs:113-116` — "limb 2 passed each operand only where the carrier's distance bound … was decided coincident with zero" leaves out the reader's closed-form stage and says nothing of which carrier and interval the bound is about. `likely`
- `crates/topo/README.md:60` — accurate as far as it goes, but one sentence carries the whole mechanism, "and so is a face with one" is hard to parse, and its list of what carries no bound omits tangent edges, null edges, lone vertices and any moved body. `likely`
- `cell_region.rs:464-481` — an invariant held by convention where the certificate could answer "my bound from this surface" itself; this is how I would not have done it. `likely`

## Spec deviations

- Reported by the author: limb 2's measured miss is not carried (the band's zero is). Unscheduled: I found no row for it under `work/embed`. See MINOR 3 before anyone builds it.
- Reported: sweep not run locally. I ran its fast set (claim 8).
- Not reported: the work row's crossing pin (MINOR 1); the mend does not reach a moved body (MINOR 4); the slot row pins nothing here (NOTE 5).

## Rubric

- Idiom and structure: 3. Small and local, but `Trim` sits beside the band rather than replacing it, and `clears` has an ignored argument.
- Test quality: 3. The three rows go red on the author's mutants; four of my mutants on the same code survive everything.
- Doc and comment honesty: 3. The site argument is true and incomplete; two doc sentences the change made false were left.

## Executed vs read

- Executed (gate env, `CARGO_PROFILE_*_OPT_LEVEL=1`, opt-0 wrapper, default ε): P1 moved-body census; P2 edge sweep (10 shifts × 5 cell shapes × 321 cells, both scalars); P3 corner sweep; P4 crossings (72 cases per scalar); P5 census; P6 curved differential; 10 mutants; topo + sweep fast sets twice (change on, change off); the 4 new rows alone × 3; the rest-of-an-edge table on and off.
- Not executed: a base-commit build (the change-off switch stands in for it inside topo); sweep booleans; a mislabelled tangent edge; conics off their locus; any ε but the default; slow sets.
- Read only: everything under claims 1 and 4 marked "by inspection".
