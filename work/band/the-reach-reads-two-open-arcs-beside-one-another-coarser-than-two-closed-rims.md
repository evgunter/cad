---
id: the-reach-reads-two-open-arcs-beside-one-another-coarser-than-two-closed-rims
kind: issue
title: Two arcs blended on one thin annular sector refuse a face clearance that the full ring's two rims read clear
status: open
opened: 2026-12-24
priority: P3
cost: M
---

**What it does.** An annular sector of outer radius 1, inner radius `r0`,
through 2 radians and 0.5 high, with both arcs of its top chamfered at
0.1 in one request, refuses `FaceClearance` from `r0 = 0.789` up, where
the strip of top left between the two bands is still 0.011 wide. The full
ring builds there. It is the safe side: the refusal says it is a bound
(`bounded: true`), and either arc alone builds.

| `r0` | left between | chamfer both | fillet both |
|---|---|---|---|
| 0.78 | 0.02 | builds | builds |
| 0.789, 0.79, 0.792 | 0.011 to 0.008 | refuses, reading 0 | builds |
| 0.795 | 0.005 | refuses, reading -0.0034 | builds |
| 0.7999 | 0.0001 | refuses, reading -0.0067 | refuses, reading -0.00056 |

**Why.** In `crates/sweep/src/blend/reach.rs`, a support another chain's
band replaces is read clear over a cell of the meridian sheet
(`replaced_in_sheet`) only where every bound of the replaced region is a
function of that sheet. A closed rim's are. An open arc's region also
holds the two half-spaces its wedge ends in, whose `Bound::frame` is
`None`, so the sheet reading answers nothing and the three-dimensional
cells decide, at their own resolution.

**What would close it.** Two arcs between the same two end faces share
their wedge, so over a cell of the reach the other region's half-spaces
hold already and the sheet reading could leave them out. That needs the
two wedges compared, plane by plane.

Found in the review of PR 10694.
