---
id: a-slit-ending-where-the-loops-make-more-than-one-visit-is-read-by-no-sectors
kind: issue
title: A slit ending at a rim vertex the face's loops pass more than once is read by no sectors, and refuses
status: open
opened: 2026-12-23
priority: P3
cost: M
---


## Finding

`injective::present_plane`'s `sectors` reads a slit the pair shares, ending at a rim vertex, by cutting the loops' visit there in two. It does so only where the loops make one visit. At a vertex they pass more than once the slit is on none of the visits, so the uses the cell holds and the uses the visits make do not agree, and the face is `Structural` there: the pair refuses `Uncertified { Departure }` at once.

It refuses and certifies nothing, and no body is known to need it. It was split off when `the-question-refuses-a-slit-whose-edge-runs-on-through-a-rim-vertex` closed.

## A suggested fix, not weighed

One of PR 10023's reviews thinks cutting any one of the visits by the slit would do, without asking which one holds it. The two parts of a cut visit pass every heading of that visit's sector whichever way the slit points, and the other visits are read as they are, so together the sectors would still hold the face's part of the cell. What needs an argument is the slit as a zero side of the two parts it is cut into, where it lies in another visit's sector: each part would then name a side its own sector is not beside.
