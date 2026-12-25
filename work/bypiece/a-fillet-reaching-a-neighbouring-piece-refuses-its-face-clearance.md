---
id: a-fillet-reaching-a-neighbouring-piece-refuses-its-face-clearance
kind: issue
title: A concave fillet whose added material reaches a neighbouring piece of an assembly refuses FaceClearance; Ev's rule builds it with a new interference finding at the fillet
status: dispatched
opened: 2026-12-06
priority: P1
cost: M
parent: an-ops-made-cells-are-read-once-against-the-other-pieces
branch: bypiece/made-cells-blend
---


## Finding

Measured by EMBEDGATE's probe lane (piece F of
`work/embedgate/an-op-over-an-assembly-answers-only-for-what-it-made.md`),
2026-12-06; pinned in
`crates/editor-core/tests/ops_over_an_overlapping_assemble.rs`
(`a_fillet_reaching_the_neighbouring_piece_refuses_today`).

An L (2 × 2 less its 1 × 1 corner, 1 tall) and a block 0.25 × 0.25 at
`[1.05, 1.3]²`, clear of the L, assembled `L ⊔ q` (no finding). A
`Node::Fillet` of the L's concave edge at `x = y = 1`, r 0.5, adds
material reaching into the block. At f64 and at Interval it refuses:

    Blend { verb: Fillet, error: FaceClearance { at: Face(FaceKey(11v1)), chain: Concave,
      margin: ClassifiedMargin { predicate: "fillet3_face_clearance", reading: -0.05, .. }, bounded: false } }

The L filleted alone builds (3 + (1 − π/4) · 0.25).

## Where

`face_clearance` (`crates/sweep/src/blend/battery.rs`), which since PR
4143 (`blend-material-is-never-checked-against-faces-that-are-not-its-supports`)
reads a concave band's material against faces that are not its
supports, reads the neighbouring piece's wall and refuses. Within one
solid that refusal is the rule; across pieces of an assembly it is not.

## The rule

Ev, PR 7068: "yes, new interference finding at the fillet, no
refusal"; `fillet(p ⊔ q)` is `fillet(p) ⊔ q`. The clearance read should
take the band's own solid only, and the overlap with the other piece is
reported as an interference finding at the fillet: the findings channel
the blend lacks is EMBEDGATE's piece (D).

## Parked (BAND orchestrator, 2026-12-11)

Ev's rule builds the fillet **with** an interference finding at the fillet. The blend has no findings channel, and building it is piece (D) of BYPIECE's `an-op-over-an-assembly-answers-only-for-what-it-made`: a made-cell read at shell, split and blend, with a findings channel. Restricting `face_clearance` to the band's own solid before that channel exists would build the overlap with no finding, which is the silent result the rule forbids. So the row waits on that piece.
