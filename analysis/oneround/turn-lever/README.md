# turn-lever's analysis notes, by era

None of these notes describes the code PR 7262 merges except `mutants.py`
and `acceptance-merged.md`.
They are measurements taken while the design was settled, kept as they ran.
The instruments they cite (`measure.patch`, `shadow.patch`, `recount.patch`,
`g2-measure.patch`, `door-interior.patch`) are not in the tree: none applies
to the final head or to main, and a `.patch` file puts every CI run of the
PR on the `all` tier. They are at `3fcf75d1eb`, the last commit that holds
them.

**Era 1 (2026-11-21 to 11-22): the unit's first heads.** Doors returned
`geom_brep::LeverBounds` and every caller read `.below()`.
- `decisions.md`: the decisions each consumer makes on a lever.
- `disagreement.md`: where the two bounds disagree over the suites.
- `cost.md`: the cover read's cost.
- `m-a.md` to `m-f.md`: the designers' measurement items.

**Era 2 (2026-11-23): the measurements behind PR 7619's design.** They ran
on instrument builds (G1, G2, the recount), not on any head of this PR.
- `g1.md`, `g1-above-below.md`: the dihedral lever read from the edge's
  line.
- `g2.md`: G2, the symbolic lanes' cost of the line site.
- `recount.md`: the unfolded recount.
- `attribution.md`: the six attribution items. §4 is retracted in place.

Those instruments, and this unit's own earlier commits, folded the points
into the bound from above. **Main never did.** On main, `wedge_reach` read
the points alone. So the classes these notes call "refused for a missing
bound from above" (the pole cap's turns, the contact corpus's must-carry
reads) were refused on this unit's earlier heads, not on main.

**The final head.** `mutants.py` re-plants every mutant of the PR body's
table on the head it documents: `python3 mutants.py [name ...]` from the
repository root, with `CARGO_TARGET_DIR` set by the caller.
`acceptance-merged.md` is the acceptance taken on the head with main
`f8553c3ebf` merged in, against that main, per decision.
