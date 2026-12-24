---
id: a-weighted-rim-far-from-the-origin-is-refused-unsettled-at-the-least-tolerance
kind: issue
title: A sound rational rim a few hundred metres from the origin is refused unsettled at the least ε, where main imported it
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Measured on `exch/printed-on-built` (PR 10536), 2026-12-24. A prism on a
rational degree-5 wall about 2 m long, its rims printed with their controls
moved by at most a tenth of the file's 1e-12 m, at a run ε of 1.37e-12:

| The prism's distance from the origin along x | Answer |
|---|---|
| 0, 10 and 100 m | imports |
| 300 m | refused: certified within 1.15e-11 m, proved 0 m off |
| 900 m | refused: certified within 3.7e-12 m, proved 0 m off |

Main at `0ac14118f` imports all of them at 1e-12, and does not prove the
distance: it had no certificate for a printed spline on a built one, and read
the two ends and the middle alone (`description_gap`'s fallback). So main's
answer was not checked and not shown right, and what is lost is an import that
nobody knew to be sound; this prism is, by how it is made. The refusal is the one that says the distance is not settled
(`crates/step-import/src/build.rs`, `standing_on`), and takes 10 to 17 s.

What was not checked is which part stops the bound. The likely one is
rounding: `stand_off` (`crates/step-import/src/stand_off.rs`) encloses both
curves' points at the coordinates that the file prints, where an ulp at
300 m is 5.7e-14 m, so the enclosures of two evaluations of a rational
degree-5 curve take much of a band of 1.37e-12 m. If so, both carriers read
about one point of the edge, subtracted from their controls at the
certification scalar, would lose only what the file's own digits lost.

Done when those prisms import at the least ε, or the row says what bounds
them and that a file so far out cannot be read at it.

The files: `prisms_far.py weights 4 5 0.3 1e-12 1e-13 <metres>`, on
`exch/printed-on-built-review`, in
`crates/step-import/examples/exch_probe_files/second/`.
