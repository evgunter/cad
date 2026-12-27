---
id: a-shell-wholly-on-part-of-the-others-shell-refuses-coincident-shell
kind: issue
title: A solid whose whole shell lies on part of the other's one shell refuses CoincidentShell
status: open
opened: 2026-12-27
priority: P2
---


**The document**: a plate less a square hole, and the unit block standing on the hole's mouth, which it meets along the
mouth's four sides. Their union is one shell. Met with the block again, it refuses. Pinned by
`on_verdict::a_shell_on_part_of_the_others_shell_refuses` (`crates/topo/tests/`).

**How often.** 24 of 84,420 operations of drawn lumps and plates with their own operands, in 4 of 3,000 documents, each
of them this pose.

**Why.** Every face of the block rests on a face of the union, so the block has no side of it to read, and that is right.
A shell is `On` another only where the other lies back on it (`boolean::shell_witness`, `check_mutual`), and the union's
shell has the plate's faces besides.

**What a cure may be.** The union's shell comes apart at the lines where it touches itself, into the block's faces and the
plate's. Read as two, the block's part is `On` the block.

**Done when** the four operations answer.
