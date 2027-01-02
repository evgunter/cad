---
id: a-verdict-on-a-piece-of-a-cut-in-face-is-not-respelled-to-the-operands-face
kind: issue
title: A judgement whose operand was cut in hands on its glue verdicts under the cut body's keys, while its rows are respelled to the operand's
status: closed
opened: 2026-12-26
priority: P2
cost: M
closed: 2027-01-02
pr: 11536
---

Found **by reading only**, while the pairs that never meet were handed on
beside the verdicts. No run has shown it.

A sphere operand that holds a crossing in its open interior is cut along
meridians, and the pair Boolean runs again on the cut body
(`crates/topo/src/boolean/ops.rs`, `reenter_cut_in`). The result is then
respelled to the caller's operands: `respell_through_cuts` rewrites the
coincidence rows, and nothing rewrote the glue verdicts
(`BooleanBody::verdicts`). A verdict on a face that a cut
minted would keep a key that the operand does not have.

**What would follow.** An n-ary fold takes the judgement's verdicts and finds
the row of each by its two faces (`crates/topo/src/boolean/nary.rs`,
`verdict_row`). The row is respelled and the verdict is not, so the search
finds none and panics, or a later step looks up a face that is not there.

**What was tried.** A ball resting in a spherical pocket under a roof that it
pokes into, in four poses, as a pair and in a fold with a far cube: one pose
builds, with its verdict on the operand's own face, and three refuse at the
pair before the question arises. So whether a verdict can land on a cut's
piece is open.

**Done** when either a pose reaches it and the verdicts are respelled where the
rows are, or an argument beside `reenter_cut_in` says why none does.

## Closed (2027-01-02, PR 11536)

The verdicts are read back where the rows are, and so are the pairs shown
apart (`BooleanBody::parted`), which had the same gap. One function,
`BooleanBody::respell_face_pairs`, does it, and both doors that state a result
over other operands call it: `reenter_cut_in` and the cut by a tool of several
solids (`material`'s `restate`).

At the second door the gap was real: a cut named its pairs shown apart by the
fused tool's faces, beside a row that said the same two faces meet
(`boolean::glued_pair_rows::two_pieces_of_a_tools_face_read_back_to_one_pair_and_its_row`).
At the first, no pose is known that puts a verdict or such a pair on a cut's
piece, so no row holds that call.
