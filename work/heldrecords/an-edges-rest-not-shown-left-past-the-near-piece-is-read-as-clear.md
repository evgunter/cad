---
id: an-edges-rest-not-shown-left-past-the-near-piece-is-read-as-clear
kind: issue
title: The junction boundary guard passes an edge whose rest past the near piece is undecided, without reading it
status: open
opened: 2026-12-25
priority: P2
cost: E
---

Found by inspection of `crates/topo/src/boolean/reduce.rs`, 2026-12-25.
Nothing was run.

## The finding

`leaves_on_its_side` (`reduce.rs:3267`) reads an edge of the target face
that leaves a junction end in two pieces: out to `NEAR_PIECE` spreads by the
side margin, and the rest by its carrier's distance floor. Whether there is
a rest is asked as

    rest_left = prove(JunctionBoundarySplit, (t_far - split) * toward)
        == Ok(Sign::Positive)

and the edge passes on `held && (!rest_left || arc_clear_of_ball(..))`. So a
length that is undecided counts as "no rest", and the distance floor is
never asked of it.

The caller's doc says the opposite: "Anything not decided clear is near"
(`junction_end_boundary_clear`). It is the shape of
`two-windows-not-shown-apart-are-read-as-leaving-no-stretch-between`, at a
second site, `JunctionBoundarySplit` in place of `JunctionWindowsApart`.

## What it can cost

As on that row, no wrong certificate was found. Over a box whose length
encloses zero, a member with a rest has it passed unread. `prove` logs the
undecided length, so a leaf that keeps the record still holds an
escalation. At `f64` a length is undecided only where it is no number. No
fixture reaches this.

## The fix

Read `Ok(Positive)` as a rest to be measured, `Ok(Zero | Negative)` as none,
and `Err` as not clear, so the guard refuses `NearBoundary`. One commit can
take this and the sibling row.
