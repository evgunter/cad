---
id: the-bore-rim-beside-a-kiss-takes-a-minute-since-the-two-implicit-faces-guard
kind: issue
title: A bore's rim beside a coaxial kiss takes a minute to answer since PR 10298's guard asks two implicit faces, where it took a second
status: open
opened: 2026-12-26
priority: P2
cost: M
---


## What

`sweep::all a_coaxial_kiss_along_a_circle::a_bore_rim_beside_the_circle_refuses_within_the_strip`
(`crates/sweep/tests/a_coaxial_kiss_along_a_circle.rs:595`, slow set, listed at 4.68 s in
`.config/nextest.toml`) still passes, but it now takes about a minute where it took a second or two.
The nightlies give it 1.1 to 1.8 s (12-23, 12-24 at `b5f71c32d3`), 83 s (12-25 at `977a256b55`) and
49 s (12-26). Locally (opt 1, the default ε) it takes 72 s on main `586a3724ca6`.

Bisected locally by its time between the 12-24 and 12-25 nightlies to SECTARMS's PR 10298
(`5d6412375d3`, "The interior-loop guard asks two implicit faces too"): 1.5 s at `49b8ef25024` just
before it and 77 s at it. Its two neighbours in the file rose with it (GREEN's
`a-bore-rim-beside-a-kiss-takes-minutes-to-answer`, closed into this row): the notch above the ball's
equator from about 5 s to 36 s and the touch along the circle from about 1 s to 13 s, in a debug run.

Not pinned: a slow row is held on its owner's row. It is in the slow set already, so no gate is red.

## Fix

Find which of the row's five offsets the guard spends the minute on, and whether the two implicit
faces' patches are read at a depth the pose does not need. Bring it back near its listed time, or
say in the list what it now costs and why.

## Reproduce

    cargo test -p sweep --test all -- --exact \
      a_coaxial_kiss_along_a_circle::a_bore_rim_beside_the_circle_refuses_within_the_strip
