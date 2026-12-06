ETA 0 (done, PR open; not merged). pose-rate: PR #8458, head 517cfd25d9, branch boxfinish/pose-rate.

FORM: route takes the rate as (rise, run) and reads the parallel margin as run·offset − rise·(L/2 + 2e), with no division. line_line passes (s, c); line_conic passes (|d̂·n̂|, 1).
- For c > 0 it is c × main's margin − s·e, so Positive here ⇒ Positive on main.
- At c = 0 it is −s·(L/2+2e): finite, and decided Negative.
- The pad is 2e because ×c alone puts a square corner's meeting at −s·e, on the escalation edge, and turned corners (s = 1±ulp) straddle it.
- The in-band angle band at offset 0 moves from 6°–45° (line-line; line-conic was on the edge at 90°) to 3°–30° for both.
- Per scalar: f64 is finite metres; Interval and Sym are a sum of products with no ⊥; the duals follow the product rule.
- k-lint row: square corners now record −2Kε (definite), not ±∞/Invalid, and the "exactly Kε" edge moves to 30°. The row's own question stays open.

ROWS (crates/geom-brep/src/curve_pair/parallel_margin_rows.rs). Each was red under the named mutants when I ran them locally:
- square_edges_meeting_at_a_point_route_alike_with_nothing_escalated: 3 corners (on the axes; dot exactly 0 off the axes; dot ±ulp), at f64, Interval and Sym<Interval>, with an empty escalation log. Red under main's form, pad e, and rise/run swapped.
- f64_decides_no_square_corner_through_an_infinity (margin watch on ±∞). Red under main's form.
- a_line_square_to_a_conics_plane_reads_its_parallel_margin_alike (the line_conic caller). Red under main's form and pad e.
- near_parallel_and_far_skew_pairs_stay_parallel (1 µm with tilt 1e-7; 45° skew 1 m apart; all lanes). Red under rise dropped, and rise/run swapped.

M30 RECOUNT: the instrument at d4ea6ad47 with my code change applied, so the population is identical (3,572 keys in common).
- Sym escalating builds: 233 → 122.
- curve_pair_pose_parallel first escalated: 126 → 1.
- All 111 of the 126 with a clean f64 log are now clean. (M30's "80" uses its own split.)
- The other 15 already escalated at f64; they now first-escalate on clear_by 7, pose_clear 5, germ_side 2, parallel 1.
- The one left is the a_rod_and_its_elbow…_refuse_typed refusal row, unchanged from main; its margins are not a zero dot.
- f64: 90 escalating before and after, and 0 node standings moved. 5 union_fold builds lost their f64 parallel escalations.
- No sign change is visible anywhere. The probe has no verdict vectors; no suite pin or log pin moved.

HIT LIST (in the PR body): 2 fixed (line_line's rate; line_conic's same edge). Guarded and disposed: ~25 margin-feeding quotients, by a prior decision, a type or a positivity proof. Gaps named: normalize(), lever doors, cross-crate divisors.
- Two unguarded, not mine: line_cone_read's graze bound /|q(vertex)| (zero through the apex: f64 decides through +inf, Interval reads Invalid), filed as work/splice/a-lines-cone-graze-divides-by-the-vertexs-distance-which-reads-zero-through-the-apex.md. The cone floor's zero as a divisor for ellipses: evidence added to germ's an-oblique-cone-section-reads-a-zero-floor.

PINS MOVED: none; nothing re-cut.

RAN:
- CI run 47610309912: lint green; kernel fast set 10,844/10,844 (geom-brep, topo); 1e-6 and 1e-12 rows 2,562 each; app (editor-core) 5,081/5,081.
- Slow selection 20/21. The one red is curve_pair::pose::window::oracle::a_window_reading_the_dense_distance_contradicts_is_pinned_red, already red on main (work/green/main-red-the-window-oracles-pinned-red-reads-radius-as-a-size.md: Size's Debug format). It is not my diff, but it holds `gate ok` red.
- Locally: the rows at the three ε rows, the mutants, fmt, clippy on geom-brep, run-gates, the M30 recount.
- Not run: geom-brep's slow set at every ε, and the tour's M30 pass.

FILED: the splice row above, and evidence on germ's row.

Not merged: gate ok is red on that main-red row only. Your call whether to merge over it or wait for green's fix.
