# Measurement: two valid bodies refused on a budget where faces leave a shared edge at a sine of 5e-5

You are a measurement lane of the EMBED program (`work/embed/`). You change no
kernel behaviour and open no PR. Your deliverable is numbers, a trace, and
evidence written into two item files.

Standing discipline: `docs/prompts/implementer-discipline.md` (read it in
full). Long jobs `setsid`-detached and polled in the foreground; your own
`CARGO_TARGET_DIR` outside the worktree (`/home/user/notch-trace-target`);
gate-profile builds with `CARGO_BUILD_JOBS=3`, one heavy build at a time (two
lanes lost runs to the OOM killer today). Every timing quoted with its cargo
profile. Timestamps from `date -u`.

## The rows

- `work/embed/a-mirrored-revolved-notch-spends-the-pair-budget-between-its-plate-and-its-flat-cone.md`
  (P1, unpriced): the revolved notch mirrored across a generic plane, pair
  `S`, `P` → `Refused(Budget { Pairs { 65536 } })` at ε 1e-9 and 1e-12.
- `work/embed/a-clear-plane-tongue-whose-faces-leave-a-shared-edge-at-a-sine-of-5e-5-is-refused-at-depth.md`
  (P1, unpriced): the clear tongue's pair `A`, `B`, and the revolved notch
  turned (and mirrored), pair `P`, `T` → `Refused(Budget { Depth { 40 } })`.

Both say "not traced: the cell chain that spends the budget is not recorded".
Fixtures: `crates/topo/src/revolved_notch_bodies/` (on main since PR 8554) and
`the_tongue` in `crates/topo/src/near_run_bodies/rows.rs` (on
`origin/embed/near-run`; a scratch copy reproduces on main, as the rows say).

## What is asked

**1. The verdicts on four trees**, each merged locally with `origin/main` (say
the two shas of each merge; do not push the merges to those branches):

| tree | what it changes at these pairs |
|---|---|
| `origin/main` | the base |
| `origin/embed/wedge-clears` | between faces that meet, distance only clears; a routed pair (plane faces, line edges) |
| `origin/embed/near-run` | each boundary part is asked its distance to the other face, in place of a run times a sine |
| `origin/embed/no-run-gate` | near-run plus: no run gates a cell's certificate |

For each tree: the mirrored notch's `S`,`P` and `P`,`T`; the turned notch's
`P`,`T`; the clear tongue's `A`,`B` at the row's five settings; and each whole
body. Both scalars, ε 1e-9 and 1e-12 (1e-6 once, as the control that reads
`Embedded`). Per reading: verdict in full, splits, pairs, wall time. If a
merge conflicts in a way you cannot resolve mechanically, say so and measure
that branch's own head instead, naming what it lacks.

If a tree does not hold a fixture, carry the fixture as a scratch copy on your
probe branch (test code only) and say so.

**2. The cell chain, on main and on the newest tree that still refuses.** For
one refused reading of each kind (`Pairs` on `S`,`P`; `Depth` on `P`,`T`; the
tongue's `Depth`), logging only:

- which cell pairs split to the floor or exhaust the pairs: where they sit on
  each face (chart box, and the 3-D distance from the shared edge or arc and
  from its end vertices);
- for each of those cells, which reading declined it and why: the name of the
  function that answered (the departure, `present_plane`, the pencil, a part
  reading's ask, a cover's near distance…), the quantity it compared, its
  enclosure, and the threshold;
- the geometric fact underneath, stated as a number: the least angle between
  the two faces along the shared edge, the true separation of the two faces
  at the stuck cells (is it above ten bands? above one?), and whether the
  stuck cells shrink towards a point (a vertex, an end of the arc) or stay
  along a curve;
- whether a cell at the floor is one the reading *could* decide with the
  information it has (true separation over the band, proved by a bound the
  code computes but does not use, or computes too loosely), or one where the
  body really is within the band there. Say which, with the number.

**3. What separates the poses.** The same body as built, a hundred units out
and at non-dyadic coordinates is `Embedded`; turned or mirrored it is refused;
at ε 1e-6 everything is `Embedded`. Find the first reading whose answer
differs between the as-built pose and the mirrored one on the same cell
(same chart box), and say what in it depends on the pose: a rounded enclosure,
a plane no longer axis-aligned, a re-derived pcurve, a different cut. The
mirrored row also says the body's rows are "re-derived by the finish": say
whether the mirrored body's stored geometry differs from the as-built body's
by more than the mirror (edge parametrisation, pcurve kinds, seam placement).

**4. One sentence each, not a design**: for each refusal, is its cause (a) on
ground one of the three unmerged branches already changes, with the verdict
that branch gives; (b) a reading that is loose where a tighter bound exists
in the tree; (c) a real near-contact the contract says to refuse (then the
row is not a defect; say what the body's true least clearance is); or
(d) none of these, described.

## What you write

- Probe branch `embed/notch-trace-probe` off `origin/main`: logging and
  `#[ignore]`d reproduction rows only, each with its run command. Push as you
  go. No change to what any reading returns.
- Evidence appended to the two item files under a dated heading (a table of
  part 1; the trace of part 2 in ten lines or fewer each; part 3's finding),
  and each row priced (`python3 scripts/work.py set <id> cost=E|M|H`) with one
  sentence saying what decided the price. Commit those two files on the probe
  branch as their own commit, `python3 scripts/work.py lint` green; I carry
  them to main.
- If you find a defect that is not these rows', file it on the slate of the
  program that owns the ground (`python3 scripts/work.py territory --files -`;
  grep that directory first) in the same commit, and name it in the report.
- A report to me, 100 lines or fewer, by message to the session that
  dispatched you: parts 1–4 in order, what you ran and did not run, the probe
  branch's head. Lead with part 4's two sentences. Then stop; do not poll.

If a premise above is wrong on the tree, say so first and do not build on it.
An interim message after part 1 (the table alone) is wanted as soon as you
have it: it decides whether the two rows wait on a branch in flight.
