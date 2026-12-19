# Review: PR 9513 `embedcorner/thin-face-cap` (first reviewer)

Frozen head reviewed: `ce13e117f9dd7b69703e237f145ec019a57264b6`.
Merge base with `main`: `abb3fa742a`. CI at the head: every check green or skipped.

Verdict: **APPROVE-WITH-FIXES**. 0 MAJOR, 5 MINOR, 7 NOTE.

No unsound reading was found. The fixes are a missing guard on the order
of the `Vacuous` return, a measured constant whose only guard is in the
slow set, and text that says something other than the code.

All measurement was on hosted `probe.yml`, on branches
`embedcorner/review-thin-face-cap-probe-r2-*` (MEASUREMENT ONLY, none
for merge). Nothing was built locally.

## Claims

### 1. The rectangle holds the face's whole part of the cell — HOLDS (high)

By inspection: convexity is decided by a certified enclosure sign of
every stored vertex against every edge line it does not end
(`injective.rs:8632-8647`); a zero or in-band lean returns `None`, so
the old arms answer. A ring is excluded twice (`b.outer` is `None` once
a ring has edges; `order.len() != b.edges.len()`). The frame keeps every
shared edge as `e1` or `e2` and every shared vertex at the corner or an
end of a shared frame edge, else `None`.

Demonstrated: a search I added (`r2_probe_whole_face_search`, 20,000
cases a run, about 20,000 faces and 80,000 cells): convex, dented and
nearly straight polygons of 3 to 6 vertices, 0.02 to 3 `Kε` across,
turned by a random angle, a fifth of them up to 100 units out
(non-dyadic everywhere), cells holding every edge, random shares. It
checks that every sampled face point of the cell is inside the
rectangle, that the zero is what the pair shares, that a `Side` zero
lies on its edge's line, and that `on_edges` implies the side is within
the edge.

| run | eps | faces | cells read Of / Vacuous / Local (convex faces) | dented cells read | failures |
|---|---|---|---|---|---|
| 50490659184 | default | 19963 | 25877 / 5324 / 8715 | 0 | 0 |
| 50490661196 | 1e-6 | 19963 | 25877 / 5324 / 8715 | 0 | 0 |
| 50490663105 | 1e-12 | 10086 | 12608 / 2693 / 4803 | 0 | 0 |
| 50492952516 | default, mirrored (clockwise loop, sense AGAINST) | 19952 | 25886 / 5345 / 8721 | 0 | 0 |

The search can fail: with the convexity check removed (mutant m2, run
50490723332) it reports 2306 failures, and with the `Vacuous` test on
`lo` instead of `hi` (m3, run 50490725389) 15992. The PR's own rows red
as it says under both: m2 reds
`a_whole_face_not_convex_or_shared_off_its_frame_is_local`, m3 reds
`a_cell_holding_a_convex_face_whole_reads_it_whole`.

Limit of this evidence: the cells are handed every edge
(`holding`), not thinned by `Local::of`; the body row is what covers
real cells.

### 2. No `Vacuous` before convexity is decided — HOLDS in the code (high); unguarded (see M1)

By inspection the only `Vacuous` in `whole` (`:8699-8701`) comes after
the convexity loop, the thinness test, the frame choice, `two_edges` and
the certified coordinates. `a_face_laid_over_a_slots_far_side_is_not_certified`
passes at the head at all three eps (runs above). That row is a two-edge
cell and never reaches `whole`, so it says nothing about this arm.

### 3. The zero is right — HOLDS (medium-high)

Demonstrated by the search for `None`, `Point`, `Side`, `Corner` against
what each cell shares (zeros seen at default eps: none 8544, point 4278,
side 8634, corner 5977; 7014 sides with `on_edges = false`; 0 failures).
By inspection: a side that runs past its edge's end is a zero only under
a plane holding the whole line; rectangle points off the face only add
constraints for the partner to clear. Fold probe
(`r2_probe_whole_face_folds`): a thin quad with a partner folded over it
through a shared edge (a strip and a wide hexagon), through a shared
vertex, and sharing nothing, each with the partner's loop walked and
not: 0 of 8 certified at all three eps (all `Split`, Departure arm);
under m3 all 8 certify, so the probe can fail.

### 4. Thinness at twice the band is liveness only; the 2 is honest — HOLDS, with M2

By inspection thinness only decides whether the arm answers or `None`
falls through to the old arms; it widens no rectangle. Mutant 8
(thinness without the halving, run 50490727388, default eps, slow set
on) reproduces the PR's red: the body row fails
`the as-built slab reads whole: (1.002, 1.0) as built, at f64: Pairs 1v1/6v1`.
No other row reds under it: both unit rows pass. See M2 for the guard.

### 5. No verdict moves outside the witness family — HOLDS as far as measured (medium)

- Census on the main-based head (the arm made to panic where it reads;
  default filter): `sweep` 3048 run, 0 hit (run 50496871901);
  `editor-core` 0 hit (50496874257); `topo` 5318 run, hit only in the
  PR's own row and in
  `tongue_rows::at_interval::rows::a_thin_wedge_whose_hinge_ends_at_an_obtuse_corner_is_embedded`
  (50496869525; my two probes aside). That row predates the PR, is
  untouched by it, and passes with the arm on and off (below), so its
  verdict did not move, but its `Interval` certificate now goes through
  this arm and neither the PR nor the rows say so (N5).
- Gate merge (`embedcorner/thin-face-cap-measure`), `topo`, arm on (run
  50492887496) against arm switched off (50492892061): the same 12
  failures with the same panic messages; arm off adds only the PR's own
  unit row. `contact9_side_codes::a_pierce_reads_a_dipping_edge_at_its_far_vertex`
  refuses both ways ("1 mm edges: −", Departure arm), as the open
  whole-face row now says. Nothing moved from a refusal or `Crosses` to
  `Embedded`.
- Body row at 1e-6 and 1e-12: passes (runs above). Off the default eps
  it can still go red: every as-built `f64` slab must be `Embedded`, and
  any verdict outside `a_verdict_the_slab_may_read` fails. At those eps
  the `Interval` half is door refusals only (`extrusion_…`), so it
  exercises nothing of this arm there.
- Not completed: the gate merge on `sweep`. Arm-off run 50492889680 was
  killed by a signal at 2195 of 3046 tests (48 failed by then); the
  arm-on run did not finish in an hour and I cancelled it; two combined
  runs died in the build (exit 143). So "no sweep verdict moves on the
  gate" rests on the PR's own runs, not mine. On the main-based head the
  sweep census above covers the default set, and the slow set is green
  in the head's CI.

### 6. Siblings (PR 9515 sectors, PR 9520 lens) — no interaction found (medium-high, by inspection)

Trial merges: 9515's head `a9ec510863` conflicts with this head only in
a list append in `.config/nextest.toml`; 9520's head `40b7b03c4d` merges
clean. Neither changes `present_plane`: they change
`present_plane_corner`, the lens and tie code and the `Zero::Point` doc.
`whole` needs every edge a line; their readings need a curved edge, and
`curved_walls` returns before the arms this PR touches. The three were
not built together.

## Findings

**M1 (MINOR, DEMONSTRATED). No row of the PR reds if `whole` answers
`Vacuous` before convexity is decided.** Mutant mv (the convexity
failure deferred until after the `Vacuous` return, run 50490721325):
both unit rows and the far-side row pass; my search then finds 274 cells
called `Vacuous` that hold face points (3160 cells of dented faces
read `Vacuous`, some of them rightly). The brief names this order as the thing the old hole turned
on, and the only thing holding it is the line order in `:8632-8701`.
`plane_part_corners` turns `Vacuous` into `Hulls::Vacant` for the
distance walk, so the wrong order would be a wrong answer there too.

**M2 (MINOR, DEMONSTRATED for the lower side, BY-INSPECTION for the
upper). The factor 2 is a measured constant whose only guard is in the
slow set, and nothing pins its upper side.** Mutant 8 reds only
`a_thin_slabs_end_faces_are_read_whole_in_every_pose`, which
`.config/nextest.toml:1950` excludes from the default filter; the claim
site (`injective.rs:8617-8625`) cites a trace ("to depth 40 as traced")
and no row. No row reds if the factor grows (the unit row's wide
parallelogram only fails with the guard removed outright), though the
PR's reason for the guard is the two pinned refusals a wide face moved.

**M3 (MINOR, BY-INSPECTION, likely). The comment's reason for the 2 is
not true as written.** `:8619-8621` and the PR body say a face no wider
than twice the band is "the face `Local::of` never thins". `Local::of`
drops an edge its ball is decided clear of past the band, so a cell
about one edge of a face `w` across sheds the far edge once its reach is
under `w − Kε`; for `w` in `(1, 2]·Kε` such cells exist. The arm is then
simply not asked (the cell no longer holds every edge), so this is a
false sentence, not a wrong reading; the measured fact is the slab trace.

**M4 (MINOR, BY-INSPECTION, sure). The specks row cites a file that
does not exist.**
`work/embedcorner/a-slab-whose-cap-and-thickness-are-both-near-k-eps-spends-the-pair-budget-at-its-end-specks.md:52`
names `crates/topo/tests/a_thin_slabs_end_face_is_read_whole.rs`; the
row is in `crates/sweep/tests/`.

**M5 (MINOR, BY-INSPECTION, sure). Three texts state the condition as
"no wider than the band"; the code says twice the band.** The
`present_plane` doc (`:7833-7837`), the body row's doc
(`a_thin_slabs_end_face_is_read_whole.rs:261`) and the unit row's doc
(`:30552-30553`) speak of a face no wider than the band; `:8650`
halves the lean. The function doc also reads as if thinness were a
remark about smaller cells and not a condition of the arm.

**N1 (NOTE, BY-INSPECTION). `whole`'s tail copies `corner`'s.** The `on`
closure, the zero match and the `Presented` build (about `:8700-8733`)
repeat `corner`'s (about `:8150-8185`) nearly line for line, with no
note at either site.

**N2 (NOTE, BY-INSPECTION, unsure). Vertices and lines come from two
sources.** Convexity and `far` read `b.vertices` (stored points); the
frame and edge lines read carrier ends. They differ by the vertex
residual. I found no case where this matters and the search (exact
fixtures) cannot show one; the module's list of ε concessions does not
mention it.

**N3 (NOTE, BY-INSPECTION). `plane_part_corners` is a second consumer.**
It calls `present_plane` with nothing shared, so the distance walk's
hulls now take this arm's rectangle and `Vacuous`. The PR body's account
of what changes speaks of the embedding certificate only.

**N4 (NOTE, BY-INSPECTION). Comments elsewhere were written before a
rectangle could be a superset with a `Point` zero.** `pieces`' note that
readings resting on rectangle points being the face's own act only on
`Past`/`Through`/`Point`, `past_read`'s "a `Side` is on the shared cell"
(an `on_edges = false` side is not), and "any other cell is `Local`: a
smaller one holds fewer edges" were not revisited. I found the arguments
still go through (the face's part of the line is the edge), but the
sentences are no longer exact.

**N5 (NOTE, DEMONSTRATED). The arm reads in one pre-existing row** (the
thin wedge at `Interval`, claim 5), unmentioned in the PR.

**N6 (NOTE). Rows.** The unit row will close with this PR; the design
question (why 2, what replaces it) then lives only as a sentence on the
open whole-face row. The PR body's list of faces still unread (an arc
edge, a reflex corner, a ring, a curved strip) is on that row as one
sentence, not as rows.

**N7 (NOTE, DEMONSTRATED, not this PR).**
`sweep::all review_5956_r2_probes::r2_cone_on_a_cylinder` (slow set)
fails at eps 1e-12 ("landed 56 of 63 normals, under the measured floor
of 93%") at this head (run 50490663105) and identically at the merge
base (run 50492045292).

## Style

Lane per `docs/prompts/reviewer-style-lane.md`. Exercised: Q1, Q2, Q3,
Q4, Q5, Q6, Q8. Q7 (taste) not exercised beyond what is below. Q8: I
read `present_plane` end to end and the helpers it calls, not the whole
67,000-line file.

- Q1, likely. `crates/topo/src/injective.rs:8700-8733` repeats
  `:8150-8185`. Two copies of the zero match for a corner frame now have
  to change together, and neither names the other. "Convex here" is now
  spelled three ways (the capped strip, `corner`, `whole`).
- Q1/Q5, unsure. `injective.rs:8650` decides a face's width under the
  row name `SELF_INTERSECTION_SPAN`, a row that elsewhere means reach
  inside an edge's ends. The name at the call site does not say what is
  being measured.
- Q2/Q5, likely. `injective.rs:8617-8625`: the comment argues the factor
  from what `Local::of` does, and the argument does not hold for widths
  between one and two bands (M3). The sentence arrived with the commit
  that narrowed the arm (`e43079ceda`).
- Q5, sure. `injective.rs:7833-7837`, the body row's doc and the unit
  row's doc (`:30552-30553`) promise "no wider than the band"; the code does twice
  the band (M5).
- Q5, sure. The specks row's path, line 52 (M4).
- Q6, sure. `injective.rs:8650`: a measured factor with a trace as its
  reason at the claim site, its one guard in the slow set and not named
  there, no schedule for replacing it (M2).
- Q3, likely. `injective.rs` rows
  `a_cell_holding_a_convex_face_whole_reads_it_whole` and
  `a_whole_face_not_convex_or_shared_off_its_frame_is_local`: both pass
  with `Vacuous` returned before convexity (M1), and both use sense
  ALONG only; the mirrored face is covered only by the slow body row.
- Q3, likely. `crates/sweep/tests/a_thin_slabs_end_face_is_read_whole.rs:246-254`:
  off the default eps the `Interval` half admits any `extrusion_…`
  refusal, and that is all it sees there, so that half cannot fail on
  this arm.
- Q4, unsure. `past_read`'s and `pieces`' comments (N4): premises a new
  kind of rectangle makes inexact.

## Corrections to the dispatcher's claims

- Claim 6 says 9515 and 9520 "also change plane presentations" beside a
  new `present_plane` arm. Neither sibling touches `present_plane`; they
  change `present_plane_corner` and the lens and tie code.
- The far-side row named in claim 2 cannot reach this arm (two-edge
  cell); re-running it shows only that the old hole stays closed.
- Probe branches `…-probe-r2-ghead`, `-gm1`, `-gcensus`, `-census` (the
  combined-package ones) produced no result; the per-package ones did.

## Time

Waiting on the build slot: 0. Building locally: 0 (no target dir was
made). Waiting on hosted CI: about 85 minutes (13:03 to 14:28 UTC),
about 25 of them on gate-merge runs that never finished.
