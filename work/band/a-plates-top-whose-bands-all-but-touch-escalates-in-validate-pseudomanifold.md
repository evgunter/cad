---
id: a-plates-top-whose-bands-all-but-touch-escalates-in-validate-pseudomanifold
kind: issue
title: "blend: a plate's top filleted until two bands all but touch gives a right body that validate_pseudomanifold cannot decide"
status: open
opened: 2026-12-29
priority: P2
cost: M
refs: [12165]
---

Found by the review of PR 12165 (scene 20782 of its slit run); it is the same
without that change. The body is right: its volume agrees, and
`validate_geometric` passes. `validate_pseudomanifold` escalates.

**The witness**: the outline (x, y; all sides straight)

    (-0.09511757600196168, 0.022729416677557235)
    (-1.8461139001591431, -0.14841357256750462)
    (-2.3491994078362692, -1.4061277312350928)
    (-1.3054055548965533, -2.393963311973661)
    (-0.9928617907645657, -2.492026235417993)
    (0.18602550766610423, -1.8479539374558522)

extruded from z = -3 to z = 0, its whole top rim filleted at
0.49895274251596844. Two bands' trims stand about 0.0002 apart there. At ε
1e-9 it says `CensusEscalated` for an edge against a face, with the margin
8.822691952579375e-9 in the band (1e-9, 1e-8), predicate
`topo::CensusRead::CurvedResidual`. The chamfer of the same size passes.

**Reach**: a size close under the largest that fits, and the reader is told
that it could not be decided, not that the body is wrong. One body of 20,600
drawn scenes.

**What is not known**: whether 8.8e-9 is a distance that the two really have,
an edge of one band beside the other's face, or a residual that the reading
leaves.
