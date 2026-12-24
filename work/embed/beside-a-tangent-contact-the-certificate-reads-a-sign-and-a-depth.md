---
id: beside-a-tangent-contact-the-certificate-reads-a-sign-and-a-depth
kind: unit
title: beside a tangent contact the certificate reads the relative curvature's sign and a depth decided within ε, with no length of the faces (decisions 2, 4 and 5 of PR 8533)
status: closed
opened: 2026-12-06
closed: 2026-12-24
pr: 8634
priority: P1
cost: H
branch: embed/contact-depth
---



## Ruling

`docs/DESIGN.md` `[topology.tiers]` (Ev, PR 8533, 2026-12-06). Where
the two leave what they share along one tangent ray, the parting is
read one order up by two readings over each cell: their relative
curvature across the contact is decided one sign; and how deep the two
could cross beside the contact, for the angle the first order leaves
there, is bounded as a distance and decided within ε. A cell where
either reading does not resolve is split; where no smaller cell can
resolve it the question refuses, naming the contact, its recourse the
relative curvature's reciprocal. No rate is multiplied by a length.

Decisions of the PR that bind the unit and are not in the clause:
- **The depth** is (the first-order rate at the contact)² ÷ (2 × the
  least relative curvature over the cell).
- **Within ε, beside the edge's own ε** (decision 4): the depth is
  held within ε on its own, not summed with the shared edge's
  certified error.
- **The contact's point is tested first** (decision 5): a reading
  that fails at a point of the contact fails on every cell holding
  it, so the unit tests that point first, for both readings, and
  refuses at once there.

## What the unit makes true

- An edge's end (`EdgeClass::End`), a tied vertex and the lens node
  are read by the curvature's sign and the depth. The run at second
  order, the tie's arm (read three times today) and the cusp's ball
  reach go.
- The first-order rate is enclosed ALONG the contact, not over the
  cell's box. Measured on the kiss (two walls tangent along a shared
  edge): 7.2e-15 at the contact against 0.07 over a posed cell's box,
  so a depth of 2.4e-28 m against 1 to 2 cm. Read off the box, the
  depth would refuse every posed cell of a valid body.
- Closes
  `the-certificate-proves-no-depth-for-the-conceded-crossing-between-an-ends-stations`.

## Measured before the unit (2026-12-06, probe `embed/no-run-gate-signs-probe` @ 8a16efc1aa)

No pinned row and no tour body reaches the tied-vertex reading; only
fixtures built to present one do. Every edge's-end reading (568) is
in one body, the kiss. So the unit's first rows are bodies that reach
a tie and an end in generic poses, with the neighbours that must
still refuse.

## 2026-12-14: built on `embed/contact-depth` (PR 8634, stacked on PR 8537)

- **An edge's end** (`second_order_edge` → `end_parted` →
  `contact_depth`, `crates/topo/src/injective.rs`): the relative
  curvature across the contact decided one sign over the cell
  (`curving`, `curves_off`), and the depth `sine² / (2·κ_least)` decided
  within ε by `order_two::depth_within`, held on its own. The sine is
  enclosed along the contact by a mean-value form anchored on each
  piece of the zero side (`sine_along`), never over the cell's box. A
  zero at a corner point is read by `corner_depth` (`cornered`'s bound,
  the rate at the corner point itself), and a seam by `seam_parted` over
  the same arm.
- **A tied vertex** (`tied_apart` → `tied_parted`): the opening read
  for its sign alone; the bends' difference decided one sign toward the
  parting, and the depth from the slopes' difference at the vertex.
  `Tie.arm`, `level` and the sagitta are gone.
- **The lens** (`lens_bends`, and the pencil's sign at its node): the
  pencil reads no depth; its residual holds the crossing within ε.
- **The contact's point first** (decision 5): both readings at the
  zero side's middle point (an end) or at the vertex's bends (a tie); a
  failure there refuses at once, `EngineRefusal::TangentContact` with
  the curvature's reciprocal as its radius.
- **The cusp** reads a sign of the normals' sum at the presented side's
  middle point, with no reach.
- Not reached: decision 4 has no sum to pin
  (`the-contact-depth-reads-no-edge-error-so-decision-4-has-no-sum-to-pin`),
  and no body built through the engine reaches a reading and must
  refuse there (`the-contact-depth-has-no-must-refuse-body-on-the-live-path`).
