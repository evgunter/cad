# Review: horn-far-corner (PR 9614), first review, DUAL letter M

**Frozen head reviewed:** `95347eee9d` (base `origin/main`, merge base `bba16986e5`).
**Verdict: APPROVE-WITH-FIXES** (no MAJOR; 2 MINOR; 7 NOTE). The fixes are one
sentence of doc at the guard and a merge note for PR 9617; neither changes code.

How I worked: read the brief's reading list, the whole of `present_plane_corner`
and every helper the cut calls (`corner_reach`, `far_corner`, `corner_beside`,
`walls_beside`, `walls_read`, `wall_past`, `wall_told`, `leaves_line`,
`walk_from_vertex`, `lens_leaves`' doc), the cut's consumers (`corner_axes`,
`wedges_apart`), the cited CI runs' logs, and PR 9617's diff. Nothing was built
locally; every execution was a hosted probe on branches of my own
(`embedcorner/review-horn-far-corner-probe-*`, MEASUREMENT ONLY).

## Claims

### 1. The relaxed cut is sound: HOLDS (confidence high)

By inspection, and probed at the threshold.

- What is in `R`: `corner_beside` refuses unless every vertex in reach of `R`'s
  ball and of the cell is admitted (`V`, `F`, and `V′`, `F′` with a second
  corner), and returns every other edge in reach as a wall (`walls_beside`).
  So an edge meeting `R` is `E`, `O`, `O′` or a wall beside. `E` is on `[0, 1]`.
  `O` is past `V` by guard (1), whose walk admits no later piece back into `R`.
- "Strictly past" is decided over the whole run in `R`: `wall_told` reads every
  piece of the path whose enclosure meets the rectangle `(x, y)` (which is `R`,
  not the cell, so a run split by the cell is still read), halves a piece it
  cannot tell, and answers `false` on an untold piece or past its budget. A piece
  is skipped only where its enclosure misses `R` strictly. `wall_past` asks
  `lo > line.hi()` (`XLo`, `vx = 0`) or `hi < line.lo()` (`XHi`, `vx = 1`) on
  that enclosure, so an edge that enters `R` several times is read on each run,
  and a tangency or a touch never passes. Rounding is the enclosure's; the test
  holds no `f64` comparison of its own. The line is `at(vx)`, a point.
- A wall with no path (`wall_paths` `None`) fails `walls_read`: no cut.
- The consumers take the cut only as a superset of the face's part of the cell
  (`corner_axes` over the rectangle, `sign_on` over its image), so walls and a
  second corner inside the quadrant change nothing they rely on.

DEMONSTRATED (probe 50552408714, row `review_probe_walls_at_the_vertexs_line`,
branch `…-probe-rows`; the run is red by a deliberate dump). The horn with a
straight wall through `(s, ±0.01)`, the top of `R`, running down to `R`'s far
side, the line leaving `V` and arriving at it:

| `s` | leaving (`XLo`) | arriving (`XHi`) |
|---|---|---|
| `1e-3`, `1e-9`, `1e-13` | cut | cut |
| `0`, `-1e-13`, `-1e-9`, `-1e-3` | kept `Through` | kept `Through` |

One arc entering `R` twice, its left run over `V`'s line and its right run past
it (two placements): kept both times. A horn tied at `V′` (`plane_horn_far`'s
face) at a vertex alone: kept (`O` leaves square to `E`, guard (1)).

I found no face with boundary beyond `V` in `R` that is still cut.

### 2. Guard (3) refuses no valid face that passes (1) and (2): HOLDS (confidence medium-high)

I checked the corrected argument line by line; it goes through, with two points
the doc leaves unsaid and one it says too strongly.

- The crossing `C = (vx, h)` is in `R` even where `O′`'s run leaves `R`'s x-span
  first: the run is the walk's consecutive rising pieces, so `h` is no higher
  than the point of `O′` in `R` at or past the line, and the segment from `V`
  to `C` is in `R`. The PR body's correction of the row's version is right.
- "`F′` … above `h`, outside `Q`" needs more than `F′` being higher: it needs
  that the whole of `∂Q` lies at heights `≤ h` (the run to `C` rises over whole
  pieces, in `R` or not) and that `O′` past `C` cannot re-enter `Q` (not across
  `E` or itself; not across the segment, where any piece in `R` is on the run
  and above `h`). Both hold. The doc states the conclusion only.
- The path from `V` to `F′` exists because `V′` has one edge beside `E`
  (`far_corner`'s premise) and any further edge at `V` is a wall touching the
  line at `V`, refused before the cut. Unsaid, true.
- "`O′` rises from `V′` wherever it is in `R`" is `leaves_line`'s fact. Where
  `O′` is a horn tied at `V′` it is read by `lens_leaves`, which decides its
  height by a bend past the band, not a strict rise from `V′`; there the
  argument holds only outside the band at `V′`. See MINOR 2.

M1 can only red on a boundary that crosses itself: agreed. The row's `crossed`
fixture is one (`O′` crosses `O` in `R`), and its doc says so. The guard is
worth keeping with that note, for a reason the note should carry: without (3)
the cut's soundness rests on the face's edges meeting only at their ends, and
this door reads boundaries as they lie. With (3) the cut is sound on what is in
`R` alone.

### 3. Relaxing guard (2) is sound: HOLDS (confidence high); the dispatch's premise is off

A wall is read wherever it is in `R`, its ends included, so where its vertices
are does not matter: a wall that reaches `V`'s line outside `R` puts nothing in
`R` beyond `V`, and the cut claims only `R`. The threshold table under claim 1
is the probe.

Correction to the dispatch: "walls beside have no vertex in reach" is not true
of the tree. A wall beside may end at an admitted vertex in reach, `F` or `F′`
(the face's next edge after `O` or `O′`). `wall_past` then reads it from that
end, and the end is strictly past the line or the cut is not made. The
soundness does not use the premise.

### 4. The witness moves for this reason: HOLDS for the cause (high); the gate measure is a dated stand-in (medium)

- The cause: `embedcorner/horn-far-corner-measure` (`61417871ba`) differs from
  the "before" branch (`8b38bf7043`) by the two guard lines and a trace, nothing
  else (`git diff`, 23 lines of `injective.rs`). Before (50534270358): `Interval`
  as built and out refuse `EmbeddingUncertified { 9v3, 11v5, Vertex(18v1),
  Departure }` inside the union. After (50534268300): all ten cells `Embedded`,
  the trace reading `walls past true`, `second past Some(true)` for `11v5` at
  `18v1` and `20v1`. Both runs conclude `failure` by the measure's own dump
  panic, not by a row; the dispatch's "shows the new tests passing" should read
  "its trace shows every cell Embedded".
- On main: M0 (main's guards) reds the root-cell horn row (50536948487), and the
  body row's `Interval` as-built and out cells pass at their new pins on the
  head (CI 50540218792, and my probes below at three ε).
- The stand-in: the measure sits on PR 9515's head, which is 3393 changed lines
  of `injective.rs` and 3448 of `clearance.rs` behind the merge base, and it ran
  at the default ε only. A merge of this head with `origin/embedgate/gate`
  conflicts (I tried; `docs/predicate-dimension-audit.md` at least), so the
  implementer's reason for not measuring on current main stands. It shows this
  cut is what the gate lacked on that base. It does not show the gate after its
  merge of main. NOTE 1.

### 5. The 1e-12 re-pins: HOLDS (high for topo and sweep's default set; see NOTE 2 for what nobody ran)

- Probe 50536912800 is main alone (`bba16986e5`) at ε 1e-12: the row reds at
  `Interval, Mirrored` with `Uncertified { 9v3, 15v1, Edge(28v3), Departure }`
  against the old pin `Escalated`, after the earlier poses passed at their old
  pins. So the mirrored cell was red on main before this PR, as claimed.
- On the head at 1e-12 (50537983398, `a9b2098a6c`; the head after it changes
  rows' helper only): green at the new pins.
- DEMONSTRATED, mine: `topo` and `sweep`, the default set (8464 tests), on the
  head at ε 1e-6 (50552375395), 1e-9 (50552381965) and 1e-12 (50552388982): all
  green. No pinned refusal in those suites moved at any of the three ε other
  than the three cells this PR re-pins.
- DEMONSTRATED, mine: the slow set (`--ignore-default-filter`) at the default ε
  on the head and on the merge base `bba16986e5`, package by package:

  | package | head | base | difference |
  |---|---|---|---|
  | `topo` | 50554550598: 5845 run, 12 red | 50554580231: 11 red | one fuzz row, NOTE 7 |
  | `sweep` | 50554556734: 18 red | 50554585651: 18 red | none |
  | `editor-core` | 50554563181: 4145 run, 19 red | 50554591044: 19 red | none |

  The red rows are the same rows with the same panic text on both (I diffed the
  messages, not only the names). So no slow row's verdict moves with this PR,
  from `Crosses`, to `Embedded`, or between refusals. See NOTE 2 for the reds
  main already carries, three of which are `Crosses` rows.

### 6. Interaction with PR 9617: no premise of the wedge changes in code; its doc sentence does (MINOR 1)

9617's wedge is read `Zero::Point(..) if beside.is_empty() && second.is_none()`:
it tests absence itself and does not call this PR's guards, so with both in, a
corner with a wall beside or a far corner in reach is cut to its quadrant by
9614 and is not read as a wedge. That is sound: the wedge's argument ("nothing
else in reach bounds the face") needs absence, and 9617's own row
`the_wedge_under_a_curve_is_not_read_with_a_wall_beside` is the case.

What changes is 9617's doc: "**The wedge under `O`**, where the zero is that
corner and guards (2) and (3) hold". After 9614, "(2) and (3) hold" means walls
and `O′` past `V`'s line, which is weaker than what the wedge needs and reads.
Whoever resolves the conflict in `injective.rs` must keep 9617's own absence
test and reword that sentence. Resolving the wedge's guard to "the cut's guards"
would present a wedge with a wall over it, which 9617's row would red.

A consequence for 9617, not a defect here: a horn read in its root cell with its
far corner in reach (this PR's witness shape) gets the quadrant, never the
wedge, so two such horns tip to tip are not parted in that cell by either PR.

## Findings

**MAJOR:** none.

**MINOR 1 (BY-INSPECTION).** The cross-PR doc premise under claim 6. Belongs to
whichever of 9614 and 9617 merges second; recorded here so the merge carries it.

**MINOR 2 (BY-INSPECTION).** `crates/topo/src/injective.rs:14358`: "(3) refuses
no face that (1) and (2) pass … `O′` rises from `V′` wherever it is in `R`" is
stated for every `O′`, and is `leaves_line`'s fact only. For an `O′` tied at
`V′` and read by `lens_leaves` the rise is a bend decided past the band. The
soundness of the cut does not depend on this paragraph (guard (3) is tested, not
assumed); the claim "a guard of form" does. Say which reading the argument is
for, or that the tied one holds to the band.

**NOTE 1.** The gate measure is on a base 3.4k lines behind main and at the
default ε. Nothing schedules a re-measure once EMBEDGATE merges main; the unit's
row will close on this PR. The row or the gate's merge list should carry it.

**NOTE 2 (DEMONSTRATED).** What is inherited, and what nobody ran. Main's slow
set is red at the merge base: 11 `topo`, 18 `sweep` and 19 `editor-core` rows,
unchanged by this PR. Three of the `topo` reds are rows that expect `Crosses`
and read `Refused(Budget { Pairs { 65536 } })` on main:
`a_keel_on_the_floor_subtracts_as_a_slit::the_slit_reads_crossing_its_floor_at_interval`,
`…::every_door_s_slit_reads_crossing_its_floor` (both `7v5`/`12v1`) and
`coincident_line_wedges::asymmetric_keels_subtract_as_a_valid_slit`
(`7v3`/`10v1`). A fourth,
`a_thin_faces_middle_is_read_as_its_strip::the_corners_bodies_read_their_thin_faces_middles_just_under_its_offer`,
pins `Depth` and reads `Uncertified … Vertex(21v1), Departure` on main. None is
this PR's, and I did not look for their rows on the slates. Not run by anyone
on this head: the slow set at ε 1e-6, 1e-9 and 1e-12, and `editor-core`'s
default set at those ε. The PR body's "no census-door verdict moves from
`Crosses`" cited no run; the table above is the evidence it has now.

**NOTE 3 (DEMONSTRATED).** The strict test has no band margin: a wall `1e-13`
past `V`'s line is cut, one on it is not (claim 1's table). That is the
standard `walls_read` already holds walls to against `y = 0`, so it is
consistent, and it is exact about the stored curves. It does mean the cut can
turn on a wall's position far inside the geometry's ε.

**NOTE 4 (DEMONSTRATED).** The mutant table is right as run: I read M0 to M3's
logs and diffs. M0 reds only the row's first assertion, so the later cases of
`a_far_corner_or_a_wall_beside_…` were not shown red singly. I ran one
half-mutant (`beside.is_empty()` restored, (3) left relaxed; 50553469504): it
reds that row at "the wedge with a wall beside", the holed case, and nothing
else of 23 rows. The arriving horn and the triangle have no mutant that reds
them alone.

**NOTE 5.** The trace on the gate measure shows the relaxed tests reading true
well beyond the two joints (`18v1` at four vertices, `1v1`, `9v3`, `12v3`): the
cut now fires on every root-cell corner of this body whose curve leaves
forward. Expected from the doc ("every corner whose curve leaves forward along
the line is cut"), and every cell stayed `Embedded`, but the PR body speaks only
of the joints.

**NOTE 6.** `Pinned::AcrossEdge` matches any departure refusal across any edge.
The three ε 1e-12 cells this PR pins there are two different pairs (`11v5`/`15v1`
at `37v1` turned and out, `9v3`/`15v1` at `28v3` mirrored), and the row cannot
tell them apart or see one move to another pair.

**NOTE 7 (DEMONSTRATED, not this PR's).** The head's slow `topo` run hit a fuzz
mismatch the base's run did not:
`boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section`,
`CAD_FUZZ_SEED=0x07e8cca6f473240a CAD_FUZZ_EFFORT=1`, "a strip crossing at a
tube circle's top … `Tangent("section_torus_square_wall_fold_half")`". The seed
is random per process (`crates/test-utils/src/fuzz.rs:174`) and the PR touches
nothing under `boolean/section_cert`, so it is a find of the run, not a
difference of the head. It wants a row from whoever owns that ground.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. **Q8 not done**: the largest
file touched is `injective.rs` at 69,508 lines; I read `present_plane_corner`,
its helpers and its consumers (about 2,500 lines), not the file end to end.

- **Q1, `injective.rs:14556-14579`** (likely). `above` and `past` are two
  closures twelve lines apart that differ in a `Side` and a line, each calling
  `h.in_frame(p, lin)` itself, and `present_line_corner` (`:14243`) has a third
  spelling, `on_face_side`. The cut now walks `beside` twice, converting every
  wall's path to the frame twice. One of several: look at every `walls_read`
  caller.
- **Q2, `injective.rs:14335-14367`** (sure). The doc defending two lines of
  guard is now over forty lines, and its last paragraph is a proof no row can
  exercise on a valid face (M1). A justification this much longer than the code
  is the shape the lane asks to flag; the proof has no home but this comment.
- **Q2, `injective.rs:14569`** (sure). The comment says "guards (1) to (3) of
  the doc"; the code tests (2), (3), then (1).
- **Q3, `injective.rs:66972-66984`** (likely). In the far-horn loop,
  `off <= 1e-12` sits one line under `cut_at_vertex`. Every sampled face point
  has `x > 0` and its `y` on the face's side by the fixture's construction, so
  once the cut is asserted on `E`'s side the sample check cannot fail alone. The
  same holds for the triangle and the holed wedge. It would catch a wrong `y`
  span and nothing about the cut.
- **Q3, `injective.rs:66862-66909`** (sure). The only row that reds without
  guard (3) is built on a boundary that crosses itself, by necessity. The row
  says so. Recorded because a reader will ask.
- **Q3, `crates/sweep/tests/rest_nested_strut.rs:340-356`** (sure). NOTE 6:
  the pin's class is wider than what it is said to pin.
- **Q4** (sure). MINOR 1 is this question's finding: a sentence in a sibling PR
  cites the premise this PR relaxes. In this tree I found no other citation of
  "no wall beside" or "no second corner" for the cut outside the unit's own row,
  which describes the old guards as history.
- **Q5, `rest_nested_strut.rs:329-338`** (sure). `Pinned::AtJoint` and
  `Pinned::Escalated` are now expected by no cell of the one row that uses the
  enum. They still classify what `cell` returns.
- **Q5, `work/embedcorner/a-mirrored-fillet-joint-union-escalates-…md`** (sure).
  The row now carries two "Pinned:" paragraphs, the first (`Escalated`) no
  longer true, and an id that names a refusal main no longer gives. The new
  title says both things at once.
- **Q6** (likely). Two disclosed and unscheduled: the gate re-measure (NOTE 1),
  and "which merge moved it from the escalation was not traced" in the mirrored
  row, which is at least written in a row.
- **Q6, PR body** (unsure). "No census-door verdict moves from `Crosses`" cites
  no run. CI on the head is the default-ε kernel set less the slow set. My
  probes cover what claim 5 lists, and NOTE 2 says what is still unrun.
- **Q7** (unsure). I would have had `corner_reach` or one helper answer "is
  everything else in `R` past this line" for both lines, in place of a second
  pass with a second closure inside a function that is already 250 lines.
- **Sweep's blind spot** (likely). The PR's sweep matched spelled-out absence
  tests. It lists the lens's `filter(Vec::is_empty)` and `graph_read`'s
  `beside.is_empty()` as not this unit, with no row filed for either. If the
  class is "a refusal by absence that position could decide", those are two
  more instances left as a sentence in a PR body.

## Corrections to the dispatch

1. Claim 3: walls beside can have a vertex in reach (`F`, `F′`). Above.
2. Claim 4: the gate measure's runs are red by their own dump; the evidence is
   the trace, at the default ε.
3. Claim 5: probe 50536912800 is as described.

## Wall clock

- Build slot: none used, nothing built locally. No target dir was created.
- Hosted CI waits, about 2 h 20 min of wall clock in all: the rows probe 10 min;
  three ε probes of `topo` and `sweep` 20 min (run together); the half-mutant
  6 min; the slow set on head and base, six runs side by side, 1 h 57 min
  (the longest, `sweep` on the base). The slow set is most of the review's
  elapsed time and found nothing of this PR's.
- Probe branches left on the remote as evidence, all MEASUREMENT ONLY:
  `embedcorner/review-horn-far-corner-probe-{rows,h1,e6,e9,e12,slow-topo,slow-sweep,slow-editor,base-slow-topo,base-slow-sweep,base-slow-editor}`.
