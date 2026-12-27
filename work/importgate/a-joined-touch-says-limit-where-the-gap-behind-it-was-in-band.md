---
id: a-joined-touch-says-limit-where-the-gap-behind-it-was-in-band
kind: issue
title: JoinedTouchUnsettled says no tolerance helps where the pair behind it was only undecided
status: open
opened: 2026-12-27
---


`BooleanError::JoinedTouchUnsettled` takes its standing from the operand's census
finding alone (`crates/topo/src/boolean/mod.rs`, `refusal`), and is
`Refusal::Limit` where that finding is a definite touch. The refusal needs a second
thing too: a pair of faces that nothing parts in the result
(`crates/topo/src/boolean/ops.rs`, `settles_the_pieces_it_joins`). Where the
finding is at other cells, and that pair's gap was only in band, a tighter
tolerance would part the pair and the operation would build. "A limit" is then
wrong.

Read from the code; no test shows it. A pair of planar faces is in band from 5ε to
14ε apart (PR 11878; 25ε to 34ε before it).

A parameter drive is not misled. It reads the escalation that the pair leaves on
the node's log before it reads the refusal, and splits its box
(`joined_faces_over_a_box_across_the_bound_say_a_smaller_box_may_part_them`). The
readers misled are those of the error's standing alone.

**Way out**: `UnpartedFaces` keeps the escalation its reading left, and the
refusal's standing is that margin's where the finding is not at the pair's own
cells.
