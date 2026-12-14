# Review — PR 9152 `conic/chart-image` at d8d7dc3e4e (base a3f6d07a0d)

## Verdict: NOT-MERGEABLE-AS-IS

Two demonstrated MAJORs. The arc-held half of the PR does what it says (claims 1, 2, 5, 7 and the two tables of claim 3 reproduce, against my own 60-digit oracle). The other half regresses: centre-held conics' plane images lose about a decade of certifying size, and an existing row is red on the head. No hosted green exists: `test (kernel)`, `lint` and `slow set` on this SHA read `cancelled`.

## Findings

**MAJOR-1. A centre-held conic's plane image is refused where the base certifies it. Claim 3's last clause is false.** `crates/geom-brep/src/pcurve_cache.rs:6872` (`plane_along_envelope`), minted at `:12493`. DEMONSTRATED, sure.
- The new envelope charges the jets' first-order rounding bounds, which for a centre-held conic are metered at the semi-axes' scale. It reads 75–100× the base's envelope.
- General position (the PR's own frame, `Ellipse::new`, own plane, ±10 m of arc about t = 1), base → head:

| | base certifies to | head |
|---|---|---|
| ε 1e-9, circle | a = 1e6 | `Escalated{Envelope}` at 1e5, `ResidualExceeded{Envelope}` at 1e6 |
| ε 1e-9, b = 0.3a | a = 1e6 | `Escalated{Envelope}` at 1e6 |
| ε 1e-12, circle | a = 1e3 | `Escalated` at 1e2, `ResidualExceeded` at 1e3 |
| ε 1e-12, b = 0.3a | a = 1e3 | `Escalated` at 1e3 |

- Axis-aligned circle exactly in the plane z = 0.5 (centre (0.1+0.3r, −0.2, 0.5)): base certifies at every r = 1…1e9 at both ε (envelope 0.0). Head: ε 1e-9 escalates at r = 1e6 (8.1e-9) and refuses from 1e7; ε 1e-12 escalates at 1e3 and refuses from 1e6. That circle is on its plane by construction, so these are false refusals.
- PR 7523 item 3 lets centre-built verdicts move "each judged against an oracle when its unit lands". These moved the wrong way and the PR body does not report them; it says such images move "at rounding level".
- Probes: `c3_centre_held_generic`, `p8_centre_held_envelope` on `<own rows branch>`, run on both trees with `CAD_TOLERANCE_EPS` unset and `=1e-12`.

**MAJOR-2. `pcurve_cache::tests::conic_in_a_plane_chart_is_exact` is red on the head, green on the base.** `pcurve_cache.rs:15862`, `assert!(cache.certificate().envelope < 1e-15)`; the head reads 1.04e-14 (ellipse 0.7 × 0.3, span 0.2…2.0). DEMONSTRATED, sure: `cargo nextest run -p geom-brep --lib -E 'test(/pcurve_cache::tests::/)'` gives 42 passed, 1 failed. The PR body says pinned numbers that moved are "re-baselined in this PR"; this one is not. Same cause as MAJOR-1, so re-baselining it alone would hide that.

**MINOR-3. A degree-two polynomial in `Channel::Along` certifies at `Interval` with an image 1e-3 m off.** `pcurve_cache.rs:249` (`HeightAlong = geom::ConicPoly`), `:337`, `:6872`. DEMONSTRATED, sure.
- `Channel::at`, `rates` and `extent` read the first-degree coefficients only; `jet_at`, which check 4 uses, reads all of them.
- Probe `p3`: `height.sum(&squared_distance(centre).scaled(δ/r²)).shifted(−δ)` on a circle is the same function to `jet_at` and is `−δ` off to `eval`. At δ = 1e-3, `PcurveCache::certify` at `Interval` returns `Ok`, envelope 3.3e-14, samples 0. At f64 the schedule catches it (`ResidualExceeded`).
- No mint produces such a row. A degree-one type closes it by construction; until the alias is swapped, nothing refuses it. I rank it MINOR because of the planned swap; it is a wrong certificate if hand-built rows count as input.

**MINOR-4. `unreachable!` reached from `PcurveCache::certify` on a plane row.** `pcurve_cache.rs:310`, via the `_` arm at `:7446`. DEMONSTRATED, sure.
- (`Along`, `Free`) on an ellipse carrier, both channels correct, f64: panic (probe `p4`).
- (`Along`, `Along`) on a line carrier at `Interval`: panic (probe `p7`; at f64 check 3 refuses first).
- The message, "a conic's channel is minted on a plane chart only", is wrong there: it is a plane chart.

**MINOR-5. `Channel::coefficients` gives a centre-held conic's constant at the semi-axis' rounding, where the base stored it exactly.** `pcurve_cache.rs:285-288`: `f.at(0) − p` is `(h + p) − p`. DEMONSTRATED (the number), sure; its effect on a verdict is likely, not run.
- Centre-held circle, stored centre u = 0.1 + 0.3r: error 1.2e-10 at r = 1e6, 7.5e-9 at 1e8, 1.2e-7 at 1e9 (probe `p8`).
- Both deciding consumers, `closed_bound::read` (`closed_bound.rs:549`, the edge certificate's stated door via `certify.rs:5282`) and `topo::injective::ChartCurve::harmonic` (`injective.rs:9382`), now take that constant for every conic on a plane.
- The injectivity row says "no verdict moved"; that holds for the arc-held case it describes and is unmeasured for centre-held.
- This is the fix minting the defect it closes: a reader re-deriving the centre-form constant from the polynomial.

**MINOR-6. Three re-pointed `#[expect]`s name a row that does not list them.** `pcurve_cache.rs:12465` (`derive_class_zero`'s rim), `:14073` (`torus_oblique_circle`), `props/curved.rs:3673` (`cone_loop_winding`) name `work/conic/a-circles-centre-is-read-as-a-datum-under-the-conic-gate.md`. That file contains none of the three names and the PR does not edit it. BY-INSPECTION (grep), sure. They are listed only on this unit's row, so they are orphaned when it closes.

**MINOR-7. The gate's wiring check does not hold the three new doors.** `scripts/gates/conic-centre-reads.sh:70` (`DOORS=`) and its header prose list the eight `geom::` doors only. Deleting the `geom_brep::` lines from `clippy.toml` reds nothing in that gate. BY-INSPECTION, sure. Also, `conic-centre-reads.counts`' header says "A pin only falls", and this PR raises three pins.

**NOTE-8.** `mesh/src/memo.rs:1171` keys an `Along` channel by `jet_at(0)[..3].value`, a computed value, where the module's contract is the inputs' bytes. Probe `p6`: on a re-seamed arc-held ellipse at a = 1e9, two images 1e-8 m apart at the anchor key identically. Reachability is nil today as far as I traced: only the trimmed lane keys pcurves, and it also keys the surface's fields. Collision sure; reach unsure.

**NOTE-9.** The cone test (`tests/a_far_sections…rs:97`) has no negative row; a `require_cone_ellipse` that returned `Ok` would pass it. My probe `c2`: a cone 5 ε off escalates reading 5.04 ε, and 30 ε and 300 ε off are `OffSurface`, at a = 42…4.2e7 and both ε. The bound is sound there; the row is missing.

**NOTE-10.** `curve_pair::pose::window::oracle::a_window_reading_the_dense_distance_contradicts_is_pinned_red` fails on head and base alike (a pinned `Debug` string, `radius: Size(…)`). Inherited.

## Claims

1. **HOLDS.** Plane arm mints `Along` for circles and ellipses (`:12493`). Over 38 near-anchor oracle rows the image stands within 9.6e-12 m of the stored curve (that worst is 1e5 m of arc at a = 1e8).
2. **HOLDS for minted rows; FALLS for a hand-built one (MINOR-3).** The identity is right. Over 230 certified rows (a = 1e2…1e9, lifts 0/0.3/0.9 ε, four spans, centred and off-centre, both ε) envelope ≥ the 60-digit sup, worst ratio 1.0000. 5 ε off escalates `MapResidual` at 4.999e-9, or incidence refuses; 30 ε off is refused at every size.
3. **Tables HOLD; last clause FALLS (MAJOR-1).** Base reproduces: own plane certifies to 1e6 thin / 1e7 fat at ε 1e-9 and to 1e3 at 1e-12; cone `Escalated` at 4.2e4 and `OffSurface` from 4.2e5 at 1e-12, `Escalated` at 4.2e7 at 1e-9. Head certifies and passes at every size. My cone oracle reads 1.224e-16 m.
4. **HOLDS**, with MINOR-7. Scoped clippy with `--force-warn`: production reads of the doors are the two door bodies, `closed_bound.rs:549` and `injective.rs:9382`. `cover`, `chord_join` (only `.y` terms and `pl.x` are read), `quad_lane` (a plane never reaches `rotational_face`) and the memo hold BY-INSPECTION.
5. **HOLDS**, BY-INSPECTION (`:14498-14570`): no `centred_at`; `stored_point` reads `Anchor` then `Center`, which a circle and a spiric both name.
6. **Counts HOLD for geom, geom-brep, topo, mesh; "names the right row" FALLS for three (MINOR-6).** `conic_centre_census.py --check` on my scoped clippy JSON reports no centre-read difference. It exits 1 on three frame-mint lines in `topo/src/region.rs` and `revolved_notch_bodies/rows.rs`, files this PR does not touch; I did not trace whether that is my scoping or inherited. No unfulfilled `#[expect]`.
7. **HOLDS**, BY-INSPECTION: the focal arm is untouched and the PCERT row is narrowed, not closed. The refusal numbers written on that row are UNTESTED.

## Style
Exercised Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 not done: `pcurve_cache.rs` is about 19k lines; I read 200–420, 1140–1260, 1430–1480, 6860–6900, 7339–7480 and the touched functions.

- **Q1, `Free` and `Along` are two spellings of one image with different verdicts.** `pcurve_cache.rs:7441-7457`. A conic's plane image restated as `Free` still takes the old centre-form arm. Probe `p5`: at a = 1e9 the `Along` row certifies (8.5e-14) and the same image as `Free` is `ResidualExceeded`; at 1e3 both certify. `Pcurve::free_harmonic` is public and documented for "a chart with no period (a plane)". sure.
- **Q1/Q3, the existing rows now test the old spelling.** `free_restated` (`:361`) is called by `envelope_lemma_fuzz.rs:749,775,802`, `closed_image_rows.rs:52,1332`, `harmonic_sup_rows.rs:33` and `:15874,15962`. Every row that perturbs or lifts a conic's plane image first turns it into `Free`, so the closed-door and fuzz rows no longer reach `plane_along_envelope` or `closed_bound::read`'s `Along` arm. sure.
- **Q3, a mutant survives.** Dropping `d(2)*bend + d(1)*reach` from `plane_along_envelope` (the envelope reads the mid-span only) passes 367 of 368 rows matching plane/envelope/corrupt/dominates/pcurve_conic/ellipse_lane/far_sections/pcurve_cache::tests/harmonic_sup; the one failure is MAJOR-2's row, red anyway and in the direction a smaller envelope cannot cause. Returning zero is killed by `harmonic_sup_rows::plane_a_radius_offset_reads_once` (that run was stopped at 416 of 692). Fuzz and sweep rows were not run under the first mutant. likely.
- **Q1, two entries, two rules.** `run_harmonic_checks` refuses `Along` on a non-plane chart (`:7370`); `closed_bound::harmonic_residual` (`closed_bound.rs:89`) has no such check and reads it as a free channel; `chord_join.rs:3775` has a third refusal by name. likely.
- **Q4/Q5, stale prose.** `:591-600` still says every non-angle coordinate is a `Channel::Free`, "any conic or line in a plane chart (both channels free…)". `ChannelKindMismatch`'s doc (`:2852`) does not name the new cause. The comment at `:7357` says "a free channel where it is not". sure.
- **Q2/Q5, `HeightAlong`'s doc says "of degree one" and nothing enforces it** (`:248`); see MINOR-3. sure.
- **Q7, `Debug` of a stored row prints `Along(ConicPoly { .. })`.** A certify error or a pinned `{pcurve:?}` loses a conic image's content. `stored_differences` (`:5763`) still compares numbers through `map_scalar`, so it is not blinded. likely.
- **Q7, `anchored::stored_point` (`:14581`) reads the centre through `Curve3::data()`**, a route the gate script itself lists as unseen. As the anchor of a rigid move it is harmless; it is another ungated spelling of the read. unsure.
- **Q6, `ConicPoly` at about 630 bytes in every `Channel` is disclosed and scheduled only by "orchestrator message".** No `work/` row names the compact form, and MINOR-3 and MINOR-4 both wait on it. likely.
- **Q7, taste.** `stated_coefficients` (`:308`) turns an `Option` into `unreachable!` and is called on input-reachable paths; I would have made check 4's plane arm a three-way match with a typed refusal. sure.
- **Class note.** MINOR-5 is one instance of "a reader rebuilds `c + a·cos + b·sin` from the polynomial"; the others I would look at are the memo's `jet_at(0)` (NOTE-8) and `free_restated`.

## What I ran
- Builds of head and base (own target dirs). The PR's two tests: green on head at both ε, both red on base at both ε.
- Probes on `<own rows branch>` (`<sha>`, `analysis/conic/<own probe dir>/`, not wired into a suite): `p1`–`p8`, `c1`–`c3`, on head and base at ε 1e-9 and 1e-12; `oracle.py` and `cone_oracle.py` (mpmath, 60 digits).
- Two mutants of `plane_along_envelope`, source restored after each.
- `cargo clippy -p geom -p geom-brep -p topo -p mesh --all-targets --all-features --message-format=json -- -D warnings --force-warn clippy::disallowed_methods`, then the census.
- A partial full `-p geom-brep` run on head, stopped at 1072 of 3379: one failure, NOTE-10's.

## Not checked
- The full suite, other crates' tests, and the other crates' census pins.
- An end-to-end verdict through the edge certificate's stated door or `topo::injective` for MINOR-5.
- `Interval` for arc-held rows beyond `p3` and `p7`.
- `map_scalar`, `scaled`, `shifted` on `ConicPoly`: read only. They look right; `map_scalar` crosses value, error, magnitude and phase up to the degree.
- The other review lane's branch and scratch: not fetched, not read, no glimpse.
