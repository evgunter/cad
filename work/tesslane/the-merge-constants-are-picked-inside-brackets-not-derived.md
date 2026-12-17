---
id: the-merge-constants-are-picked-inside-brackets-not-derived
kind: issue
title: LINE_MERGE and LINE_RESOLUTION are powers of two picked inside measured and hand-computed brackets; the lemma and two measurements that would bound them are owed
status: open
opened: 2026-12-15
priority: P3
cost: M
refs: [a-thin-torus-less-a-box-folds-past-its-rim-chord, 9335]
---


Ev asked on `[ev]` PR 9335 (2026-12-15) how the two merge constants of
the one division were determined, whether they provably do what the rule
wants, and whether they depend on ε in principle. Both designers of the
fork answered independently and agree; this row holds what their answer
leaves owed. The constants are in `crates/mesh/README.md`,
`[mesh.sizing]`, the structural bullet.

## What is known

Every measured figure below is the probe implementer's (branch
`tesslane/lattice-node-out-probe`, never merged; the reports are on
`analysis/tesslane/fork12-problem`, addenda 41, 43, 46, 48 and 49), and
every computed one is a designer's hand arithmetic (addenda 42 and 44).
None is re-run by the orchestrator.

- **The allowance** is `cert::rounding_allowance`: 8 × f64's machine
  rounding × the coordinates' size. It is not the kernel's ε.
- **The window.** A division point 1.5 allowances from a rim's end
  refuses on three bodies (a torus of tube 0.1, the same ×100, and tube
  0.05); 2 allowances meshes, by 1.2 to 1.3 times the read's bound; 2.5
  meshes, by 1.4. The margin fits 0.64 × the piece over the allowance
  across tube, scale and gap (addendum 43).
- **`LINE_RESOLUTION` = 2¹⁰ allowances.** Lower bound: the window.
  Upper bound, computed: an end standing off its line by that length
  (about 1.8e-12 m at unit scale) folds only a face about that thin.
  Picked: a power of two well above the window, the room being for an
  edge that meets the end at a shallow angle. 16 in its place passes
  everything measured (addenda 46, 49).
- **`LINE_MERGE` = 2⁻²⁰ of the division's step.** Lower bound, computed:
  it clears the window at a 45° step when the rim's radius over its
  distance from the origin is above about 5e-9 (4.7e-9 for the 2
  allowances that mesh; first computed as 6e-9, from 2.5). Upper bound, computed
  for a torus: an end standing off its line by that fraction folds a
  tube thinner than about a millionth of its ring. Picked over 2⁻³⁰,
  the side away from the measured failure. Measured: two ends are one
  line at 0.99 of the fraction and two at 1.01 (addendum 46).
- **Why two.** For any multiple of the allowance there is an angle
  below which two ends just past it cannot be read, so the allowances
  alone fail at a shallow angle; the fraction alone fails on a small
  rim far from the origin, where it is under one allowance.
- **ε.** Neither reads it, and neither designer finds a case where the
  right distance is a function of it: the merges guard the mesher's own
  f64 read, and a merge moves no point of the body.

## Owed

1. **The lemma, written and tested.** From the fold read's own
   arithmetic (`validate::folded`, bound = the allowance × the
   triangle's longest side), the smallest separation it resolves as a
   function of the triangle's angles, with the measured 0.64 checked
   against it (a piece resolves from about 1.6 allowances, not from
   one). `validate`'s own doc says its bound omits the face
   normal's rounding; the lemma states that limit or removes it. It is
   conditional: no body-independent guarantee exists, since the angle
   at which an edge meets a rim's end has no lower bound.
2. **The geometry bound as a proof**, for a face of revolution and not
   only a torus: how far a lattice line may stand off a rim's end
   before a face of a given thinness folds.
3. **`LINE_MERGE`'s upper bound, measured**: a torus whose tube is near
   a millionth of its ring, or the boolean's refusal of it.
4. **`LINE_RESOLUTION` beside ε, measured**: at ε 1e-12 and unit scale
   2¹⁰ allowances is about 1.8e-12 m, more than ε, so two rim ends the
   kernel holds distinct can share one lattice line. Each rim keeps its
   own end, so no harm is expected; a row should show it.
5. **Not checked by anyone here**: whether topo guarantees that two
   distinct vertices stand more than ε apart.

With 1 and 2 in hand both ends of each bracket are proved and the two
powers of two stay picks inside proved brackets; the residue the page
names (an edge meeting a rim's end under about 1e-8 radians, on a rim
small and far enough that both constants miss) becomes a theorem's
stated exception.

## Correction carried here

PR 9335's body and the README's first text said the read "was measured
to fail up to about 2.5 allowances apart". The record says it refuses
at 1.5 and meshes at 2 and at 2.5; 2.5 was the widest piece swept, not
the widest that failed. One designer could not source the figure, the
orchestrator read addendum 43 and corrected both.
