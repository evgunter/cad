---
id: a-box-passes-over-a-vertex-in-band-that-stops-its-member
kind: issue
title: A box passes over a vertex in band without a word where its member's ray stops at it, since the readings went on demand
status: closed
opened: 2026-12-25
closed: 2026-12-25
priority: P1
cost: M
branch: attempts/on-demand-red
---

Taken by ATTEMPTS' carrier-walk lane, 2026-12-25.

Two slow rows of `crates/sweep/tests/review_band_rays.rs` are red on main:
`review_a_box_that_answers_holds_its_members` and
`review_a_box_that_answers_holds_its_members_curved_and_symbolic`. PR 11018's
lane found them on plain main at 77cf03df235, 52 lines, all on straight prisms
between planes. Both passed at 28d7d49cc8, before that branch took main in.

**Six members refuse beside a box that answers with nothing open**, all on the
lid 25 ε thick:

- The aim about `p = (1, 0, 2.021641473361175e-8)`, `n = (−1, 0, 0)`, over
  `[−18.291, −1.984] ε`. The box reads `Out`. Its members at −1.984, −3.126 and
  −5.735 ε read `SetAside(Corner)` on faces 3v1 and 4v1, their vertex gaps 4.1
  to 4.5 ε.
- At `Sym`, about `EdgeKey(7v1)`, over `[−17.670, −12.060] ε`: the members at
  −12.060, −12.453 and −13.351 ε.

**46 more members leave another record with the same side**, on the needles, the
plates and the lids: mostly an `Edge` reading met by one and passed by the
other, or asked by one alone.

**It is PR 10525.** Its first parent `b8f4aba7b74` passes both rows, and its
merge `f42d0199553` is red, as main `9604c3f0a56` is, alike: the six, and 83
members that leave another record.

**How far it went.**

- Each of the six boxes leaves its middle member's record on that ray, so at the
  level of one ray a leaf would certify.
- A point's walk asks its next ray where one is set aside, and no whole question
  was found wrong: by the corners of plates 12 to 40 ε thick, without the cure,
  687 boxes answered with nothing open, and none of 3,435 members beside them
  refused, read another side or left another record.
- No ray read a wrong side. In a wider draw, two members of a box that read
  `Out` met nothing at all, and the ray starts outside them.

**The cause.** An edge whose end is not shown inside or past waits, and is read
where the count reaches it. It waited at the near bound of where the ray passes
the edge. A member that is shown inside the end meets the edge, and a met edge
stands for its two faces' crossings, which can lie nearer the ray's start, with
a corner in band of them. The member's count comes to that corner, and the box's
had turned before the place.

**The cure**, in `topo::solid_contain::ray_crossings`: where a member may be
inside the end, the place waits at the near bound of the edge's passage and its
two faces' crossings. At a point no member differs, so it stays where it was,
and no `f64` ray changes.

**What the two rows compared, and no longer do.** One ray's own verdicts still
part with the cure, and at more members than before: 239 in main's version of
the two rows at ε = 1e-9, where it was 83. A box may leave an edge's end waiting
that a member decides, and since the cure it may read one early that its members
leave waiting. No leaf holds a ray's verdicts: the reader door keeps the side,
and what the answering ray left open. So the rows now compare the record of the
whole question at each pose, and of a ray its side, whether it answers, and that
beside a clean box it leaves nothing open.
