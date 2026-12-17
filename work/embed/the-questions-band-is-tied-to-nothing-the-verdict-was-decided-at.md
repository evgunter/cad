---
id: the-questions-band-is-tied-to-nothing-the-verdict-was-decided-at
kind: issue
title: the embedding question's band is tied to nothing the verdict was decided at: a class and a singular vertex are tier 3's readings at one tolerance, asked at another
status: open
opened: 2026-11-30
priority: P3
cost: M
---


## What is so

`topo::clearance::embedded(&Geometric, faces, band, budgets)` takes the
verdict's facts and a `band` of the caller's. `Tier3Facts`
(`crates/topo/src/rest_facts.rs`) carries no tolerance, so nothing says
at which one the facts were decided. Two of them are readings against
that tolerance's band:

- **an edge's class** is check 4's reading: a seam at one tolerance can
  read a crease at a tighter one the body also passes at. The question
  bars or admits its separators by the class as kept
  (`injective::departure`), whatever `band` it is asked at;
- **a singular vertex** is check 6's incidence. The question holds the
  verdict's key for it (`injective::present_chart_in`) and then asks
  `injective::singular_ends` which end of the chart it is at, and that
  is the question's own incidence (`held(point)`,
  `vertex_at_singular_point` at the question's `band`). Where the two
  disagree no end comes back and no collapsed side is presented at a
  vertex the verdict placed. `injective::reaching_its_singular_points`
  asks the same reading of every vertex with no key held: at a coarser
  band it can read singular a vertex the verdict did not place, which
  widens the face's extent or leaves it with none. `face_nappe` reads
  the nappe by the question's own reading too.

Both reviewers of PR 7666 read the second by inspection and judged it
unable to certify wrongly (an unpresented face or a wider extent
refuses); neither built a case, and this lane built none. Said at the
three sites and at `embedded`'s doc.

## What it needs

A decision on whether the facts carry their tolerance (the door then
refuses, or re-derives, at another band), and `singular_ends` reading
the end from the verdict: check 6 would keep WHICH singular point a
vertex is at (a sphere has two), where it keeps the key alone today.
First a fixture that states the disagreement: a vertex inside the
verdict's band of a pole and outside the question's.

Found by the reviews of PR 7666 (`embed/verdict-read`); filed by that
unit's last pass.
