# Face-box provenance (designer A, MEASUREMENT ONLY branch)

Tree: main 0435536df + PR 8348 head 44ef7393a.

- **Where the box is built.** `crates/topo/src/clearance.rs` `window_of`
  (fn at ~3868); plane arm ~3913: `along` -> `offset` ->
  `cover.range_along(dir)` over `boundary_of`'s cover (clearance.rs
  ~4327: every edge's carrier cover over its span, `cover::arc_cover`,
  hulled with the lifted vertex points), outward-rounded, over |dir|^2.
  Torus / cylinder / spindle: `crate::cover::bounded_chart_window`
  (cover.rs ~1619), the stored chart images' rectangle widened by
  certificate slack. Cells are halvings of that window; `piece_of`
  (clearance.rs ~2943) hands injective only `c.u`, `c.v`.
- **Is its bound the hull of the boundary readings?** No. It is the
  hull of enclosures of the edges' carriers (covers) and vertex
  points: a superset, and a different enclosure of `V` from the one
  `graph_read` compares against (`p.chart.on(axis, at(th.t))`, the
  chart curve at `V`'s parameter) or `present_wall`'s
  (`chart.at(at(th.t))`). Equality is not by construction; the gaps
  measured are 7e-16 (tie bar) and < 1e-14 (fat bar, about 10.2k
  corner reads), against >= 1e-5 for cells really past `V`.
- **Provenance.** Not today: `Piece` carries no window, so injective
  cannot tell a window side from a split. It can be made exact: halving
  keeps the window's ends bitwise, so a per-side flag on `Piece`
  (or the window itself) says which column ends are the face's own box.
- **What provenance alone proves.** The window holds the face, so the
  face in `R` past `V`'s reading lies within the gap between `V`'s
  reading and the window's bound. Provenance does not bound that gap:
  a box side set by another vertex or an arc's bulge is far from `V`.
  The sound form needs both: (1) the column end is the window's own
  bound, by provenance; (2) that bound is within the touch
  (`few_ulps`) of `V`'s reading. Then the curve continued past `V`
  in `R` covers only a sliver of the touch's width, the face points
  dropped are within `few_ulps` of a line the face's extent is placed
  on — the touch's concession (module docs), so the count stays seven.
  (2) is a tolerance, the touch's existing one, not a new one. A
  tolerance-free form would need the window and the reading to be one
  enclosure of `V`, which they are not.
- **Unchecked:** whether every fat-bar gap is within `few_ulps` (my
  TMP_UB used 1e-14 relative, ~45 ulps at 1). Re-run with
  `few_ulps` and the provenance flag before ruling.
