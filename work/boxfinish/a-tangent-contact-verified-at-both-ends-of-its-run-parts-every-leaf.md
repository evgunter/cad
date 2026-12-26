---
id: a-tangent-contact-verified-at-both-ends-of-its-run-parts-every-leaf
kind: issue
title: A tangent contact verified at both ends of its run keeps both tables' verdicts, so a box parts from its members with nothing open
status: closed
opened: 2026-12-26
priority: P1
cost: E
closed: 2026-12-26
---


Found by the review of PR 11260 (its N5), and run on main at 38a3dff87d4 (2026-12-26).

**The pose.** A quarter disc of radius 1 drawn at the origin and extruded `2 ± h` along `z`, united
with a block 1 × 2 × 1 turned three quarters about `x` and set down at `(0, −0.5, 0.5)`. The disc's
wall touches the block's side `x = 1` along a line.

**Measured**, `f64` against `Sym<Interval>`, both orders, at `h` = 7.3e-6 and 1e-8. Both build and
nothing is open in either. The 225th verdict is the first to differ: 9,637 at `f64` and 9,694 over the
box. The 57 more are one whole tangent table: 9 each of `ContactVerifyRead::Gap`, `OffFirst`,
`OffSecond`, `Opposed`, `Parallel` and `SecondOrder`, 2 `WithinBandRead::Within` and 1 `Touch`. Turned
once or twice about `x`, where the two do not touch so, the records are equal and the document
certifies in one leaf.

**Cause, by reading.** `tangent_table` (`crates/topo/src/boolean/contact_verify.rs`) reads the table
at both ends of the faces' run where the run is an enclosure, and once where it is not. Where the
two agree the near end's reading is `superseded`, which drops its escalations and keeps its verdicts. A
member has the one table, so no width of box agrees with it.

It is a held run of the kind that
`work/attempts/a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node.md`
lists. That row names other runs of this file and not this one.

**What it costs.** Every union with a declared tangent contact whose run is boxed. This document stops
earlier, on `an-arcs-overlap-read-from-the-edges-own-start-is-open-over-a-box`.

The probe is `probe_n5s` on `boxfinish/probe-n5`, never to be merged.

**Closes when** the two records above are equal, with a row that holds it.

## Closed (2026-12-26)

Where the two ends answer alike and record the same verdicts, the near one is dropped
(`at_both_ends`, ledger F99), so the box holds the one table that each member holds. Where they
answer alike and record apart both stay, as before: the shorter arm can need a finer schedule, and
a member then records either.

Row: `sweep` `a_prism_touching_a_block_records_over_a_box_as_its_members_do`.
