# Review of PR 10588, "A pipe of two nearly equal bends comes back through STEP", at `4b7d32ab37`

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 3 MINOR, 5 NOTE, 9 style.

It does what it is for. Every pipe that I could sweep from nearly equal bends
comes back at the ε it was built at, twice. No file with its arcs stated the
usual way imports on the base and refuses, or changes, on the head. One rare
file does refuse now: a joint whose two arcs name the walls in opposite orders
is still built on two circles, and the new reading puts them further apart
(MINOR 1).

"Base" is the merge base, `a2fae8619e`. Each side was built in its own target
directory. ε is 1e-9, 1e-6 and 1.37e-12 unless said otherwise.

## Findings

**MINOR 1. The arcs of one joint do not answer alike when they name the walls
in opposite orders, and a file that imports on main refuses for it.**
`crates/step-import/src/build.rs:1314-1351` (`pipe_joint`),
`crates/geom-brep/src/section_circle.rs` (`shared_section_circle`,
`section_circle_at`). Sure. DEMONSTRATED.
Both readings take the first ring torus of the pair as the one that holds the
circle, and an edge's pair is in the order of its two half-edges. If one arc of
the joint is stated the other way round, with its uses flipped to match (a
valid file), its pair is swapped. So each arc stands on the other wall's circle.
- Rings 1 m and 1.5 m, the second bent toward azimuth 2, moved 0.9 ε along the
  pipe: imports with both arcs one way round, and refuses with one flipped
  ("whether two parts of the body touch is undecided"). The base imports both.
  The same at all three ε, at declared uncertainties of 1e-9 and 1e-6 m, and
  with the arcs written as splines.
- The base has the two circles too, 0.90 ε apart. On the head they are further
  apart: 0.47 ε against 0.40 ε for the same file moved 0.4 ε.
- 500 random joints within ε: one more such pose (rings 0.56 and 1.64 m, 0.91 ε
  along), again at every ε.
- In my table of joints (560 flipped files per ε) the base always answered a
  flipped file as it did the plain one; the head differed for 4. In the random
  set (1,000 per ε) the base differed for 2, 4 and 0, and the head for 4, 6, 2.
It is MINOR because it needs a wall nearly ε off and arcs stated opposite ways.
It does falsify claims 2 and 5 as written.

**MINOR 2. `shared_section_circle` still answers by the order of the walls**, and
the row that asks for both orders to answer alike is closed.
`crates/geom-brep/src/section_circle.rs:296` (the choice among three products,
and the doc of `shared_section_circle`). Sure. DEMONSTRATED at the function.
Between two rings of unrelated sizes, the second tipped 0.1 to 0.95 ε at the tube,
the two orders gave different answers (a circle against undecided or none) in
129 of 1989 poses. Where both gave a circle, the two stood up to 44 ε
apart along the pipe. `section_circle_at` never disagreed in 60,000 poses. The
importer is mostly saved by it: I found no file that this alone refuses. The PR
says that the choice stays, "for the walls' own place only", and that both
orders are "tested on the reading". That test has exact walls and small leans.

**MINOR 3. The disclosed tips that still refuse have no row.**
`work/importgate/a-pipe-of-two-nearly-equal-bends-does-not-re-import.md`. Sure.
BY-INSPECTION. The row's done-when is that "the second table's files join", and
that table holds 5 m at 0.9 ε. The refusal looks true to me (claim 7 below), so
what is owed may be a sentence in the row rather than work. As it stands, the
row is closed with one of its files refusing, and only the PR body says so.

**NOTE 1. A coarser declared uncertainty refuses nearly equal pipes of ours, on
base and head alike.** DEMONSTRATED. At ε 1e-9, with the uncertainty rewritten to
1e-8 m, 13 of 353 refuse; at 1e-7 m 47, at 1e-6 m 62. The messages at 1e-8 and
1e-7 m are the snap catalogue's or the one-record reading's, in the band, before
this PR's code decides. At 1.37e-12 more refuse, most of them at an edge's end
that no longer certifies. I think the catalogue makes the two tori coaxial and
the far end moves; I did not trace it (likely). No row that I know of has it.

**NOTE 2. Reading the walls' own circle at the file's band is right.**
DEMONSTRATED. I suspected it, and read it at the run's band instead: no native
pipe changed, and two stated files that import now refused.

**NOTE 3. One branch of `pipe_joint` has no test.** `build.rs:1345-1349`, the
undecided stated circle that falls back to the walls' own. DEMONSTRATED: with it
removed, all 13 bent-pipe tests pass at 1e-9 and 1.37e-12. It also reads the arc
and not the whole circle, against the function's doc.

**NOTE 4. "Two bends, along" at 3 ε is no longer tested either way.**
`a_bent_pipe_round_trips.rs`, `a_wall_off_its_neighbours_section_circle_refuses`.
BY-INSPECTION, sure. The PR body says that they join now. No row asserts it.

**NOTE 5. A tipped bend's refusal can say nothing of the miss.** DEMONSTRATED. At
5 m into 0.3 m, tipped 0.9 ε, the head says only "a built spline carrier whose
end does not project onto it". The base named the joint.

## The claims

| claim | answer |
|---|---|
| 1. every such pipe comes back | **Holds.** 11 values of d from 1e-11 to 1e-2 m; tube/ring 0.25/1, 0.02/1, 0.9/1, 0.05/0.3, 0.25/7.3, 0.25/60 m; one side, short, larger first, S-bend, three in a row, there and back, a hair out of plane, out of plane, a line between; two splits. All that the sweep builds import with their census and volume, and again on a second trip: 732, 810 and 817 at the three ε, of which 73, 0 and 427 are new. |
| 2. one circle for all arcs | Holds for arcs stated one way round, as circles or splines. **Fails for one stated the other way round** (MINOR 1). Two arcs only; I ran no joint split in more. |
| 3. the wall with the longer arm | **Right, as far as I can break it.** Against the first wall, the other wall or the shorter arm, at ε 1e-9, it imports 5, 18 and 22 files that they refuse. The only file they win is MINOR 1's. For a turn of θ the circle leaves a bend's own row by θ times its ring, so the larger ring needs it more (by inspection). At equal arms it takes the first wall, so there it follows the order. |
| 4. within ε of both walls | **Holds.** 60,000 random pairs, both orders: no circle over 1 ε off either wall, at 1e-9 and 1.37e-12. The refusals I read give the distance that I had put in, but for NOTE 5. |
| 5. no file that imports on main refuses or changes | **Holds for 4,928 stated files at each ε**, uncertainties 1e-9, 1e-8, 1e-6 and 1e-4 m: none differs that imports on the base, and 88, 110 and 64 are new. Also for 500 random joints with their arcs one way round. **Fails for MINOR 1's two poses.** Tapers included: none changed. |
| 6. `PlacedCircle` is only a candidate | **Holds**, by inspection. Import asks its circle where it lies, and only `shared` decides. `pipe_joint` places it at the printed joint, and does not ask whether the edge lies on it before it asks the walls; `on_description` asks that afterwards. |
| 7. the disclosed exception | **A true refusal.** Tipped 0.9 ε at a 0.3 m ring, the bend's far outer rim stands about 1.5 ε off the stated edge (my arithmetic). At 0.7 ε it is about 1.2 ε. |

## Style

Q1 to Q8 were all exercised. **Bold** marks the ones that matter most.

1. **Away from the P1 row's one function, on balance** (Q1).
   `section_circle.rs` (`section_circle_at`), `build.rs:1318`. It adds a seventh
   function to the question of which curve two walls share, and a new order
   among readings in import: the walls' own, then the stated one, then the
   walls' own again on two of its three answers. What moves toward the row is
   that it returns a candidate and not a decision, as `crossing_section_circles`
   does. Sure.
2. **Two functions in `build.rs` do one job** (Q1). `section_circle`
   (`build.rs:1022`) and `pipe_joint` (`:1314`) each ask whether the printed edge
   lies on a placed circle, and then whether the walls share it. One reads the
   arc and the other the whole circle. One separates a clear miss from an
   undecided one, and the other does not. If the arcs of a joint must be read
   alike, that seems as true of a taper's joint or a ball's. Likely.
3. **Which wall comes first is an unstated input** (Q2, Q7). "The first ring
   torus of the two" is in `section_circle_at`'s doc as a detail, and nothing
   says that the answer depends on it. MINOR 1 and MINOR 2 both come from it.
   Any reading that starts with `(Some(bend), _) => (bend, b)` is worth the same
   look; there are three in the file. Sure.
4. `pipe_joint`'s doc says that both readings are "of the printed circle ... and
   not of the arc". The last arm reads `on(spec, &circle)`, which is the arc
   (`build.rs:1347`) (Q4, Q5). Sure.
5. `on_description(..).is_ok()` (`build.rs:1333`) drops an undecided reading as
   if it were a miss. That may be meant, since the stated circle is asked next.
   It is not said. Likely.
6. `shared_section_circle` returns a decided circle and its two siblings return
   a `PlacedCircle` (Q1, Q7). So a caller that wants to ask its edge first can do
   it for two of the three. Likely.
7. `kept`'s rule is explained by `arm`'s doc, and a reader needs both and the
   chart's row to follow why a turn is a length at the ring (Q2). No unit test
   holds it: with the shorter arm, all 9 section-circle unit tests pass and only
   the import tests fail. Sure.
8. `a_pipe_of_two_nearly_equal_bends_comes_back` asserts that at least 4 of 7
   sweep (Q3). A sweep that started refusing one more of them at 1e-9 would pass
   unseen. Unsure whether that is this test's to say.
9. The `[build]` header sentence "or, where the surfaces do not place that"
   (`build.rs:21`) is hard to read, and `PlacedCircle`'s doc still says "two walls
   cross along", which is not what a pipe's joint does (Q5). Sure.

## Deviations

Reported: the tips that refuse, the three moved expectations, the choice among
products that stays, the red gates, the draft. Silent: the order of the walls
(MINOR 2). `SectionCircleRead::Circles`'s doc still names only "the other wall's
axis or a tangent".

## Hosted run and gate

The PR is a draft, so the hosted run on this head ran the change filter only;
its "gate ok" says nothing of the tests. The local evidence in the body covers
step-import and the section-circle units. I repeated neither suite in full. The
gate has still to run once it is ready. It merges with `main` at `afb2b8ffc1`
without a conflict.

## What I executed

- `import-probes.patch`: `r88_native`, `r88_stated`, `r88_odd`, `r88_random`, on
  head and base at three ε. My first spread measure counted the walls' own rims
  and reported false distances; I corrected it before I used it.
- `section-fuzz.patch`: 60,000 pairs of walls, both orders, at 1e-9 and 1.37e-12.
- `mutants.patch`: eleven mutants behind an environment variable. Ten are caught
  by the bent-pipe or section-circle tests, one survives (NOTE 3). The direction
  mutants ran on about half to two thirds of the random files, at 1e-9 only.
- The PR's 13 bent-pipe tests and 9 section-circle units, at 1e-9 and 1.37e-12.
- Not run: clippy, the full step-import set, other crates' suites, the docs gate.
