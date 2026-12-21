---
id: a-tangent-pairs-touch-in-band-can-read-definitely-off-the-other-carrier-and-panic
kind: issue
title: A touch the census reads in band, at the band's edge, can read definitely off the other face's carrier, and the held check panics
status: open
opened: 2026-12-21
priority: P3
cost: M
refs: [9742, the-census-panics-where-a-confirmed-pairs-touch-reads-in-band-of-its-own-carrier]
---

Found by argument on `boxfinish/census-held-panic`; no case is known.

`census::in_overlap_closure` holds the touch `q` of two cells in band of
both faces' carriers, so `census::placed` panics where `q` reads
definitely off one (`Held::check` in debug; on a curved face
`census_fault` in every build). `Declared::confine` asks it of a touch
its lane read in band too, up to `k·ε` apart.

- **One carrier (`PairContact::Area`): out of reach.** The pair's carriers
  agree within the levered zero over the faces, so `q` stands about `ε`
  from each, `k` times short of definite. A search of 3600 posed bodies
  with offsets at `k·ε` found none.
- **Two tangent carriers (`Point`, `Line`): not excluded.** Two vertices
  `k·ε` less an ulp apart along the normal, beside the tangency, escalate
  at their gap; the same offset read as the implicit residual can land an
  ulp past `k·ε`, definite.

**What closes it.** A row that reaches it or an argument that none can.
If reached, `q` definitely off a carrier is outside the overlap's closure,
so `Some(false)` is its reading, and the lane's own finding stands.
