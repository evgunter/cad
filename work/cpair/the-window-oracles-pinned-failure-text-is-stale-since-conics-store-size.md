---
id: the-window-oracles-pinned-failure-text-is-stale-since-conics-store-size
kind: issue
title: The window oracle's pinned failure text is stale: a circle's radius prints as Size(..), so the slow pin is red
status: open
opened: 2026-12-03
---


`curve_pair::pose::window::oracle::a_window_reading_the_dense_distance_contradicts_is_pinned_red`
(`crates/geom-brep/src/curve_pair/pose/window/oracle.rs:327`, a slow row
`.config/nextest.toml` keeps out of the gate) pins the whole failure
text of the contradicted seed. The pin at `oracle.rs:353` reads
`radius: 457.44658154992277 })`; the sweep now prints
`radius: Size(457.44658154992277) })`, since a conic stores its radius
as a `Size` (commit `e31690767a`, "conics store Size"). The contradicted
reading itself is the pinned one (draw 7, `Recedes` on the same piece of
the same circle), so the row is red on the text of the print alone.

Seen running `geom-brep`'s slow rows with `--ignore-default-filter` on
the branch of the unit that bounded the conic's and the line chart's
storing doors; that branch touches neither `Size` nor the oracle. Not
run on main.

To do: re-pin the text (or pin the reading's fields and not the
carrier's `Debug`), and confirm the row is then green on main.
