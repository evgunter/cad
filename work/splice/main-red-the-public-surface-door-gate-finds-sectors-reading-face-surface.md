---
id: main-red-the-public-surface-door-gate-finds-sectors-reading-face-surface
kind: issue
title: Main red: topo's live::tests::the_public_surface_door_is_read_only_outside_the_crate finds boolean/sectors.rs reading Body::face_surface inside the crate
status: closed
closed: 2026-12-07
opened: 2026-12-07
priority: P2
cost: E
pr: 8717
---


Found by TESSLANE's unit 6 (PR 8613, `tesslane/rectangle-faces`): its
hosted `test (kernel)` (run 47806068355, on GitHub's merge of
`99b43edb7c3` into main `cc1f0b1d001`) ran this slow-set row because
the unit edits `crates/topo/src/live.rs` (one path in another gate's
list), and it was red. The unit does not touch
`crates/topo/src/boolean/`.

## Measured, and read

Measured on the hosted run above (job 146585217980, the step "the
slow-set tests this diff adds or edits"):
`topo live::tests::the_public_surface_door_is_read_only_outside_the_crate`
panics at `crates/topo/src/live.rs:2303`:

    the public surface door read inside the crate: [
        ".../crates/topo/src/boolean/sectors.rs",
    ]

Read on main `312747b9e04`, not run there: `boolean/sectors.rs` calls
`body.face_surface(` at two sites (in the function near line 150,
`let surface = body.face_surface(face).ok()?;`, and in the
`StarFace::Tangent` arm near line 184), and the gate's `READERS` list
holds `body.rs` alone. `git log -S'face_surface(' --
crates/topo/src/boolean/sectors.rs` names SPLICE's commits of
2026-12-06 (`5da327dddb4`, `dc24f4bac28`, `e75499f6dfb`) as the ones
that moved the count.

The row is in the slow set, so it runs on a PR only when the PR edits
`live.rs`, and otherwise at the nightly: the merges that added the
reads did not run it
(`work/ciw/tree-wide-source-censuses-in-the-slow-set-run-on-no-pr-that-moves-a-site.md`).

## What it leaves

The gate's doc says a face is read inside the crate through a resolved
`FaceView`, so the door's `Result` is never a second spelling of
`Body::face`'s. Either the two reads in `sectors.rs` go through the
view, or the gate's list names `sectors.rs` with the reason it reports
its own miss. Which is SPLICE's call; this row only records the red.

## Closed by PR 8717

`boolean::sectors` (`BoolSector::of_star` and its divider `section`)
reads a star face's surface through its resolved `FaceView`
(`body.proven_face(face).surface()`), not `Body::face_surface`. The
door gate passes, and so does topo's fast set.
