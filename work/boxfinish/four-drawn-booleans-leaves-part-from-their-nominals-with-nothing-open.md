---
id: four-drawn-booleans-leaves-part-from-their-nominals-with-nothing-open
kind: issue
title: Four drawn Booleans' leaves part from their nominal with nothing open, by three readings
status: closed
opened: 2026-12-27
priority: P1
cost: M
closed: 2027-01-02
pr: 12000
---

ERROR-DESIGN E6 calls a record that differs with nothing decided the other way a kernel defect, and the drive refuses
the leaf. Four scenes of the draw at 10024a4c109 (`crates/sweep/probes/touching.rs`, ε 1e-9) do so, the same pairs
offered to both runs and the same body built. They stand on `d8e1e723e35` too (our open PRs 11784, 11811, 11821 and
11827). The causes are not looked for.

| seed | scene | the first difference, `f64` against the box | half-width |
|---|---|---|---|
| 1665 | a block less a rod whose rim touches the block's edge, the rod's base boxed | `LinkRead::Wedge` `Zero` against `Negative` | 4.2e-7 |
| 1973 | a rod less a block that touches it at a corner, the rod's base boxed | the same | 5.5e-5 |
| 1555 | a block less a ball centred on the plane of its side, the ball's height boxed | `SpanRead::EndChord` `Zero` against `SpanRead::EndSide` `Positive`; 5,259 decisions against 5,772 | 3.4e-6 |
| 1907 | two like rods end to end, intersected, the first one's height boxed | the box lacks 24 pairs of `CurvedPartnerRead::Hull` and `Coincident`, both `Zero` | 1.5e-6 |

Seeds 1860 (a rod less a block, the rod's height boxed, 3.1e-6) and 6605 (2.2e-6) part by `LinkRead::Wedge` too, and by
nothing else: the box has six `Negative`, six `Positive` and one `Zero` more. They refused over the box until the shared
run was read (`work/boxfinish/a-shared-runs-far-end-is-decided-positive-by-the-boxs-own-width.md`).

In 1665 and 1973 the box has two `Negative` and two `Positive` more a touch, and three `Zero` fewer. So the ends that
the fan reads are other ones, or in another order.

1555 stops at the readings at which the die's corner stops undecided
(`the-dies-pip-refuses-past-ten-micrometres-on-second-order-readings`, ±1e-6 on the x of its corner (0, 0)).

## The causes (2026-12-28)

Traced on main 39e22452236 by a backtrace at the first verdict that differs, in the member's run and in the box's. All
four still parted there, at the nominal and at both ends of the box, and on PR 11877's branch too.

- **1907 is cured.** The two walls are one cylinder's, which the surfaces' own reading refuses, so
  `boolean/faces_first.rs` asks the two faces. That reading runs at `f64` alone. It declined, and a decline's verdicts
  stayed. A decline leaves nothing now, and
  `two_like_rods_record_over_a_box_as_their_members_do` (`crates/sweep/tests/`) holds it. In 266 drawn scenes of two
  round bodies the stage was asked of 38 pairs of 331 and cleared none.
- **1665 and 1973 are cured, one cause.** `Tie::read_down` (`crates/topo/src/bound_side.rs`) asked by `point_value`
  whether the slack between two vertices is nothing. It is at a member and is not shown so over the box, whose curved
  edge then read `Unresolved::Slack` against a plane, off the record, and `vtxfac::cone_classes` handed the cone one side
  fewer than at the member. The slack comes off the height that the edge is shown to reach now
  (`geom_brep::conic_bend_over`), and where some member may be shown its side and another not the reading stays open.
  `a_rod_at_a_blocks_edge_records_over_a_box_as_its_members_do` (`crates/sweep/tests/`) holds both scenes. 1860 and 6605
  record as their members do with it too (7,255 and 7,806 verdicts), and have no row of their own.
  PR 11980, reviewed as a single FULL: every curved corner on a plane is read here.
- **1555 is cured.** Which side of a run a ring is on (`chord_join::path_ring_side`) is climbed over paths. A member
  decides by the first. The box leaves that one in band, decides the same side by a later one, and kept the readings of
  those it passed over. The record holds the side alone now (`RingPathRead::RingSide`), and
  `a_rings_side_of_a_run_is_one_answer_over_a_box` (`crates/sweep/tests/`) holds it. The end's chord named in the table
  is only the first reading that differed. Not shown to be the cause that the die's pip has: its chord stays open.

**The class, drawn.** 2,698 further seeds (0 to 8, 2500 to 3783, 5000 to 6404), 1,209 boxes with nothing open, whole
records against three members each: 2 part, 2843 and 5583, both
`a-shared-runs-far-end-is-decided-positive-by-the-boxs-own-width`'s. The probe is that row's, from 10024a4c109.

**Closes when** each of the four certifies, or has a row of its own that names its cause.
