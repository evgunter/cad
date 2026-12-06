# EMBEDCORNER: an acute two-line plane corner read without a cancelling bisector (implementer brief)

**Unit:** `work/embedcorner/an-acute-two-line-plane-corner-reads-its-ray-and-its-pieces-through-a-cancelling-bisector.md`
(P0). EMBEDCHART filed it and offered it to us, and the orchestrator has moved it to our slate.
**Branch:** `embedcorner/acute-corner-quadrant`, **off main** (not stacked on 8188/8195/8191).
**Review tier:** dual FULL (two reviewers). It changes the region a corner certificate signs over.
If the reading signs a region that does not hold the face's part, a crossing certifies.

**Read first, in full:**
- `docs/prompts/implementer-discipline.md` (binding), and `CLAUDE.md`.
- The unit's row: the witness, the three cancellations, what reads it, and why only where the
  corner's edge is shared.
- The adjacent row `a-plane-face-whose-every-vertex-lies-in-one-cell-is-read-by-no-presentation`
  (P2, also ours now, **not this unit**). It is where two of the seven witnesses refuse next.
- EMBEDCHART's trace and trial on `origin/embedchart/departure-planar-edge-measure` (1396c29519).
  It uses the switches `TMP_TRACE`, `TMP_RAY` (the ray from `t1 + t2`) and `TMP_QUAD` (one quadrant
  piece on the shared edge). Its harness puts the merged gate on (`embedgate/gate-measure`). Port
  what you need. The trial is a hypothesis about the fix, not the fix.
- In `crates/topo/src/injective.rs`, read in full:
  - `present_plane` (from :6110);
  - its two-line corner, `pieces`, `ray_inside` and the `SELF_INTERSECTION_CORNER` site;
  - `cone` and `coords`;
  - the `parts` rates per piece axis;
  - `present_quadrant`/`quadrant`, with `past_line` (PR 8433, merged), the nearest precedent for
    "a presented region that is a superset of the face's part".

## What to build

The row names three cancellations. Fix each where it lives, so that a corner decided convex and
acute reads at angles down to the band.
1. **Where the corner's edge is shared:** present ONE piece in the orthonormal frame of that edge
   and its toward-face normal.
   - Its zero is that edge's side.
   - Its extents are the cell's orthogonal projections on the two axes.
   - Its spike test is the cross product `to2·n1`, which does not cancel.
   - The corner must be decided convex and acute (`to1·to2 > 0`, each edge on the other's face
     side), as interval signs.
2. **Elsewhere:** keep the two-piece sector, with the ray read from `t1 + t2`, which does not
   cancel at an acute corner. Bound `x` and `y` by the cell's orthogonal projections, not by the
   oblique `(e, r)` solve.
3. **The sine** must be across the zero side, not along a piece axis that runs θ/2 off it. Say
   where the code reads it, and fix it, or show that 1 and 2 already remove it.

**The soundness argument goes at the site, once, findable by a stranger.** It must cover:
- the quadrant is a superset of the face's part of the cell;
- the quadrant's points past the other edge are off the face, yet every separator that signs the
  face signs them (they lie in the face's plane, on the same side of the shared edge). Prove this
  for every separator kind that reads a presented piece, not only the bisector plane;
- why only a shared edge: the row's `planes_through`/`wedges_apart` evidence, that the quadrant at
  a vertex shared alone throws away the wedge;
- the decide's strictness, and what a corner in band refuses as.

If the argument needs a design ruling, or a new ε concession the row says it does not need, stop
and report before building further.

## Rows and mutants

- **The witnesses.** The 5 `topo::all` tests the row names go green with the gate on. The 2 that
  refuse next must refuse at the P2 row's shape. Measure all 7 on your branch with the gate on, by
  EMBEDCHART's harness.
- **Unit rows** in `injective.rs`: acute two-line corners built directly, at interior angles from
  about 1e-2 down to about 1e-8 rad, both orientations, mirrored, with the shared edge either one.
  - Each reads apart where it should.
  - A row for each cancellation, pinning the old reading's failure.
  - A crossing control: a pair whose faces do cross near such a corner must refuse.
- **The control** `contact9_side_codes::a_near_coincident_pair_at_a_corner_refuses_typed` stays as
  at the base.
- **Mutants**, each at its real use site, each red by at least one row:
  - the quadrant on unshared corners as well (it must red the control);
  - the ray back to `u1 + u2`;
  - oblique coordinates;
  - the spike test read off the bisector;
  - the convex/acute decide dropped;
  - the sine along the piece axis.
  Put the table in the body.
- **Nothing certifies that should not.**
  - Run the census door on main before against after: Crosses byte-identical, and no ask moves to
    a refusal. List every ask that moves to Embedded, and explain each by this reading.
  - Run topo's `presentation_rows` and `margin_rows`, `contact9_side_codes`, `sliver_shell_role`,
    and mesh's `winding_rows`.
- Every new row passes at ε 1e-6, 1e-9 and 1e-12. Any ε gate on a row must be derived from the
  quantity the row pins, and the body states what each ε asserts (class logged 2026-12-06 15:20Z).

## Coordination

- A second lane is building the pinched-vertex reading in `present_plane`'s dispatch
  (`embedcorner/pinched-plane-vertex`). Keep to the two-line corner and its helpers. Whichever
  lands second merges main.
- The 8188/8195/8191 stack also edits `injective.rs`, and waits on Ev. Do not stack on it.
- When the PR opens, say on EMBEDCHART's log (`work/embedchart/log.md`, by union) that A is in
  build here, with the PR number.

## Mechanics

- The orchestrator has already moved the row onto our slate on main. In your first commit, set
  `status: dispatched` and `branch:` with `python3 scripts/work.py set`.
- Use the dev profile, and a private `CARGO_TARGET_DIR` and scratch directory outside the worktree.
- **Foreground rule, both halves:** never arm waiters or background chains for your own builds or
  tests. Launch any job over 600 s `setsid`-detached, and poll it in the foreground.
- **Identity:** commit as `git -c user.name=evgunter -c user.email=evgunter@gmail.com commit …`.
  That is the only identity that may appear in any commit, file or GitHub text. Do not name your
  model.
- Run `python3 scripts/work.py lint` before each push.
- Open the PR (not a draft) once it builds, with the build section at the top of the body: the
  three fixes, the argument's location, the mutant table, the census, and the witnesses.
- Report the head and the PR number to the orchestrator via send_message to `@parent`. Then end
  your turn.
