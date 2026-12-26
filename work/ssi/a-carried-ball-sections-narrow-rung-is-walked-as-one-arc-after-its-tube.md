---
id: a-carried-ball-sections-narrow-rung-is-walked-as-one-arc-after-its-tube
kind: issue
title: A carried section's narrow rung is proved one arc by a second walk after the tube's: a ninth of ball ∪ rod once the two open regressions are out
status: dispatched
opened: 2026-12-23
priority: P1
cost: M
refs: [7776, 7056, the-one-arc-walk-costs-a-cone-bites-section-twice-what-it-did, a-limb-3-covers-halving-rows-are-built-for-every-span-before-any-is-halved]
branch: ssi/walk-cost
---

Found by SECT lane `sect/ball-cylinder-reprofile`, 2026-12-23.

## Measured

ball ∪ rod (a unit ball and `cyl(0.1, 0, r 0.3, z −2..2)`), default ε,
`--release`, callgrind on the main thread, inclusive, in 10⁹ instructions:

| tree | one-arc walks | all of them | `narrow_rung` | whole op |
|---|---|---|---|---|
| `fa2c927896`, first parent of PR 7776's merge | 2 | 0.47 | absent | 25.3 |
| `78165e506` (12-14) | 4 | 2.23 | 1.74 | 29.5 |
| main `e2082bc52` with PRs 9957 and 9707 merged in | 4 | 6.16 | 3.96 | 36.6 |

So the narrow rung is 11 % of that operation, and 3 % of main today, where
the two regressions those PRs fix stand over it.

## What it is

Limb 3 proves each marched branch's tube one arc at the widest rung that
proves. The carry then asks `ssi::certify::narrow_rung`
(`crates/geom-brep/src/ssi/certify.rs:3194`, from `narrow_asked`,
`crates/geom-brep/src/pair_section.rs:3214`) for the narrowest rung that
does, and that is a second walk of the same branch. Here it is one probe
and one walk for each of the two branches, and it costs more than the
tube's own.

Two claims, two rungs, is Ev's decision on PR 7056, which PR 7776 built,
and the pad, the witness's reach and a loop's winding are read off the
narrow chain. This row is the second proof's cost only. The cost of one
box's reading is `the-one-arc-walk-costs-a-cone-bites-section-twice-what-it-did`'s,
and a cheaper reading makes this one cheaper too.

## 2026-12-23: re-banded P1

A blocker of `work/sect/a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build.md` (P1), which is parked on it: 11 % of the main thread's instructions
of ball ∪ rod once PRs 9957 and 9707 are in (that row's 2026-12-23
section). (SECT orchestrator)

## 2026-12-24: nothing of the tube's walk can be reused (`ssiarith/narrow-rung-one-walk`)

Measured on main `3c43114fe1` (PRs 9957 and 9707 merged), ball ∪ rod,
`--release`, a throwaway `src/bin` timer (not committed, no read pins),
callgrind over the whole process. Counts of probes and pieces come from
throwaway `eprintln!` counters on the same build, since reverted. The op
ends in a body at each ε.

| ε | whole op, 10⁹ | `narrow_rung` | its share | links of the first cover | tube rung | narrow rung |
|---|---|---|---|---|---|---|
| 1e-6 | 6.26 | 0.71 | 11.4 % | 176 | 0.0625 | 1.53e-5 |
| 1e-9 (default) | 35.39 | 3.98 | 11.3 % | 994 | 0.125 | 4.77e-7 |
| 1e-12 | 187.11 | 9.84 | 5.3 % | 5,590 | 0.125 | 4.77e-7 |

Per branch (two branches, alike): the tube's climb probes 0.25, which is
no graph (`CoverStop::Padding`, no walk), then 0.125, which is a graph
and proved. `narrowest_proving` then probes the floor rung first, and it
is a graph and proved. **So each proof is one walk, and both walks run
over the same links**: the first cover, halved at neither rung, each
link's hull padded by 0.125 for the tube and by 4.77e-7 (the ladder's
last rung, ⅛ · 2 · 2⁻¹⁹ of the extent 2) for the narrow chain.

**Why no reuse is available:**

- **The ladder walks no rung below the tube.** The climb stops at the
  first rung that proves, and the narrow search stops at the first rung
  from the floor that proves. Neither walks a rung that the other could
  read.
- **No box, face piece or root is common to the two walks.** The walk
  reads each box's boundary (`one_arc::face_roots`). The narrow box
  `b_k` lies inside the tube box `B_k`, and their boundaries are 0.125
  apart on every side. The tube's roots lie on `∂B_k`, and so they are no
  seed for `∂b_k`. The carrier's own points are nearer seeds, and the
  face walk's bisection already finds the root at the scale where
  Krawczyk isolates it: about 7 halvings for each root at the default ε,
  which a seeded partition would trade for its complement's pieces.
- **The narrow claim says something that the tube's does not.** The tube
  places the arc somewhere within 0.125 of the hulls. The narrow chain
  places a piece of it in each box padded by 4.77e-7, which the pad, the
  reach and the winding read. Every proof of that has to exclude the
  locus from `∂b_k` outside two points. That exclusion is the walk, and
  the tube's proof does not contain it. Two arguments that would read
  the tube's proof instead were tried on paper. Each axis's monotonicity
  along the arc over `B_k` needs the tangent's components zero-free over
  a 0.25-wide box, which this arc's are not. A slice-wise Krawczyk at
  each knot still has to exclude `∂b_k` between the slices, which is the
  same walk.

**Where the narrow proof's cost goes** (default ε, 3.98 × 10⁹ inclusive,
two calls):

| part | 10⁹ | share |
|---|---|---|
| the face walks (`face_roots`, 994 boxes × 2) | 3.68 | 92 % |
| · the pair's value enclosures (`implicit_enclosure`) | 2.34 | 59 % |
| · · the cylinder's form (`Radial::over`) | 1.00 | 25 % |
| · the Krawczyk image (`image_with`) | 1.66 | 42 % |
| · narrowing each isolated root (`one_arc::narrowed`) | 0.44 | 11 % |
| · the folds (`fold_piece`), their own narrowings 0.15 | 0.38 | 10 % |
| the cover built again (`CoverBase::of`) | 0.23 | 6 % |
| the cover at the rung (`CoverBase::at`) | 0.07 | 2 % |

Pieces read per box, narrow against tube: 33 against 24 at the default
ε, 34 against 15 at 1e-6, and 11.5 against 24 at 1e-12. Narrow boxes
are the bare hulls, whose span ends sit at a corner, so their roots lie
near an edge or a corner of a face. Each narrow box has 7.2 face pieces
that Krawczyk excludes, where a tube box has 0.6.

## Options

1. **Keep both claims, and cut the walk that both proofs pay alike.**
   No claim moves. Two levers are already the sibling row's:
   `the-one-arc-walk-costs-a-cone-bites-section-twice-what-it-did`
   (narrowing a root only where `distinct` or a link needs it, at most
   15 % of this proof; and the cylinder form's cost, 25 % of it). A third
   is filed as its own row:
   `a-limb-3-covers-halving-rows-are-built-for-every-span-before-any-is-halved`
   (3.0 % of the whole op, measured, 0.21 × 10⁹ of it in this proof).
   Each cuts the tube's walk too.
2. **Change the narrow claim so that it costs fewer walks.** Examples are
   a narrow chain over runs of links instead of each link, or a narrow
   rung chosen for what its readers need instead of the narrowest that
   proves. Each reads the pad, the reach or the winding off another
   region, and that is the two-claims decision of PR 7056.
3. **Prove the narrow chain by an argument that reads the tube's proof.**
   None was found (above). An argument that does not exclude the locus
   from `∂b_k` proves less than the claim.

The design question is whether option 2 is wanted. Without it, this row
has nothing of its own left to build: option 1's levers are the two rows
named. (SSIARITH implementer, cross-program sitting)

## 2026-12-26: option 1, measured again first (SSI orchestrator)

The two claims of PR 7056 stand, so option 2 is not taken: nothing yet
says that their cost is worth a weaker claim. All the figures above are
of a loop of 994 spans. SECT's PR 11224 stores the same loop in 33, and a
walk pays by the link, so the unit measures this proof again on that
branch. If its share is then small, this row closes on the figure.
