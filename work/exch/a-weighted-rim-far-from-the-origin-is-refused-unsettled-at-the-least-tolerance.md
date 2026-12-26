---
id: a-weighted-rim-far-from-the-origin-is-refused-unsettled-at-the-least-tolerance
kind: issue
title: A sound spline rim a few hundred metres from the origin, on other knots than its wall's, is refused unsettled at the least ε, where main imported it
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Measured on `exch/printed-on-built` (PR 10536), 2026-12-24. Prisms on a
spline wall about 2 m long, polynomial and rational (weights from 0.3 to 3),
their rims printed with their controls moved by at most a tenth of the file's
1e-12 m along each axis, at a run ε of 1.37e-12.

A rim printed on its wall's own knots and weights imports at every distance
tried, up to 900 m: the two are read by their controls
(`on_built::same_basis_gap`). The same rims with their knots stated three
times as far apart, which is the same curve:

| Wall | 100 m along x | 300 m | 900 m |
|---|---|---|---|
| cubic | imports | refused, 2.3e-12 m | refused, 6.7e-12 m |
| rational cubic | imports | refused, 2.7e-12 m | refused, 8.1e-12 m |
| degree 5 | imports | refused, 4.0e-12 m | refused, 1.2e-11 m |
| rational degree 5 | refused, 1.6e-12 m | refused, 4.4e-12 m | refused, 1.3e-11 m |

The length is what the certificate brings the bound down to, and 0 m is
proved. Each refusal takes 3 to 45 s in an optimised build.

Main at `0ac14118f` imports all of them at 1e-12, and does not prove the
distance: it had no certificate for a printed spline on a built one, and read
the two ends and the middle alone (`description_gap`'s fallback). So main's
answer was not checked and not shown right, and what is lost is an import that
nobody knew to be sound; this prism is, by how it is made. The refusal is the one that says the distance is not settled
(`crates/step-import/src/build.rs`, `standing_on`), and takes 10 to 17 s.

Rounding is what stops the bound. The review ran a closed wall at 1000 m with
twenty times the work allowed and it refused still, and at 300 and 900 m the
cubic wall's pieces divide no further. Where the refusal names the cap on
pieces instead, more of them were not tried. `stand_off`
(`crates/step-import/src/stand_off.rs`) encloses both curves' points at the
coordinates that the file prints, where an ulp at 300 m is 5.7e-14 m, so the
enclosures of two evaluations of a rational degree-5 curve take much of a
band of 1.37e-12 m. If both carriers were read about one point of the edge,
subtracted from their controls at the certification scalar, they would lose
only what the file's own digits lost.

Done when those prisms import at the least ε, or the row says what bounds
them and that a file so far out cannot be read at it.

The files: `prisms_far.py <wave or weights> 4 <degree> 0.3 1e-12 1e-13 <metres>`,
each knot of its two `B_SPLINE_CURVE_WITH_KNOTS` then multiplied by 3, on
`exch/printed-on-built-review`, in
`crates/step-import/examples/exch_probe_files/second/`.

## Read 2026-12-26 (nothing run)

Why the rims with knots three times as far apart miss the control-by-control reading:
`on_built::same_basis` compares the two knot vectors and the weights bit for
bit, and `same_basis_gap` answers `None` where they differ. A knot vector that is
the other's under `t → a·t + b` has the same basis functions, and
`same_basis_gap`'s bound would hold with the trim mapped, where the map is exact
or its rounding is bounded. That would reach the table's rims without a finer
`stand_off`, but not a rim on truly other knots (a knot inserted), which is
still the case that needs the two carriers read about a near point.
