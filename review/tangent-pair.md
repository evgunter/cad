# Review — PR 8036, tangent-pair (frozen head `76814241d1`)

**Verdict: APPROVE.** No MAJOR; every claim HOLDS, UNSURE only where not re-executed (census counts).

## What I executed (dev profile, this container)
- `topo` lib on the head + one probe row (`review_probe_graph_run_sign_falsifiers`,
  committed on this branch in `injective.rs`): (a) arc turning back in the cell,
  (a') its rising part only, (b)/(b') a square corner (tangent ⟂ `t`) with the vertex
  at θ = fl(π) and θ = 0, (c)/(c') a radius `1 ± 1e-9` (Interval), (d) a reach of the
  vertex alone (`1e-12`).
- The PR's six mutants (`review/tangent-pair-probes/mutate.py`: `chord`, `negheading`, `nodir`,
  `always`, `aminusb`, `length` with `band` threaded back) plus `chord2` (chord, direct
  heading assert removed), each against the PR's rows + my probe; and the **whole `topo` lib
  suite (3,434 rows)** under `tilt` (bisector turned 60° about `t`) and `tiltheading`
  (zero-side heading skewed by `(0.3, −0.5, 0.4)|h|`).
- PR rows + probe at `CAD_TOLERANCE_EPS=1e-12`, `1e-6`; tour `embed_walk` (release) on the frozen
  head (`walk-76814241d1.txt`); CI run 46912079141's jobs and logs on `76814241d1`.

## Claims
**1. (3) is sound — HOLDS.** The argument that makes a sign enough: the sign of a
rigorous enclosure of `t·c′` over every parameter the image can hold (`edge_piece`, a
hull from first to last hit, `injective.rs:9413`) makes the stored arc strictly
monotone over `s` there. So `γ` is a function, and the `under_graph` zero claim that
`sign_on` trusts structurally (`:8450–8465`) is true of the stored carrier. The
advance's *magnitude* still counts, just not at the premise: `m·d/advance` is hulled
into `Psi::Graph.slope` (`:9608–9611`), which sets `gradient_norm`/`lipschitz`
(`:8005–8023`, inf/sup). That divides `sign_on`'s rate and multiplies `parts`' banded sum
(`:1139–1155`). A near-zero advance widens the slope and makes both harder, never
easier. Probes: (a) `None`, (b) `None`, (b') `None`, (c') `None`. (a') is `Some` with
slope `[−1.33, 0]` (right: −tan up to asin 0.8), (c) `Some`, (d) `Some(≈[−2.3e-8, 0])`.
Interval and f64 agree. Nothing is "positive only by rounding" beyond the stored
carrier's own truth: `Band::enclosure_sign` decides only an enclosure wholly off zero
(`predicate.rs:504–519`). The direction factor cannot change sign along the cell:
`away` and `onward` are discrete and per-edge (see S2: the third factor is constant).

**2. (1) and (2) certify nothing wrong — HOLDS (topo suite); sweep suites not run under
mutants.** Heading and bisector reach only `planes_through` (`:9316`, `:9322`, `unit(hx−hy)`
at the vertex-alone branch) and `graph_of`'s `m` (`:9592–9593`). The line plane's `n` is
projected ⟂ `d` (`:9323`). Every side is still decided by `sign_on` (structural zero + `departing`)
and `parts`; `bisector`'s orientation is immaterial (`signed` asks opposite signs).
Under `tilt` 16 FAIL, under `tiltheading` 7; I read every injective failure message: all
are liveness (`Split` where `Certified` expected, `parted` false where true expected, or a
heading-direction pin). `…is_not_parted` and `…not_one_across_it` failed on their *parted*
halves ("the quadrant just outside the tangent", "the quadrant off the disc"); their
negative halves held. The other three (`offer_rows::every_offered_tolerance…`,
`face_normal::no_source_file_folds_the_bit_by_hand`, `square_search::the_square_wall_arm…`)
fail unmutated here too and CI is green on the head: local only (probe text / fuzz seed).

**3. Mutants — HOLDS.** All reproduce as reported: `chord` reds `a_side_grazing…`;
`negheading` leaves `two_faces_leaving…` green and reds three liveness rows; `nodir` reds
`the_runs_other_edge…` (parameter toward the vertex); `always` reds `the_graph_does_not_run_on…`,
`the_runs_other_edge…` and my probe; `aminusb` reds `the_bisector_parts…` and `a_crease…`
(at 1e-9 too: the exact headings expose it); `length` reds `the_graph_runs_on_along_an_arc…`
at `graph_of(..).expect("a graph")`. `chord2` confirms the separation assertion reds for its
stated reason once the direction pin is out of the way. No mutant that should red and does
not was found; my probe adds a soundness row red under `always`.

**4. Nothing certifies that should not — HOLDS (suite, tour); census counts UNSURE.**
`test (kernel)` is green on `76814241d1` (the suite's negatives and pins). The only pin
removed is the seam fold's; its row asserts both halves, `Certified` at 1.2× and `Split` at
0.7× the band, under crease and seam (`:26704–26724`), and I ran it green at 1e-12 and 1e-6:
the body holds, so the row is right to close. Tour on the frozen head: `WALK TOTAL 82 of 85
hold`, the three `bench*` lines `Crosses (FaceKey(1v1), FaceKey(8v1))`, `disc` summed
167,233 — exactly the PR's "after". Census-door before → after counts **not** re-executed (N2).

**5. Trace — HOLDS by inspection (not re-run on the measure branch).** The two fixed
causes match the code paths and the mutant rows. The sliver path is as described (the touch
pushes to `outside` at `:3122`; with `inside` set it is dropped, `:3145`), and
`present_chart_in`/`extent_of` is a curved face on its chart, EMBEDCHART's by
`work/embedcorner/program.md`'s split (but see S11). The rider's Gordan argument (corner
cones sharing the ray `±y`; second-order departure) is correct geometry, and nothing in the
diff touches `wedges_apart`: staying open is right.

**6. Rows — HOLDS.** Both body rows ask as built, turned about a generic axis, mirrored,
a hundred units out, on and off the grid (scaled 0.7, moved by `1/3`), at f64 and Interval
(`door_in_every_pose`). The pocket's Interval on-grid poses pin a named exit
(`Uncertified{Edge, Departure}`, citing the sliver row). Both are in the slow-set filter
(`.config/nextest.toml:753`); CI ran them in the slow leg, 5.0 s and 55.2 s.

**7. CI — HOLDS.** Sha `76814241d1`, run 46912079141: `test (kernel)`, `test (app)`,
`corrupt input`, `merge ref`, `change filter` success; `lint` failure whose only
non-selftest `##[error]` is `bit-identity-consumer.sh` on `extent.rs:2745/2746/2795` and
`cover/tests.rs:2715` (inherited); mesh budget `in_progress` (not gating).

## Findings (correctness lane)
- **NOTE N1.** The stated soundness argument for (3), in the PR body and in the comment
  at `injective.rs:9678–9686`, cites `departing` but not the mechanism that keeps the
  magnitude banded: the run's slope feeds `lipschitz` and `sign_on`'s rate. That path is
  what a future edit must not cut (for example, clamping the run slope out of the hull).
- **NOTE N2.** The trace and census moves were measured on `tangent-pair-measure`,
  which carries `a50aab00a5`. That is before the base merge `99436f9515`, which changed
  `injective.rs` by 178 lines and `clearance.rs`. The §5 sweep is "accurate as of
  `bc0b84677f`", a third sha. The tour reproduces on the frozen head; the census counts
  are unverified on it.
- **NOTE N3.** Direction mutants ran against `topo` only; sweep/editor-core negatives not (cost).

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q6, Q7. Q5 was partial (const and fn docs, not the
module header). Q8: **not** end to end. `injective.rs` is 27,318 lines; I read
`:960–1200`, `:1890–1930`, `:3100–3175`, `:7886–8060`, `:8374–8470` and `:9130–9700`.
Prose sweep (`verbatim|re-derived|ported from|mirror of`) over `injective.rs`: 0 hits.
Q2 pattern: hits only on "by hand" fixtures. Constants grep: S6.
- **S1 (likely)** `injective.rs:163–168, 9597–9603, 9690–9694`. `SELF_INTERSECTION_GRAPH`
  now names two readings: a metres margin against the band (the own edge) and a bare
  sign against `enclosure_sign` (the run). `departing`'s precedent, which the PR cites,
  gave its sign read its own site (`SELF_INTERSECTION_DEPARTURE_SIDE`, `:163`).
  `recourse_roster.rs:346` lists the site as recourse-carrying, while a sign read
  "offers no recourse" (`predicate.rs:511`). Q4: `docs/predicate-dimension-audit.md:826`
  still describes the site as metres only.
- **S2 (sure)** `injective.rs:9689`. `(reached.1 - reached.0).signum()` is always `+1`:
  `edge_piece` returns only `lo < hi` (`:9487`). Of the "direction factor kept and
  pinned", only `away·onward` does any work. This is a vacuous term beside real ones.
- **S3 (likely)** "The chart derivative across side `s`, signed into the rectangle" is
  now spelled three times: `heading` (`:9145–9151`), `corner_axes` (`:1893–1899`) and
  `sign_on`'s `departs` (`:8405–8415`). The zero-side variant lists differ too:
  `heading` reads `Side|Past|Through`, `shared_normal` `Side|Past` (`:1907`), and
  `graph_of`'s piece reads `Side` only. Class: look at every `match &p.zero` that
  picks "a zero side".
- **S4 (likely)** Q3: `two_faces_leaving_a_line_the_same_way_are_parted_by_no_heading`.
  The only heading-dependent assertion is `headed.is_empty()` on two parallel headings.
  Its leaning planes are hand-built. No heading mutant that keeps the two headings
  alike can red it, and `negheading` and `tiltheading` both left it green. It is a
  `sign_on` soundness row named as a heading row.
- **S5 (likely)** `a_side_grazing…` (`:23056` in my build). Under `chord` it reds first
  on the direction pin `h.z < -0.99`, not on the separation its doc names. That still
  holds (`chord2`), but the doc's "Red if" names the second assertion.
- **S6 (likely)** Q6: dated measurements sit in comments with mixed units. `graph_run`
  says "`2e-8` of the rounded pocket's arc" (`:9685`); the row says "`2.3e-8` long" and
  "in metres" (`:22764`, `:22806`); the PR says "2.34e-8 of a turn". `heading`'s doc
  says "`6e-13` of a cylinder's turn" against the table's `6.3e-13`. None is guarded or
  marked unguardable at the site. The `1.5e-8` in `bisector` is derived (fine).
- **S7 (unsure)** `band_closed_mixed_chain.rs`, the pocket row's pin. It is pose- and
  scalar-keyed and written inline, a second spelling of a pin beside
  `test_utils::pinned_red` (which is ε-keyed, so not a fit). Would any reader that
  collects pins see this one?
- **S8 (likely)** Q2: the same gap as N1 at the comment site. The 9-line justification
  in `graph_run` argues by analogy and omits the dependency that makes it true.
- **S9 (unsure)** Q7: in `bisector` (`:1033–1045`), the `apart` branch is oriented
  implicitly and the `t × sum` branch explicitly (`m·a`, with `Equal => None`). Two
  conventions in eight lines. I'd orient once, after choosing.
- **S10 (likely)** Q1: `graph_of`'s own edge is still a length at the band (filed
  P2, `the-graphs-own-edge-advance-…`). One function now holds one premise two ways.
  The fix closes the duplication-of-rule shape by minting it.
- **S11 (unsure)** The sliver row's reading (1) lives in `clearance::extent_of`
  (EMBEDWALK owns `clearance.rs` per the split) and reading (2) in `present_chart_in`
  (EMBEDCHART). Its "ground" depends on the reading not yet chosen.
- **S12 (unsure)** Q5: `heading`'s doc says the zero-side direction is "the direction
  `sign_on` reads the face leaving the separator in". `sign_on` reads `fx`/`fy` at the
  image box per axis; `heading` reads `vmid` of the whole-rectangle jet. They are alike
  in sign, not in value. That is fine for a choice, but the sentence overstates it.
