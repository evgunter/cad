# Review: the corner readings (PR 9588's rule, as built)

Head read: `53a61dc5ac02a52b310fa76b027fc628cfa9a417`. Diff against
`cc226939dcdde452a34d1f21db58f22cd953071c`.

## VERDICT: NOT-MERGEABLE-AS-IS

Two readers answer `Certified` for a pair of faces that cross (F1, F2).
The defect is one: the readers that rest on "the cell lies whole inside an
enclosure" never ask how wide the enclosure is, and at a wide one the claim
is false. Main answers `Split` on F1's pair.

**What limits it.** I reached both at `departure` on hand-made boundaries,
and **not** through a whole body's embedding verdict, in about a dozen
attempts (under C1). The widths needed (F1 past the band, F2 past `4ε`)
come from a stored value that is itself a box, as the symbolic box scalar's
are (the tree asks the embedding of a slab over `±0.1`). A line or a joint a
few ulps wide, which is what a numeric body stores, is read correctly.
On every body I could build, the head loses nothing main has.

---

## Findings

### MAJOR

**F1. A cell inside the enclosure of the face's own end line is read as
holding none of the face, at any width.** `crates/topo/src/injective.rs`,
`sheets` (7765) with `end_enclosure` (7849), used by `present_chart_in`.
`sure`. **DEMONSTRATED at `departure`; a regression against main.**
On a periodic axis a copy "meets" the cell only where the cell runs past the
end's far bound, so a cell inside the enclosure is `Sheets::Missed`, hence
`Presentation::Vacuous`, before any line is read. The README says the
opposite of that cell: "the line is the cell's side away from the face, and
the face may lie anywhere in the cell". Where the line's true value is the
enclosure's low bound the face fills the cell. A plane crossing the wall
there, sharing one vertex with it, comes back `Certified`. No width is
asked, neither the band nor a joint, and it holds all along the line, not
only at a joint. The wall's next cell has its rectangle moved out over the
strip, which might be thought to cover it; by reading, not run, it does not,
since a pair is first parted on the cells' own balls.

```
cargo nextest run -p topo --lib a_wall_crossed_inside_its_own   (first row to lift: FAILED)
low line [1, 1]      crossed at u 1.0008 : Split         (head and main)
low line [1, 1.001]  crossed at u 1.0008 : Certified { corner: false }   main: Split
low line [1, 1.1]    crossed at u 1.08   : Certified { corner: false }   main: Split
```

**F2. `joint_box` asks the size of the cell and not of the enclosure, so
any small cell anywhere in a wide vertex enclosure is certified as the
joint.** `injective.rs`, `joint_box` (24333), `joint_concedes(p.ball, …)`.
`sure`. **DEMONSTRATED at `departure`; new on this head.**
The README's condition is that "the enclosure holds one vertex's joint, no
wider than the joint concedes". The code bounds the cell's ball by `4ε` and
asks only that the cell lie inside both lines' enclosures. With `V` enclosed
`±1e-3` or `±0.1`, a cell of half-width `1e-14` lying `9e-4` or `9e-2` from
`V`'s stored point, on the partner's plane, is `Certified`; with `V` exact
the same cell is `Split`. A meeting there is over a hundred thousand
times farther from the vertex than the concession. The unit's own row,
`a_box_wider_than_the_joint_concedes_is_no_joint`, widens the enclosure and
the cell together, so it cannot see this.

```
cargo nextest run -p topo --lib a_small_box_in_a_wide_vertexs   (second row to lift: FAILED)
V +-0     cell on V        joint_box false  Split
V +-1e-3  cell 9e-4 off V  joint_box true   Certified { corner: false }
V +-1e-1  cell 9e-2 off V  joint_box true   Certified { corner: false }
```

### MINOR

**F3. A shared edge is still named inside an end wider than a joint.**
`injective.rs`, `in_an_ends_enclosure` (8452) and the `at_an_end` loop
(8880). `sure` of the contradiction, `unsure` of a false certificate. The
README says such an end "puts the face in every cell the end may lie in,
and names nothing there". The first half is done (`a_wide_end_reaches`); the
second is not: with the end enclosed `0.5 ± 0.1` the cell `(0.41, 0.45)`
has `zero Side(YHi, EdgeKey(3v1))`. Main names it too. This is F1 and F2's
class, the third reader of four.

**F4. A seam-started window is not a superset of the face where the seam is
wide.** `clearance.rs`, `seam_start` (6205). `sure` of the reading, no body
reached. The window runs from `b` to `a + τ` for a seam enclosed `[a, b]`, so
the strip `[a, b]` is in no window: a seam `1 ± 1e-3` leaves `2e-3` of the
turn unread, `1 ± 0.1` leaves `0.2`. `window_of`'s own doc (6237) opens "A
window must be a SUPERSET of the face's region". It fires only where the
window equals `full_turn()` exactly, and the builders set the reference
direction at the seam's vertex, so every seam I saw there was exact and
lost nothing. Nothing bounds the width or says why the strip may be skipped.

**F5. No row of the per-PR fast set holds four of the new readers.** `sure`.
Of 14 changes I planted, nine red no row of topo's fast library set (4952
rows each); the table is under C10. The heaviest: the
joint concession multiplied by a thousand (`joint_concedes`); the seam's
window started `1e-6` past the seam, or ended `1e-3` short of its copy
(`seam_start`); `joint_box` asking one of the two lines; a shared line read
on the wrong side (`rect_corners`). The first and third also pass all ten of the
unit's bodies I asked at 1e-12, slow rows included. The BODY says only two of the lane's
changes are of this kind. The sweep rows it leans on for those two
(`a_reflex_corner_on_a_cells_side`, all eight) are on
`.config/nextest.toml`'s slow list (3432): they run at night, and on a PR
only if it spells or edits them, so a later change to these readers in
`injective.rs` alone meets none of them before it merges.

**F6. `rect_corners`' stated reason is false in the case this diff adds.**
`injective.rs:10428`. `sure` of the sentence, `unsure` of any harm. It says
"the cell lies wholly on the rectangle's side of the vertex". For a cell
inside a line's enclosure (`[_, _]` in `side_at`) the vertex may lie
anywhere across the cell, so part of the face in it can be on the other
side. Beside a reflex corner, cell `(0.4991, 0.5005) × (0.25, 0.5)` with the
line `0.5 ± 1e-3` is given `Point(XHi, YHi)`; main gave `Through(YHi)`. At a
few ulps the points concerned are inside the joint, so I have no false
certificate; the argument `sign_on` rests on needs a width it does not state.

**F7. The README's *Not yet* list leaves out a reading the unit itself
filed.** `sure`. "No window end lies inside a line's enclosure" is the
principle `seam_start` states, and
`work/embedchart/a-line-in-a-full-turn-windows-strip-is-read-at-both-ends.md`
says it is not met on 63 faces and that reading a line at both ends "is
sound is not shown". It is in the BODY's "What stays" but not beside the
rule, where CLAUDE.md asks for the gap to be marked.

**F8. Stale sentences the change leaves behind (C11).** `sure` of each.
- `injective.rs:90`: "Every point dropped lies within a few ulps, in the
  chart, of a line". A point is now dropped anywhere in the line's
  enclosure, whatever its width. It is the module's statement of what a
  certificate excuses, so this one matters.
- `injective.rs:8842`: edges "run through their joints and stopped at a
  corner with a line the cell is outside of". Nothing is stopped at a corner
  since `reaching_ranges` went; the BODY says so.
- `injective.rs:10614`: the lines are "at the cell's side or outside it by
  the touch". They may now lie inside it.
- `injective.rs:24742` and `:25064`: soundness arguments that list "the
  touch, the cover and the sheet's overlap" as the concessions, "within
  their few ulps". The sheet's overlap has no slack now and drops a whole
  enclosure instead, and `joint_box` is not listed.
- `clearance.rs:9046`: `cut_at` cuts at a corner's line "enclosed within the
  touch of the cut" and at the midpoint "where that line is enclosed wider".
  That limit is gone.
- `crates/sweep/tests/self_intersection_proves_injectivity.rs:6075`: "Red if
  a line enclosed wider than `few_ulps` is not cut there".
- `crates/sweep/tests/a_reflex_corner_on_a_cells_side.rs:360`: `at_interval`'s
  doc still tells of a corner "past the touch", refusals at 1e-12 and "the
  poses `posed` names are those that still refuse there"; its one caller
  left asks at the least ε alone.
- The filed row above cites `injective.rs:2746` and `clearance.rs:5001`,
  neither of which is the code named, and evidence on a probe branch.

### NOTE

**F9. The notched bends cost more at `Interval`.** `sure`. Head against main,
splits: 430 against 261, 542 against 341, 508 against 368, on a partial torus
notched at half its turn, at the default ε and at 1e-6. They hold on both, and the
sum over all bodies is level (113,794 against 112,319). The BODY gives no
count.

**F10. A tube of two torus walls whose shared line is `±2e-5` wide takes
200 s to embed, against 1.3 s exact, at the same 251 splits.** `unsure`: the
time is per reading, at the symbolic scalar, and I did not run main on it.

---

## The claims

- **C1 no false certificate: FALSIFIED (executed)** at the departure, F1 and
  F2; not at a body. Bodies tried: a rod through the wall of a one-face torus
  at its boxed seam; a tube whose profile circle is two arcs, so two walls
  share a line `±2e-7` or `±4e-5` m wide, with a square rod through the wall
  inside that strip, at ε 1e-9 and 1e-6, against each wall. Exact, the walk
  answers `Crosses` (or a sliver at 1e-6). Boxed, it answers `Refused`
  (depth budget or sliver) every time, never `Embedded`. The reason is that
  faces that share nothing are parted by distance and never read a
  presentation, so F1 and F2 reach only faces that share an edge or a
  vertex. I did not find a body whose faces cross and share one there.
- **C2 the cell inside a line's enclosure: stands (executed)** for the side
  picked at a few ulps; the reason given for it at a corner is false (F6).
- **C3 the shared edge near its end: falsified as text (executed)**, F3. The
  three conditions: "not strictly inside" and "whole inside the end's
  enclosure" each have a unit row I read; the third, `whole`, has a row for
  a spline. I found no body for any of them.
- **C4 one vertex's joint: FALSIFIED (executed)**, F2. The other conditions
  (two lines, partner at `V`, one sheet, no other vertex) stand on their
  rows, read; places are listed, not hulled (read). Asking only one line
  reds nothing on the fast set, nor the unit's
  bodies at 1e-12 (F5).
- **C5 what the reach drops is the joint's: stands (read only).**
  `a_wide_end_reaches` measures the end's own box in metres
  (`chart_ball`), so a pole, an apex and a thin torus are read in metres
  and not in the chart. Both ends of a short edge are each asked. It is the
  one reader of the class that asks the width.
- **C6 copies a turn on: FALSIFIED (executed)** at a wide seam, F4, and in
  F1's reader. Stands for the exact seams every body I built has. The
  strip read twice is filed and open (F7).
- **C7 the walk ends: stands (executed).** A cut costs one, a cell no float
  splits takes the other axis, and the grid refuses. 168 to 174 bodies and
  poses at each ε, all ended; counts under F9.
- **C8 what moves: stands (executed)**, see the table. No body main
  certifies is refused.
- **C9 what is left is listed: stands but for F7 (read only).** The other
  slacks I found (`misses_by_a_rounding`, `pole_band`, `meridian_of`,
  `on_sheet`, `vacuous`, `inward`) are each on the list. The unbounded
  widths of F1 to F4 do a slack's work and are on none.
- **C10 tests: partly falsified (executed)**, F2's row and F5.
- **C11 stale sentences: falsified (read only)**, F8.

### C8: what I built, head against main

Drilled block (two seams, and at a lean), bends, stepped and notched sectors
and notched bends at turns 0.3, 1.0 and 2.1, a stepped ring, a block with all
edges filleted (two radii) and chamfered, a rod filleted and chamfered. Each
as built, turned, moved 100 m out and mirrored, at `f64` and `Interval`.

| ε | poses asked | head embedded | main embedded | lost | gained |
|---|---|---|---|---|---|
| 1e-6 | 168 | 168 | 168 | 0 | 0 |
| default | 168 | 168 | 168 | 0 | 0 |
| 1e-12 | 165 | 154 | 153 | 0 | 1 |

At 1e-12 the 11 others are not embedded on either (the notched bends of 1.0
and 2.1, refused or not built). A cross-drilled rod is not built at
`Interval`; at `f64`, default ε, it holds on the head in all four poses
(400 to 510 splits), as it does on main with
the same counts. Two crossed rods united had not finished
after 5 more minutes on the head and I stopped it: **not covered**.

Why two gains are true (read from the code):
- *The bend of 0.3, notched and mirrored, `Interval`, 1e-12* (main refuses
  its plane against the torus after 1316 splits; the head holds it at 153).
  The line through the notch's corner is wider than main's touch, so halving
  always left a part of it in the cell. `line_cut` cuts at its near bound. The
  outer part has every value of the line at its far side, so it holds none
  of the face. The inner part's rectangle is moved out to the line's far
  bound, so it holds every point the face can have there, and the plane is
  signed over all of it.
- *The rod less the foot, `Interval`*: the same cut, on `v = 1`, enclosed
  `7e-15`. The line is a non-periodic one, so F1's reader is not in it.

Both strips are orders below the band, so what they excuse is within it.

### C10: my 14 changes

Each alone, on `topo`'s library rows under the `ci` profile. The sweep column
is the eight reflex-corner rows, the cone top and the node of one shared arc,
at 1e-12.

| # | change | red on topo's fast rows | sweep rows |
|---|---|---|---|
| 1 | `sheets`: a copy met by under `1e-9` is missed | 5, among them `a_strip_beside_a_shared_line_is_presented_however_thin` | not run |
| 2 | `line_on_side`: any line overlapping the cell is its side | 14, among them `beside_a_reflex_corner_a_line_inside_the_cell_names_no_corner` | not run |
| 3 | a line partly past the cell is `outside` | `a_straddling_cell_inside_the_joint_names_nothing`, `a_cell_past_a_reflex_corners_cut_…_is_vacuous` | not run |
| 4 | `meets_core`: running in by under `1e-9` reaches none | `an_edge_running_into_a_cell_past_a_few_ulps_reaches_it` | not run |
| 5 | `joint_concedes` a thousandfold | **none** | **none** (10 of 10 pass) |
| 6 | `end_enclosure`: a pole's hull read as one end | `two_records_of_equal_values_are_not_read`, a row about two sphere records, by a count of splits | not run |
| 7 | `end_enclosure`: a posed end read as an enclosure | **none** | not run (no sphere in them) |
| 8 | `line_on_side`: a posed line read as one value | **none** | not run (no sphere in them) |
| 9 | a posed line is past only where all of it is | **none** | not run (no sphere in them) |
| 10 | a posed boundary not marked `posed` | **none** | not run (no sphere in them) |
| 11 | `joint_box` asks one line | **none** | **none** (10 of 10 pass) |
| 12 | `rect_corners` takes the wrong side | **none** | `the_bar_on_the_meridian_plane_at_f64` red, by a refusal; the node row cut off by my limit |
| 13 | `seam_start` starts `1e-6` past the seam | **none** | none in 9; the cone top was still running at 717 s, against 32 s unchanged, when my limit cut it off |
| 14 | `seam_start` ends `1e-3` short | **none** | not run |

Changes 13 and 14 drop a strip of the face from its window, and 5 excuses a
meeting `4000ε` from a vertex: by reading, those three would certify a wrong
body. Changes 7 to 10 together say the `posed` flag, a parameter threaded through
about 135 fixtures, is held by no row I ran.

### Spec deviations

- An end wider than a joint "names nothing there": SILENT (F3).
- "The enclosure … no wider than the joint concedes": SILENT (F2).
- A window end in a line's enclosure where no seam starts it: reported in the
  BODY, not on the README's list (F7).
- The least ε is not run, and the notched half donut's mirrored refusal
  there is pinned "untraced": reported.

---

## Rows to lift

Both go in `injective.rs`'s `presentation_rows`. Run as
written on this head: 2 run, 2 failed, on the assertion named.

```rust
/// **A wall crossed inside the enclosure of its own low line is not
/// certified**: the low line `u = 1` enclosed `[1, 1 + wide]`, and a
/// plane through the cylinder's axis crossing the wall along the ruling
/// four fifths into that enclosure, the pair sharing one vertex. The
/// wall whose line is the enclosure's low bound holds that ruling. Red
/// if a cell inside an extent's end is read as holding none of the face.
#[test]
fn a_wall_crossed_inside_its_own_lines_enclosure_is_not_certified() {
    let v3 = |x: f64, y: f64, z: f64| Vec3::new(iv0(x), iv0(y), iv0(z));
    for wide in [1e-3, 0.1] {
        let mut b = staircase(&[(1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0)]);
        let e = Interval::from_bounds(1.0, 1.0 + wide);
        b.edges[3].uses[0].iso.as_mut().unwrap().at = e;
        b.edges[3].uses[0].image =
            b.edges[3].uses[0].image.map(|im| im.map(|p| Point2::new(e, p.y)));
        b.edges[0].uses[0].image.as_mut().unwrap()[0].x = e;
        b.edges[2].uses[0].image.as_mut().unwrap()[1].x = e;
        b.extent = Some([(1.0, 2.0), (0.0, 1.0)]);
        b.facts = Some(Facts::default());
        let b = b.with_runs();
        let s = cylinder();
        let u0 = 1.0 + 0.8 * wide;
        let cell = ((1.0 + 0.7 * wide, 1.0 + 0.9 * wide), (0.0, 0.25));
        let plane = Surface::Plane {
            frame: geom::Frame::new(
                s.eval(iv0(u0), iv0(0.0)),
                v3(-u0.sin(), u0.cos(), 0.0),
                v3(u0.cos(), u0.sin(), 0.0),
            ),
        };
        let q = staircase(&[(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]).with_runs();
        let shared = b.edges[0].ends[0];
        let (la, lb) = (
            Local { edges: vec![0, 3], vertices: vec![shared] },
            Local { edges: vec![], vertices: vec![shared] },
        );
        let piece = |n, surface, boundary, (u, v): ChartRect, local| Piece {
            face: face(n),
            surface,
            whole: false,
            boundary,
            u,
            v,
            local,
            toward: None,
            ball: Ball::holding(origin(), s.eval(iv0(u0), iv0(0.1))),
        };
        let x = piece(1, &s, &b, cell, &la);
        let y = piece(2, &plane, &q, ((-0.25, 0.25), (-0.25, 0.25)), &lb);
        let near = Near { edges: vec![], vertices: vec![shared] };
        let none = FacePoses::default();
        let got = departure(&x, &y, &near, band(), true, (&none, &none));
        assert!(
            !matches!(got, Outcome::Certified { .. }),
            "{wide:e} wide, crossed at {u0}: {got:?}"
        );
    }
}

/// **A small cell inside a wide joint's enclosure is no joint**: `V`
/// enclosed `±d`, `d` far past what a joint concedes, and a cell
/// `1e-14` about its stored point. Red if only the cell's size is asked.
#[test]
fn a_small_box_in_a_wide_vertexs_enclosure_is_no_joint() {
    for d in [1e-3, 0.1] {
        let wide = CornerBox { d, half: 1e-14, ..AT_V };
        assert!(!is_the_joint(wide, Partner::AtV), "V enclosed ±{d:e}");
    }
}
```

For F4, in `clearance.rs`'s `floor_rows`: a cylinder boundary whose line
`u = 1 ± 1e-3` one edge uses twice, asked of `seam_start` with
`full_turn()`; assert the window is no shorter than `TURN`. It comes back
`(1.001, 7.282…)`, `2e-3` short.

---

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8 (Q6 above, under deviations).
The three that matter most are marked **(!)**.

- **(!) S1, Q5/Q7: "inside the enclosure" is a claim with no width in its
  type.** `injective.rs:7765`, `:8425`, `:8452`, `:24333`; `clearance.rs:6205`.
  `sure`. Five readers each take an `Interval` and conclude something only
  true when it is narrow, and one (`a_wide_end_reaches`, 8282) remembers to
  ask. The condition is stated once in the README and held by convention at
  each site. F1 to F4 are this one thing; I would look for a sixth wherever
  a bound of a line is passed on as an `f64`.
- **(!) S2, Q1: the copies of a range a turn on are enumerated three times.**
  `injective.rs:5843` (`turned_copies`), `:8258` (`meets_core`), `:8464`
  (`in_an_ends_enclosure`). `sure`. The stored range and `k - 1, k, k + 1`
  about the nearest one, with outward ends in one and inward in the others.
  The three differ in which bound they keep, which is the part that decides
  soundness, and nothing names that difference.
- **(!) S3, Q8: the module doc is 229 lines before the first item, and its
  account of the concessions is now wrong in its first sentence** (F8).
  `injective.rs:1`. `sure`. This diff grew it again. "Eight places" is a hand
  count of a list that this change alters.
- S4, Q1: `line_ranges` (8178) and `line_cores` (8206) are the same walk of
  edges, uses and joints, keeping the outer or the inner bounds. `sure`.
- S5, Q1: `turned` (4215) is `wrap_by` (4220) under a second name, public so
  that one other module can call it. A test helper of the same name with
  another meaning sits at 31013. `sure`.
- S6, Q7: `if if b.posed { p.max(q) } else { p.min(q) } >= 0.0` (8828).
  `sure`. It is the line that decides whether a cell holds any of the face,
  and it has to be read twice.
- S7, Q7: `posed` is told to `present_chart_in` twice, as its parameter and
  as `b.posed` (8711, 8828). `likely`. Nothing keeps them equal, and
  `vacuous` is given the one while the test above it reads the other. The
  same shape may be wherever a boundary is passed with a flag about it.
- S8, Q2: `Boundary` gained a `posed: false` line at 135 places in
  this diff, and `Cell` a `cuts: 0` at 15. `sure`. Each fixture spells every
  field by hand, so the next field costs the same again.
- S9, Q5: `b.facts.is_none()` (7798) stands for "this boundary was lifted for
  a question with no verdict", which the doc has to explain. `likely`. An
  absent fact and a kind of question are two things.
- S10, Q2: `end_enclosure` (7849) skips a singular end "whether or not tier
  3's facts name the vertex singular", by two tests in a row, one geometric
  and one by key. `likely`. Either the second is redundant or the first
  misses a case that the text does not give.
- S11, Q7: `at_floor` (9344) is `cuts >= floor` with an eight-line doc.
  `unsure`. A field compared twice may not need a door.
- S12, Q3: the joint rows are asked through one fixture with `d` and `half`
  both `1e-14`. `sure`. Rows that vary one of two sizes and hold the other
  equal to it cannot tell which is read (F2). I would look at every fixture
  here with one tolerance used for two things.
- S13, Q4: sweep test docs carry the history of refusals by PR number and
  tracker path (`a_reflex_corner_on_a_cells_side.rs:360`, `:510`).
  `sure`. Much of it was deleted in this diff and what stayed is what went
  stale.
- S14, Q2: `line_cut`'s doc has a line that runs on past the others
  (5766), as do `on_cell_side`'s module paragraph (125). `sure`, small:
  text spliced in and not re-read.
- S15, Q7: `line_cut` skips an edge used twice because "the cut has nothing
  to stand on" (5760). `unsure`. The reason is about emptiness of a part,
  while the function only picks where to cut; `corner_cut` beside it asks
  no such thing.

---

## Rubric (1 to 5)

- **Idiom and structure: 3.** `reaching_ranges` and three slacks go, but the
  same enumeration is written three times and the width condition has no
  home (S1, S2).
- **Test quality: 3.** Each condition of `joint_box` has a named row; one
  cannot see its defect (F2) and nine of my fourteen changes red nothing on
  the fast set.
- **Doc and comment honesty: 3.** The BODY discloses its two uncaught changes
  and what was not run; the module's own statement of what a certificate
  excuses is now false (F8).
- **What was executed: below.**

## What was executed

All on this head unless named, built in target directories outside the
worktree, `Compiling topo` seen in each.

- `topo`'s fast set, default ε, clean tree (`cargo nextest run --profile ci
  -p topo --no-fail-fast`): 6089 run, 6089 passed, 837 skipped.
- The unit's library rows (`presentation_rows`, `floor_rows`, `posed_rows`,
  `margin_rows` and all of `clearance::`), clean tree: 879 of 879 at 1e-6
  and 879 of 879 at 1e-12.
- The unit's bodies in `sweep` (the eight reflex-corner rows, the cone top,
  the node of one shared arc, the slab over a box), clean tree:
  11 of 11 at the default ε, 11 of 11 at 1e-6, 11 of 11 at 1e-12.
- My bodies, head and main, at three ε: the C8 table.
- 14 changes: the C10 table.
- Unit probes of F1 to F4 and F6 on the head, and F1, F3 and F6 on main.
- The crossing bodies of C1, on the head only.

Only read: C5, C9, C11, the reasons in C8, `work/` rows, the BODY. Not run: the
two long soundness tests, the least ε, the rest of the slow sets, clippy and
the doc gates, and the union of two crossed rods.
