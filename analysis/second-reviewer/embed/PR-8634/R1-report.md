# Review: PR 8634 `embed/contact-depth` at `39f4dd1b99` (diff `72682e4ba2...39f4dd1b99`) — full review, claims and style lane

**Verdict: NOT-MERGEABLE-AS-IS**, on one demonstrated MAJOR (M1) whose fix is small. With M1 fixed this is APPROVE-WITH-FIXES: the order-two argument is sound at every site I checked, the PR's mutant list reproduces exactly, and no body I ran moved.

Probe branch: `embed/contact-depth-review-a95759` @ `03856fef9c` (no PR). It carries one patch that makes every mutant a run-time switch (`CD_MUTANT=<id>`; unset, the readings are the head's), a trace (`CD_TRACE=1`), and probe rows in `crates/topo/src/injective/review_probe_contact.rs` plus one in the tie body's sweep file. Line numbers below are the head's (`39f4dd1b99`), not the probe branch's.

## MAJOR

**M1 — DEMONSTRATED, code. On a spline chart the "contact's point" is read off the whole rectangle, so a valid tangent contact refuses at once where the base certifies and a smaller cell certifies.**
- Cause: `Presented::jet_on` (`injective.rs:3472-3481`) returns the whole rectangle's jet for any flat box on a `Surface::Nurbs` under `Map::Chart` (its own doc: "a side, with no extent across, reads the whole rectangle's"). `sine_along` (`:1977`) takes both its anchor `g(t_m)` and its slope from `jet_on`, and `contact_depth`'s point read (`:1909-1926`) calls it with `(mid, mid)`. So on a spline-presented face neither the point read nor the mean-value form is anchored on the contact: both are the cell's box.
- Probe `contact_depth_rows::review_a_spline_charts_point_read_is_the_rectangles` (red on the head): the sheet `(u, v) ↦ (u, v, v²/2)` against the plane `z = 0`, exactly tangent along `v = 0`, curvature 1 everywhere, cell `u ∈ [¼, ¾]`, `v ∈ [0, h]`, read through `end_parted` with the edge classed `End`:

  | h | κ over the cell | "point" sine read | head | base's criterion (sagitta at run 1 m, 5 mm) |
  |---|---|---|---|---|
  | 2e-2 | [1.5e-3, 74] | [0, 2e-2] | `Refuse(1.0)` | certifies, certifies |
  | 2e-3 | [4.2e-3, 29] | [0, 2e-3] | `Refuse(1.0)` | certifies, certifies |
  | 2e-4 | [4.5e-3, 27] | [0, 2e-4] | `Refuse(1.0)` | certifies, certifies |
  | 2e-5 | [4.6e-3, 27] | [0, 2e-5] | `Split` | certifies, certifies |
  | 2e-6 | [4.6e-3, 27] | [0, 2e-6] | `Within` | certifies, certifies |

  The true rate at the point is 0. The same point `(½, 0)` refuses in the first three cells and is `Within` in the last, so "a reading that fails at a point fails on every cell holding it" is false as built here, and the refusal names a radius (1 m) for a contact that is not deep. The base column is the base's own comparison (`Margin::sagitta(|κ|, run)` decided past the band), computed in the probe, not a base build.
- What I could not show: a built body. The profile builder has no spline leg, and every spline body I ran (the twisted loft at both scalars, the tour) is green, so no population body reaches an `End` on a spline chart today. The rule "no body main certifies may refuse" is broken in mechanism, at fixture level.
- Same cause, lesser effects: `corner_depth` reads its "corner point" rate off the whole rectangle on a spline chart (`:2033-2036`, against its doc at `:2012`), and it splits, so it only costs reach. On a seam, `seam_parted` drops the refusal, but by reading, each cell can spend up to 4096 `sine_along` calls whose anchor does not narrow with the piece (not measured).

## MINOR

- **m1 — BY-INSPECTION, contract. `opening`'s same-side guard is a rate times a cell length held at the band** (`:2370`, `is_zero(t.off * t.reach, band)`; `reach` is `sup|f|` times the rectangle's width, `TiedSide::reach`). It gates the tie's certificate beside a tangent contact, and the contract says no rate in the proof is multiplied by a length. The unit's own audit row states it ("times its reach, is decided zero at the band") and `tied_parted`'s doc says "no length of the faces enters". Not filed anywhere under `work/` (grepped). This is my answer to claim 12.
- **m2 — DEMONSTRATED, test gap. No row pins that `sine_along`'s slope is enclosed over the piece.** Mutant `r2` (slope read at the piece's middle point only) survives all 731 topo rows; it is red only on my probe `review_sine_along_encloses_the_true_rate` (a torus's top circle under a plane tilted β, true rate `∓sin β·cos u`: "misses 1.29e-10" at β = 1e-9). It under-encloses by about `g″·w²/8`, so I could not make it turn a body `Embedded`.
- **m3 — BY-INSPECTION, contract (reported deviation, unscheduled). The corner point walks to the floor where the contract refuses naming the contact.** `corner_depth` (`:2023`) has the rate at a point already; only `L` and `S` narrow. Where `G²/(2·L)` at the point is past ε no smaller cell resolves it, and the exit is a `Budget` refusal, not `TangentContact` with a radius. No row under `work/` schedules it.
- **m4 — BY-INSPECTION, doc/claim. The cusp fires on a true cusp only where both faces' middle points are one point or the normal is constant along the edge.** `shared_normal` (`:3648`) reads each face at the middle of its own presented side, and `cusp` sums the two. On two curved faces whose cells cover different stretches of the edge, `n_x(P₁) + n_y(P₂)` is off zero by the normals' turn between the two points, so the reading does not fire and the pair walks on. The body's sentence "opposed at every point of it, so its middle point fires" assumes one point. Both cusp rows are on a plane (`:28921`, `:35679`). It certifies nothing (confirmed: `Outcome::Cusp` only routes), so this costs a typed refusal, not soundness.
- **m5 — DEMONSTRATED, test gap. No row has a curvature changing sign *along* a contact.** The PR's row changes sign across the cell (a cylinder past its quarter turn). My probe `review_a_curvature_changing_sign_along_the_contact_is_never_within` (sheet `z = (u − ½)·v²`) shows no cell holding `u = ½` is `Within`; its control half is red on the head for M1's reason (the one-sign cell `[0, 0.4]` refuses at once, radius 1.67).

## NOTE

- **n1.** A `None` from the point's `sine_along` (a speed enclosure that is not positive) refuses at once as `TangentContact` (`:1918-1926`), though it is "read nothing", not "failed at the point". Unreached in anything I ran.
- **n2.** `sine_along`'s half-width `(t.1 − t.0)/2` (`:1995`) is rounded to nearest, and so is the middle; the true `|t − t_m|` can exceed it by an ulp. Not an enclosure to the last bit; immaterial in size.
- **n3.** A zero that is a curve across the rectangle now always splits in `contact_depth` (`:1908`), where the base read it by `curving`. Stated in the function's doc, not among the PR body's deviations. Certifying needs only one direction, and no row I ran lost anything.
- **n4.** Mutant `r3` (radius from the enclosure's largest magnitude) survives: a point's curvature enclosure is a rounding wide, so no row can tell least from largest.
- **n5.** `TangentContact`'s `say()` and the shell sentence say "deeper than the band"; the depth is decided within ε (the band's zero), and a depth between ε and K·ε also refuses. The shell sentence names only the depth, though the same refusal fires on a curvature of no one sign (then it prints `inf m`).

## The claims

1. **Held** (by hand at each site, plus a brute-force probe). `r` is the largest rate over each piece of the shared side and κ the least over the whole cell, one strict sign. The metres are an upper bound: the sine divides by the least speed on the contact and κ by the greatest `|Φ_w|²` over the cell, so the quotient can only over-state; `|∇ψ|` is divided out once in each. `corner_depth`: `G ≤ |g_a| + |g_b|` at the corner, `L` over the rectangle, same `S`. All of `Psi`'s carriers are unit-gradient distances, so ψ is metres. Probe `review_no_within_cell_crosses_deeper_than_the_band` (cylinder leaving *into* the plane, 126 cases × 4001 samples, as built and turned): no `Within` cell is deeper than ε; under `m1` it is red ("Within but −1.009e-9 deep"). No edge error reaches the depth: confirmed, the filing is right.
2. **Held on analytic charts, false on spline charts (M1).** The form is `g(t_m) + g′(T)·[−w/2, w/2]` with the polarised Hessian; my probe checks containment against a closed form at 41 points of up to 24 pieces at 6 tilts in 2 poses (n2 aside). `CONTACT_PIECES` decides only splits: at 1 (`r4`) three unit controls go `Within → Split`, and 31 end, tie and kiss body rows keep their verdicts. The kiss: 568 end reads, point sine median 4.6e-15, max 8.5e-15; over the side's box median 0.14, max 1.6. The body's "7.2e-15 against 0.07" is the right order.
3. **Falsified for spline charts (M1); held otherwise.** `radius` is the least magnitude inverted, infinite where the enclosure holds zero: as the contract names. The refusal fires only under an `End` class or a kept tie; a seam drops it.
4. **Held.** `extent_of`, `parts` and `Psi::lipschitz` are `#[cfg(test)]`; no production reader is left. What went is covered by the depth (`level`, the lens's `off`) or is the ruling's (signs alone).
5. **Partly.** It certifies nothing: confirmed. It does not fire on a G1 seam (the normals add) nor on the twisted loft (green at both scalars). It misses a true cusp wherever the two middle points differ on curved faces (m4), and one opposed only near an end.
6. **Held.** On `other`, `Q_sep = μ·P_e·P_f + R` with each plane's sign decided over the presented part, so the wrong-side value is at most `|R|`, and `|R|/r` decided within ε bounds the distance everywhere on the part, not only beside the node. I could not construct a counterexample; the algebra excludes one.
7. **Seam: held, and arguably no deviation** (a seam's tangency to the other face's carrier is the proof's, which the contract says does not refuse as a tangent contact). **Corner: deviates** (m3).
8. **None built by me either.** Tie: I pushed the tie body's cylinder δ through the wall (`review_a_tie_whose_rim_is_pushed_through_the_wall`, f64, as built): at δ = 0.5ε the union reads the tangency and the pair is `Embedded` (within ε, conceded); at 2ε and 5ε the union itself escalates (`pc_parallel_gap`, in band); at 20ε and 200ε it builds a transversal, valid body. So the boolean's own band refuses the crossing tie before the door sees it. End: the argument (tier 3 classes it `Crease` first) holds arithmetically: `End` needs α·lever within the band, which leaves a depth of at most about ε/(4K) at the base's own run. Sign change along a contact: fixture only (m5). Cusp: not attempted. Interval and turned poses on the live path: not attempted.
9. **Held on what I ran, head only** (no main build): 39/39 sweep rows green on the head — all of `wedge_end_doors` (the end bodies in every pose), `a_tied_vertex_is_kept_as_a_fact`, the lune rows, the kiss, `a_nodes_lens_is_parted_by_its_pencil`, the twisted loft, `short_arcs_at_a_crescents_tip`, the tie body, and `two_cones_through_one_apex_build_across_the_pose_families` (one of the four the hooked reruns did not cover, 39 s). The tour at default ε: 100/100 (18 skipped by its `ci` profile; the 1e-12 walk not run). I did not re-take the census hook, so the crescent tip's `Crosses` diagnosis and review_tilted's move are **not tested**.
10. Below.
11. **Held.** Census on the untouched head: 5/5 (`every_production_endpoint_read_is_counted_and_dispositioned` green at 374/149). Each new read asks before its ends: `least_curvature`, `sine_along`, `corner_depth`, `shared_normal`, `tied_parted`, `lens_bends`, `depth_within`.
12. **One found** (m1). Also still present, not this diff's: `pencil`'s `wide` compares a cell ball's reach with `√(2ε/κ)` to route refuse-at-once against split (`:18631-18632`), and reads `ball.lo()` with no certification ask.
13. **Mostly true; false where listed**: the three "never over the cell's box" sentences (`:237`, `:1878`, `:2012`) on spline charts; the body's cusp sentence (m4); n5; and the style items on stale docs below. Filings: each says what was measured. The crescent-tip filing's P3 is defensible as "latent unsoundness"; a `SOUND` body from an ordinary boolean whose boundary meets itself reads close to "a live wrong answer", so its band is worth a second look (`unsure`).

## Mutants (topo rows: `injective`, `clearance`, `order_two`, `shell`, `near_run_bodies`; 731 tests, base 731/731)

| id | definition | red |
|---|---|---|
| m1 | depth dropped at the end's point and cell, the tie, the lens | 13 rows (the PR's 13) |
| k1 | `corner_depth` returns `Within` after its sign | 1: `a_corner_leaving_its_separator_at_a_rate_is_read_by_its_depth` |
| m2 | rate read over the piece's box, no mean-value form | 1: `a_posed_torus_on_its_top_circle_is_read_along_the_contact` |
| m4 | least curvature from the cell's middle point | 1: `the_depth_reads_the_least_curvature_over_the_cell` |
| m6 | point not read first, end and tie | 8 rows (the PR's 8) |
| s1 | tie's curvature read against the parting | 23 rows |
| g1 | `\|∇ψ\|` not divided out (`curving_on`, `sine_along`) | 1: `the_depth_is_in_metres_whatever_the_gradient` |
| r1 | κ for the depth read at the contact's point only | 2: `a_curvature_changing_sign_over_the_cell_splits`, `the_depth_reads_the_least_curvature_over_the_cell` |
| r2 | `sine_along`'s slope at the middle point only | **survives**; red on my `review_sine_along_encloses_the_true_rate` (m2) |
| r3 | radius from the largest magnitude | **survives** (n4) |
| r4 | `CONTACT_PIECES` = 1 | 3 unit controls `Within → Split`; 31 body rows unchanged |
| r5 | depth accepted up to K·ε | 9 rows, among them `order_two::rows::the_depth_is_the_squared_rate_…` and both tie depth rows |

No surviving mutant turned an invalid body `Embedded`.

## Style

Exercised: Q1 (prose and data greps over the diff, then by reading), Q2, Q3, Q4 (who cites what went), Q5, Q6, Q7. **Q8 not done**: `injective.rs` is 59,446 lines. I read in full every function the diff adds or rewrites, `first_order`, `pencil`, `curving`, `cornered`, `Psi::{rate, gradient_norm, second}`, `opening`, `tied_side`, `jet_on`, and every added or restated row; I did not read the rest of the file, `clearance.rs` or `shell.rs` beyond the diff.

- `injective.rs:1904-1954, 2023-2054, 2298-2336, 14288-14313` — **One depth, several spellings of what feeds it.** `depth_within` is the one function, but "decided one sign, then its least magnitude" is spelled two ways: `curves_off(k)` with `least_curvature(k)` at the end and the corner, and `definite_as(sign_of) == Positive && k.is_certified()` with `k.lo()` at the tie and the lens. The two differ in which signs pass, deliberately, but nothing says they are one reading with a side. `sure`.
- `injective.rs:1706, 2312, 14297, 19821, 18664` — Four spellings of "the sign of an enclosure against no band" (`curves_off`'s `matches!`, `definite_as(..) == Some(Positive)` at the tie and the lens, the cusp's `is_ok_and(|s| s != Zero)`, the pencil's `.ok()`). I would expect one helper. `likely`.
- `injective.rs:1719, 1840, 1738` — `EndRead`, `Depth` and `EndExit` are three enums for one outcome ladder, with `second_order_edge` translating `Depth` into `EndRead` by a four-arm match. `EndRead::Deep(_) => EndExit::Refuse` (`:1753`) is unreachable: `first_order` returns the refusal before `end_exit` is called (`:17434`). `sure`.
- `injective.rs:17627, 17790-17808` — The tie's refusal leaves `pieces_parted` through a `Cell<Option<f64>>` out-parameter of a `bool` closure, and `notch_apart` passes throwaway cells. Whichever refusing piece pair is visited last sets the radius. Not how I would carry a third outcome. `sure`.
- `injective.rs:1916, 2332` — The radius is spelled twice; `contact_depth` calls `least_curvature(here)` three times. `sure`.
- `injective.rs:1997, 2043, 3670` — One "certified and strictly positive" guard pasted three times; the PR lists two of them as unpinned survivors. `sure`.
- `order_two.rs:29-47` with all four callers — `metres_per_unit` is passed `1.0` everywhere on this branch: a knob never varied here, and each caller converts by hand. `likely` (the corner unit may vary it).
- `injective.rs:1870-1903` against `:3470-3481` — The doc argues the point read and the cancelling form at length; the function it stands on documents the opposite for one chart kind twelve hundred lines away (M1). The length of the argument hid the premise. `sure`.
- `injective.rs:1572-1598, 17981-17992, 16091` with `:51804-53544` — `parts`, `extent_of` and `Psi::lipschitz` survive as `#[cfg(test)]`, and about thirty rows of `margin_rows` ("a sine levered at the faces' reach") now exercise only them. Those rows cannot go red for any production change. `parts`'s doc still says it is what `tied_parted` reads (`:1572`). `sure`.
- `injective.rs:713-723` — `Facts::edge_runs` and `vertex_runs` are still built for every face in production and held under `expect(dead_code)` so the test-only readers have something to read. Production computes data only tests consume. `sure`.
- `injective.rs:268-275` — `SELF_INTERSECTION_DEPARTURE`'s doc says the site carries the shared side's sine "decided one strict sign against no band (`departing`)"; `departing` decides at `SELF_INTERSECTION_DEPARTURE_SIDE`. `likely`.
- `injective.rs:57073, 57642, 56854, 56876, 58534, 55782` — What went, still spelled in the rows: `end(w, _arm)` and `tie(_arm, parting)` keep a dead parameter (the first's doc still says "at `arm`"); two loops run one assertion three times "at arm {arm}"; `let arm = 1.0`; the module header still lists "an end with no run". `sure`. Class: grep `_arm`, `arm {arm}` and `run` across the restated row modules.
- `injective.rs:56136, 56029` — `an_end_is_read_at_second_order_with_no_run` and `the_opening_is_read_for_its_sign_alone` name a red ("reads a run again", "levered at a length again") that the signatures no longer admit; each is now a control that passes for anything that parts. `likely`.
- `injective.rs:1856` — `CONTACT_PIECES = 4096` is a measured constant (the body: "at most 512") with no guard or register; `r4` shows no verdict depends on it, so it is cost only, but nothing re-measures the cost, and on a spline chart an unresolved cell can spend all 4096 (by reading). `likely`.
- `injective.rs:2363-2385` — `opening` returns the opposite-side sum `x.sine + y.sine`, and its one caller reads only `is_none()`: the sum is returned to no reader, and the doc's "is returned as it is" describes a value nothing takes. `likely`.
- `crates/sweep/tests/a_brick_on_a_tangent_cylinder_holds_a_tie_and_a_horn.rs:45-52` — Faces are found by the `Debug` string of their keys (`"FaceKey(3v1)"`). It works, and it is the kind of pin that breaks on an unrelated key renumbering. `unsure`.
- Fix-mints-its-own-defect check: the unit removes lengths from the certificate and adds a count (`CONTACT_PIECES`) and keeps a length-times-rate guard beside it (m1). The count decides no verdict (checked); the guard does. `sure`.

## Spec deviations

Reported and my read: cusp at a middle point (not an improvement as documented: m4); pencil reads no depth (sound, claim 6); corner splits (m3, unscheduled); seam splits (arguably the contract's own rule); decision 4 not constructible (agreed, filed); no must-refuse body (agreed, filed; my tie attempt supports it); row 8's lost contrast (filed on the embedcorner row).
Not reported: the point read on a spline chart is the rectangle's (M1); a curve zero now always splits at an end (n3); `opening`'s banded `off·reach` guard stays (m1).

## Rubric

- **Idiom and structure: 3.** One shared depth function called alike, but three outcome enums, a `Cell` out-parameter and two spellings of sign-plus-least around it.
- **Test quality: 4.** Every mutant in the PR's list reproduces by name and count, and the rows state closed forms; gaps are the slope's enclosure (r2), spline charts, and a sign change along a contact.
- **Doc and comment honesty: 3.** The Taylor argument is checkable from each site's doc, units and direction included; but the central "at the point, never the box" claim is untrue for one chart kind, and test-only leftovers still describe the arm and the run as live.

## Executed, and read only

- **Executed** (gate build env, opt-level 1, one target dir): the census on the untouched head (5/5); the topo rows, base and 12 mutants (731 tests each); my five topo probe rows under base, and four of them under `m1`, `m6`, `r1`, `r2`; the kiss under trace; 39 sweep rows plus `two_cones…`; 31 body rows under `r4`; the tie probe; the tour at default ε (100/100); `work.py lint` (ok).
- **Read only**: the PR body, the unit row and every filing, the contract on main, the whole diff, and the functions named under Q8. **Not run**: main or the base (the base criterion in M1 is computed in the probe), the census hook, 1e-6 and 1e-12, the slow sets whole, fmt, clippy, the doc gate, hosted CI. My verdict does not rest on a CI run I did not check.
- **Wall-clock**: about 1 h 10 min.
