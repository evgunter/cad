---
id: an-annulus-rim-around-a-mixed-rim-refuses-in-one-call
kind: issue
title: An annulus rim around a mixed rim refuses in one call
status: closed
opened: 2026-11-12
priority: P0
cost: M
refs: [a-mixed-rim-and-an-annulus-rim-on-one-support-refuse-in-one-call, a-mixed-ring-inside-a-few-wide-arcs-refuses-at-the-support-meter]
branch: band/annulus-beside-mixed
closed: 2026-12-24
pr: 10507
---

Filed by the band-mixgates lane (2026-11-12), measuring the shared-support gate.

`surgery::shared_support_gate` (`crates/sweep/src/blend/surgery.rs`) refuses `UnsupportedChain` "an annulus and a ladder or mixed rim share a support; blend them in SEQUENTIAL calls" when an annulus rim and a mixed rim of one request share a face. A mixed rim beside a ladder rim carves in one call.

Witness: a disc with the rounded outline through it.
- The disc: radius 1.5, authored as eight arcs, 0.5 thick. Its rims are hostless annuli on the caps' outer cycles.
- Through it, the rounded rectangle `[−1, 1] × [−0.6, 0.6]`, corner radius 0.3. Its rims are mixed rims, rings of the caps.
- Every edge filleted at 0.05 in one call refuses at the gate.
- The outline's rims first, then the disc's, builds at the closed form (`band_mixed_rim_shared_supports::an_annulus_rim_around_a_mixed_rim_refuses_and_composes_sequentially`).

Lifting the gate's arm was measured on the lane's scratch, by review lane band-gates-r1 on PR 6865, and again by the band-meter lane and both reviewers of PR 6887 once the support meter read circles clipped to each window:
- **Arm lifted alone, with the meter's exact read** (PR 6887): every edge of the disc filleted in one call builds, at tier 3 and at the closed form 0.0164274846917652, for 8-, 4- and 2-arc discs, at `f64` and at `Interval` (ε 1e-9). The whole trim circle of radius 1.45, clipped to each link's window, lies far from every strip. ΔV at `f64`: 0.0164274846917665 (8 arcs), 0.0164274846917647 (4), 0.0164274846917651 (2); the `Interval` enclosures hold the closed form, width ≤ 6.1e-12.
- **Before the exact read**, the arm lifted alone refused `RingClearance` at −0.45 for 2-, 4-, 8- and 16-arc discs alike: the meter read the whole trim circle's ranges across and along each strip separately. Windowing the annulus trims (each arc read between its own feet) brought an 8-arc disc to −0.0247 and let a 16-arc disc build at tier 3, ΔV 0.0164274846917665.

So the meter no longer stops the pair: the exact read alone suffices, and the annulus trims need no windowing. What lifting the arm still owes is the gate's own reason, that each carve's walk survives the other's on the shared face (`surgery::shared_support_gate`'s docs); the disc is the witness to pin when it lands.

- 2026-12-23 — P1, from P2: a design page marks this as *Not yet*, and
  filleting every edge of an ordinary disc with a rounded outline
  refuses in one call and builds in two.

## An everyday witness, and P0 (2026-12-23)

A round boss on a plate, its top edge and its base edge filleted in one
call: the same gate refuses, "an annulus and a ladder or mixed rim share
a support; blend them in SEQUENTIAL calls" (main `312541cf0e`, from
Python). The shared support here is the boss's own wall, between its two
rims, where the disc's is the cap. Two calls build. "Fillet everything"
on a boss is what a person asks first, so the row is banded P0, on
request in chat. The boss should be a second row of the fix.

## The gate is gone, and why the carves commute (2026-12-24)

Branch `band/annulus-beside-mixed`. Outside the faces that it mints, a
rim's carve changes three things on a support:

- its own rim's edges and vertices, which no other closed rim has: beside
  its two rim edges, a rim's vertex carries one edge off the rim, or one
  chart seam a side, and a seam is smooth and so in no request;
- the cycles that held them, whose place its trims take. The face keeps
  its key and its other cycles;
- each edge that runs off one of its vertices, cut at the foot. **This is
  all that another rim's plan can find changed**, where the edge's far end
  is that rim's vertex (the boss's wall seams). The ladder and the mixed
  rim already read that edge off the vertex. The annulus now does so too
  (`surgery::crossing_seam`).

So no arm of the gate had a reason left, and `shared_support_gate`,
`rims_share_support`, `LiveSeams` and `refresh_annulus_seams` went. The
argument is on `surgery::RimPlan`. Whether the two bands overlap is read
before any carve, by predicate 2's screen and by
`support_boundary_clearance`.

Rows: `band_rims_sharing_a_face` (boss, counterbore, disc, a boss over a
teardrop lug, which is the annulus and the mixed rim on one wall, and an
off-centre hole). The counterbore answers
`the-shared-support-gates-annulus-beside-a-ladder-arm-has-no-fixture`.
Filed: `the-reach-refuses-two-bands-a-little-apart-on-a-plane` and
`some-closed-rims-refuse-at-interval-at-eps-1e-12`.
