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
- `ONE_FOOT_MUTANT`'s `gap-along-zero` hook (`topo::replace_face`'s re-anchor) has no row that reds under it. A re-anchored vertex lies on its carrier, so its foot's slope is about 1 and it poses shallow only where the carrier's lever passes `R`, the run's rounding reach (`Tol::rounding_reach`, about `5·10⁶` m at ε = 10⁻⁹ and K = 10, never below the session box). Its reach is decisive against ε only on such a carrier, which no re-anchor row builds yet. Every other hook is pinned in the box: `window-without-reach`, `within-span-without-along` (both ends) and `foot-along-without-reach` by pair_section's shallow foot on the unit circle (a point a millimetre from its centre), `on-without-reach` by on_carrier's past-box row.

Done in PR 9203's fix pass: `within_span` reads the reach at the start (a site within it of the start straddles), and `polished` carries a dual's `FlatSlope` with a diagnostic to `foot_along`'s caller (`SiteRefusal::Escalated`); one decided flat is a site at the carrier's centre of curvature, which the bend refuses.
