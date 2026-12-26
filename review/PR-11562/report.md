# Review of PR 11562, "a spline edge covers the part of its curve its vertices stand on", at `31874cda21a`

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 2 MINOR, 6 NOTE, 5 style. Base is
main at `f003e78dec`. I built `dc4ecd2e4f6`; the head adds one tracker row to it.

The reading is right, and I found no wrong body. The fixes are small: a
second kind of file is newly refused and nobody is told (MINOR 1), and the
branch conflicts with `main`, so nothing hosted has run (MINOR 2).

"ε_in" is the file's own declared precision; ε is the run's.

## MINOR

**1. An edge with a crease knot just inside its end, on a spline that runs
past that end, imported on main and now refuses.**
`crates/step-import/src/knot_split.rs:105`. DEMONSTRATED, sure.
`spline_trim` takes the domain's own end where a vertex stands within the band
of it. Nothing does the same for a crease knot, so an edge that ends beside
one is split there into a sliver, and the sliver refuses.

I took the committed wedge, let its arc's spline run one or two spans past the
arc, creased it beside a vertex, and slid it. 720 files at each ε:

| ε | newly import | newly refused | the crease stands inside the end by |
|---|---|---|---|
| 1e-9 | 324 | 46 | 10 to 100 ε_in (0.1 to 1 µm) |
| 1e-6 | 240 | 0 | |
| 1.37e-12 | 300 | 115 | 0.01 to 30 ε_in; 16 at 5,000 ε_in (0.05 mm) |

- Most say that a length of ten bands "lies in the band"
  (`Reading::EdgeSection`), or that the march past the edge's end is undecided.
  Those are the readings of the P0 row
  `an-edges-section-is-cut-at-the-edges-own-end-and-refuses-at-some-bands`. I
  infer that it is one cause and did not trace it.
- At 1e-9 a crease up to 1 ε_in inside a vertex refuses as well, down to
  1e-6 ε_in. Main refuses those too, for another reason.
- A crease exactly at the vertex imports. No such file is in the corpus, and I
  do not know how common one is.

The PR body says "One kind of file is known by reading to be newly refused".
This is a second. It can wait for the P0 row's unit, if that row or the body
names it.

**2. The branch does not merge with `main`.** `git merge-tree` conflicts in
`knot_split.rs` and in `work/importgate/a-ruled-vase-whose-ring-turns-…md`.
DEMONSTRATED, sure. The hosted run stopped at `merge ref`, so no test has run
there. The code conflict is a doc comment only, but main now keeps the sentence
that this PR makes untrue: "A B-spline edge spans its carrier's whole knot
domain". Main also gained PR 11543, PR 10471 and the cell origins (PR 11553),
which touch the same functions.

## Claims

**1. Each end is the right one: holds, but for a vertex on two passes.** By
unit probe of `spline_trim` at 1e-9:
- *A loop that crosses itself*: right from 1e-9 of the parameter either side of
  the crossing. Exactly at it, the first of the two found is taken (NOTE 1).
- *A hairpin*: right with the vertices on the curve, whatever the gap. With a
  vertex off the curve by up to 0.9 ε_in, right at a gap of 30 ε_in and
  up; at 9 ε_in and under the other pass can be nearer (NOTE 1).
- *A cusp and a crease*: right, with the vertex off by 0.5 ε_in too.
- *Edges 0.5 to 100 ε_in long*: right, in the middle and at either end.
- *A closed spline with a vertex by its start*: within 0.5 ε_in either side it
  is the start or the end, as the edge needs. From 1.5 ε_in on the wrong side it
  refuses as running through the start.

**2. Nothing silently takes the other arc: holds.** I made a peg cut by a
cylinder, its rim two arcs on one closed spline, the start at ten places, both
directions, three pairs of vertices: 60 files.
- An edge through the start refuses, typed, at every one.
- Main gave no body for any of the 60 at 1e-9, 1e-6 or 1.37e-12, right or
  wrong. So nothing is lost here. (At 1e-6 both trees refuse the peg stated on
  two splines as well, so that row says little.)
- 22 of them, with the start at a vertex, now import at 1e-9, and 20 at
  1.37e-12, at the volume from a separate integral.
- Is it ordinary elsewhere? I think that systems with periodic splines write
  it, but I have no file to show it (unsure). The row filed at the head covers it.

**3. No committed file and no Boolean result is lost: holds.**
- 146 of the 147 committed files print the same result on both trees at
  1.37e-12, and all 147 at 1e-9 and 1e-6. My script left one out at the least ε.
- 282 round trips of results of two and three Booleans, each marched edge cut
  by a further plane in most, and each file written both ways round:

| ε | come back on both | newly come back | refuse on both | no body to write |
|---|---|---|---|---|
| 1e-9 | 102 | 20 | 36 | 2 |
| 1e-6 | 82 | 0 | 32 | 8 |

  Censuses are equal, and volumes agree within the pads and a few ε. At
  1.37e-12 I ran one shaft on the head alone: 14 of 22 come back, and the other 8
  refuse. Those I read are cut through the cone's axis (NOTE 6).

**4. Promotion, crease splits and pole splits keep the interval: holds for
the first two.** Creases outside the edge split nothing, and creases inside
split it once (but MINOR 1). The pole split I checked by reading alone, and no
test holds it (NOTE 2).

**5. The caps: holds.** A coil of 500 to 2,500 turns round its vertex runs the
search out in 0.35 to 0.75 s and refuses, typed. Every other case answered in
under 0.1 s.

**6. The tests go red: holds, at 1e-9 and 1e-6.** With the whole domain, with
the start alone and with the end alone taken from it, the two unit rows and both
new round trips fail. The ball stays green, as the body says. Dropping
the filter on crease knots fails `a_section_edge_inside_its_printed_spline_imports`.

## NOTE

1. **A vertex within the band of two passes of its curve takes the nearer one,
   and nothing says so.** The edge can then gain or lose the bend between
   them. I showed it on `spline_trim` and did not find a file whose body goes
   wrong by it. A loop's edge from crossing to crossing, on two vertices, says
   that it "runs against its own curve", which is not so.
2. **The new lines in `split_at_point` (`normalize/surgery.rs:178`) are held by
   no test.** Without them all 224 unit tests pass at 1e-9, and so do all the
   integration tests but `probe_knot`, which I left out. DEMONSTRATED, sure.
3. **A closed spline that starts half an ε_in before a vertex** can still
   refuse with "a built spline carrier whose end does not project onto it", on
   one of my three pegs. Main refuses it too.
4. **Cut marched edges still refuse at 1e-6** for the P0 row's cause: rods of
   0.5 and 0.3 m, 0.1 off, cut by a plane through the marched edge.
5. **`a_ball_bored_off_its_centre_reads_back` passes on main** and takes 67 s in
   the slow set. The body says why it is there.
6. **Both trees refuse a cone face cut through its axis** beside a marched edge
   ("holding its pole or apex"). I did not look for its row.

## Style

The class is Q1 and Q4: this is a second way to put a vertex on a spline, and
some text still tells the first. **1 matters most.**

1. **Q1, likely.** `spline_trim` and `build.rs`'s `spline_end_param` do nearly
   one job: snap to a domain end, else find the foot. They differ in
   the band, in the search (certified against projected), and in that one tries
   both ends for each vertex and the other only its own. Neither names the other.
2. **Q4, sure.** The new comment in `endpoint_params`'s spline arm says who
   trims an edge inside its domain, and no longer says when that arm is
   reached: a loop on one vertex, and callers that made the edge themselves.
3. **Q5, likely.** `Reading::AtDomainEnd` now covers two readings at two bands,
   the run's and the file's. A refusal or a log that prints the key cannot
   tell which.
4. **Q2, unsure.** `nearest_param` ends by taking Newton's foot where it reads
   as one and the search's point where it does not, without a word on why the
   second is good enough. The distance was already proved, but a reader has to
   work that out.
5. **Q4, sure.** The doc of `a_spline_edge_its_vertices_do_not_place_refuses_typed`
   is left with a short line in its middle ("takes it; an end before its start
   on").

## Deviations

Silent: MINOR 1. Reported: the closed spline's start, the P0 row, and the two new
rows.

## What I executed

The probes above, on both trees except where one is named; the PR's own tests
under five mutants. Not run: the whole suite unmutated, clippy, the dependent
crates. Probes, with the mutant switches: `probes.patch`, on `dc4ecd2e4f6`.
