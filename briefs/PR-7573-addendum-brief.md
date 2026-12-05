# PR 7573 — the addendum: the merge of main and the delta-fix pass, at `56f3ec37d053897e1893110b6f862d55d402e99c` (2026-12-05 03:30Z)

Your delta review was of `c58b8f5294`. This is the short addendum
that brief promised. It is the same file for both reviewers; you
still work apart. Read no branch under `analysis/`; of PR 7573 only
its description and check runs; nothing of PR 7615, PR 8033 or PR
8233. `crates/mesh/README.md` on main, including what PR 7592
decided, is the tree's text and you may read it. Commit, push and
post nothing. Your report names no model. Everything below that the
implementer "says" is its claim: verify, do not trust.

Your container has probably been rebuilt since 12-02. Say what you
had to rebuild.

**The head.** `git fetch origin tesslane/join-split main && git
checkout --detach 56f3ec37d053897e1893110b6f862d55d402e99c`. The main
it holds is `080fefddfef6` (second parent of the merge
`cd36a9bf2ce`): the base for every differential. Since
`c58b8f5294`, first-parent, oldest first:

- `c60dadad365` a merge of main; `65b3569ea23` the rows read main's
  `Radius` and the `face_surface` `Result`
- `90b027c0f55` the memo key folds a lone-vertex ring as a loop with
  no edges; both doors answer alike
- `636ac80deeb` corners travel whole; `point_at`'s range is a test;
  the census refuses a side used past twice; a natural body's pieces
  are read
- `e8f4d0b640a` **a wider trigger (a curved face splits a side held
  by one face), built in place of the pair trigger, and later
  withdrawn**
- `f1721f755e8`, `41763c66725`, `ce986dd15f1`, `c94f09ebc63` rows
  and names
- `cd36a9bf2ce` a second merge of main (`080fefddfef6`);
  `9960d748070` the rows read main's `RingTorus`, `SpindleSheet`,
  `HalfAngle`
- `a2d3b83f0f9` **the pair trigger restored in the census; the wider
  form's pins re-taken; the cap row's three-face cell asserts what is
  owed; the family filed**
  (`work/tesslane/a-thin-cap-clipped-by-a-third-face-meshes-nearly-flat.md`)
- `12120eacda3` `every_lane_reads_the_pieces_of_its_split` reads
  each face's pieces on its own row (the bored ball at δ 0.02)
- `0ac014e78ff`, `56f3ec37d05` tracker only

## What I ruled between the two heads, for you to attack

Both delta reviews raised the three-face family (a thin cap that also
meets a third face meshes positive but nearly flat). Three things
followed, and each is a judgement of mine, not the implementer's.

**R-A. The pair trigger as you reviewed it stays; no wider form
lands.** Two wider forms were built and measured (in the family row:
H1, V2, V3). Each cures the family and each costs: H1 +160% plane
triangles and eleven rows red; V2 and V3 +7.0% over `sweep`'s meshing
modules. The owner has decided on main that `tessellate` owes
distance and a closed manifold, not volume ("δ does not bound
volume", `crates/mesh/README.md`), after these nearly flat caps were
put to them. So the family is filed at P2 and does not block this
unit. Attack: is the family row's table true; is anything in the
family refused, non-positive or open (that would be a defect, not
the family); did withdrawing `e8f4d0b640a` leave anything of it in
the tree.

**R-B. Condition (c), "about 1% of triangles added", is exceeded on
`sweep` and I let it stand.** On this head, trigger on against
trigger off: `mesh` +0.01%; `sweep`'s meshing modules **+4.94%**
(414,888 of 8,399,380), 0 outcome flips. The implementer says
plainly that 414,608 of those are on four rows where the trigger-off
mesh was already sound (volume share 0.802 to 0.807 on the lens
rows): `spheres_crossing_off_every_edge`'s
`a_circle_beside_a_pole…` (+243,884) and
`a_trimmed_face_cut_beside_its_pole…` (+169,500), and
`bisector_nodes::slanted_bores…` (+1,224). Without that one module
the figure is +0.026%. The reason given: those lens faces are laid
on a shared circle of 16,001 and 31,430 chord points where the arm's
cap asks 8, because the trimmed sphere arm chords a circle passing
5e-7 from a pole as finely everywhere as its approach to the pole
needs; main lays the same points, and against main these rows LOSE
104,178 and 66,956 triangles. That density is an open P1 row
(`work/tesslane/a-tilted-circle-near-a-sphere-pole-refuses-at-the-sphere-arm.md`).
I read the condition on its purpose (the trigger must not tax
ordinary bodies) and held it met; its letter is not. Attack this:
reproduce the two lens rows off and on; say whether "already sound,
for nothing" is true; say whether a body with no near-pole density
pays more than about 1%; and say whether you would merge on it.

**R-C. Two earlier judgements of mine were corrected by
measurement**, and the PR description says so: the wider trigger
(`e8f4d0b640a`) was built on my ruling and withdrawn when it failed
the overhead line; and my first account that the foot is what
recovers the lost bodies was wrong (with the pair trigger on, the
chart midpoint loses none either). If the description still
overstates either, say so.

## Claims to falsify (each briefly; this is an addendum)

1. **The restored trigger is the one you reviewed.** `join::census`
   on this head against `c58b8f5294`'s: the same rule, with only
   the delta-fix changes (corners whole, the side used past twice
   refused typed). Nothing of the wider form remains.
2. **The delta-fix list, item by item** (the PR description lists
   them): done as said. In particular the corner-order mutant (two
   chart corners swapped: said to red 14 rows now) and "pieces read
   on another face's row" (said to red
   `every_lane_reads_the_pieces_of_its_split` at the bored ball,
   δ 0.02, with `CertificateExceeded`, and to have been silent before
   because the cylinder and sphere certificates are one-sided). Run
   both.
3. **The lone-vertex ring through both doors** (`90b027c0f55`,
   `f1721f755e8`): the key folds a marker; ringed first then twin and
   twin first then ringed give the same bytes; two faces differing
   only by such a ring are two entries.
4. **The merges lost nothing.** Read the two merges' conflict
   resolutions. On the merged tree the unit's conditions hold as
   said: the 636-cell class 0 refused, 0 flat, 0 negative (least
   0.363); the bored ball nowhere refused or non-positive where main
   is positive; the three-face family unchanged (least 0.014).
5. **The moved lists against `080fefddfef6`** as the PR description
   gives them: `mesh` 13,874 calls, 27 outcome flips, every one main
   refusing where this head meshes; `sweep`'s meshing modules 3,805
   calls, 0 flips. Take your own differential on at least `mesh`.
6. **The cap row and the shell row on this head** pin what is owed
   and measured margins, not fits; the three-face cell asserts
   closed and positive and points at the family row; the three
   foot's-witness cells still refuse `FoldedTriangle` under the
   chart-midpoint mutant.
7. **The loft row's close.**
   `work/tesslane/a-line-rim-on-a-creased-loft-wall-does-not-mesh.md`
   is closed as cured on main by PR 7478: both bodies mesh on
   `origin/main` alone with `check_mesh` Ok. One run settles it.
8. **What ran where.** Hosted CI on this head is green on every job
   (it holds `080fefddfef6`; main has since moved and carries reds
   of its own that are not in this tree). The implementer's local
   list: `mesh` with the slow set 585/585 at ε 1e-9 and 1e-6, and at
   1e-12 three reds it says are red on `080fefddfef6` alone
   (`d9_mesh_goldens`' two rows, `perf1_torus_sizing`' sweep row);
   `sweep`'s meshing modules uncapped were still running when this
   brief was written. Check the three at 1e-12 on the base if you
   can afford one of them.
9. **Anything the pass broke that this brief does not name.** Read
   `git diff c58b8f5294 56f3ec37d05 -- crates/mesh crates/sweep/tests
   crates/editor-core work/tesslane` by commit, main's own changes
   aside.

## Report

At most 90 lines: **Verdict** (APPROVE / APPROVE-WITH-FIXES /
NOT-MERGEABLE-AS-IS / REJECT) on this head; R-A and R-B each
answered (agree, or what you would rule and on what measurement);
each claim held, corrected or falsified with what you ran; findings
as MAJOR / MINOR / NOTE, each DEMONSTRATED or BY-INSPECTION, with
file and name; the style questions you exercised on the delta, and
the three rubric scores if they moved; what you executed and what
you only read. Send any MAJOR the moment it is demonstrated, with
its source, and an interim if your runs pass 45 minutes. One build
chain at a time, built narrowly; a job that could outlive a 600 s
foreground call is launched detached with its output to a file and
polled; delete build output you no longer need. Send the report with
the `send_message` tool of the claude-code-remote server to
`session_01BJC3B1cF4p5C8uaoTcK91p`, then end your turn.
