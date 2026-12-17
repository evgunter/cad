---
id: the-r3-march-ends-no-branch-at-a-crossing-tangency
kind: issue
title: The ℝ³ march ends no branch at a cone pair's crossing tangency, so its section still refuses ConeNode
status: dispatched
opened: 2026-12-17
priority: P1
cost: H
branch: sectcone/crossing-tangency
---


Split from `the-r3-march-ends-no-branch-at-a-cone-node` when its apex half landed (PR 9527, 2026-12-17).

A cone pair whose section lists a crossing tangency (`ruling::Crossing`) still refuses its carry `CarryRefusal::Unminted(NoCarrier::ConeNode)`. PR 9527 built the ℝ³ march's node exit (`march::NodeExit`), the certificate's node end (`certify::apex_ends`, `ChainEnd::Node`, `NodeCubes`) and the grade climb for the apex node, whose box is the apex's closed form, claimed by `enclose::apex_alone`. A crossing tangency's node is not a closed form: it is a Krawczyk zero of the pair's tangency, so its cube needs its own claim (that it is the cube's only tangency, and a node rather than a touch), and the march's exit and the certificate's end need to take a cube that is not centred on a known point. The parent row's body, kept on that closed item, records what the apex half pinned and its limits (`a-narrow-oblique-cone-against-a-wall-exhausts-its-node-grades-at-the-widest-band`).
