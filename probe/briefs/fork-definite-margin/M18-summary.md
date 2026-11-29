M18 summary (probe lane). Report `probe/M18-REPORT.md` (111 lines) + `probe/m18/` on `boxfinish/probe-side-reading`, head 03fee65402; runs on `boxfinish/probe-switch-off` with today's main merged (PR 7712 in), head 322cd5eb6e. No reading tried: one observe pass and one clean timing pass of the tour's first drive (211/301/511 both). Members are now 8 box corners + 5 diagonal points per ask. Measured unless marked. (Your note of 20:41 did arrive late; it was answered as an M17 addendum and is redone here with corners and one step back.)

1. THE SPLITS TABLE (511 splits). Every split's parent names the SAME deciding node and its last undecided margin is `assert_bound` (a document assertion's measured-versus-bound comparand).
 kind of the parent's margin | both children certified | one certified | both split or refused
 (a) crosses: corner members hold both definite signs | 0 | 145 | 300
 (a′) reaches the band from one side (a corner member at 2e-19, the rest one sign) | 0 | 66 | 0
 (b) straddles, every member agreeing | 0 | 0 | 0
 (c) INVALID | 0 | 0 | 0
 (d) declined for another reason | 0 | 0 | 0
 No split has two certified children, and no split's margin fails to cross: there is NO split a better reading or a better value would have saved. In all 511 the assertion's boundary passes through the parent's box.
 512 is a WORK CAP, not the depth budget: the tour's driver sets `max_leaves: 512` (`demos/tour/src/tolerance.rs`; per-axis depth default 24). Terminal depths differ: certified at 1 (1), 4 (3), 5 (2), 6 (2), 7 (9), 8 (6), 9 (9), 10 (22), 11 (25), 12 (84), 13 (48); refused at 12 (87) and 13 (214). So boxes certify above the bottom level; the 301 refusals are boxes the cap stopped on the assertion's boundary.

2. THE INVALID MARGINS (35,054 asks this pass). Operation, operand over the box, and at 13 members:
 curve_carrier_clear 13,392, curve_pair_span_end_chord 8,928, curve_carrier_gap 4,464: ONE shared quotient; denominator [−5.4e-5, 3.4e-4] over the box; 1.874e-4 … 1.920e-4 at every member.
 side_at_infinity_winding 8,270: `atan2`; y [−3.1e-12, 1.2e-13], x [−1.9e-12, 1.3e-12]; members y −7.6e-13 … −8.3e-13, x −4.5e-14 … −4.9e-14.
 No member, corners included, reaches the violation: it is the enclosure's width only.
 One step back: the shared denominator is `sqrt(…) − (a sum)`: the root is [5.6e-5, 2.4e-4] over the box, and the sum is [−9.5e-5, 1.1e-4] over the box but −1.4e-20 … 6.8e-21 at every member — a value that is zero at every member, read on the value channel as wide as the box, subtracted from a stored root. Inferred from shape and sizes, not re-traced: this is M12's `geom_brep::quartic::quadratic_roots` dividing by `√disc − b` with the wall quadratic's `b ≡ 0`. The winding's `atan2` takes `0 − (a difference)` for both arguments, each difference about 1e-12 wide over the box and 4.5e-14 … 8.3e-13 at members: a vector ~1e-12 long at every member, three decades inside the band (site: `solid_contain`'s loop turn; the stored values behind the differences not traced). They sit in two document nodes, in 977 of 1,023 leaves (199 of the 211 certified); none is a deciding margin of any split or refusal.

3. THE HULL AT THE CENTRE. For `period_near_mark` and `curve_pair_span_end_side` the hull nearest the margin's root joins two values (node ops `Sub` and `Add`): −1.5707963… and 4.7123889…, the same angle and that angle plus one period, each a point at every member and over the whole box; deeper, the pair is [−26.7, 23.6] and [−20.4, 29.8], again one period apart (members not evaluable, hulls under hulls). The shape is `Period::run_from` (`geom-core/src/period.rs`): at a tie of `period_run_behind` it returns `ahead.enclosure_hull(behind)`, `ahead = n − from`, `behind = n + period − from`. So the hull joins the two candidates of a selection's tie; they differ at EVERY member by exactly one period, and which is right at a member is the sign of `n − from` there. Not traced: why the lane's `period_run_behind` margin ties where the probe's own pass reads `n − from` as a point.

4. LEAF TIME, PR 7712 merged, clean pass: the first drive 392 s (wall 107 s): leaves that go on to split 215 s (55 %, 421 ms each), end certified 80 s (20 %, 380 ms), end refused 97 s (25 %, 321 ms). Before PR 7712 the same drive was 1,452–1,546 s of leaf time (wall 394–404 s): about 3.8 times less now, same verdicts.

Starting M19, cheapest decisive case first (the verb-built tilted body as a document, driven over ±0.05 on its lift, form reading off and on); I will send that result ahead of the rest.
