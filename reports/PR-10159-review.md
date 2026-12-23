# Review: PR 10159 at 2bc0b9ed4 — a claim on a volume states its tolerance

**Verdict: APPROVE-WITH-FIXES.** No body was found on which δ is short, and holds/fails are read as the clause says. One claim of the brief is falsified by a red row (the tolerance an undetermined claim is told is not the least), and two parts of δ are pinned by no row.

Rows: `scalar/review-volume-tolerance` @ b851518 (no trailers), based on the frozen head.

## Findings

**1. MINOR · DEMONSTRATED (red row) · sure — the tolerance told is not the least, on any body read by quadrature.**
`claim_walk` (`topo/src/props.rs`) refuses `Undetermined` at the first round where `relation_step` reads `Open{false,false}`, and `Claim::holds_at` reads the tolerance off that round's bracket. That bracket can be nearly 2δ wide, so the tolerance told is up to (width + δ) where the least is (V − b + δ).
- Lofted rod r 0.4 m, h 0.6 m, ε 1e-9, `AtMost` at the bracket's middle, tolerance 0: bracket width 0.879·δ, told 3.705e-9 m³. Restated with 0.9 of it: **Holds(true)**. With 0.75 of it: **Holds(true)**. At 0.5·δ under the middle: told 4.992e-9, holds with 0.9 of it.
- On the ball, torus and cone (closed forms, bracket width ~1e-15) the told tolerance is the least; 0.9 of it is `Undetermined` again.
- So `[tolerance.measure]` "with the least tolerance that the claim would hold at", `HoldsAt::Tolerance`'s doc ("The least tolerance"), the Python docstring and GUIDE's "No larger budget helps there" are untrue of a spline body: a restated claim refines further and holds with less.
- Row: `crates/sweep/tests/review_volume_tolerance.rs::a_little_under_what_it_was_told_the_claim_does_not_hold` on my branch. Its sequence of asks ran red in my probe (308 s, debug); the trimmed file as pushed was not run again.
- The PR's own rows cannot see this: every "short of it does not hold" row is on a planar or analytic body (`a_claim_at_the_volume_itself_is_told_what_it_would_hold_at`, the settle unit row on a fixed reading).

**2. MINOR · DEMONSTRATED (mutants stay green) · sure — `1/cos θ` and the trims' border charge are unpinned.**
Brief claim 12 names `cosθ taken as 1`. With `over_cosine` returning 1, all of `boundary_move::tests` (4), `a_claim_on_a_volume_states_its_tolerance` (3) and the 17 topo rows pass. With the `trims` term of `face_excess` dropped (the `leaning` charge on the face's own loops), the same: all green. `a_tight_wall_of_parts_holds_the_shell_over_it` says it is "past the 4% that its parts' tilt is allowed" but reddens only for `leaning` → 0.

**3. NOTE · BY-INSPECTION + measured · likely — the ε offered rests on a sentence that is not true of a spline face.**
`undetermined` (props.rs) says "every term of the change being at least linear in ε" and covers the exception with `31/32` and a comment ("a few thousandths more"). A `Charge::Ball` is `ball(reach + ε)` under a threshold that itself depends on ε, so it is not linear, and where `MOST_PARTS` runs out it does not shrink at all. Measured on an octant with a pole row (r 1 m, ε 1e-9, ten clearances): δ at the ε offered is 0.9638–0.9692 of the clearance, so at most 1.0005 of linear, inside the 1/32. Green row on my branch (`review_boundary_move.rs`). Not tried: a chart whose parts run out.

**4. NOTE · BY-INSPECTION · unsure — "no more than one side's neighbourhood" assumes the moved surface still bounds a body.** Where two sides stand under 2ε apart a move can pass them through each other, and a flux volume then changes by twice the overlap (winding 1 → −1). The module doc does not say that such moves are excluded, or that the gate keeps sides 2ε apart. `a_hair_is_not_held_within_a_multiple_of_its_area` passes.

**5. NOTE · BY-INSPECTION · unsure — a trim's leaning cylinder is carried along the border on the surface, and its length is read off the 3-D edge carrier** (`length(e)` in `face_excess`), a curve within ε of it and not the same one. Second order of an ε² term.

**6. NOTE · DEMONSTRATED · sure — PR body table is stale for the cone**: it says δ 15 728; the row prints 15 071 at the head. The other six rows match.

**7. NOTE · BY-INSPECTION · sure — Python's refusal drops δ** (`value.rs`: `change: _`), while the PR body says the refusal "carries the volume, δ, the least tolerance". A NaN tolerance has a Rust row (`Poisoned`) and no Python row.

**8. NOTE · measured in debug only — cost (claim 11) not settled.** `boundary_change` is computed afresh in every `claim_walk`, with no memo. One `face_excess` on an octant with a pole row costs about 4.5 s in a debug build (13.5 s for the PR's three-call row). A lofted wall with no pole adds nothing measurable (door row 3.2 s with or without the spline excess).

## Claims

1. **δ bounds the change — held, not broken.** Read the argument: nearest-point split, `q` above the part (holds for any θ < 90°, since the graph cannot pass over the ball about `q`), the border cylinder and its sweep bound, part borders ×2 per side, `tilt` capped by the face's area. Apex and poles: tier 3 refuses an apex or pole inside a face ("end the face at the apex", `validate.rs`), so each is a vertex. `Approx`: "the fit IS the geometry" (`Surface::spline_chart`). Executed: the PR's counted row (7 kinds) reproduced; spline walls and caps of r 0.05–9 ε hold their shells (green row, mine); mutants below. Not executed: a many-edged corner, a fold-back edge, a torus near its spindle beyond the PR's rows, a cusp patch.
2. **Upper bounds, rounded up — held by inspection.** Everything in `boundary_move` is `Interval`, `bounded` reads `.hi()`, lengths are `length_hi::<Interval>`, sums use `add_up`. Area at the upper end: mutant red. A coverless edge in `slant` yields NaN, which sticks through `max` and refuses.
3. **δ never a `T` — held.** `ClaimReading::change` is `f64`. The `Dual64` row passes. Note: `base_claim` walks under `Budget::KERNEL`, not the question's budget.
4. **Holds/fails/undecided, ties, negative and NaN — held** in Rust (mutants below; `a_negative_tolerance_is_refused` passes). Python read, not run.
5. **Least tolerance — FALSIFIED** (finding 1). The ε: rows pass; see finding 3.
6. **The two ends told apart — held** (mutants 19, 20 red). Stopping at the first moment is what makes finding 1.
7. **The log — held at f64** (name mutant red in `a_claim_refines_a_quadrature_face…`). Over a box: not exercised.
8. **Hand-widened callers — held by reading**: `volume_holds` and `assert_sound` go from `2·K·ε·A` to `2·ε·A`. Neither suite was run. See Style.
9. **Empty body, reversed containment — held** (both rows pass, tie mutant reddens both). No `over_lever` or area quotient left in `settle.rs`.
10. **Words — held by reading**: `eps` is `None` where the bracket reaches the bound. `recourse_roster` not run.
11. **Cost — not settled** (finding 8). A release timing against main on a many-pole body would settle it.
12. **Rows can go red — held but for finding 2:**

| mutant | red in |
|---|---|
| δ = ε·A alone | hair, both-ends rows; grown-body and counted rows |
| edges dropped | hair; grown-body and counted rows |
| balls dropped | `a_patch_with_a_pole…` only |
| **cos θ = 1** | **nothing** |
| `leaning` = 0 | `a_tight_wall…` only |
| **trims' charge dropped** | **nothing** |
| cone / cylinder term dropped | `each_kinds_own_terms…` only |
| sphere, ring terms dropped | unit row and counted row |
| whole spline excess dropped | two unit rows; no door row |
| tolerance ignored | 7 topo rows, grown-body |
| tie no longer holds / fails at tie | relation row, reversed-ends, empty body, battery |
| fails or holds not widened | relation row, battery, join row |
| area at lower end | both-ends row |
| claim logged under another name | `a_claim_refines…` |

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 partly (`props.rs` not read whole).

- **★ Q4/Q5** `docs/GUIDE.md` ("No larger budget helps there"), `HoldsAt::Tolerance` doc, `pncad.pyi`: each states finding 1's premise. sure.
- **★ Q3** The door rows (`the_bound_holds_every_point…`) stay green with a spline's, a cone's or a cylinder's own term dropped: edges cover them at 40ε. Only unit rows pin a face's term. Class: any per-kind term at door level. sure.
- **★ Q6** `.config/nextest.toml` puts four of the new rows outside the default filter; the PR body does not say so or where they run. likely.
- **Q6** `31/32`, `STEEPEST`, `POLE_SHARE`, `MOST_PARTS`: each a measured constant with no register that takes it again. likely.
- **Q1** `Interval::from_bounds(x, x)` as a local `at` is written five times (`boundary_move.rs`, `BoundaryChange::at`, `undetermined`, `holds_at`, `clearance`). sure.
- **Q2** `boundary_move`'s module doc is a proof resting on "a body at rest holds no crease, no edgeless vertex"; `face_excess` and `edge_change` are `pub` and `measure_unvalidated` reaches them with any face. Nothing enforces the premise there. likely.
- **Q7** `relation_step` records up to four decisions a round under the claim's name (holds, fails, two "could a narrower one" probes), and `checked` records the tolerance's sign under it too. A log reader counts asks that are not the claim. likely.
- **Q7** `three_figures` rounds by formatting, parsing back and trying four hand-picked neighbours. unsure.
- **Q7 (claim 8)** `2·ε·A` in `volume_holds` and `assert_sound` is still the kernel's δ dressed as the author's tolerance: the nearest number that passes, as `2·K·ε·A` was. likely.
- **Q5** `Stop::Band`'s doc now speaks of claims it no longer applies to; fine, but `"band"` stays in the Python literal for every predicate. unsure.

## Executed

- Built the head (debug, own target dir). One build carried env-switched mutants (`RV_MUT`), behaviour unchanged when unset; baseline rows were run on that build.
- Green at baseline: topo `measure_door_rows` + `props::settle::tests` + `predicates_on_a_structural_certificate_settle_to_the_volume` (17); geom-brep `boundary_move::tests` (4); sweep `a_claim_on_a_volume_states_its_tolerance` (3).
- 19 mutants, table above. Probes: least tolerance on five bodies; ε scaling on an octant; tight walls and caps.
- **Not run**: Python tests, `recourse_roster`, editor-core and `curved_trims` suites, `Interval`-box leaves, anything on main, release timings, hosted CI.

## Deviations

- Disclosed: the brief's candidate δ replaced by the face-and-edge sum. Better than the brief.
- Disclosed: dual claims read at the base; remainder scheduled in `work/oneround/…`. Fine.
- Silent: the nextest default-filter exclusions; `base_claim` at the kernel's budget; Python without δ; the stale cone number. Each owes a line in the body.
