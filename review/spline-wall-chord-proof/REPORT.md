# Review of PR 10717, frozen head `6d01b38a3f`, merge base `8c8754a71a`

**Verdict: approve with fixes.** No MAJOR. I found no edge that reads a proof it should not, no
enclosure that misses, and no result worse than the merge base's in what I drew. The fixes are four
rows that are missing (MINOR 1, 2) and text that is now false (MINOR 3).

What this rests on: probes, planted faults and my own comparison, all built from the frozen head. I
ran no suite. No hosted test ran at the head: the PR is a draft, every test and lint job is
`skipped`, and the green `gate ok` holds nothing. So the suites stand on the author's word (claim 7).

## MAJOR

None.

## MINOR

1. **The strip's charge is held by one row on a constant integrand and a level chord, so two wrong
   charges pass.** `crates/geom-brep/src/props/quad/trimmed.rs`, `knot_piece`, row
   `a_piece_past_a_knot_is_charged_for_the_strip_within_its_slack`. **sure.** The code is right; both
   of the PR's trimmed rows stay green with either fault:
   - the strip charged by the chord at the middle and not over `band`. Input: `f = 1 + 100·max(v − ½, 0)`,
     knot ½, chord 0.4 → 0.60000001 over `u ∈ [0, 1]`, slack 0.2. Truth 0.5833; the faulty reading
     is [0.49999999, 0.50000001];
   - `sup|f|` read on the knot and not over the strip. Same `f`, level chord at 0.56. Truth 0.74; the
     faulty reading is [0.44, 0.56].
   My rows `strip_of_a_tilted_chord` and `strip_of_a_growing_integrand` (`trimmed_probe.rs`) are red
   under them and green at the head.
2. **Two faults in `of_spline_edge` pass every `locus_certificate` row.** **sure** that they pass
   there; I did not run the `topo` or `sweep` rows with them.
   - The held images paired with the asker's order and not the certificate's
     (`sides(&certificate.0.pair)`). `the_crossing_angle_is_read_at_the_edges_own_feet` calls
     `spline_crossing` itself, and the other-order case of `one_proof_…` is a plane beside a wall,
     where order does not matter. Input: two charts, held as (a, b), asked as (b, a). My row
     `charts_in_the_other_order` (`locus_probe.rs`) is red under it.
   - A made proof that stores the clamped view (`read`) and not the loop (`stored`). No row makes a
     loop's proof at the door and then reads it. My rows do not catch this one either.
3. **Text that the change made false.** **sure.**
   - `trimmed.rs`, `chord_polygon_flux`, above `column_pad`: "No row can go red on this term … the pad
     is `~h·ulp`". The PR's own finding is a pad of 1e-3 to 1e-1 there, and its new row asserts
     `Piece::Column`. This comment is why the defect stayed unseen.
   - `certify.rs`, `NurbsLane`'s doc: "the ones the lane's functions derived" names
     `plane_nurbs_limbs`, `curved_nurbs_limbs` and `nurbs_pair_limbs`. No field holds them now.
   - `edge_nurbs.rs`, `Partner`'s doc: the wall's image is read "in the door itself
     (`residual_nurbs_limbs`)". It is read in `spline_door`.
   - `geom-core/src/real.rs`, the bounds register: `residual_nurbs_limbs` "calls `chart_image` and the
     rung-3 door". It calls neither, and `spline_door`, `spline_limbs`, `limbs_on` and
     `spline_crossing`, at that bound, have no entry.
   - `pcurve_cache/mutants.rs`, `pair_enters_one_image`: names `nurbs_pair_limbs`; it is in `pair_limbs`.

## NOTE, by claim

1. **Coverage: holds.** Of my faults, a made proof that records nothing and a loop not known by its
   content go red in the PR's rows; the two of MINOR 2 do not. An interval past the net's domain is
   proved over the domain, as the merge base did. No new spline-wall row runs at `Interval`. **sure**
2. **Main refuses, this accepts: none found.** Edges of 1e-2, 1e-3 and 1e-4 on a wall whose slope dips
   between two stations (least sine 1e-3 to 1e-7), and a second branch 3e-2 to 1e-5 beside edges of 1
   to 1e-3: `plane_nurbs_limbs` (one extent, as main), a proof made and a proof read agree on all. The
   angle between stations is now tested at the whole curve's lever alone, as for analytic chords. **likely**
3. **The rule is certified.** `∫G(u, ℓ) = ∫G(u, k) + ∬_k^ℓ f`. The first is a midpoint rule with a
   constant top, so `φ'' = G_uu`; the second is at most `h·|band − k|·sup|f|` over `hull(k, band)`. It
   needs nothing of the slack, the side, or which knot is chosen, so a repeated or near-coincident
   pair costs width only. **The condition does fire where the piece is truly across the knot**; the
   charge then runs to the far end of `band`: looser, never short. Against my own Gauss quadrature:
   180 faces and 473 pieces by the rule, 1341 readings truly across, both directions, interior knots
   of low continuity and both chart ends, **0 misses**. **sure**
4. **Nothing got worse.** Hosts: lofted cylinder and prism, twist, cubic, quintic, crease, round;
   partners: ball, rod, box, cone, torus; three operations, each with a second on its result.
   178 steps compared (108 at ε 1e-9, 34 at 1e-11, 36 at 1e-7; the base ran out of time on 2 more):
   **no refusal new, gone or reworded, no stop changed, no faces changed, no pad over 1.5 times the
   base's**, every volume within the two widths, and 22 bodies with fewer edges. **sure**, for what I drew.
   Shell after a cut shows nothing: 8 cuts match, and all 7 shells refuse on both sides alike
   (`offset_fit_sample_cap`).
   The author's three `Met` → `Wall`: volumes agree, the pad is about 3 times wider, and it is still an
   enclosure. The QUAD row states the cause, figures and a way out. **P3 and a row is enough.** **likely**
5. **The rows can go red**, but for MINOR 1 and 2, and none is a codomain check. The four slow-set
   rows are listed at 0.32, 22.2, 17.4 and 9.2 s, over the 0.25 s bar. I did not time them. **likely**
6. **The figures are of the right size.** Callgrind on lofted cylinder − ball: 59.50 → 29.14 × 10⁹ with
   set-up (2.80 on both); **56.70 → 26.35, −53.5 %** without. The PR's wall ∪ ball is −54.4 %. My
   build has debug assertions on, so only the ratio compares. `admit_fit` is 10.6 % after. **sure**
7. **What ran.** The body now puts the fast suites, reachable slow rows, clippy and gates on the head,
   and the 750-boolean sweep on `1565dd424f`, before the last merge of main. My comparison is on the
   head and covers that gap in part. The rest of the slow set and the demos did not run, as it says.
   **ε = 1e-12 is not admitted**: `1e-12` and `1.36e-12` run at **1e-9** with nothing printed, and
   1.37e-12 is honoured. `cargo nextest` stops on it (`scripts/admitted-eps.py`); `cargo test`, a bare
   binary and the demos do not. So any row run at 1e-12 outside nextest ran at 1e-9. The body claims
   none: its least is 1.37e-12. **sure**
8. **The roster entry is right.** `limbs_on` and `pair_limbs` admit by the calls they replace: the
   same lane, `Limbs::All` and `Limbs::Tube`, `pcurve` sides and extent. The gate passes. **sure**
9. **`a_disc_standing_on_another_unions_over_a_box_on_its_turn`:** the author is right. The debug build
   overflows at 2 MiB and passes at 2200 KiB and 8 MiB, on the head and on the merge base alike. **sure**

## Style

Questions exercised: Q1 to Q8. The first two matter most.

- **Q1, Q3. The edge's rule stands in two places, and the older rows test the one that no edge runs.**
  `edge_nurbs.rs`, `spline_edge_limbs` behind `plane_nurbs_limbs`, `curved_nurbs_limbs` and
  `nurbs_pair_limbs`, levers tube and angle by one extent. `LocusCertificate::of_spline_edge` levers
  them apart, and it is what an edge runs. The three public doors now have test callers only (nine
  files, 21 calls in `spline_pair_any_carrier.rs`). Drift there would show nowhere. **sure**
- **Q2. `of_spline_edge` repeats `read_or_derive`'s filter by hand** (`recorded.here().is_some()`), and
  a comment reconciles the two. It is otherwise near a twin of `of_edge`. **likely**
- **Q1. No second copy of the strip rule found.** Its nearest relatives in `trimmed.rs` are
  `image_cuts`' grid clearance, `Chord::sliver` and `cell_of`, and each answers another question.
  `knot_met`'s doc reads as if the slack decides at every knot; at an interior knot the middle always
  holds the knot itself, so it decides only past the chart's ends. **likely**
- **Q7. `SplinePair` is unpacked again and again**: `sides` and `limbs_on` end in `unreachable!`, and
  `spline_crossing` asks `Partner::of` twice more with an `unreachable!` each. A pair that held its
  `Partner` and its images would have no such arm. **likely**
- **Q7. `spline_edge_limbs` takes its sine out of the callback through a `Cell`**, while `Through`
  returns a sine that `spline_door` drops. **likely**
- **Q5. `a_loops_images_are_read_a_turn_back` builds a certificate by hand** with limbs of its own, so
  it holds the reading and not that a loop's proof is made so (see MINOR 2). **unsure**
- **Q8. Small**: `certified_error`'s doc in `cell_region.rs` and two row docs are left unwrapped after
  an edit; `work/sect/plan.md` is stale, as the author says. **sure**

One command of mine held a stray `pkill`; the permission check refused it, nothing ran, and I dropped it.
