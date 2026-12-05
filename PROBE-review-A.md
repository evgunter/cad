# grid-on-line review A probes (never merge)

Env-switched mutants over the frozen head 168f23db944 (`MUT=a,b`):
`nok` (cut_at halves), `now` (finish keeps slack), `oldturn`
(within_turn's whole-turn branch back to full_turn), `seam` (seam
halves counted), `onereflex` (one edge's reflex reading only),
`nomargin` (corner_cut's inside without few_ulps).

Rows: a_reflex_corner_on_a_cells_side::* (7) and
self_intersection_proves_injectivity::a_wedge_through_a_collar_holds_beside_the_seam_in_every_pose.

- head: the 7 pass; the wedge row FAILS (turned pose at Interval is Embedded, pinned refusing).
- nok,now / nok / now / seam / onereflex / nomargin: wedge row FAILS.
- oldturn: wedge row PASSES (bar f64, bar Interval, vertex Interval red).
- onereflex, nomargin: no row red.
