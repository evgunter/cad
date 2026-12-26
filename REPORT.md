# Review of PR 11528, reviewer 1

Head 3e85daa9d1c, merge base 8334dcad524. The PR has no comments or reviews.

**Verdict: NOT-MERGEABLE-AS-IS**, for one MAJOR. Where no hole of the opened
face comes within a wall's thickness of a rising wall, the cut is right: I could
not break it in some 750 newly opened bodies of my own. Where one does, a body
whose boundary lies on itself is handed out in silence. Main refused all of
these.

## Findings

### MAJOR 1. A hole within `t` of a rising wall gives a body whose rim lies on itself
`shell.rs` `shell_open_at` (the `outlines`/`hole_cuts` block, lines 2589-2690).
DEMONSTRATED, sure.

The outer pair of outlines is cut, and each hole's pair is cut, but nothing
reads one pair against the other. The hollow goes on `t` past the opened face's
edge under a rising wall, and `t` round a hole. So with a hole nearer than `t`
to that wall, the hole's rim (facing out) and the wall's end (facing the hollow)
overlap in the opened surface. Two faces of opposite sense are made where there
should be none.

| body (mm) | t | head | main |
|---|---|---|---|
| L 40 x 40 x 20, legs 15, opened at y = 15; bore r 5 along y at x = 20.4, 21.3 or 21.7 (0.4 to 1.7 from the wall), the bore's seams turned 45 or 90 deg | 2 | opens, 21 faces | refuses |
| block 60 x 40 x 30, counterbore r 10 deep 10, bore r 3 off centre by 5.7 or 6.5, opened at the shoulder | 2 | opens, 22 faces | refuses |
| the same, off centre by 6.5 | 1 | opens | refuses |
| half a stepped shaft (r 20 and 10) at its narrow wall; a 6 x 8 slot 0.5 or 1.5 from the step | 2 | opens | refuses |
| the same with a round hole r 4 instead, 0.5 or 1.5 from the step | 2 | opens | refuses |

Each passes `validate_geometric`, the mass, `check_mesh`, and membership at
1,500 points. The two sheets cancel in every signed sum, which is why volume,
winding number and tier 3 cannot see it. What does see it:

- STEP read-back refuses each: for the counterbore, "two faces of the part lie
  on each other there, as a slit or a doubled face does", with the outlines
  crossing at (9.0192, +-4.319, 20).
- A ray probe across the surface finds two sheets 0 mm apart, for example at
  (14.09, 15, 8.23) on the L and (-1.73, 8.84, -9.85) on the shaft.
- A cut through the overlap is refused as "not a finished body".

**The limit case is handed out too**: with the hole exactly `t` from the wall
(L, bore at x = 21, t = 1; and the square bore) the solid touches itself along a
line or at a point. It passes tier 3, and its own STEP file is refused.

**Whether it opens depends on the bore's seam.** The L with the bore at
x = 20.4 and t = 1 opens with the seams at 45 or 90 deg and refuses with them
at 0. There the point that `rim_is_inside` places is the seam vertex, which
lies past the opened face's edge, so the hole's region is turned over. The
refusal then says "a hole in a face reaches outside the face's outline ... move
the hole", of a hole that is well inside.

The PR body, the README's *Not yet* and the tracker row do not mention it. The
one limit on holes that they state is "more than one".

### MINOR 1. The same missing reading refuses bodies that ought to open
DEMONSTRATED, sure. A boss that stands within `t` of the opened face's edge is
joined to the strip of the opened face there, so what is left is one piece:
plate 40 x 40 x 10, boss r 5 whose side is 0.4 mm from the plate's, t = 2. In
the box survey (e.g. `s906`, `s963`, `s2704`) a voxel model finds one connected
solid. All refuse with "splits a shell's boundary into 2 pieces ... designate
faces whose removal leaves one connected boundary". The PR body's "a boss that
stands on the opened face alone ... would float" is false for these.

### MINOR 2. Crossings on a carrier that is not read are dropped in silence
`validate.rs` `loop_crossings` (12883; the `filter_map` at 12894). DEMONSTRATED
refusals, sure; the risk of a silent body, unsure. An edge on a spiric or
spline carrier is left out of the list, and off a plane `ring_outer_contact`
answers `Disjoint`, so nobody says "not read". Every opening of a part turn's
cone wall beside a rising wall (90, 120, 180, 270 deg, t = 1 and 2), and of half
a pipe tee at its main wall, therefore makes no cut. Tier 3 then refuses with
"keep each hole strictly inside the outline", or "a curved face's boundary
encloses no one region", on a body with no hole. `Outlines::unread` has the true
sentence and is never reached. A stepped shaft opens here and a conical one does
not, and neither the body nor the row says so. I found no body where this is
silent, but what stops it is a later check and not the reader.

### MINOR 3. An opened face narrower than the wall, beside a rise, refuses untruly
DEMONSTRATED, sure. The two outlines then stand side by side and neither is
round the other, a third case that `rim_is_inside` has no answer for.
L with the foot ending 0.3 or 0.8 mm past the leg, t = 1: "a hole in a face
reaches outside the face's outline ... move the hole". A 0.8 mm band of a
stepped shaft: "a curved face is inside-out". Both bodies are sound and have no
hole. What is true is that the wall uses up the whole opening.

### MINOR 4. `Rim(face)` names the wall's end on a pocket, and changes face under an edit
`emit_shell.rs` `name_shell` (156); GUIDE.md 1568; PR body, "Names".
DEMONSTRATED, sure of the fact, likely that it matters. Block with a pocket,
opened at the floor: `Rim(floor)` is the annulus that faces DOWN into the
hollow, no part of the opened face. Run the cutter out of the block's side
(`SetProgram`), and the same name is the strip of the opened floor that faces
UP, while the wall's end is now a `RimPiece`. Nothing is reported. The GUIDE's
"`Rim` is what is left of the opened side" and the body's "`Rim(face)` is the
part of the opened face" are both false for the pocket, the counterbore and the
flange. `HoleRim` has the same two meanings (`HoleRim::of`).

### MINOR 5. The naming rows do not pin the names
`lib_g17_shell_node.rs` `an_opening_beside_a_risen_wall_names_each_of_its_rims_faces`.
DEMONSTRATED, sure. Three mutants of `emit_shell.rs` pass all 17 rows of the
file: `RimPiece` without the hollow's edges, `enters` always true, and `Rim`
given to the wall's end in place of the opened part. The row counts roles, and
checks no face, side or edge. Its comment, "the rim's part of the opened side
keeps the name `Rim`", is what the third mutant breaks.

### MINOR 6. No row has a hole whose outline crosses the hollow's
BY-INSPECTION of the PR's rows, sure. `HoleRim::pieces`, the second `splice`
loop and the hole branch of the naming run in none of them. The geometry is
right where I tried it (a tower or a rod beside a through hole, two towers, a
tower at the hole and one at the edge: closed volume and membership agree).

### NOTES
1. A result whose rim has faces of both senses cannot be shelled again, closed
   or open: "two faces share a surface but not an orientation". For the
   counterbore the sentence is "two faces face each other across 0 m of material
   ... use a thinner wall", and no wall is thinner than 0. DEMONSTRATED, sure.
   The check is older than this PR, and I found no tracker row that quotes the
   first sentence. A pocket's result shells again.
2. Import can part a chart differently: box-survey seed 100046 opens natively
   and refuses after STEP ("another face on its chart was not"). 1 of 829.
   Likely older than this PR; not tried on main.

## The claims

1. **Bodies right: held, except MAJOR 1.** References of my own: a voxel erosion
   for boxy bodies, compared cell by cell on every plane with a count of the
   sheets there; and analytic membership by winding number at 1,500 points a
   body, for rounds, cones, turned towers and rods. 404 newly opened boxy bodies
   and 287 plates with one to three rising rods and turned boxes: none wrong,
   nor were pockets, counterbores, segments or part turns (90 to 270 deg).
2. **No silent wrong body: FELL**, MAJOR 1. It held for up to 8 crossings,
   crossings on arcs and on cylinders, at random angles, and for touching
   outlines of one pair, which refuse. On a spline or a hyperbola it
   refuses, by luck of a later check (MINOR 2). Two loops of the hollow at one
   opening I could not make: the walls refuse first.
3. **The placed point: FELL in part.** It is bad where a hole's hollow runs
   under a wall (MAJOR 1, the seam). With every guess forced to "usual" and then
   to its reverse, on 116 specs, no body with the outlines truly swapped
   came out: check 9, or the face's side on a cylinder, refused each. So the
   fallback claim itself held.
4. **Sides: held** for one pair of outlines, hole or outer, on planes and
   cylinders. It is wrong only where pieces of different pairs overlap.
5. **Unchanged bodies: held.** Boxy survey: 7,246 openings; the 1,725 that open
   on main give the same volume, tier 3, mesh check, STEP volume and counts of
   faces, edges and vertices on head. Curved survey (boxes, bars, turned parts,
   holes, rods, one or two openings): 1,400; the 766 that open on main are the
   same, and 80 open newly. Names and records I did not compare.
6. **Refusals true: FELL**, MINORs 1, 2 and 3. More than one hole, a floating
   boss and outlines that touch refuse as said. The 63 poses I did not examine.
7. **Names: FELL in part** (MINOR 4). In an L they are the same, on the same
   cells, after both legs change length. Appending is right: both roles are
   last in `RoleSeg`, and 75 and 76 are unused tags. By inspection; I loaded no
   stored document. An edit of the thickness and a corner rounded first: not
   tried as edits.
8. **Use: held** apart from MAJOR 1's bodies and note 1. Eight kinds of body:
   mesh, mass, STEP both ways, three cuts through the rim each (halves sum to
   1e-11; one of the 48 halves refuses, a contact record not read), 10 m and
   turned both before and after opening, rim edges rounded or refused with a
   reason.
9. **From STEP: held.** 829 boxy openings, one difference (note 2). My written
   curved bodies give the same outcome read back as native, MAJOR 1 included.
10. **Readers of a rim's record: held** by inspection. The Python binding has
    both tags; the viewer reads none; the tour counts `Rim` alone, on a cup.
11. **Mutants.** The PR's 17 `sweep` rows, by how many go red: last crossing
    dropped 10; all dropped 10; `enters` flipped 10; two crossings' `enters`
    swapped 10; order on an edge reversed 9; the wall end's side 10; usual side
    always 5; reverse always 4; a boss's region never turned 1. All caught. The
    names' mutants: none of three (MINOR 5).
12. **Cost: no change that I could see.** Release, best of 360 calls, on a busy
    machine, main against head: box 1.49 and 1.55 ms, cup with a hole in its rim
    4.67 and 4.62, round cup 3.00 and 3.04, L at its top 2.16 and 2.20. The L at
    its inner side takes 2.46 ms (main refuses in 0.54).

## Deviations

- Silent: MAJOR 1 and MINORs 1 to 4 are in neither the PR body, the README's
  *Not yet* nor the tracker row.
- Reported, and true as far as I tried: more than one hole, touching outlines,
  bodies that opened before, the slit chart's mean radius.

## Rubric

- Idiom and structure: **4**. `outline.rs` is a small, typed step with a clear
  invariant. It takes two loops, and the problem has up to four.
- Test quality: **3**. Closed forms, every cut mutant caught. The oracles
  (volume, tier 3, mesh) cannot see overlapping sheets, and the names are
  counted, not checked.
- Doc and comment honesty: **3**. Mostly exact. `Rim` is described wrongly in
  three places, and "where the point is not placed" leaves out where it is
  placed and misleads.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. The first three matter most.

1. **A test's switch in the kernel (Q7).** `with_rim_sides_unread` and the
   thread-local `RIM_SIDES_UNREAD` (`shell.rs` 4895-4918, exported from
   `lib.rs`) exist only so that one row can make a wrong guess. DESIGN
   `[simple.checks]` says that nothing is added to the code for a check's sake.
   If some body leaves the point unplaced, that body is the row. If none does,
   the arm needs none. Likely.
2. **`cycle` is `cycle_of` again (Q1).** `outline.rs` 281 and `shell.rs` 4819
   are the same body with another panic text, one the parent module of the
   other. `start` and `loop_of` beside it may have twins as well. Sure.
3. **Fields that mean something only sometimes (Q7).** `RimNaming::around` and
   `HoleRim::of` are "what the shell gives" where the outlines cross, which is no
   fact about the rim, and `pieces` empty or not decides how `rim`, `ring`,
   `around` and `of` are to be read. Every reader repeats that test (`lineage`,
   `name_shell` three times). An enum, one annulus or pieces, would hold it.
   MINOR 4 comes from the same place: the naming never asks `around`. Sure.
4. **Two readers of one meeting (Q1).** `crossings` asks `ring_outer_contact`,
   throws the found meeting away, and `loop_crossings` computes every pair
   again. They disagree on what is unread: one answers `Unread` or `Disjoint`,
   the other drops the edge (MINOR 2). Likely.
5. **A stale comment (Q4).** `eval/mod.rs` 12388, "The newest words, pinned",
   pins 52 and 42 to 44. The newest are now 75 and 76, and are not pinned. Sure.
6. **An old doc that the change made false (Q4, Q5).** `role.rs` 1775, `Rim`:
   "the annular rim a designated chart became". It is neither annular nor the
   whole rim on an L. `HoleRim` below it: "the annulus between a hole's boundary
   and its cavity twin". Sure.
7. **`splice` (Q8)** holds the walk, the sorting into pieces, the sources and
   the turning over of faces, in some 130 lines. Unsure.
8. **`pair_rings` (Q5)** reads no geometry now, and returns a `Vec` of at most
   one pair, over which its callers loop. Unsure.
9. **The module header of `shell.rs` (Q8)** grew again: the rule for a rising
   wall is now told there, in `RimNaming::around`, in `RimPiece::of`, in
   `outline.rs`'s header, in the README and in the GUIDE. Likely.
10. **The sweep's shape (Q6).** "Every other reader ... assumed one rim face" is
    a sweep over readers of the record. It could not find an assumption between
    two of the module's own loops, which is where MAJOR 1 is. Sure.

## What I ran, and did not

Run: probes `crates/step-import/examples/r1_rims.rs` (voxels) and `r1_spec.rs`
(bodies as text; inputs in `examples/r1_data/`), in release on head and main;
the PR's `sweep` rows alone (`r1_risen`), and `lib_g17_shell_node` with my
`crates/editor-core/tests/r1_names.rs`, on head, with the mutants chosen by
`R1_MUT`. All on this branch; the mutants are in the shipped files here, off
unless the variable is set. In the box survey and the curved one every timing
and comparison used binaries built before the mutants went in.

Not run: anything with debug assertions, so `record_rooted` was not exercised on
my bodies (the build queue was too long); the `Interval` lane; `topo`'s own
tests; the PR's `step-import` row; Python and the viewer; a stored document; the
63 poses; opened spheres and tori; splines on a flat opened face. Part of my
first two box surveys ended early, where the probe itself panicked on an operand
that touches itself. The surveys that I quote ran in short batches.

I read no other review, log or transcript. The build queue's status lines showed
me that another lane was building, and nothing else.

Start 15:39 UTC, end 17:54 UTC, 2026-12-26.
Tokens (input, output, cache write, cache read): 134, 87724, 2778265, 14810348 (up to the writing of this report)
