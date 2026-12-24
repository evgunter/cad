# Review: the corner readings (PR 9588's rule built)

Frozen head `53a61dc5ac02a52b310fa76b027fc628cfa9a417`, against `cc226939dcdde452a34d1f21db58f22cd953071c`.

## VERDICT: NOT-MERGEABLE-AS-IS

One pattern runs through four readers. Each concedes "inside an end's enclosure" and does not
ask how wide the enclosure is. The README allows that only for an enclosure no wider than a joint
concedes. The code asks it in one place (`a_wide_end_reaches`). In the other four the reader
claims something false of some value the enclosure holds, and `departure` returns `Certified`
(M1 to M3) or the walk's window leaves the strip out (M4).

**No body is known to be certified wrongly.** The attacks on bodies found none, and the
enclosures measured on the reflex-corner solids are 1e-14 rad or less at `f64` and up to
3.6e-14 rad at `Interval`. The four are shown on stated boundaries, at the level the unit's
own rows work at.

## Findings

### MAJOR

**M1. `sheets` / `end_enclosure` (`injective.rs:7765`, `:7849`): a cell inside a wide extent end is read as holding none of the face.** DEMONSTRATED. Confidence: sure.
On a periodic axis a copy is met only past the far bound of its low end and short of the near
bound of its high end. A cell inside the end's enclosure is `Missed`, so `Vacuous`, so `Certified`
before any separator is read. No width is asked. A cylinder face whose low line is enclosed
`[1, 1.1]`, in the cell `[1.025, 1.075]`, against a plane crossing it at `1.05`, is certified; with
the line at `1` the two cross in that cell. The strip runs the whole length of the edge, so no
vertex's joint concession covers it. **This is new with the unit**: on the base the same pair
splits at widths 1e-3 and 0.1, because `chart_slack` bounded the drop. It also contradicts the
README ("puts the face in every cell the end may lie in").
In metres the drop is the width times the radius. At the 3.6e-14 rad measured on a chart line
at `Interval`, it passes the 4e-12 of a joint at ε = 1e-12 from a radius of about 110.

**M2. `joint_box` (`injective.rs:24333`, `joint_concedes` `:8273`): the cell's size is asked, not the joint's.** DEMONSTRATED. Confidence: sure.
`joint_concedes(p.ball, band)` measures the cell. The README's condition is on the enclosure ("the
enclosure holds one vertex's joint, no wider than the joint concedes"). A `1e-10` cell inside
corner lines enclosed `±1e-3` (or `±0.05`) is `Certified`, though the vertex may be a millimetre
from everything in it, against a concession of 4e-9. The row that names this condition,
`a_box_wider_than_the_joint_concedes_is_no_joint`, sets the cell and the enclosure equal, so it
cannot see it. New with the unit.

**M3. The `at_an_end` clips in `present_chart_in` (`injective.rs:8880`): a wide end still names the shared edge.** DEMONSTRATED. Confidence: sure.
The README says an end wider than a joint concedes "names nothing there". The three conditions do
not include the width. The wide-end check runs beside them and only sets `inside`. With the edge's
end enclosed `0.45..0.55`, the cell `u ∈ (0.45, 0.525)` below the edge names it, and the pair
with the plane through the edge's circle is `Certified`. With the end at `0.525`, the face holds
that circle in its interior along the whole cell, `0.075` long. The base certifies the same pair,
so this is not a regression. It is still a reading the rule forbids, in a reader the unit
rewrote, and it is not on the *Not yet* list.

**M4. `seam_start` (`clearance.rs:6205`): the window leaves out the seam's enclosure.** DEMONSTRATED for the window, BY-INSPECTION for its effect. Confidence: sure that the strip is unread; unsure that any body is harmed.
For a seam `[a, b]` the window is `(b, lower(a + τ))`. That is short of a turn by the seam's
whole width, unmeasured: `9.8e-15` for a seam 1e-14 wide, `0.1` for one 0.1 wide. Even an exact
seam at `0` loses the turn's rounding. `window_of`'s doc still says "a window must be a SUPERSET
of the face's region", and every clearance question reads this window, not the embedding alone.
The base's window was a superset. Widths logged on real seams (14 windows): at most 1.3e-15.
No unit row calls `seam_start`. A mutant that starts the window `1e-3` late reds none of the
779 fast rows run (N1).

Rows for all four are at the end. Command and output:

```
$ <topo lib test binary> --nocapture presentation_rows::a_cell_inside_a_wide \
    presentation_rows::a_small_cell_in presentation_rows::a_window_started
a_cell_inside_a_wide_extent_end_is_not_read_empty ... FAILED       Certified { corner: false }
a_small_cell_in_a_joint_wider_than_conceded_is_no_joint ... FAILED assertion failed: !is_the_joint(..)
a_cell_inside_a_wide_end_names_no_edge ... FAILED                  Certified { corner: false }
a_window_started_at_a_wide_seam_holds_a_whole_turn ... FAILED
test result: FAILED. 0 passed; 4 failed
```

A probe of the same window at widths 1e-14 and 0.1 printed
`(1e-14, 6.283185307179586), 9.77e-15 short of a turn` and
`(1e-1, 6.283185307179586), 9.999999999999964e-2 short of a turn`.

### MINOR

**N1. Readers whose failure certifies more have no fast row.** Confidence: sure.
Of the 14 mutants planted (table under C10), these passed all 779 fast rows run: the seam window
started 1e-3 late; `seam_start` answering the window unchanged; `joint_concedes` allowing fifty
times the joint; `rect_corners` taking the other side when both hold; `end_enclosure` answering
the plain bound. The first and third certify more. Rows for the first are given below. The
threshold in `joint_concedes` is tested at 1e-3 against 4e-9 only, so its size is not pinned.

**N2. `rect_corners` (`injective.rs:10430`) and `zero_of` (`:10614`) rest on a premise the unit removed.** Confidence: sure of the text, likely harmless.
Both say the cell "lies wholly on the rectangle's side of the vertex", and that "the point's
reading rests on" it. For a rectangle inside a line's enclosure the vertex may lie anywhere across
it, so the cell can be wholly past the vertex, in the quadrant beside it. A probe with the vertex
at the enclosure's far end was certified at width 1e-14. At 1e-7 and 1e-3 it was not, because
`sign_on` holds the separator's value at the corner to the band. That check is what makes the
choice safe today. The text credits the premise instead.

**N3. `a_wide_end_reaches` (`injective.rs:8282`) reads a possible range by the reader for certain ones.** Confidence: likely.
It passes an end's possible range to `meets_core`, which moves a range by whole turns with its
ends INWARD. A turn round, a wide end that enters the cell by the turn's rounding is read as not
entering it. An ulp, but in the direction that drops the face.

**N4. The new tracker rows cite lines that are not there.** Confidence: sure.
`the-vacuous-touch…` cites `injective.rs:5673` (the read is near `:8023`), `the-covers-want…`
cites `:3998` (near `:5830`), and `a-curve-sides-end…` cites `:11900` and `:27129` (near `:12289`
and `:27670`).

**N5. Sentences left describing the old readings (C11).** Confidence: sure.
- `injective.rs:90`, "The ε concessions": "Every point dropped lies within a few ulps, in the chart,
  of a line the face's boundary is placed on". The reach and the sheet now drop up to an
  enclosure's width.
- `injective.rs:24742`, and the like sentence at `:25065`: "the touch,
  the cover and the sheet's overlap can drop points within their few ulps".
- `present_chart_in`, `injective.rs:8841`: "run through their joints and stopped at a
  corner with a line the cell is outside of". Nothing is stopped at a corner now.
- `zero_of`, `injective.rs:10614`: "each at the cell's side or outside it by the touch".
- `docs/predicate-dimension-audit.md:1330`: "within a few ulps, in the chart".
- `work/embedchart/the-sheets-overlap-and-the-touch-concede-a-chart-length-…` still tables
  `chart_slack` for the sheet's overlap and `within_touch` and `meets` for the reach. The unit
  deletes those, and the row says to be revised if they go. It is also the row that asks for the
  metres M1 lacks.
- `work/embedchart/a-line-a-deck-moved-…`, `work/embedchart/a-clips-edge-end-a-rounding-wide-…`
  and `work/embedsmooth/the-reach-reads-…` cite the deleted `corner_reach_rows`.

### NOTE

**T1.** `joint_box`'s condition that the pair is near the vertex is redundant: `joints_at` already
asks the partner for it by key. Dropping it reds nothing. Harmless. Confidence: likely.

**T2.** Dropping the shared-edge condition on the `at_an_end` clips reds nothing. I found no body
it is there for. `zero_of` names shared edges only, so it looks like a cost choice. Confidence: likely.

**T3.** `every_withdrawn_tolerance_stays_withdrawn` fails in my direct run of the topo test binary,
on the base as well. It is not this unit's. The body reports 10,679 of 10,679 through nextest;
I did not reproduce that count. Confidence: sure of the failure, unsure of its cause.

## Claims

- **C1: falsified** at the reader (M1 to M3, executed). No wrong body certified (executed, below).
- **C2: stands for `on_cell_side` and `line_cut`** (read; `line_cut` claims nothing). `rect_corners`'
  choice is safe through `sign_on`'s value check and not for the reason written (N2, executed).
- **C3: falsified** (M3, executed). "The edge's own line or circle", "not straddling" and "inside the
  end's enclosure" each have a row by the body's table; I re-planted none of those, and the shared-edge condition beside them has no row (T2). A fourth, the width, is missing.
- **C4: falsified** (M2, executed). Listing a vertex's places and not hulling them is right for the
  one reader that asks, since a place not reached only refuses (read). A cone's apex, a sphere's
  pole and an edge used twice were not built for this reader.
- **C5: stands** (read) but for N3. The size is a ball in metres, so it holds near a pole and an
  apex. A short edge's two ends each drop their own vertex's joint.
- **C6: falsified** (M1, M4). A seam of several edges starts at the first edge found, so a window end
  may lie inside another edge's enclosure (read).
- **C7: stands** (executed for time, read for termination). Every cut costs one, `splittable` and the
  grid check leave no empty part. No walk counts were compared.
- **C8: stands** on what ran (below). Why two gains are true, from the code: a part cut at a line's
  near bound has every value of the line at or past its side, so `outside` holds of all of them;
  and the face-side half of a reflex corner's cut has no value of the line inside it, so the line
  is its side whatever the width.
- **C9: falsified in part.** I found no further count of ulps. The widths in M1 to M4 are outward
  readings that are not on the list.
- **C10: falsified** (N1). **C11: falsified** (N5).

### C10's mutants

All in one build, switched by an environment variable, against 779 fast rows of `injective` and
`clearance` (three rows over a minute each skipped). Unmutated, with those three: 782 of 782.

| mutant | caught by |
|---|---|
| `sheets` misses 1e-6 past each end | 5 rows, `a_cell_touching_a_line_misses_the_copy_of_an_extent_ending_on_it` among them |
| `meets_core` on the stored sheet alone | 5 rows, `a_cell_an_edge_runs_into_is_not_vacuous` among them |
| `a_wide_end_reaches` never | `a_cell_beside_a_convex_corner_its_other_edge_is_stored_into_is_vacuous` |
| `joint_concedes` fifty times wider | **none** |
| `at_an_end` without the shared-edge condition | none (T2) |
| `rect_corners` takes the other side when both hold | **none** |
| `line_on_side` holds wherever the line meets the cell | 14 rows |
| a stored line is past a cell where any value is | 2 rows, `a_straddling_cell_inside_the_joint_names_nothing` among them |
| the seam's window starts 1e-3 late | **none** |
| `end_enclosure` hulls a singular joint's ends | `two_records_of_equal_values_are_not_read` |
| `joint_box` without the near vertex | none (T1) |
| `line_cut` never cuts | `a_seam_is_not_cut_at_its_near_bound` |
| `end_enclosure` answers the plain bound | none (refuses more) |
| `seam_start` answers the window unchanged | none |

## Spec deviations

The code against the README's own text: M1, M2, M3. Against `window_of`'s contract: M4. The body
(`BODY.md`, "What each reader claims") says the box "is no wider than a joint concedes", which is
true of the cell, and does not say that the enclosure goes unasked: SILENT.
`seam_start` is new in this diff and moves the window of every clearance question on a seamed face.
The body never says so, except as a filed finding about windows with no seam: SILENT.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7. The first two entries matter most.

- **One question, asked in one of five places** (Q1, Q7; sure). `sheets` (`injective.rs:7765`), `joint_box` (`:24333`),
  `in_an_ends_enclosure`, `a_wide_end_reaches` and `seam_start` all decide what an end's enclosure
  may hide, and only `a_wide_end_reaches` asks how wide it is in metres. A type for "an end no wider
  than a joint" would have made the omission visible.
- **Whole-turn copies are listed by hand three ways** (Q1; sure). `meets_core` tries
  `0, k−1, k, k+1` (`injective.rs:8246`), `in_an_ends_enclosure` (`:8452`) tries them again, and `turned_copies` (`:5838`) is the third. The
  first two round in opposite directions, and nothing in either name says which (N3 is the result).
- `turned` (`injective.rs:4215`) is a one-line wrapper of `wrap_by`, beside `turned_by`, `turned_copies` and a test helper
  also called `turned` (Q1; sure).
- `line_ranges` (`injective.rs:8178`) and `line_cores` (`:8206`) repeat the same `through`/`run`/`on` preamble (Q1; likely).
- `at_an_end` and `beside` (`injective.rs:8846`) are tuples of five and four fields; named fields would read better than
  `(side, line, ei, ranges, cores)` (Q7; likely).
- `injective.rs:8828`: `if if b.posed { p.max(q) } else { p.min(q) } >= 0.0` hides the one line that decides emptiness (Q7; sure).
- `line_on_side`'s (`injective.rs:8433`) `near == at || a <= lo && hi <= b` puts two different claims in one boolean. The
  second does not say which side the face is on, and callers need to know (Q7; likely).
- "Main's slack, kept" in shipped comments dates itself: after the merge there is no other main
  (Q2; sure). It is at `injective.rs:132`, `:136`, `:5826` and `:8023`.
- `seam_start`'s doc (`clearance.rs:6205`) states "no window end lies inside a line's enclosure" as a principle. The code
  meets it for one seam of a face on a canonical turn (Q5; sure).
- `cut_at` filters `line_cut`'s answer by `lo < at && at < hi`, which `line_cut` already ensures (Q2; likely).
- `an_axis_the_window_does_not_span_counts_whole` (`clearance.rs:17518`): with the floor a count, the test's helper cuts
  the axis it is told to, so its first claim is close to a restatement (Q3; unsure).

## Rubric

- Idiom and structure: **3**. The three-way reading is clear in the parts; the width question is scattered.
- Test quality: **3**. Rows are named for their defects, but the boundary sizes hide M2 and the seam start has none.
- Doc and comment honesty: **3**. Long and mostly exact; the "few ulps" sentences and N2's premise are now wrong.

## What was executed

On the frozen head unless a line says base. Probe edits were mine and are not on this branch.

- `topo` `injective::` and `clearance::`, default ε: 1,178 passed, 0 failed.
- `presentation_rows` and `floor_rows` at 1e-6 and 1e-12: 660 of 660 at each.
- The 14 mutants above, 779 rows each.
- 54 crossing, flap and fold rows of `sweep`, solids that must not be certified, at 1e-9: 54 of 54.
- An attack on bodies: a brick grafted through each witness vertex of the reflex-corner solids, in
  five poses. 370 solids each at `f64` 1e-9, 1e-12 and 1e-6, and `Interval` 1e-9 and 1e-12. None
  read `Embedded`. `Interval` at 1e-6 was not run.
- The reflex-corner solids and poses, 65 of them: `Interval` at 1e-12, head 65 embedded, base 48
  with 17 refused; `f64` at 1e-12, 65 on both; `Interval` at 1e-6, head 65. The body's 75 and 23
  count more solids than I built, and agree in direction.
- 53 embedding rows of `sweep` at 1e-12, each side cut at 900 s: 26 passed and 2 failed, the same
  two on both sides. `a_brick_through_a_steep_elliptic_end_is_embedded_in_every_pose` refuses alike.
  `every_edge_of_a_rounded_pocket_filleted_is_embedded_in_every_pose` fails while building the solid.
- The rest of `topo`'s library rows, stopped at its 1,500 s limit: 2,491 of about 4,355 passed, 2
  failed. Both (`every_withdrawn_tolerance_stays_withdrawn` and
  `the_public_surface_door_is_read_only_outside_the_crate`) fail on the base in the same way of running.
- Time: head and base are within the noise of a loaded box; one solid by processor time
  (`Interval`, the vertex on a box face) took 20.5 s and 19.8 s on the head and 19.9 s on the base.

**Not run:** the crowns and random-rods soundness rows, the slow sets, the least ε, clippy, the
gates, and the 53 embedding rows at 1e-9. The body says the first three were not run on this head either.
No body was built with a line enclosed wide enough to reach M1 to M4.

## Rows the fix pass can lift

For `injective::presentation_rows`, beside `mod closed_line_rows`. The last needs `seam_start` to be
`pub(crate)`. It also reds at width `0`, by the turn's rounding alone.

```rust
    /// [`notched_wide`]'s cylinder face in `cell` against a plane, `V` (vertex 4)
    /// stored at `v0`, the pair sharing `near_e` of the first face's edges.
    fn against_a_plane(
        b: &Boundary,
        cell: ChartRect,
        near_e: &[usize],
        v0: (f64, f64),
        frame: geom::Frame<Interval>,
    ) -> Outcome {
        let surface = cylinder();
        let on = surface.eval(iv0(v0.0), iv0(v0.1));
        let mut b = b.clone();
        b.vertices.insert(vertex(4), on);
        let shared = b.edges[2].key;
        let b = b.with_runs().with_vertex_runs(&[vertex(4)]);
        let mut q = staircase(&[(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]);
        for (i, r) in q.edges.iter_mut().enumerate() {
            r.key = edge(40 + i as u64);
            r.ends = [vertex(40 + i as u64), vertex(40 + (i as u64 + 1) % 4)];
            for u in &mut r.uses {
                u.image = None;
            }
        }
        if !near_e.is_empty() {
            q.edges[0].key = shared;
        }
        q.vertices.insert(vertex(4), on);
        let q = q.with_runs().with_vertex_runs(&[vertex(4)]);
        let plane = Surface::Plane { frame };
        let la = Local { edges: vec![2, 3], vertices: vec![vertex(4)] };
        let lb = Local { edges: vec![], vertices: vec![vertex(4)] };
        let held = surface.eval(
            Interval::from_bounds(cell.0.0, cell.0.1),
            Interval::from_bounds(cell.1.0, cell.1.1),
        );
        let piece = |n, surface, boundary, (u, v), local, held| Piece {
            face: face(n),
            surface,
            whole: false,
            boundary,
            u,
            v,
            local,
            toward: None,
            ball: Ball::holding(on, held),
        };
        let x = piece(1, &surface, &b, cell, &la, held);
        let y = piece(2, &plane, &q, ((-0.5, 0.5), (-0.5, 0.5)), &lb, on);
        let near = Near {
            edges: near_e.iter().map(|&i| (i, 0)).collect(),
            vertices: vec![vertex(4)],
        };
        let none = FacePoses::default();
        departure(&x, &y, &near, band(), true, (&none, &none))
    }

    /// M1. The face's low `u` line is enclosed `[1, 1 + w]`, and the plane crosses
    /// the cylinder at `1 + w/2`, in the cell. With the line at `1` they cross there.
    #[test]
    fn a_cell_inside_a_wide_extent_end_is_not_read_empty() {
        let w = 0.1;
        let line = Interval::from_bounds(1.0, 1.0 + w);
        let mut b = staircase(&[(1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0)]);
        b.edges[3].uses[0].iso.as_mut().unwrap().at = line;
        for p in b.edges[3].uses[0].image.as_mut().unwrap() {
            p.x = line;
        }
        b.edges[0].uses[0].image.as_mut().unwrap()[0].x = line;
        b.edges[2].uses[0].image.as_mut().unwrap()[1].x = line;
        b.extent = Some([(1.0, 2.0), (0.0, 1.0)]);
        let cell = ((1.0 + w * 0.25, 1.0 + w * 0.75), (0.25, 0.75));
        let across = iv0(1.0 + w * 0.5);
        let radial = geom::Frame::new(
            origin(),
            Vec3::new(-across.sin(), across.cos(), iv0(0.0)),
            Vec3::new(iv0(0.0), iv0(0.0), iv0(1.0)),
        );
        let got = against_a_plane(&b, cell, &[], (1.0 + w * 0.5, 0.5), radial);
        assert!(!matches!(got, Outcome::Certified { .. }), "{got:?}");
    }

    /// M2. The corner's two lines are enclosed a millimetre wide; the cell is
    /// `1e-10` wide, so its own ball passes and the joint's does not.
    #[test]
    fn a_small_cell_in_a_joint_wider_than_conceded_is_no_joint() {
        let c = CornerBox { d: 1e-3, half: 1e-10, ..AT_V };
        assert!(!is_the_joint(c, Partner::AtV));
    }

    /// M3. The shared edge's end is enclosed `0.45..0.55`. With the end at `0.525`
    /// the face holds the plane's circle in its interior all along the cell's top.
    #[test]
    fn a_cell_inside_a_wide_end_names_no_edge() {
        let d = 0.05;
        let level = geom::Frame::new(
            Point3::new(iv0(0.0), iv0(0.0), iv0(0.5)),
            Vec3::new(iv0(0.0), iv0(0.0), iv0(1.0)),
            Vec3::new(iv0(1.0), iv0(0.0), iv0(0.0)),
        );
        let cell = ((0.5 - d, 0.5 + d / 2.0), (0.25, 0.5));
        let got = against_a_plane(&notched_wide(d), cell, &[2], (0.5 + d / 2.0, 0.5), level);
        assert!(!matches!(got, Outcome::Certified { .. }), "{got:?}");
    }

    /// M4 (`seam_start` made `pub(crate)`). A window holds every angle of the face.
    #[test]
    fn a_window_started_at_a_wide_seam_holds_a_whole_turn() {
        for w in [0.0, 1e-14, 0.1] {
            let mut b = staircase(&[(0.0, 0.0), (TURN, 0.0), (TURN, 1.0), (0.0, 1.0)]);
            b.edges[3].uses[0].iso.as_mut().unwrap().at = Interval::from_bounds(0.0, w);
            let again = b.edges[3].uses[0].clone();
            b.edges[3].uses.push(again);
            let (lo, hi) = crate::clearance::seam_start(&cylinder(), &b, Axis::U, full_turn());
            assert!(
                hi >= certified_hi(super::turned(iv0(lo), 1.0)),
                "{w}: ({lo:e}, {hi}) is {:e} short of a turn",
                TURN - (hi - lo)
            );
        }
    }
```
