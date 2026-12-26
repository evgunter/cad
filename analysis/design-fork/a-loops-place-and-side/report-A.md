# Designer A — a loop's chart position and the side a face lies on

## Recommendation (likely)

**Represent one fact per face, the *turn* of its boundary in its chart, read by one reader on the
lift; derive every "side" answer from (turn, the loops' windings, the sense bit); and stop every
home below `topo` from deciding a chart position or a turn: they are handed both.**

Terms. The *lift* is `topo::pcurves::Lift`: a loop's chain of chart images, each moved by the
stored joint elements, with its *winding* (the whole periods the chain ends away from its start;
`Lift::winding`). The *turn* of a face's boundary is the sign `s` such that its lifted loops wind
`s` times round every chart point they enclose and 0 times round every other (counterclockwise in
`(u, v)` is `+`). The *sense bit* is `Face::sense`.

1. **The turn has one reader, the one DESIGN already ratified.** `[topology.operators]`: "Which way
   a loop turns is read wherever no movement of its points by less than ε could reverse it, and
   nowhere else" (PR 10034, branch `scalar/ev-which-way-a-loop-turns`, 2026-12-23). Its curved
   means exists: `topo::spline_trim::chart_side` (`spline_trim/side.rs`) reads the stored `Lift`,
   is bound on `Decide` and a band only, and already reads spline, cylinder, cone, sphere and
   spindle faces. It becomes the reader for every kind (a torus arm is missing), named for what it
   is and placed beside the lift, since it is a function of the lifts alone.
2. **Every side question is that turn against the bit, not a reading of its own.** With
   `s·sense = +` the face is the region its loops enclose in the chart; with `−`, the complement.
   - A chart that cannot hold a complement face (plane, cylinder, cone, open spline: the
     complement is not compact): tier 3 requires `+`. This is check 6 (`CurvedSenseInverted`).
   - A chart that can (sphere, torus, spindle sheet, closed spline): both are legal faces and the
     sign *is* which face it is. This is `cover::is_bounded_side`, `props::is_rest_of_torus`,
     `one_region::torus_rest_finding`, check 6's `NoSide`, and the "both poles or neither" case of
     `cover::poles_held`.
3. **A finished body's reader does not read the turn where the finish settled it** (`[one-way.places]`,
   "A body is finished once"; `[topology]`, "Every 'which way is out' consumer reads the signed
   normal"). On a cylinder the walk's window needs no area: the face is on its loop's bounded side
   exactly where every loop's winding is zero, an integer read of the lift. On the compact charts
   the turn is asked of the one reader, or carried as the finish's fact about its support (the
   face's rows), which is sequencing.
4. **Below `topo`, orientation and chart position are inputs.** The flux lanes
   (`geom_brep::props::quad::rotational`, `quad::trimmed`'s `Winding`/`lune_area`,
   `topo::props::quad_lane`'s `Turn`, the closed forms' `cylinder_material_sign`) keep their
   integrals and lose their decisions: the loop they are handed is the lifted chain with its
   winding, and the sign they turn their area by is the reader's. `rotational`'s `loop_windings`,
   `loop_lifts` and `edge_branch`, and `rotational_material_sign` / `quad_lane::material_sign` as
   side readers, go.

Why it is right as a final state: there is one reader of the turn and one of the position, and no
other home holds the arithmetic to form a second answer. The gate then falsifies the very sign the
flux used, as the planar arm and the merge's role assigner share `loop_winding`. Principle:
`[one-way]` ("two ways of deciding one fact can decide it differently inside the band").

## Corrections to the premise (sure unless marked)

- **`bounded_side_loops` no longer exists.** The window's reading is `cover::is_bounded_side` and
  `cover::poles_held`, over `stretches::area_sense`, read by `bounded_chart_window`,
  `latitude_window` and `chart_boundary`. It already reads the stored lift (`face_window_steps`
  calls `Lift::read`): the window is not a second *position*, it is a second *turn*.
- **The two readings are not one quantity as the row states it.** Check 6 asks whether the turn
  agrees with the bit; the window asks whether the face is the enclosed side. They are the one
  product `s·sense` put to two uses (item 2). "One door serving both postures" looked hard because
  the shared thing is the turn, one level down, not the side.
- **The turn is read in at least seven homes, not two**: `spline_trim::side` (winding round a
  clear point); `cover::stretches::area_sense` (band-free shoelace with slacks); `props::curved`'s
  closed forms (`cylinder_material_sign`, `TorusChart`'s rest-of-torus, the sphere's `FaceArea`:
  mean width `2A/P` against the band); `quad::rotational_material_sign` (quadrature);
  `chart_singularity::loop_holds_on_left` (sampled area against its error); `quad::trimmed`'s
  `Winding`; `quad_lane`'s `Turn`. `is_rest_of_torus`'s docs say so: "Two others ask a face the
  same ... no one of the three can hand its question to another".
- **Tier 3 has mostly left `chart_singularity::walk_loop`**: a singular point's side is "the face's
  point-in-face door". The walk is read at rest only for a spindle sheet's apex
  (`one_region::sheet_apex_side` → `holds`), and by STEP import (`normalize/singularity.rs`).
- **The second row's obstacles 1 (the at-rest bound) and 4 (the lane refuses the torus) come from
  taking the quadrature lane as the shared reader**: `chart_side` needs no `AtRestPolicy`.
- **Obstacle 3 (postures differ) is settled by text ratified three days after the row**: one
  posture, ε-robustness, "and nowhere else". Neither existing one (mean width; band-free) is it.

## What the issue is evidence of

1. *A fact with no home*: the face's turn. Each consumer built it from whatever it held.
2. *A type that lacks what it stands for*: `geom_brep::props::LoopEdge` is a loop's step with no
   chart position, so everything below `topo` re-derives it. Its field `lifted: Option<LiftedEnd>`
   (the lift's `v` at one end, for spindle apexes) is the lift let in one coordinate at a time.
3. *A fallback chain*: check 6's analytic arm runs closed form → seam region → quadrature lane →
   `chart_side`, "the first that decides answering for the face". They decide different rules,
   each reached because the one before declined: `[one-way.readings]`, "Stages, not fallbacks".

## The final state

| Question | Today | Recommended |
|---|---|---|
| Where a loop runs in the chart | `Lift`, and `rotational`'s own junction closure | `Lift`, handed down as the chain |
| The face's turn | seven homes | one ε-robust reader on the lifts, refusing typed |
| Check 6, curved arm | four readers in order | turn against the bit, on one-sided charts |
| Window, cylinder | area sign, band-free | every loop's winding zero |
| Window / rest of torus / both poles | three area readings | the turn against the bit |
| A pole a finished face holds | `poles_held` (turns, area); `holds` (walk) | the face has a vertex there (tier 3 requires it), else the turn: *likely*, wrap tips unchecked |
| Flux orientation | each lane's own | the reader's sign, passed in |

The chain type sits in `geom-brep` beside `Pcurve` and `LiftedImage`: steps of (carrier, span,
direction, placed image) and the loop's winding; `topo`'s `Lift` is that chain keyed by half-edge.
The reader's bound stays `Decide`: at `f64` the turn of the model's loops, at `Interval` that of
every loop the enclosures hold, at `Sym<Interval>` the same over the parameter box; no `Dual`.

**Worked example.** A ring-torus face with one closed loop, a thin lens, whose sense makes the
face the rest of the torus. Today `is_rest_of_torus` decides "rest" by mean width against the band
and refuses a lens thinner than that; `is_bounded_side` decides the same product by a band-free
sign of the shoelace, which at `f64` is the sign its terms round to. Where the lens's area is
below what an ε movement changes, props refuses and the window may answer "bounded": the window is
then the lens's hull while the face is everything else, though a window is promised to be a
superset of its face. Recommended: both ask the one reader, which refuses, and the window keeps
the whole turn. *Unsure* whether a finished body can hold so thin a lens (the census may refuse it
first); the window also runs on the boolean's working copies, which no census has read.

## Alternatives, and why each lost

- **B. The row's own: one door in `props` (closed form, else the quadrature lane) for check 6 and
  the window.** It joins the callers and keeps two rules behind the door, neither the ratified
  one; it carries the at-rest bound through `Side::windows`, `min_separation`, the measure lane and
  the boolean's first exit; it puts a quadrature in a pruning reader; and it refuses the torus.
- **C. Store the turn** (decided at the mint, as joint elements are). On one-sided charts it is a
  second stored copy of the sense bit, the pair check 6 exists to compare; on compact charts it is
  derivable from the rows, a cache nothing certifies. A fact carried from the finish with its
  support is the legitimate form, and can be added later without changing any reader.
- **D. Only the first row's change: hand the lift's decks to the rotational lane.** Part of item
  4, but it leaves six turn readers and the fallback chain: a patch.
- **E. Leave it, the triplication documented**: coherent only if the questions differed (item 2).
  **F. The certified area sign (`area_sense`) as the one reader.** Simplest, but it reads a turn an
  ε movement could reverse, which the clause excludes, and no loop that winds a closed channel.
- Reversibility: the recommendation backs out consumer by consumer; C is the hardest to undo.

## Ratified text I would change

- `[one-way.places]`: a new row, "Which way a face's loops turn in its chart | the one turn
  reading | [topology.operators]"; and the lift's row says that readers below `topo` are handed
  it. That row came from an agent docs commit (`ccd4828d6d4`); I found no PR where Ev worded it.
- `[topology.operators]`, "Which way a loop turns": say that the reading is of a face's boundary
  on its lift at every kind, and that a side question is the turn against the bit. Its "today's
  means" (area first, else a clear point) describes the planar reader; the curved one reads the
  point only. Say which is meant per kind, or make them one. This re-words PR 10034's text: Ev's.

## What the orchestrator needs

- **Not checked**: that `chart_side` reads every face the closed forms and the lane read today
  (sphere seam regions and wrap tips are the risk; `read_seam_regions` unread); what a torus arm
  needs (`TrimChart::revolved` is `None` there); the reader's cost in the window.
- **Assumed**: a cylinder face whose outer loop closes while its rings wind is refused at rest or
  given no window (the outer-loop rule for a wall not found); and that Ev ratified PR 10034's
  clause, inferred from its branch name `scalar/ev-...`, the PR itself not opened.
- **Import** asks another question before a body exists: whether a pole lies in a face, so as to
  make it a vertex. That is point-in-face, not the lift; whether import should ask `topo`'s door
  for it on a working body in place of `chart_singularity`'s walk is its own row (`unsure`).
- **Errors in the brief**: the function name above; `a-loops-signed-chart-area-is-read-in-three-homes`
  is P2, not P1; the first row's claim that tier 3 reads `walk_loop` is mostly stale.
