---
id: main-red-the-window-oracles-pinned-red-reads-radius-as-a-size
kind: issue
title: Main red (slow set): geom-brep's window-oracle pinned_red row expects 'radius: 457.44658154992277' and the tree prints 'radius: Size(457.44658154992277)'
status: closed
opened: 2026-12-05
priority: P2
closed: 2026-12-11
---


Filed by ONEROUND's system-libm lane on 2026-12-05, from PR 8258's
review (its n7), reproduced by the lane.

`geom-brep`
`curve_pair::pose::window::oracle::a_window_reading_the_dense_distance_contradicts_is_pinned_red`
(slow set, default ε, its own pinned seed) fails on `d196c12ea`, on
PR 8258's frozen head `7004d9a6d` and on that branch merged with main
at `c2a357558`, with the same text. The pinned stop text
(`crates/geom-brep/src/curve_pair/pose/window/oracle.rs`, the
`radius: 457.44658154992277 }) b ...` line) expects

    radius: 457.44658154992277

where the contradicted reading now prints the circle's radius through
its `Debug` as

    radius: Size(457.44658154992277)

The number is the same: the drawn input and the contradiction are
unchanged, only the rendering of a circle's radius moved (a `Size`
newtype's `Debug`). The pin is open on CPAIR's
`a-window-reading-at-f64-is-contradicted-by-the-dense-distance-since-7131s-squaring`;
what is owed here is the pin's text re-cut to the tree's rendering, by
whoever owns the row's text, and a note of which merge changed the
rendering.

2026-12-11 (PR 8997): closed. The pin's text is re-cut to the tree's
rendering, `radius: Size(457.44658154992277)`; the number is unchanged.
The rendering moved with `Size`'s introduction, `8e924be737`, merged to
main in PR 7822 (`febdf28c1d`). The pin itself stays open on CPAIR's
`a-window-reading-at-f64-is-contradicted-by-the-dense-distance-since-7131s-squaring`.
