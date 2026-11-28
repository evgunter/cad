M16b addendum (probe lane): your two later notes (queued 18:50 and 18:54) reached me only after M16b was sent, so they are folded in now as section 7 of `probe/M16b-REPORT.md` (150 lines, `boxfinish/probe-side-reading` head f1b11bc369; tables `probe/m16b/*holdback*`; probe code also on `boxfinish/probe-switch-off`). One more observe pass of the tour's first drive was run for them (211/301/1,023 again). Measured unless marked.

(a) INVALID MARGINS (`decide_sign`'s `domain_violation` arm; never reach the tier; NOT among the 37,218): 35,042 more undecided asks in the drive — curve_carrier_clear 13,392; curve_pair_span_end_chord 8,928; side_at_infinity_winding 8,258; curve_carrier_gap 4,464. None in the fixtures, slab or verb-built body. So the drive's undecided asks are about half invalid margins that no form reading is ever asked about.

(b) HULL INDETERMINATE: confirmed as the designer reads it (`combine`'s `Hull` arm = `Poly::indet(indet_hull(kid0, kid1))`, no atom record) — but it is 3,596 of the 15,200. The other 11,578 are frozen ring nodes (`form_in`'s `frozen` closure, `Poly::indet(id.bits())`: Powi 6,648, Mul 2,500, Add 2,430). To enter either, the probe walks the margin's node graph (`Session::node_of`), recomputes each hull's indeterminate from its children's ids to map it back to its node, and builds the children's plain forms (`plain_form`, session held mutably) before the walk; nothing in the form itself leads from the indeterminate to the children.

(c) HOLD-BACK. P = the margin's graph enclosed op by op in `Interval` at the leaf's midpoint (same atoms, outward-rounded), read at the same band. "Terminal" = F∩V wholly within P's width of the band edge it was read against.
 population | reading decides | P agrees | P straddles/differs | terminal | P declines
 fixtures (topo rows) | 319 | 295 | 24 | 24, in 8 rows | 0
 slab + verb-built | 81 | 81 | 0 | 0 | 0
 tour first drive | 1,964 | 1,634 | 0 | 0, in 0 leaves | 330 (a hull or free value in the graph)
 The 24 are exactly `pm_census_ef_residual_side` (reading [6.58e-19] Positive; P [−3.6e-16, 4.7e-16]; least band): the hold-back catches all of M16's differing asks and nothing else. Tour by predicate (agrees / declines): azimuth_near_cut_side 592 / 320; curve_face_pose_disc 456 / 0; period_near_mark 296 / 10; curve_carrier_clear 248 / 0; side_at_infinity_winding 42 / 0. On a sample of ladder-Zero asks (1,890 tour, 33 + 112 others) P agrees wherever it evaluates (100 `ssi_hull_sup` decline).
 `assert_bound`'s 812: `editor_core::measure`'s measured-versus-bound comparand of a document assertion (`decide_flagged(ASSERT_BOUND, …)`), i.e. a decision (the assertion's verdict) on a measured value against a stated bound, not a build predicate; in 67 of 241 sampled the members really cross the band.

(d) VALUE ENCLOSURE ⊇ MEMBER f64: sampled on asks the VALUE signs (20 per predicate per thread: 4,767 in the tour, 302 fixtures, 529 slab/verb; 212 not evaluable) × 5 members, plus 5,032 unsigned asks with members: NO member's f64 margin lies outside the leaf's value enclosure. (Members are the expression graph evaluated at f64, same ops and order as minted; a closed spelling chosen at `Sym<Interval>` is whatever the graph holds.)

(e) DOCUMENT REPLAY at f64 members of ten newly decided leaves: skipped — there is no newly decided leaf (the switched-on drives changed no leaf).

Standing by.
