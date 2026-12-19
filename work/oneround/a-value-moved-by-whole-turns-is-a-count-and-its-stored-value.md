---
id: a-value-moved-by-whole-turns-is-a-count-and-its-stored-value
kind: issue
title: A value moved by whole turns is a count of turns and its stored value, not their enclosed sum
status: open
opened: 2026-12-18
priority: P3
cost: M
design: true
refs: [9588]
parent: the-touch-reach-and-cover-read-a-corners-two-readings-within-few-ulps
---


The corner fork behind PR 9588 ended agreed that this is the better final state, and that no ratified text names either form. Neither designer built it. The unit `the-injective-chart-reads-an-enclosure-against-a-cells-side-three-ways` lands the measured form: the sum's enclosure, read three ways against a cell's side.

## The final state

A position on a periodic chart axis is a stored value and a whole count of turns. The count says which copy the value is placed on (`turns_toward` already chooses it), and is never derived from the value.
- **Within one count**, two positions compare exactly, with no width.
- **Across counts**, the sum is formed at one door, and that comparison is the three-way reading of PR 9588: certainly below, certainly above, or holding.
- **A whole-turn window's end** is its start with the count one more, by identity. Today it holds only by how `turn_from` rounds.

## Why

- `[one-way.readings]`: today `x + 2πk` is summed at several sites, so one moved value is computed several times.
- `[intrinsic.contingent]`: under the enclosed sum, a reading can depend on which copy a cell is in. One meridian stored as `…8966` and `…8972` reads as two lines in place, and as one once moved a turn, because each sum is wider than their gap.

## What it costs

A cell's side becomes a position, and a free cut between two counts needs a stated representation. That is a change to the walk, and no body needs it today.

## Evidence to gather first

Run the notched half donut (`T − P`) with its face's window a turn away from its stored values, at `f64`. If the two meridian values read as one there and as two in place, the copy-dependence is shown on a body. Nobody has run this yet.

The rounds are on `analysis/design-fork/oneround-corner-readings`. Do not read that branch before Ev decides PR 9588: it holds the label mapping.

## Further evidence (corner fork round 5, 2026-12-18)

Near `u = 0` a line moved by whole turns is an enclosure about `9e-16`
wide, while the floats there are far denser. So the walk can cut cells that
lie wholly inside one moved line's enclosure, and such a cell has no
interior under "holds is at the side". Under a turn count, a moved line at
`f64` is a point and no cell lies inside it. Both designers also name the
turn count, with the half-open window `[(0,0), (1,0))`, as what answers a
seam line stored past `2π` on a face that must take the canonical turn
(a cone). There the overhang `(2π, …587]` of the enclosed-sum form is a
double cover.
