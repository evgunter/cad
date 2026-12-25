---
id: a-reading-of-two-ends-in-t-leaves-a-box-other-verdicts-than-its-member
kind: issue
title: A reading that decides both ends of a value in T leaves two verdicts under one name, so a box and its member can part where they answer alike
status: open
opened: 2026-12-25
priority: P2
cost: E
---

By reading, and not seen to happen. Two readings decide a value's lower end and
its upper one, both always, and leave a verdict for each under one name.

- `topo::census::enclosure_reading` answers `AtMost` on the upper end alone. The
  lower end's sign is on the record all the same. So a box whose lower end reads
  `Negative` answers with a member whose lower end reads `Zero`, and leaves
  another record.
- `geom_brep::curve_face::pose`'s first-harmonic extreme
  (`roots::rounded_readings`, `EdgeFacePose::Extreme`) takes `Zero` where its
  ends differ. A box leaves `Zero` and `Positive`, where a member may leave
  `Zero` twice.

The drive compares a leaf's record with the witness's. One that differs though
the answers agree is a kernel defect by ERROR-DESIGN E6, and today refuses the
leaf as `Parted`. It costs certified mass, and no wrong answer.

`roots::spread_readings`' two callers are clear of it: each answers only where
both ends have one sign, which every member's ends then have too.

**Done** when each leaves its answer once, as `Margin::either_way` and
`k_stats::decide_whether_negative` do, or a row shows that box and member cannot
part.

Found by PR 11211's review.
