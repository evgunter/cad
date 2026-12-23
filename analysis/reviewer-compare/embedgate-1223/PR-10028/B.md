Review report, PR 10028

**Verdict: APPROVE-WITH-FIXES.** I found no wrong certificate, and no reading that was made before and is now made differently. The fixes are one missing test leg and stale docs. Head 4df73ac1564.

## Claims

1. **Beside a shared arc: holds.**
   - Random falsifier, 5 seeds: curvatures of either sign and nearly equal, right and wrong ties, either sense and either end, spans to 6.1 rad, any ray. 805 presentations; in 411 the other arc was longer than 3.2 rad.
   - It sampled the other arc inside the cell. The deepest point on the wrong side was 0.96ε; none was past ε.
   - A tie of another edge, another vertex or another end reads nothing.
2. **At a vertex alone: holds, given tier 3's tie.**
   - 259 quadrants held both arcs. With a true tie the complement was never read.
   - 604 certified pairs of a horn and a random coplanar sector: no sector held the horn's ray. See N1.
   - The cylinder was checked by its row and by reading only.
3. **Dip: rightly conceded.**
   - The rule is DESIGN `[topology.tiers]`, "At order two the conceded distance is the depth", with "two edges at a vertex" among its cases.
   - At curvatures −1 and 1, from either arc, 0.999ε is read and 1.001ε refused. At 1.9 it turns between 0.99ε and 0.999ε. Everything I tried from 1.001ε to 3ε is refused.
4. **Slide: holds.** It turns between 0.9ε and 1.2ε at a horn and at a corner at an angle. Topo's lib fast set shows nothing withheld. See M1 and N2.
5. **Refusal to pass only: holds, by inspection.** `leaves_curve`'s new arm fires only where the piece went unsigned at order one, and `horn_axes` only where `curves_corner_in` returned `None`. Some refusals change from `Structural` to `Local`.
6. **Mutants: every row of the body's table went red on this head**, the slide's included, under my own 11 mutants for it. Two further slide mutants survive (M1).
7. **What it frees: confirmed, but for one run.**
   - Seven of the eight pass at 1e-9, 1e-6 and 1e-12. The eighth, the seam, passes at 1e-6 and fails at 1e-9. Its 1e-12 run had not finished.
   - With the horn code off at 1e-9, six of the seven fail, and so does the new `Interval` row. `a_trim_across…` had not finished there.
8. **Text:** see M2, M3, N3 and N4.

**Topo.** Lib fast set: 4,634 of 4,636 at 1e-6 and 1e-12, as the body says. At 1e-9 I ran it with `topo::all` and got the same two lib reds. I stopped that run with 571 `all` tests not run and 3 interrupted; its 10 real failures are all in `reds.tsv`.

## Findings

**M1, MINOR, sure, demonstrated.** `injective.rs:17546-17547`. The slide check covers both legs and corners at an angle, and no row pins either. Reading only the first leg, or skipping corners at an angle, leaves all 830 fast `injective` tests green. `a_horns_tip_is_conceded…` (76039) moves both arcs together and tries horns only. My angled-corner probe (certified at 0 and 0.9ε, refused at 1.2ε, 5ε and 100ε) would do as a leg.

**M2, MINOR, sure, inspection.** Docs left false or short by the change:
- `17310-17313`, `curves_corner`: says two curves leaning by no decided amount give `None`, "held by no quadrant at any depth". The function now returns horns.
- `220`, the module's list of concessions: "the depth" is given at a straight-angle corner only. It is now conceded at a plane's horn too. The slide is not in the list, though `17490` states it.
- `14636-14643`, `present_corner` step 1: order two at a straight angle, or a line's horn by its tie. A horn of two arcs is neither.
- `18044`, `quadrant`: "Two legs at an angle". A horn's legs are not.

**M3, MINOR, sure, demonstrated.** `tier3_tests.rs:2189`, `a_horn_whose_arcs_cross_again_beside_its_vertex_refuses`, does not test this PR. It stays green with the horn code off, and with the tie, the rate or the bend dropped. Its lean of 1e-2 is a decided angle, so I expect tier 3 keeps no tie there (not traced). The closed row `a-horn-of-two-arcs-on-a-plane…` lists it under what stops a wrong certificate. Say there that it is a body-level control.

**N1, NOTE, sure, demonstrated.** `horn_axes` (17617) takes horn or complement from the tie alone. Given a tie of the wrong sign, it presented the complement as the horn (13 random cases). `horn_beside`'s reading decides the bend as well and refuses. Tier 3 should never keep such a tie, but the doc should state the dependence.

**N2, NOTE, unsure, inspection.** On a cylinder the slide is read from the chart curve. An end pin and a pcurve residual, each within ε, could add along the surface past ε and refuse a finished corner. I found no body.

**N3, NOTE, sure.** The PR also files `a-thin-strips-far-edge-is-read-by-axis-aligned-boxes…` (P1), which the body never mentions and which is not about horns.

**N4, NOTE, sure.** `a-horns-tip…` says 12 plane pairs for `a_trace_between_two_edges_…`; the body says three. The body explains the different base, the row does not.

**N5, NOTE, sure.** `a_plane_horn_whose_arcs_cross_again…` (75015) tries 0.1ε and then 3ε, so a turn anywhere between passes it. `order_two`'s own row pins 0.5ε and 2ε.

## Ratings

- **Idiom and structure: 4.** Both readings reuse `bends_onto_face` and `present_quadrant`; the tie's side is spelled three times.
- **Test quality: 4.** Every row in the table goes red; M1 and M3 are the gaps.
- **Honesty of docs and comments: 4.** The numbers I re-ran match and limits are disclosed; M2 is stale prose.

## Style

Exercised: Q1, Q2, Q3, Q4, Q6, Q7, Q8 (in part).

- **Q1, sure, matters most.** "The tie's parting puts the second edge past the first toward the face" is written out in `horn_beside` (16022), `horn_axes` (17617) and the `horn` closure of `present_vertex_corner` (17276). Each builds its own across-vector and sign. `horn_graph` and `lens_leaves` are where I would look next.
- **Q1, sure.** The traversal-to-face-side sign (`ue.plus == (end == Start)`, then `to_interior`) is in both `present_curves_corner` and `horn_axes`.
- **Q7, sure.** `present_curves_corner` calls `horn_axes` (17551) before it knows whether the corner is at an angle, and drops the result if it is. For a horn, `curves_corner_in` has already called it and thrown the axes away.
- **Q7, likely.** The two arms ending `present_curves_corner` differ only in `axes`.
- **Q2, likely.** `leaves_curve`'s doc is now far longer than its code, and its horn section repeats `graph_read`'s step 1.
- **Q3, sure.** `horn_of_two_arcs` and `arc_horn_off` build nearly the same fixture.

## Not checked

`sweep` beyond the line-contact module; the `rim_star_nodes` table; the census on/off comparison; `near_tangent_pierce_poses`; topo's slow set; clippy and `scripts/gates`; PR 10100's check against this one. The random probes were on planes only, and tested presentations and coplanar pairs, not whole bodies.
