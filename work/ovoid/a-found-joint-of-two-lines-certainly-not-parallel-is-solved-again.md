---
id: a-found-joint-of-two-lines-certainly-not-parallel-is-solved-again
kind: issue
title: The crossing of two lines that meet at a joint is solved again beside the joint, and over a box the second reading refuses
status: closed
opened: 2026-12-24
priority: P0
cost: E
closed: 2026-12-24
---

Found by the seg differential (`crates/profile/tests/common/plane_differential.rs`), `seg` being `profile::seg`'s pair reader.

Two lines in one plane that are certainly not parallel cross at one point. Where
the ends have found that point, `line_line` (`crates/geom-brep/src/curve_pair/pose.rs`)
still solves for the crossing and offers it, and it is read against the found
one (`MeetRead::PairGap`). On points it rings onto the found meeting. Over a
box it cannot, and the pair refuses, though nothing was open.

The page's own rule is that the arms in one plane divide a found root out. The
module docs of `pose.rs` say that two lines need not, since their crossing has
no square root. That holds on points only.

**Closes when** a found joint of two such lines leaves nothing owed, and the
boxed rows of `a_boxed_rectangle_validates` hold with
`two-ends-that-are-one-vertex-are-read-against-each-other`.
