# Review: the pen is the last written coordinate and what was added since (PR 12468)

You are one of two reviewers, and neither sees the other's report. You are
on a machine of your own. Review the frozen head that your dispatch names.
Push only to the branch it gives you, your report and your probes. Comment
nowhere on GitHub.

**Read in full:** `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md`,
`docs/prompts/ci-and-merging.md`, `memories/review-and-dependency-policy.md`;
then the PR's body and comments, `docs/PATHS-DESIGN.md` §2, and
`analysis/lever-drawn-corners/README.md` on its branch.

**Claims to falsify.** They are the author's and the orchestrator's beliefs.

1. No corner of an outline is worse off than on main by more than a last
   place, whatever the steps: look for a drawing where it is. The survey
   drew nearly level outlines folded back by turns, and a few with real
   corners. Draw what it did not: large arcs, fillets, many small steps off
   one written number, a pen far from its last written number, cancelling
   displacements, coordinates of very different size.
2. A swept arc's displacement by its chord is right at every sweep, near 0
   and near a full turn too, and at `Interval`, `Dual` and `Sym`.
3. Only `pose.rs` sees the two parts, and no key, equality or junction check
   depends on them. One decision does: a leg until a coordinate reads its
   gap from the sum, and three gates decide on it. Is a different answer for
   two programs at one stored corner only ever rounding at a band's edge?
   Try to get a refusal, or a build, that is plainly wrong.
4. At `Sym`, a swept arc's end radial is no longer the zero form, and is
   decided zero through the registered end. Does anything lose a proof by
   it, or pay for it in time?
5. At `Interval` no enclosure misses its member, and no box is wider than
   main's by more than the PR says. Derivatives at `Dual` are main's, to
   rounding.
6. Each golden that moved is explained. The body says that the new fillet
   value is the farther of the two from the exact one: check that it is
   within one last place, and that nothing larger hides behind it.
7. The new rows can fail. Plant faults in the pen, the chord and the gap.
8. The body and the filed rows claim no more than was measured.

**Use it**: write real outlines through the public API (`pncad`, as the
demos do), build solids from them at ε 1e-9, 1e-6 and the least ε, and
say what that showed.

**Run** what only a reviewer would: probes, comparisons with the merge base,
planted faults. Not the suites that the gate ran, but look its run up.

**Report**, at most 150 lines: a verdict (APPROVE, APPROVE-WITH-FIXES or
REQUEST-CHANGES), findings as MAJOR, MINOR and NOTE, each with a `file:line`
and a confidence, then `## Style` as the style brief says. Commit it as
`reviews/PR-12468.md` on your branch, and send the orchestrator (the session
that created you) the verdict, the MAJORs and the commit.
