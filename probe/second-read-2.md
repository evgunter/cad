# PR 10137, second read of the whole unit, at 0ac418388f4 (base 52cec5bb217)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. The new form holds against
everything I ran. The fixes are prose, one tracker row, and one omission in
two lists; none changes code that decides anything.

"Measured" is something I ran on both trees or on the head. "Read" is by
inspection.

## Findings

**MINOR 1. A P2 row asks for this unit's cover change and is still open**
(sure, read). `work/boxes/a-line-edges-cover-is-as-wide-as-its-carrier-not-its-ends.md`
is what `edge_cover` now does (`crates/geom-brep/src/session_box.rs:512`),
except that the row prescribes the ends' hull widened by the edge's
certification residual, and the code does not widen. Neither the diff nor the
body cites it. Close it, and say there why nothing is widened: the edge is the
segment between its vertices, so the residual is the stored line's.

**MINOR 2. The two lists of readers leave one out** (sure, read).
`crates/topo/src/boolean/face_reading.rs:599` builds its `Span` from
`member.curve.carrier()` for a member that was not read, which is a stored
line for a straight edge. Neither the P1 row's *Not yet* list nor the body's
table names it; the body before this one did. The table's claim to name what
each reader reads held for the others I followed. Neither names `meetings`'
own bare chord for an uncertified edge (`crates/topo/src/census.rs:6811`).

**MINOR 3. Prose that states the old design** (sure, read).
- `crates/topo/src/census.rs:14810`, on `on_its_line`: "A vertex is the body's
  cache of where an edge ends and the line is what the edge is". That is the
  opposite of `straight_edge.rs`, of `edge_cover` and of the README's "Which
  way does a straight edge run?". Fix this one first: a reader who believes
  it would put the stored line back.
- `crates/geom-brep/src/extent.rs:1478` and `:1902`, and
  `crates/topo/src/cover.rs:826`: an edge's cover as "the carrier's hulled
  with the edge's ends". For a line it is the ends alone.
- Rows under `work/` that name `point_in_vertex_polygon` or `LoopEdge::Chord`,
  both gone: `tesslane/the-ring-door-reads-a-spline-face-…`,
  `cleavetail/point-in-loop-row-names-…`, `charttail/the-chart-polygons-…`,
  `embed/a-trims-certified-error-…`. `oneround/a-moved-body-the-gate-admits-…`
  relies on the hulled cover.

**MINOR 4. The body should say that `f64` decisions move** (sure, measured).
"That is the same line to the endpoint check's zero" is true. But definite
decisions turn inside that zero, and one refusal changed its name (claim 2).
One sentence is enough.

**NOTE 5. "Bit for bit" is not exact for the loop walk** (sure, read; the
rounding was not measured separately). Main drew the chord in loop order; the
head draws it from the edge's first vertex. A half-edge used in reverse can
get a distance that differs by rounding. The head's way is better: the two
faces of an edge now read one line.

**NOTE 6. Ev's sign-off** (unsure). The geom-brep README is a companion
design page, and "Which way does a straight edge run?" is a rule that binds
later readers. If it isn't already covered by something Ev agreed to, it
falls under CLAUDE.md's test. I did not look for a ratification.

## Your eight claims

1. **`held_near`: holds** (derivation checked by hand, and measured). The
   ratio is 1/cos(θ/2) ≤ √2 for an open turn, so the factor 2 suffices, and
   the clamp is the identity at every member. On 200,000 poses with zero
   components and open crossings, over `Interval`: 414,489 components asked,
   0 poisoned, 0 wider than the chord's, 0 members lost.
2. **`f64`: verdicts move, bodies don't** (measured). Chains of two booleans
   of near-flush blocks (offsets of 0, 0.4 and 0.8 ε, small yaws, up to 500 m
   out), base against head:
   - 1,200 chains, 2,120 booleans, 1,801 built on both. 32 chains differ in
     the record only. One differs in its outcome: chain 758's second boolean
     is refused on both, as `Crossing(OnEdge)` on main and as
     `Coincidence(VertexOnFace, Moot)` here.
   - A second seed, 100 chains: 2 records differ.
   - No boolean built on one tree and was refused on the other. No point of
     any body differs.
   - I dumped two chains. In one, main has an extra `SpanRead::On` at zero
     where the head is in band. In the other, `MeetRead::Same` goes from
     positive to zero twice: two lines within the tolerance are one line on
     the chords and two on the stored lines. The chord is right in the second,
     because the vertices are what both edges share. The first is a matter of
     band edges, and neither answer is wrong.
   These draws compare the trees. They are not a check against the truth.
3. **"None of main's lost": holds on my draws** (measured). 160 draws, four
   seeds of 40, one process each with a 240 s cap: 36 certify on both, 64 stay
   open on both, 48 build on neither, 12 hit the cap on both. None lost, none
   gained, none parts. Your 45 certified against my 36 may be draws that my
   cap cut; I did not check that. I did not repeat the 1,600.
   One document too, on both trees at ± 1e-4 in one leaf (unions and
   intersections, three cases): five of six certify on both. The union flush on
   both long sides with its far side moving parts on both, at the same record
   (12127 of 13477), with 8 open on main and 4 here. It certified at c911669b1.
   The body says that this gain was given up, and it is right that main loses
   nothing by it.
4. **Frames: not mixed** (read). Each reader you list takes carrier and span
   from one call of `carrier_read`, or both from the stored curve. `courses`
   is used only where no parameter is kept. Only the method's name tells the
   two frames apart, which is filed.
5. **Stored-line readers and the cover** (read; the standoff measured).
   `line_passes` and `stored_spans` read every edge without pruning by cover,
   so neither relies on it. The stored line's end stood at most 0.98 ε off its
   vertex in my chains. The box sweeps pad by more than 2 ε. I found no
   answer this turns.
6. **`point_in_loop_projected`: holds** (read). At `f64` the boundary pass
   reads main's chord up to note 5, and the walk is main's. Over a box a
   narrower boundary reading only decides more. I found no new state in which
   the two contradict each other.
7. **The first read's findings.**
   - Cured: the planes' direction that lost boxes (the MAJOR), the second copy
     of the climb (`any_segment` is the only one), the mixed frames.
   - Moot, their code being gone: the choice between two lines, the miss, the
     tilt cap, the rounding charge, the `one_line` contract.
   - Standing, and the same on main: crossings decided wrongly at `f64` far
     from the origin at a small sine. The P1 row under `censusread/` has my
     numbers right. I did not rerun those rows against the truth here.
8. **The rows: true**, with the omission in minor 2. The flush-union row now
   has the offsets right.

## Style

- **Q1** (likely). The course is computed in more places than it is used.
  `face_boundary.rs:146` builds one for every edge, also for `carrier_cross`,
  which reads only `stored_spans`. `line_passes` calls `edge_geo` for its keys
  and faces and drops the direction. `carrier_loop` and the census snapshot
  each compute it again. Not a blocker; at a point scalar the planes aren't
  read. I have no timing.
- **Q5** (sure). README, `straight_edge.rs`, `certify.rs` and `edge_cover`
  agree with each other and with the code. `on_its_line` doesn't (minor 3).
- **Q4** (sure). Stale prose is minor 3.
- **Q7** (sure). One edge still has three readings: course, bare chord, stored
  line. That is what the P1 row is for, and why its list should be complete.

Ratings: idiom and structure 4, test quality 4, honesty of docs and comments 4
(5 after minor 3).

## What I ran, and what I didn't

- Both trees, dev profile: the 160 box draws, the 1,300 `f64` chains, and the
  document row `review_10137_a_flush_block_certifies_over_a_moving_side`
  (`editor-core`), which is red on both by the one case above.
- Head only: the 200,000 poses, and `a_block_flush_on_one_whose_side_moves_certifies`,
  which passes.
- Rows are on `review/readers-2`, never to be merged, in
  `crates/topo/src/census/review_10137b.rs`: `draws_over_a_box` and
  `chains_at_f64` (ignored, by hand) and
  `a_direction_open_in_one_component_leaves_the_chord`. The branch now has the
  frozen head merged in.
- Not run: the full or slow sets, the document tables, `#v18` on this head,
  any timing. I take the fast-set counts from you.
- The body still has its four TO COME places. It needs them filled before merge.
