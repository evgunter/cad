---
id: a-post-as-wide-as-a-bore-refuses-to-meet-the-bored-block
kind: issue
title: The common part of a bored block and a post as wide as its bore refuses, and so does the post less a rod as wide
status: open
opened: 2026-12-29
priority: P2
cost: M
---

## What a user meets

A block `[-1,1]³` bored through along z with radius 0.5, and a post 1 × 1 along x, as wide
as the bore. Cut either way round and joined, they build. Their common part is what the
post keeps of the block on either side of the bore: two pieces that touch along two lines,
at `y = ±0.5`. It refuses, in either order, in one of three wordings by where the bore's
seams and the post's ends stand:

| Scene | Refusal |
|---|---|
| the bore's seams off the lines of touch, or the post as long as the bore is wide | "could not carry a contact record the Boolean found onto its result: whether record 16's touch is on [face, face] could not be read" |
| the seams on those lines | "edge … of the result lies in face …, whose material parts it into two edges, and the parting is not built where one of the edge's faces is tangent to the face along it" |
| the seams on those lines, the post's ends inside the bore | "a contact disagrees with its records (2): two faces of one part are pinched" |

A post less a rod as wide is the like solid, and refuses in the same three ways. So does a
post less a block and a rod.

The first wording gives the user no way forward: it names a record and two faces, and no
edit that would help. It is the commonest of the three. The two reviews of PR 12314 met it
in 218 answers of 2,781, all of the common part, and in 280 results where main had 112.

The first wording was hidden behind a kernel error until the bored block's cut and join were
cured (`a-rod-and-a-post-that-touches-its-wall-refuse-as-two-tools-in-one-order`).

## Why

The second is `EdgeInFaceGap::Tangent`, not built, which
`the-boolean-parting-refuses-its-rarer-configurations` holds. The first and the third are
not traced. All three are of one solid, so a cure of the second should be tried on all.

## Done when

The common part builds as two pieces at volume `2 - π/4`, wherever the seams stand, or
refuses in one wording, which says that two pieces would touch along a line.
