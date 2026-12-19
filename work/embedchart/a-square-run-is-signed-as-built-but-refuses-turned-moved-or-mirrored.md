---
id: a-square-run-is-signed-as-built-but-refuses-turned-moved-or-mirrored
kind: issue
title: A torus run turning square at its vertex is signed square to both faces in every pose at both scalars, and the bar less the ring is parted by the torus carrier in every pose
status: closed
closed: 2026-12-14
pr: 9301
branch: embedchart/after-torus-carrier
opened: 2026-12-06
priority: P2
---


## Finding

Found by `embedchart/square-run-t` (2026-12-06), whose part 1 signs a
torus run that turns about square at its vertex by the graph over a
direction square to both faces' leaving directions (`graph_of`,
`square_to_both` in `crates/topo/src/injective.rs`). On the census the
fat bar moves 185/80 → 191/74, its six B5′ differences embedded. The
same shape built through the public doors
(`crates/sweep/tests/a_torus_wall_corner_against_its_cutting_plane.rs`,
`notched`: the fat ring `(1, 0.6)` less the corner bar of half-width
`0.3`, and the bar less the ring) in the program's five poses, at both
scalars (`the_fat_rings_wide_bar_differences_are_pinned_in_every_pose`):

| | as built | turned | 100 out | non-dyadic | mirrored |
|---|---|---|---|---|---|
| ring less bar, f64 | Embedded | Departure plane×torus | Departure | Embedded | Departure |
| ring less bar, Interval | Embedded | Departure | Departure | Embedded | Departure |
| bar less ring, both | Departure | Departure | Departure | Departure | Departure |

The census's spelling of the bar less the ring (`germ_plane_torus_spiric`'s
fat torus, `P ∖ T`) refuses too, before and after square to both; the
fat bar's six moved asks are `T ∖ P` on three spellings, each asked
twice.

## Where the stops go (review B of PR 8450, correlated, not causally traced)

Review B probed the corner-extreme stop's decisions (`REVB_CE`, on
`embedchart/square-run-t-review-B` @ ae614c1c5) on the ring less the
bar at f64, against the as-built pose. Two sites:

- **Turned and mirrored**: 360 stops each are withdrawn at
  `corner_extreme`'s exact-zero `along` test on a plane: the other
  edge's direction component on the column's reference reads `≈ ±4e-16`,
  not an exact zero, so (a) fails.
- **A hundred units out**: 449 stops are withdrawn at `short_of`: the
  other edge's end reads `1.1e-14` past `vc` toward the strip
  (`reading.hi 0.30000000000001137 > vc.hi 0.3`). That is the strip-side
  miss at a hundred times the scale, which the design keeps refused
  (two readings of one vertex, one only through the vertex concession).

These withdrawn stops correlate with the refusals; that they cause them
is not traced. **Trace first**: follow each refusing pose's pair to its
exit (the census door and the departure trace) before deciding. The
bar less the ring, refusing even as built, is untraced; the sharp-notch
row `a-sharp-notch-at-a-runs-vertex-needs-a-two-piece-presentation`
holds the census's twelve left at `graph_run`.

## Traced and fixed for turned and mirrored (2026-12-06, `embedchart/square-run-poses`)

Two exits stacked on the ring less the bar, both an exact zero as built
that is a rounding turned or mirrored:

1. `corner_extreme` on a bar plane: the corner's line `O` reads its
   direction's component on the column's reference as an enclosure of
   zero (`≈ ±4e-16`), its ends within the vertex's reading, the corner
   convex. Only the exact-zero test failed. The line is now placed by
   its ends within the reading and the strip on its non-face side
   (its normal toward the face leaving the strip), the along case's
   own argument with the side read from the corner.
2. Then the graph over `square_to_both` at the plane F15 × torus pair:
   the plane's rate under it is `−0.50`, but `Psi::gradient_norm` read
   `|m − t·γ′|` per component, the slope hull in every component once
   `t` is generic, and its lower bound read `0`. It now names the slope
   once, `√(|m|² − a²/c + c(γ′ − a/c)²)`.

Turned and mirrored now embed at both scalars. A hundred units out stays
refused at `corner_extreme`'s `short_of`: `O`'s vertex end, read on its
carrier, is `[0.29999999999998295, 0.30000000000001137]` against `vc`
`[0.29999999999999977, 0.30000000000000027]`; bridging that alone embeds
it, and it needs the vertex concession, which the design keeps refused.
**Left on this row**: the bar less the ring, refusing in every pose,
untraced.

## Landed (2026-12-06, PR 8575); residue parked

PR 8575 had a dual Opus review and merged at 7d37af602. The ring less the bar now holds turned and mirrored, at f64 and at Interval, through two changes:
- `places_line` places a line within the vertex's reading by its face side;
- `gradient_norm`'s graph arm names the slope once, clamped at 0 and met with the per-component reading.

The hundred-out pose stays refused by design: the strip-side miss.

Residue: the bar less the ring refuses in every pose, untraced. Under designer A's torus-carrier probe (`PROBE_TORUS`, embedchart/design-interval-reflex-A), "the bar less the ring as built at f64" reads Embedded (logged on work/embed/log.md 18:27Z). So this row is parked on EMBED's torus-carrier row: re-measure the bar's poses when it lands, then trace what is left or close the row.

## Evidence from `embed/torus-carrier` (2026-12-06)

On that branch's head (main `9adeb96810` merged), with `implicit_of`'s
torus arm, `a_torus_wall_corner_against_its_cutting_plane::the_fat_rings_wide_bar_differences_are_pinned_in_every_pose`
reads the bar less the ring `Embedded` in all five poses at both
scalars, at the default ε and at 1e-6, each pair parted by the carrier
arm with the torus's carrier as the separator (no second-order read);
the ring less the bar reads as PR 8575 pinned it (the hundred-out pose
refused). The branch re-pins the row so. At 1e-12 the row stops before
any verdict, in `moved` (`CycleSideUndecided` on the moved body), on
main as on the branch.

## 2026-12-13: the torus carrier landed (PR 8652), from EMBED

PR 8652 embeds this row's residue, the bar less the ring, in all 5 poses at both scalars (the pairs the torus carrier parts there meet at a vertex alone). Re-read whether anything of the finding is left.

## Closed (2026-12-14, lane `embedchart/after-torus-carrier`)

Nothing of the finding is left. Measured on main `98ddaa2650`
(probes on `embedchart/after-torus-carrier-measure` @ `50d3ee6595`,
dev opt-level 1).

- `the_fat_rings_wide_bar_differences_are_pinned_in_every_pose`
  (`crates/sweep/tests/a_torus_wall_corner_against_its_cutting_plane.rs:308`)
  asserts `Embedded` for both differences in all five poses at both
  scalars, and it is green at the default ε, 1e-6 and 1e-12. That
  includes the ring less the bar a hundred units out, which this
  title kept refused by design: it is now read by the torus's notch
  (`present_notch`, `crates/topo/src/injective.rs:13570`). The 1e-12
  stop in `moved` noted on 2026-12-06 is gone too.
- **The bar less the ring needs the carrier, and only the carrier.**
  With `implicit_of`'s torus arm off (`TMP_NOTORUS`), all 10 of its
  bodies refuse `Uncertified { Departure }` on plane `3v1` and torus
  `6v3` at vertex `10v1`. With the arm on, all 10 embed. That is the
  reading the ruling designed, at a vertex alone. The ring less the bar
  embeds in all 10 either way.
- The square-run signing (`square_to_both`, the graph's gradient norm,
  `places_line`) holds as PR 8575 landed it, with no refusal left to
  trace.
