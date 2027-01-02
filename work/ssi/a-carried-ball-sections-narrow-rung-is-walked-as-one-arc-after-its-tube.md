---
id: a-carried-ball-sections-narrow-rung-is-walked-as-one-arc-after-its-tube
kind: issue
title: A carried section's narrow rung is a ninth to a third of a curved boolean, and the length of its links, which sets that, has no stated reason
status: open
opened: 2026-12-23
priority: P1
cost: M
refs: [7776, 7056, the-one-arc-walk-costs-a-cone-bites-section-twice-what-it-did, a-limb-3-covers-halving-rows-are-built-for-every-span-before-any-is-halved]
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

## 2026-12-26: what is left is how long its links are (`ssi/walk-cost`)

**The "1e-12" figures above were taken at an ε that is not known.** 1e-12
is below the least ε a run admits (`.config/least-eps`, 1.37e-12), and such
a run falls back to another ε without stopping.

**The proof did not shrink with the spans.** PR 11224 stores the loop on 64
spans in place of 994, and reads this rung over links cut to 1/200 of the
carrier's box (`NARROW_LINK`, `CoverBase::shortened`), so it walks some 470
to 1,080 links a branch however few spans there are. On that branch it is
22 to 66 % of an operation.

**Cured beside it**, with no claim changed: the chain is handed to its
reader with its proof, where the carry built the cover twice; a part is cut
by two de Casteljau splits; and the walk itself is cheaper
(`the-one-arc-walk-costs-a-cone-bites-section-twice-what-it-did`). Callgrind,
`--release`, 10⁹ instructions, PR 11224's head (`0d616aa129`) → with the
cures:

| | ε | whole op | `narrow_rung` | its share now | links a branch |
|---|---|---|---|---|---|
| ball ∪ rod | 1e-6 | 3.68 → 2.01 | 1.32 → 0.41 | 20 % | 584 |
| | 1e-9 | 5.90 → 3.80 | 2.51 → 1.21 | 32 % | 592 |
| | 1.37e-12 | 12.61 → 9.92 | 2.74 → 1.40 | 14 % | 712 |
| cone ∖ the rod's sector (the bite) | 1e-6 | 2.41 → 1.19 | 1.54 → 0.71 | 59 % | 474 |
| | 1e-9 | 4.26 → 2.41 | 2.80 → 1.52 | 63 % | 506 |
| | 1.37e-12 | 7.09 → 4.38 | 3.40 → 1.95 | 45 % | 626 |
| ball ∪ donut | 1e-6 | 13.31 → 9.90 | 4.31 → 2.11 | 21 % | 681 |
| | 1e-9 | 21.11 → 15.89 | 9.36 → 5.71 | 36 % | 734 |
| | 1.37e-12 | 36.81 → 29.04 | 11.93 → 7.19 | 25 % | 1,081 |

**On main of 2027-01-02** (`841e33cdc5`) the operations cost more outside this
proof, so its share is less: `narrow_rung` is 11 to 31 % of an operation with
the cures merged, and 18 to 40 % without them.

(The bite is one operation, and refuses at its cap plane, so its section is
nearly all of it. The donut is `germ_sphere_torus_placements`' ring.)

**What `NARROW_LINK` buys** (measured at `65af3d14f8`, whose whole operations
read up to 2 % above the table's). The volume and its pad are the same at all
three lengths, to every digit printed, at each of the three ε, at the default
resolution and at a sixteenth of it. What moves is the component's own pad
(`CarriedComponent::pad`), about as the link's length:

| ε 1e-9 | whole op, 1/200 → 1/100 → 1/50 | `narrow_rung` | component pad, mm | volume pad |
|---|---|---|---|---|
| ball ∪ rod | 3.86 → 3.54 → 3.28 | 1.28 → 1.13 → 0.95 | 1.9 → 3.7 → 7.5 | 2.4e-7 at each |
| the bite | 2.42 → 1.85 → 1.64 | 1.53 → 1.06 → 0.88 | 3.2 → 4.8 → 9.7 | no body |
| ball ∪ donut | 15.98 → 14.05 → 13.26 | 5.78 → 4.08 → 3.38 | 2.5 → 5.0 → 10.0 | 1.1e-8 at each |

The whole op at 1e-6 is 2.05 → 1.76 → 1.63, 1.20 → 0.97 → 0.80 and
9.97 → 9.36 → 9.05, and at 1.37e-12 9.99 → 9.69 → 9.51, 4.40 → 4.27 → 4.27
and 29.17 → 27.81 → 27.22, where the spans themselves are nearly as short.

**The question.** The constant sets the cost, and its doc says only that the
pad is as wide as the boxes are long. Who needs that pad, and how narrow:
the band of every reading of a point against the component is widened by it
(W3), a cut end is told from another arc by it (`CutEndsOnTwoArcs`), and
the winding needs boxes that part from the axis. None of the three
operations here strains any of those, so they give no reason for 1/200, and
none against it. A length read off what its readers need would be a reason.
PR 11224 chose the constant, so SECT has a say.
