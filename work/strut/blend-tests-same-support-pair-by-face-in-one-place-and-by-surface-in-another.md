---
id: blend-tests-same-support-pair-by-face-in-one-place-and-by-surface-in-another
kind: issue
title: a joint is the same support FACES, a host junction's refusal the same SURFACES, so a seam-split pair is neither
status: closed
opened: 2026-11-30
priority: P1
cost: M
pr: 7924
branch: strut/blend-support-is-its-surface-record
closed: 2026-11-30
---


Found by the style review of PR 7878.

"The two links lie on the same support pair" is tested two ways:

- By FACE keys in `battery::joint_verdict` (`battery.rs` ~:2923,
  `JointVerdict::OtherFaces`).
- By stored SURFACE keys in `battery::same_supports` (~:1636). This one
  is deliberate: its doc says two faces of one surface, the halves of
  a seam-split wall, give one band. Predicate 4 (`chain_g1`'s band
  reading, ~:1581) and `junction::shape` (`JUNCTION_ON_ONE_PAIR`) both
  read it.

Take an open-chain junction between two links whose supports are
different faces of the same two surfaces. `joint_verdict` reads it
`OtherFaces`, so it is not a joint. The open-chain door
(`admit.rs`, `HostJunction::admit`) then hands it to `junction::shape`,
which refuses it `JUNCTION_ON_ONE_PAIR`, so it is not a host junction
either. Predicate 4 has already decided it tangent, one band through.
The two answers disagree about whether that is one band.

**Reachability**: not established. It needs a door that leaves two
plane faces of one stored surface meeting at a requested chain's
interior vertex; a coplanar split that keeps the surface key would do
it. If it is reached, the request refuses typed (`UnsupportedChain`,
`JUNCTION_ON_ONE_PAIR`). It does not build wrong geometry, so the cost
is a refusal of a band that predicate 4 calls one band, not a defect in
a built body.

Design question: which identity makes a joint, faces or surfaces?
Faces is what the joint carve fuses across (`admit::Joint::faces`).
Surfaces is what the band is a function of. Either answer needs
`joint_verdict` and `same_supports` to agree, or a stated reason why
they should not.

## What was measured (2026-11-30)

A probe on origin/main `ba7956ba81`:

- **One plane record vs two.** A hand-split box top (construction doors
  plus `describe_at_rest`) passes f64 `finish`. On ONE plane record,
  filleting the split rim refuses "two consecutive links on one support
  pair" (`junction.rs`, through `HostJunction::admit`). On TWO records it
  builds, and every boolean then refuses the result as `NonMaximalFaces`.
  A split-top stadium's closed rim refuses both ways, under two different
  messages (`junction.rs`; `surgery.rs` "shares no one support face").
- **Tier 3 checks maximal edges (check 11) and not maximal faces.** Only
  the boolean's input gate (`gate_maximal_faces`) does. The half revolve
  (two caps on one record across the axis) and STEP import (`fuse_boxes`:
  three top faces on one record) ship such pairs at tier 3 OK.
- **The open-chain joint is reached only at Dual.** At f64, a split rim
  refuses `JoinableVertexAtRest`. At Dual64 the Replay finish runs tier 2
  only, and the joint carve builds (`joined_blends` non-empty). No test
  reaches a joint. Filed on BOXFINISH as
  `a-replay-finish-admits-a-body-the-builds-own-finish-refuses`.

## The question

Four linked rulings, on which the two designers who weighed this agree:

1. Tier 3 checks maximal faces, defined as exactly what
   `merge_coplanar_faces` leaves: period cuts on curved records and the
   merge's recorded curved skips stay legal. Spline records are never
   decided equal by value, so the loft's per-segment walls are not read.
   The boolean's `gate_maximal_faces` becomes tier 3's reading, not a
   second copy. Doors that leave such pairs end with a reported merge:
   STEP import after `one_record` (this rules the open fork
   `work/export/an-imported-union-ships-coplanar-same-record-neighbours-no-boolean-takes.md`
   as "check at rest, merge at the door"), and the half revolve emits one
   cap (`work/lathe/half-revolve-caps-are-never-an-operand.md`).
2. A blend support is its stored surface record. `same_supports` is the
   one reading of "one support pair or two". It is read by predicate 4,
   the open door, the closed door, predicate 2 and the reach meter's
   sections. Faces are the carve's handles, read as the vertex's edge fan
   in `junction::shape`.
3. The open-chain joint retires: `admit::Joint`, `JointVerdict::Joint`,
   the joint fusion, predicate 2's joined runs and `joined_blends`. The
   alternative is to keep it (same single verdict) for the one untested
   f64 input left, a pinch vertex.
4. A band crossing a curved support's period cut inside a mixed or open
   chain refuses under its own name, with the recourse to request the
   whole closed rim. `JUNCTION_ON_ONE_PAIR` retires. The crate README's
   mixed-rim sentence "A run of two links on one support pair inside
   such a chain … refuse" changes with it.

## Decided (Ev, PR 7891, 2026-11-30)

1. **Tier 3 checks maximal faces**, defined as exactly what
   `merge_coplanar_faces` leaves:
   - Period cuts on curved records and the merge's recorded curved
     skips are legal.
   - Spline records are never decided equal by value, so the loft's
     per-segment walls are not read.
   - The boolean's `gate_maximal_faces` becomes tier 3's reading.
   - Doors that leave such pairs end with a reported merge: STEP import
     after `one_record`, which rules
     `work/export/an-imported-union-ships-coplanar-same-record-neighbours-no-boolean-takes.md`
     as "check at rest, merge at the door", and the half revolve, which
     emits one cap.
2. **A blend support is its stored surface record.** `same_supports` is
   the one reading of one pair or two. Predicate 4, the open and closed
   doors, predicate 2 and the reach meter read one junction verdict
   derived from it.
3. **The open-chain joint is deleted.** That covers `admit::Joint`,
   `JointVerdict::Joint`, the joint fusion, predicate 2's joined runs and
   `joined_blends`. A pinch vertex refuses typed.
4. **A band crossing a curved support's period cut** inside a mixed or
   open chain refuses as `Refusal::Unbuilt` (DESIGN `[failure.taxonomy]`
   row 2), with the recourse to request the whole closed rim.
   `JUNCTION_ON_ONE_PAIR` retires, and the crate README's mixed-rim
   sentence changes with it.

## Closed

The blend half (rulings 2–4) landed in PR 7924. One junction verdict,
`battery::SupportPairs` (`junction_pairs`), reads a support as its
stored surface record. Predicate 4, both doors through
`junction::admit`, the closed rim's routing and the reach's sections
all read it. The open-chain joint is deleted along with
`joined_blends`. A one-pair junction in an open or mixed chain refuses
`BlendError::SeamCrossing`, whose recourse is to request the whole
closed rim; a pinch refuses `UnsupportedChain` with `JUNCTION_PINCH`.
`JUNCTION_ON_ONE_PAIR` retires. Ruling 1 (tier 3's maximal faces) is
U2's.
