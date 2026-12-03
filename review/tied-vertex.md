# Review A — PR 8097 `embedcorner/tied-vertex` @ `4b7bf86dd5`

**Verdict: APPROVE-WITH-FIXES.** One MAJOR (demonstrated at the reading's level), and three MINORs that must be fixed before merge. These are a fail-open in the no-horn path, a roster red the PR adds that main's red hides, and an overstated `Alike`. Detection, the horn sign, the corner arm's shortcut and the fact's payload hold as built.

**What I executed.** Probes are on `embedcorner/review-tied-vertex-a` (commit `828692620`, never merged):
- `tied_vertex::rows::review_probes`: P1–P5 below, run against `decide_tie`, `turn_about` and `tied` directly.
- Mutants run on the targeted rows: M1, M7, and two one-ulp mutants (U1, U2). The targeted rows are `tied_vertex::rows::*`, the two `tier3_tests` tied rows, the two `validate::tests` corner rows and the roster.
- The roster, patched to report every offender instead of panicking on the first.
- The four red CI rows, rerun on `origin/main` `81470fda7`.
- CI evidence read from run 47091645583 (head sha confirmed).
- **Not executed:** the full topo, sweep or tour suites, and `TIED_TRACE` (see N1).

## Per claim

1. **Detection is fail-closed: HOLDS, with a sub-band caveat (N2).**
   - P5: at θ = 1.01·escalate/arm a pair reads apart, and at 0.99 it reads tied. This was checked on a 1 m arm and on a 1 mm arm.
   - An in-band sine reads tied. Opposite rays are no tie (row, and M2 by inspection).
   - All pairs are read at a vertex with three or more sides: the double loop at `tied_vertex.rs:244-248` reads every i<j. This was checked by inspection, not on a body.
   - A curved edge's rounded tangent was not built.
2. **Second-order decision: HOLDS for the horn; UNSURE beyond the rows.**
   - Sign convention checked: the face's wedge is CCW from out to back about the outward normal, so `back` CCW of `out` is the horn, `Cusp` (`tied_vertex.rs:199-206`). The M5 row pins this.
   - The arm is the shorter extent (`:147`), pinned by `curvatures_alike_within_the_band_refuse_in_band`.
   - Not built: a horn on a curved face, NURBS sides, or a chart pole.
3. **`Alike` left to the census: FALSIFIED (MAJOR M-1, MINOR m-2).**
   - `Alike` is not only "a Zero parting at the band". In the no-horn path it also covers a curvature that does not read and, at Interval, a parting whose direction straddles zero (P1, P2).
   - Even a true Zero parting at second order can part at third (P3). The PR's own row says the census reads no contact between two edges that share a vertex, so nothing downstream reads that case.
   - I did not establish that every truly coincident `Alike` pair reaches `EdgeEdgeOverlap`: UNSURE.
4. **The fact carries what the arm needs: HOLDS** (`rest_facts.rs` `TiedVertex`).
   - It carries the two sides, the ray, `across`, κ_rel from the vertex jets (an enclosure at Interval), the arm, and the horn's face and end. It is read through `geometric(..).facts().ties(v)`, which the body row does.
   - Gap against spike item 5: an `Alike` tie keeps no fact, so it has no direction for the arm.
   - NOTE: where both faces' corners are this same pair, the horn kept is whichever corner comes first in arena order (`:251`). That may be the `Slit` side rather than the horn. `unsure` that this is reachable.
5. **Check 9's corner arm: HOLDS by inspection and by M7.**
   - The shortcut `(Ordered(±), TwoRays, TwoRays)` at `validate.rs:9776-9780` is right for a horn and for the whole turn but a horn.
   - M7 reds `a_tied_corner_holds…`. I did not build a body pinch.
   - The "a crossing no valid body holds" claim is plausible but not tested.
   - Caveat N2: `TwoRays` also means "sense undecided".
6. **Nothing valid is refused: UNSURE, partly supported.**
   - CI run 47091645583 ran the whole default kernel set (8196 tests, including `sweep::all`) plus topo at 1e-6 and 1e-12. Only the cone-legs row failed there. The two new sweep rows pass.
   - The tallies cannot be reproduced: "1002 decided, 0 refused, 48 `Alike`", "107 refusals and 18 failures before `Alike`", and the tour byte-identity (N1).
7. **Mutants: partly HOLDS.**
   - M1 reds `a_small_decided_angle…` (θ = 5.5e-9), and M7 reds `a_tied_corner…`. Both reproduce.
   - M2–M6 and M8–M10 were not rerun.
   - **One-ulp mutants survive every targeted row** (m-4). U1 scales the detection margin by (1−ε/2) (`tied_vertex.rs:85`). U2 scales `y`'s bend by (1+ε) (`:151`).
8. **Couplings: mostly HOLDS; roster FALSIFIED (m-1).**
   - The RESTFRONT row is edited, not closed, and its third bullet is struck.
   - The `censusread` and `splitdoor` rows are real: `census.rs:1849` and `section_cones.rs:199` still call `wedge_holds_named`, which hands `[Unread; 3]`.
   - The 14 → 15 display-payload change is `tie_ending` reading at rest: justified.
   - The `a-face-tangent…` row carries real residue.
9. **CI: HOLDS for the four kernel rows; the PR body's CI section is stale (N3).**
   - On `origin/main` `81470fda7`, locally:
     - `offer_rows::every_offered_tolerance_passes_just_below_it` fails with the identical message (`neighbours_lifted_in_band`, 5.5000000109e-9).
     - `square_search::the_square_wall_arm…` fails with 2 mismatches, fuzz-seeded and on different seeds, both `section_torus_square_wall_fold_half`.
     - The roster fails on main's names.
     - The cone-legs row passes locally on both main and the head, which matches `work/green/a-cones-circle-legs-pin-reads-30-on-a-ci-runner-and-29-locally.md` (runner-only).
   - All four are main's, but the roster row also hides a PR-own red (m-1).

## MAJOR

**M-1 (DEMONSTRATED at the reading level; no body built): the no-horn path turns an unreadable or undecided parting into `Alike`, which passes tier 3 silently.**
- `decide_tie` maps `(TieUnread::Unbounded, None)` to `Alike` (`tied_vertex.rs:184-187`). It is meant for "an exact-zero parting normalised", but it also catches:
  - **P2:** at f64 with no horn, a bend of `inf` or `NaN` returns `Err(Alike)`. With a horn the same inputs return `Err(Unbounded)`.
  - **P1:** at Interval with no horn, a parting enclosure of [−1e-2, 1e-2] (sagitta up to 5e-3 at a 1 m arm, 10⁶× the band) returns `Err(Alike)`. The same pair about a face normal returns `InBand`.
- Neither case is refused and neither keeps a fact.
- This path is taken by every two-faces' tie and by every horn whose face normal the door does not give (cone apex, NURBS, `Approx`: `:268`).
- So the PR body's "A curvature that does not read refuses as `Unbounded`, a kernel defect" holds only for horns.
- I did not show that a built body reaches it. The brief's risk ("a wrong legal lets an undecidable vertex through") is shown at the reading.

## MINOR

- **m-1 (DEMONSTRATED): `recourse_roster` is red for `tied_vertex_*` too, hidden behind main's red.**
  - With the row patched to report every finding, the head shows three PR-own findings:
    - `stale prefix: tied_vertex_`. No name is censused under it, because both sites pass consts, not literals.
    - `a site names the const TIED_RAY, not declared a carrier`.
    - The same for `TIED_SENSE`.
  - The PR body says the row "is red for the same names and not for `tied_vertex_*`". It could not see this, because the row panics on the first name in sorted order (`edge_join_far_a_turn_on`).
- **m-2 (DEMONSTRATED at unit level, P3): `Alike` passes ties that part only at third order or later, against `[topology.tiers]`.**
  - The rule says a tied vertex is "legal only where the tangency is jet-determinate".
  - P3: a circle of r = 0.5 and an ellipse a = 2, b = 1 at its major vertex have equal curvature vectors, read `Alike`, and pass unread.
  - It is disclosed in the module doc and filed (`a-face-tangent-to-anothers-edge-at-a-vertex-is-no-tied-pair`, P3). The row's own "shape to give" is "refused typed until a reading exists", which is a fail-open filed at P3.
  - The PR body and `work/restfront` both say `Alike` means they "coincide to the tolerance there", which overstates it.
- **m-3: the trace branch the brief and PR cite, `origin/embedcorner/tied-vertex-measure`, does not exist on origin.** `git ls-remote` lists only `tied-vertex` and `second-order-spike`. `TIED_TRACE` is not in the head. Every tally in "The trace" is therefore unreproducible (claim 6).
- **m-4 (DEMONSTRATED on targeted rows only): no row sits near either band edge, so a one-ulp mutant at detection (U1) or at the second order (U2) reds nothing.** The rows use 2·escalate, the midpoint, and 0.5·zero. I did not run the full suite under U1/U2.

## NOTE

- **N1:** "Witnesses" and the "Sweep … 1002 … 48" numbers rest on the missing branch (m-3).
- **N2 (`likely` unreachable):** `tied` requires the sense to be decided Positive (`:86-90`).
  - Where the shorter extent is below escalate, an exactly-one-ray pair reads "not tied". P4: extent 5e-9, 1e-9 and 1e-10 give `tied false`; 1e-8 and 1e-6 give `tied true`.
  - `ray_pair` then hands it as `TwoRays`, and the horn shortcut answers "holds nothing" with no reading.
  - Likely unreachable, because such an edge's dihedral arm escalates at check 4 first. I did not verify that.
- **N3:** the PR body's CI section lists interval, step export and viewer as green and tools as red. On the frozen head's run, all four were **skipped**.
- **N4:** an in-band tie at a pinch refuses twice for one cause: `TiedVertexUnread` (Dihedral) and `PinchCornerEscalated` from `ray_pair` (`validate.rs:9572-9576`).

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6 and Q8. For Q8, I read the largest wholly-new file, `tied_vertex.rs`, end to end. `validate.rs` (~15.8k lines) was read only around the diff, so Q8 is partial.

- `validate.rs:9071-9076` (`sure`): the comment says the corner arm "reads a pinch's tied sides by the ties kept here". `ray_pair` (`:9606`) recomputes from the body and never reads `Tier3Facts`. The ordering note asserts a dependency the code does not have. This gives two readings of one tie (`tied_vertex_errors` and `ray_pair`) that only agree because they call the same helpers.
- `validate.rs:9349-9354` (`likely`): "two that curve alike there … at one vertex are the tied vertex's refusal". `Alike` is never refused (`tied_vertex.rs:279`). The residue line that named coincident lines as the census's was deleted, but `Alike` still covers them, plus third-order partings.
- `validate.rs:15676-15689` (`sure`): the new test's doc was inserted between `wedge_holds_escalates_in_band_only`'s doc and its `fn`. The old test lost its doc, and `a_tied_corner_holds…` now opens with the old test's "Escalation fires in band…" paragraph.
- `validate.rs:9568-9584` (`sure`): the `escalated` closure is built and used for the three `order` calls. Then the same `PinchCornerEscalated` is spelled again inline for `wedge_holds_tied`'s `map_err`.
- `tied_vertex.rs:61` `leaving` vs `validate.rs:9652` `side` (`likely`, Q1): these are two readings of "a half-edge's departure from its vertex". One gives the unit direction, bend and extent; the other gives a `Departure` lever. They are parallel, and the corner arm now calls both on the same half-edge. Elsewhere, look at `geom_brep::ConicBend::of` / `EdgeDeparture`, which carry the same bend.
- `tied_vertex.rs:95` `TieUnread` vs `:124` `TieRefused` (`unsure`): these are two enums whose `InBand` and `Unbounded` arms mirror each other, mapped by hand at `:280-281`. A third arm added to one will not reach the other.
- `tied_vertex.rs:184-187` (`sure`, Q2): the comment defends conflating "a bend that does not read" with "exact zero parting" (M-1). The justification is the defect.
- `work/censusread/…-first-order.md` and `work/splitdoor/…-first-order.md` (`sure`, Q1): two near-verbatim issue bodies for one defect, "callers of `wedge_holds_named` read a tied corner at first order". The fix made `wedge_holds_named` a wrapper that hands `[Unread; 3]`, so it left a fresh instance at each remaining caller. That is the "fix mints the defect it closes" shape: the PR fixed one caller of three and filed the other two separately.
- `tied_vertex.rs:327-339` (Q3, `likely`): `a_small_decided_angle…` places its decided case at 2·escalate. It cannot go red if strictness degrades by less than 2×, which is m-4.
- `work/restfront/the-corner-slice-arm…md` (`unsure`): the struck-through bullet with "read since …" is history text in a tracker row. That is close to the status scaffolding CLAUDE.md asks to keep out.
- `rest_facts.rs` `TiedVertex::kappa_rel` doc (`unsure`): "decided positive" holds at f64. At Interval it is an enclosure whose lower bound is not stated to be positive; the decision was on the sagitta at the arm, not on κ_rel.
