# The line hinge, cut down to the readers that still need it

Read `briefs/lane-rules-2027-01.md` on `lever/briefs` first.

**Your branch:** `lever/line-hinge-2`, cut from `lever/main-merge-2`
(@ `30ae6cd15ae`: main merged into the integration branch; it compiles,
and no test has run on it yet). Its base is `oneround/ev-definite-sign`.
Merge `lever/main-merge-2` in when it moves. A red there may be that
branch's: compare before you call one yours, and tell the orchestrator.

**What it is.** Two faces part along an edge only as far as the narrower one
runs across it, so that is the lever a dihedral is read at. PR 10486
(`lever/line-hinge` @ `56c7b091bf`) put this at every door that writes an
edge, and **is not to be merged**: Ev then ruled on PR 10745 that an edge is
legal where its two faces part, and only an operation that needs to know
whether it is a crease asks. RESTFRONT built that (PR 10868, on main).

**Read:** PRs 10486, 10745, 10868 and 7619, bodies and every comment (one
on 10486 says where PR 12237 moved `joinable`'s body); the item
`work/lever/a-dihedral-along-a-line-edge-is-levered-from-the-edges-line.md`;
`work/lever/a-declared-tangencys-parallelism-check-is-levered-at-a-curvature-arm-the-reach-never-caps.md`;
and the two reviews' branches, `lever/line-hinge-review-a` and `-b2`.

**1. Survey, before you build.** On your base, list every reader that still
decides crease, tangent, convex, concave or a side from a dihedral, and for
each: what it needs the answer for, what extent it levers at today, and
whether a body can get a wrong answer or a false refusal from it. The
candidates: readers that need a class for a decision of their own, the
slit's rider wall, the split's and the join's side readings at a vertex, and
`TangentJet::parallelism`, whose `Positive` arm takes `min(R, 1/|κ_rel|)`
(say there whether the boolean's contact table is capped too). Run PR
10486's table of profiles (`φ` at 0 to 19ε) and its list of new refusals on
your base first: what main cures already is not yours to build.

Report it in at most 100 lines: what is left, what you take from PR
10486, what you drop, and the cut into PRs. **If little is left, say so.** A
small answer is a good one.

**2. Then build**, without waiting for an answer unless the survey finds a
design question or a class of ordinary bodies that would newly refuse.

- **PR 7619's sentences** (approved by Ev) land with this. PR 7948's text
  narrowed its (B), so write the two as one and check that they agree, and
  that each is true of the code as it stands. What the code doesn't do yet
  is marked beside it as *Not yet*, with its row.
- PR 10486 opened a gap by which a boolean refuses by the order of its
  operands
  (`work/lever/two-doors-read-a-bound-from-below-off-a-boundary-that-is-not-yet-on-its-face.md`).
  Yours must not: run its two families in both orders, here and on the base.

**Tier:** dual (H). The orchestrator dispatches the reviews on a frozen head.
