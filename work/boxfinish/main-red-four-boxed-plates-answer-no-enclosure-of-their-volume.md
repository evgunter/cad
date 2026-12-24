---
id: main-red-four-boxed-plates-answer-no-enclosure-of-their-volume
kind: issue
title: Main red: a_boxed_plates_volume_holds_every_members_exact_volume answers no volume enclosure at four boxes
status: closed
opened: 2026-12-24
closed: 2026-12-24
branch: boxfinish/a-boxed-plates-volume-gives-its-bracket
priority: P0
cost: M
---


Found by CANAL's `canal/fitted-volume` lane, running `sweep`'s slow volume
rows on its diff, which only touches spline faces. This body has none.

## Measured

On main `dd6da6a20d3`, default ε, the gate's build:
`cargo nextest run --tests --profile ci --ignore-default-filter -p sweep -E 'test(a_boxed_plates_volume_holds)'`
fails in `crates/sweep/tests/a_boxed_plates_volume_holds_every_members_exact_volume.rs`
with "boxes whose certified enclosure misses a member, or whose outcome
moved". Four boxes, each owed `Outer`, answer `Ok((Some(Outer), None))`:
the role and no enclosure.

- r (0.09, 0.41), d (0.34, 0.66)
- r (0.01, 0.49), d (0.26, 0.74)
- r (0.17, 0.25), d (0.34, 0.42)
- r (0.9, 0.98), d (0.5, 0.6)

It is in the slow set, so no PR's gate ran it. The same test was red for
another cause until PR 10177
(`work/scalar/main-red-a-boxed-circle-refuses-its-own-profile-where-its-radius-moves-by-a-tenth.md`),
so this one may have been behind it. Not bisected.

## Closed

The same red as
`work/boxfinish/main-red-a-boxed-plates-volume-gives-no-bracket-at-the-read-door.md`,
which has the cause and the cure.
