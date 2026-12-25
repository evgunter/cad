---
id: the-rest-gate-reads-a-wall-back-through-a-bore-past-a-leaned-cap
kind: issue
title: The rest gate reads a face as coming back through a bore where the two only meet at a cap that leans
status: open
opened: 2026-12-25
priority: P2
cost: E
refs: [a-boolean-cuts-no-elliptic-cylinder-wall]
---

Found by the review's campaign on PR 10976, 2026-12-25: one of 322 poses at
leans of 80 to 87 degrees (`POSE=2000042 TWIN=1 review_10976 slender 2 60` on
`lathe/review-10976`). A bored post is united with a wedge whose keel lies on a
ruling of the bore. The meet and both differences hold their volumes, and the
union is refused `ResultInvalid(FaceThroughEdgeWedge)`, where the round twin's
builds.

The union is cut as it should be. The finding is false, and comes of
`wall_comes_back` (`crates/topo/src/census.rs`). It steps the wedge's side past
the ruling where it meets the bore again, and asks whether the side at that
point and the bore at the point's foot hold one stretch of the line. The two are
read along two parallel lines a few of the band apart. The side runs on past the
post's cap there and the bore ends at it, so the two stretches only meet at the
cap. But the cap leans by 80 degrees to the lines, which cross it `1.2e-7`
apart, and that reads as an overlap past the band.

On an upright body the cap is square to the lines and the two crossings fall
together. A round bore cut by a leaning plane has the same reading.

**The union is right.** With this one reading answering that the wall does not
come back, its volume holds to 5e-14, its area adds up, and the gate finds
nothing else (the delta review of PR 10976).

**What to change, and what not to.** The overlap has to exceed what the
distance between the two lines makes of a boundary that both cross: that
distance times the slope of the boundary to the lines. The same allowance can
turn a true "comes back" into "does not", which lets a body through that enters
itself, so the short stretch beside a leaning cap needs its own row.

## Done when

An overlap is asked past what the distance between the two lines can make of a
boundary that both cross; the pose above builds; and a wall that does come back
through a bore, for a short stretch beside a leaning cap, is still found.
