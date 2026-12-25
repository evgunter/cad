---
id: main-red-the-vessels-lanes-first-differ-at-the-offsets-axial-alignment
kind: issue
title: Main red (slow set): the vessel's two lanes first differ at the offset's axial alignment, not at the listed decision
status: closed
opened: 2026-12-24
priority: P2
cost: E
closed: 2026-12-24
pr: 10439
---

`crates/editor-core/tests/the_lanes_record_alike_at_the_nominal_interval.rs:119`,
the row `vessel`, fails at the default ε. The first entry at which the
`f64` lane's record and the box lane's differ is not the listed one:

| | `f64`'s entry | the box lane's |
| --- | --- | --- |
| read | `topo::OffsetAxialRead::Alignment:Zero:Choice` | `geom_brep::SessionBoxRead::Reach:Positive:Choice` |
| listed | `geom_brep::SphereFaceRead::CircleOn:Zero:Choice` | the same |

Read on a clean checkout of main at `52da9c6e1`. The row passed in the
scheduled nightly of 2026-12-23 (run 51255719130, head `d35fffba5`).
PR 10256 changed `crates/topo/src/offset_axial.rs` between the two; that it
is the cause is not checked.

PR 10256 is not the cause: the row fails the same way before it. Probes of
it at the default ε:

| Commit | Row | Run |
| --- | --- | --- |
| `506159f35a` (PR 9852) | passes | 51557290489 |
| `a5138760ab` (before PR 9946) | passes | 51568883915 |
| `6b0fa165f2` (PR 9946) | passes | 51568845757 |
| `72de572705` (PR 10046) | passes | 51571266522 |
| `0c0372602e` (before PR 10065) | fails, `f64`'s entry new | 51550975634 |
| `b55a07373e` (PR 10065) | fails the same way | 51566390532 |

So the merge is after `72de572705` and at or before `0c0372602e`, and the
decision-name conversion (PRs 9852, 10061, 10065) is not it. The merges
between them that touch the kernel: 10138, 9825, 10042, 10081, 10124, 10260
and 10209. Not probed further.

PR 10138 is not the cause either (SECT, 2026-12-24): the row passes at its
merge `7a87846fe1`, run locally at the default ε. So the merge is after
that, and the kernel merges left are 9825, 10042, 10081, 10124, 10260 and
10209.

Done when the merge is named, and the row lists the difference that stands
or the lanes agree there.

## What closed it

The listed read was inside the shell's lift, which moved an opened face's
counterpart back out after the cavity was built. An opened face now stays
where it is (PR 10439) and the lift is gone. The lanes first differ at the
glue's `RingVertexGap`, as the cup's do, and the row lists it. The merge that turned the
row red was not named: the read it changed is no longer made.
