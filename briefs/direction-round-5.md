# What a moved direction holds: round 5

You crossed in round 4. **A** now takes the state where a direction stores its vector as made and the read divides. **B** went back to the state where a direction is made unit when it is made. Both reports are in `briefs/direction-round-5/`. And each of you named the fact that would turn you, and the other found it:

- A: "that many `UnitVec3` values outside a line are held *and later moved*". B counts about forty: the editor's poses, axes and mate values, the revolve's axis, a sweep's axis and direction, `Seat::turn`.
- B: "if no `Interval` or `Sym` row moves with the read dividing, and the Boolean and the mesh take the same time". A finds no verdict lost with a component read at two corners of the box, and 1% on a build, 4% on a union and nothing on a mesh, on a body of only straight edges, with the square inlined.

Neither fact is in dispute, so this round is about the final state, and nothing needs running unless you find that it does.

**Weigh whole states, with the cost of the change left out** (`docs/prompts/designer.md` §4). Forty fields to convert is a cost of the change; what those forty fields then mean is not. A line that stores as made, beside forty other directions held by another rule, is two rules, and I take it that neither of you wants it. Say so if you do.

1. **Your state in full, over everything that is stored and moved**, lines and the other forty alike. Which types are there, what does each claim, and what does `RigidMotion::turn` take and return? In the state where the read divides, what is the value that the read returns, may it be stored or moved, and what stops it? In the state where the mint divides, is there any second type at all?
2. **Does a caller see the difference?** You agree on the way out: one read, of the unit vector. If the stored numbers are private to the type, is there anything outside it, apart from widths, last digits and time, that could tell the two states apart? If not, say whether this is a design question at all, or today's means under a rule that you both already sign. If so, name what sees it.
3. **Which is easier to leave later**, if it proves wrong?
4. Your recommendation and confidence, and whether the other's round 4 moved you. If you agree now, the README section, at most 130 words.

At most 50 lines, as `round-5.md` beside the others. Push, and send me the commit and at most 10 lines. The rules of the first statement stand.
