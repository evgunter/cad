---
id: the-certificate-of-an-edges-image-over-a-box-past-the-band-runs-long-before-it-answers-undecided
kind: issue
title: The certificate of an edge's image on a spline wall, over a box past the band, runs for 14 s at Interval and past memory at Sym before it answers undecided
status: open
opened: 2026-12-27
priority: P2
cost: M
---

**What happens.** An edge's image on a spline wall is certified over the box by bounding its distance from the edge over the whole span
(`crates/geom-brep/src/ssi/certify.rs`). Where the box moves the wall by more than the band, the bound is the size of that move, so the
answer is undecided however finely the span is read. It is read finely all the same.

**Measured (2026-12-27, ε 1e-9, unoptimised), the edge on its wall at every member:**

| wall and edge | box | scalar | the image's search | the certificate |
|---|---|---|---|---|
| a quarter cylinder and its arc, turned about two axes | ±1e-4 | `Interval` | 0.5 s | 14 s; 404,434 open readings |
| the same | ±1e-4 | `Sym<Interval>` | under 0.5 s | past a limit of 100 s |
| the same, turned about one axis | ±1e-4 | `Sym<Interval>` | under 0.5 s | past 100 s |
| a bilinear wall and its ruling, turned about one or two axes | ±1e-4 | `Sym<Interval>` | under 0.5 s | past 100 s |
| the turning bilinear wall, its exact image handed in | ±1e-2 | `Sym<Interval>` | none | past 2.6 GB |

The last needs no search, so the cost is the certificate's own.

**Where to look.** The bound could stop once a halving no longer narrows it, since the box alone then keeps it open. Not tried, and which
reading leaves the open ones was not looked at.

**Done** when such a box answers undecided in about the time that a member takes to certify.

**P2**: the answer is right, and no document is known to stop here. A box that fits its band certifies in milliseconds.
