---
id: readers-of-a-foots-place-along-do-not-take-its-reach
kind: issue
title: Readers of a stored foot's place along the carrier do not take its reach
status: open
opened: 2026-12-13
priority: P3
---


Owed by PR 9203 (`one-foot-on-a-carrier`). A stored foot carries its reach along the carrier (`geom::OnCarrier::On { reach }`, `geom_brep::SplineFootAt::Admitted { along }`), and these readers of its place along do not take it, keeping their present behaviour (the reach is a few float steps at the carrier's speed on a steep foot):
- `geom_brep::curve_pair::Span::read` and `place` (`crates/geom-brep/src/curve_pair/span.rs`), which read `On`'s `t` against the span's ends;
- `pair_section::past_its_end` (`crates/geom-brep/src/pair_section.rs`);
- `topo::replace_face`'s stored ends' readers: `re_ask_on_pair`, `must_carry_over_edge`, `set_edge_curve`, `split.rs` `tangent_piece`, and `boolean/join.rs`'s `bool_join_foot_heading` / `_ahead` / `_travel`;
- `sector_face.rs` `spline_normal` and `pcurves/tier3.rs` `decide_at`, which read a re-anchored end;
- `Foot::seed` consumers (`curve_pair/pose.rs` `foot`, `curve_pair/walk.rs` `polished_feet`, `solid_contain/curved_edges.rs`, `boolean/edge_join.rs`), and `Foot::least`.
A shallow foot (the pose's band bracket, about 2K zeros long) makes the reach matter; each reader then decides for every candidate within it, or refuses naming it.
- `pair_section::within_span`'s start side: it reads the reach at the stop end only, a candidate below the start standing a turn on; the start read in its own right is owed.
- `pair_section::polished`: a refusal of the one foot (a dual's `FlatSlope` among them) keeps the witness and is not carried to a reader.
- `ONE_FOOT_MUTANT`'s `gap-along-zero` hook has no row that reds under it yet: it needs a re-anchor's corner whose foot is shallow in the box, its reach decisive against ε. (`window-without-reach` and `within-span-without-along` are pinned by pair_section's in-box shallow-foot rows on the unit circle; `foot-along-without-reach` by a line past the box, which leans on the box standing for `R`.)

