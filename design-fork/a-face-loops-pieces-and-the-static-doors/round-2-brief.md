# Round 2

Both first reports are in this directory: `A-round-1.md` and `B-round-1.md`. You know which is yours.
Read the other in full. `docs/prompts/designer.md` still binds you, and you still change nothing.

You agree on: the loop is one written step whose pieces only the body states; the static readers answer an
upper bound and never refuse for it; the step id is in a piece's name; the hole's read sits in the loop
entry; each piece is lowered on its edge's own carrier with a smooth joint declared before it; and a hole's edge
that has been divided still says which hole, while all that is left of it lies in one. Do not argue these again, unless
the other report gave you a reason to doubt one.

You differ on these. For each, say what you now recommend, what moved you (an argument or a fact, named), and
whether your own argument was answered:

1. **What a piece's name cites**: the edge's line, with a stretch only where two pieces share it (A), or the
   edge's own table name, with the sweep's table carrying over the face body's record of shortened edges (B).
   Check against the code what each needs, and what each does past a union, a fillet and a shell, where that record may not
   exist, and to a selection of a wall whose source edge is shortened and later divided.
2. **What a corner's name cites**: the two pieces it lies between (A), or the body vertex's own name (B).
   Work through: a fillet at that corner; a loop of one closed edge; a loop of two edges; an edge at one end renamed.
3. **The stored type**: a separate entry enum for a profile's loops, with the block lifted out of
   `LoopProgram` (A), or a variant of `LoopProgram` (B).
4. **A straight side of a face's loop as a revolve's line**: not writable for now (A), or writable, with
   straightness answered at evaluation (B).
5. **A cusp in the face's loop**: lowered as `.cusp()` (A), or refused for now (B).
6. **A run of pieces on one carrier**: its spelling, along the walk (A) or as a set in name order (B).

Also say, for each of the six, whether it needs Ev (it binds later work, or changes ratified text) or is the
build's own choice. At most 100 lines, to `round-2.md` in your private directory, and as your final message.
Do not name your model.
