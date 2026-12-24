# Review of PR 10462, `curve_pair::InOnePlane`, at `57bf59f0a1`

## Verdict: NOT-MERGEABLE-AS-IS

There is one MAJOR, and its cause is one line. The rest of the change held up well: `meet` is unchanged over 7,920 reads, and no meeting was lost or invented in the fuzzes, the band-edge joints or the touches. Counts: 1 MAJOR, 5 MINOR, 4 NOTE.

The probes are `crates/geom-brep/src/curve_pair/review_{draw,probe_rows,compare_rows}.rs` on this branch. They print, and assert little. The mutants are `review/mutants.patch`, chosen by the `MUT` environment variable. The branch's own sources are the PR's, plus three `mod` lines.

## MAJOR

### M1. The gap that backs a root compares a point with itself in two of the seven arms. DEMONSTRATED

`curve_pair.rs`, `Found::read_placed`: the gap is `b(c.tb) − c.point`. That is the gap between the two places only where `c.point` is the first span's point at `c.ta`. It is not in two arms:

- **`LineConic`**: `line_beside_conic` (`pose.rs`) sets `point = k.point_at(theta)` and `tb = theta`, where `k` is the second span.
- **`CircleEllipse`**: it is read swapped, so the point is the ellipse's, again the second span's.

There the gap is zero whatever `ta` is. The doc ("in the band's gap it escalates, and past the band ... refuses and is never read as no meeting") is false, and so is the PR body's "past the band it refuses". `posed`, for `meet`, does it right: it resets the point to `a.carrier().eval(c.ta)`.

What I ran:

- **The guard alone** (`gap_is_vacuous_...`). Two parallel lines 0.1 m apart, a root at 0.5 on each, ε 1e-9. With the first line's point it refuses. With the second line's point it answers one meeting, inside both, margin 0. The author's `a_root_whose_places_part_is_refused` tries only the first line's point.
- **The whole door** (`big_radius_orders`). A circle of radius 1e4 about the origin, a line crossing it, ε 1e-12, 200 pairs. Circle first, 92 escalate on `PairGap`. Line first, all 200 answer, with margin 0. In 80 of the 92 `meet` escalates too. The worst pair answered has its two places **1.017e-11 apart, past K·ε = 1e-11**. At radius 1e5 and the same ε the worst is **8.5e-11, 85ε**; in 52 pairs there line first answers a meeting, circle first refuses, and `meet` answers none. At ε 1e-11 and radius 1e5, 97 of 200 split by order.
- **Circle and ellipse** (`vacuous_gap_by_arm`). Radius 1e4, ε 1e-12: ellipse first, 76 of 200 escalate on `PairGap`; circle first, none does.

So the door gives a definite meeting whose parameters name two points outside the band's zero, in the worst cases past its escalation width, says its margin is zero, and answers differently by argument order. It is a wrong place without a word, and `meet` escalates on most of the same pairs. It needs a large radius for the band: about 1e4 at ε 1e-12, and 1e5 at 1e-11. At ε 1e-9 one pair in 200 split, at radius 1e6. It blocks because this guard is what the PR offers against a wrong root, and it is absent in half the orders.

Evidence on the cause: mutant 3 resets the point to `a.carrier().eval(c.ta)` first. Both orders then escalate at one rate (94 and 95 of 200 in `vacuous_gap_by_arm`). Single pairs still split by order, 24 of 200 in `big_radius_orders`, now in both directions. The author's rows stay green, so no row sees the difference.

## MINOR

### m1. Charting a short arc can move it far past the zero, and then the door panics. DEMONSTRATED (`tilted_short_arc`)

An arc's circle can be turned about the arc's chord while every point of the arc stays within ε of the face. The chart keeps the radius and projects the centre, so the arc moves by `rφ²/2`, with `φ` up to about `8rε/L²`. That is about `32 r³ε²/L⁴`, which is not bounded by ε. `plane.rs`'s header says that charting drops "up to the band's zero", which covers the height and not this. ε 1e-9, r = 1, height 5e-10, and `read_edge_incidence_held` (tier 3's check 5) reads each edge on the plane:

| chord | moved by | line ending at the arc's middle | line crossing there |
|---|---|---|---|
| 1e-2 | 8.0e-10 | meets | meets, places 8e-10 apart, margin 2e-16 |
| 5.5e-3 | 8.7e-9 | **escalates** | **meets, places 8.7e-9 apart, margin 2e-16** |
| 5.3e-3 and less | 1.0e-8 and more | **panics** in `Span::joined` | **panics** |

`meet` answers every one of these correctly. Without debug assertions the last row would be a silent miss (by inspection). For a tilted full circle the error is negligible. The geometry is contrived, and I did not search for a producer of such an arc, so I do not call it a MAJOR. It should be bounded or refused before the face checks or the census read this door.

### m2. A caller's data can reach `Span::joined`'s assertion. DEMONSTRATED (`sketch_lowering`, `big_radius_orders`)

`InPlane::span` names the ends on every read, and `joined` asserts that each is within K·ε of the carrier's own. The workspace keeps debug assertions in release.

- A sketch arc whose stored end is 11ε off its circle panics. `SketchSpan::of` takes any segment and refuses only a sweep or a radius, and profile validation is meant to read segments that are not yet validated.
- Exact arcs of radius 1e5 and 1e6 at ε 1e-12 panic by rounding alone: 58 and 193 of 200 pairs, of which `meet` answers 39 and 178.

At ε 1e-9 no radius up to 1e6 panicked.

### m3. "No reading decides coplanarity and no caller asserts it" is not so. BY-INSPECTION

`plane.rs` header, lines 7-9. Three ways for a caller to assert it:

- `in_sketch` takes two `SketchSpan`s, and neither holds which sketch it is from. Two sketches' spans go in and are read as one plane. Its doc is one line and does not say so.
- `on_record` takes `(SurfaceKey, Span)` pairs. The caller pairs the key with the span, and nothing ties them. Keys of two bodies' arenas can be equal.
- `Charted::held` builds a `Charted` under a key from any surface the caller likes.

The spec has the same limit for the second. The text should say what each door rests on.

### m4. An edge that stands definitely off its face is read as in it, and nothing says so to a caller. DEMONSTRATED (`edge_off_its_face`)

A line lifted by 1e-8, 1e-3 or 5 m over the plane, on the right record, meets the line below it, inside both, margin 0. `meet` says none. That is what "never read" implies, and the answer follows C5. But a reader that moves from `meet` loses that check, and neither `on_record`'s docs nor the PR says that the caller owes edge-on-face first.

### m5. The rows do not pin that a span keeps its holder's ends, nor a place in the gap. DEMONSTRATED (mutants)

These leave all of `in_one_plane_rows` green:

- **11** ignores every given end; **17** uses the carrier's own ends in the chart; **14** does so for a sketch's far vertex. This is C5's "a span there keeps its ends as its holder has them". It changes answers: two edges whose carriers stop 0.9ε either side of their vertex meet when the ends are named and escalate when they are not (`holders_ends`). The rows' vertices are the carriers' own ends up to rounding.
- **2** reads a place in the band's gap as inside. No row has a root there.
- **16** makes `SketchSpan::endless` do nothing. The one full-turn row does not meet the seam.
- **13** drops the second edge's end from `given`. **9** gives coplanar circles a slant of 1 m: there are no concentric circles in the rows.

## NOTE

- **n1. A touch's arc can be on another turn than its meeting. DEMONSTRATED (`arc_turns`), and it is #10332's, not this PR's.** A circle over `(−1 + 6π, 1 + 6π)` touches at 18.85 with its arc's ends at 6.283. Even with no extra turn a touch at 0.000 has ends at 6.283. `meet` gives the same. The points are right on the carrier, and a reader that compares parameters with the span would be wrong. The arms that read the subdivision do not do it.
- **n2.** `InOnePlane::on_record` accepts an edge square to the plane. Its charted direction is no direction, and `meet` escalates on `Tilt` with one meeting in `found` (`edge_off_its_face`, last case). Honest, but the row it names is odd.
- **n3.** Some touches refuse, typed. At ε 1e-12 and `Interval`, up to 23 of 60 (two ellipses, aspect 200) on `TouchSpread` or `CoplanarSubTouch`, where `f64` answers 57. At ε 1e-6, up to 5 of 60 with an ellipse, mostly on `CarrierRead::Gap`, at both scalars. At ε 1e-9, one of 60 in one cell.
- **n4.** In the lifted comparison `Tilt` is read for two lines. It is their angle in the plane, so it is right, but the row's name now means two things.

## The claims

| # | Result | What I ran, or read |
|---|---|---|
| 1 | **Held** | 1,620 pairs with the two edges lifted by 3.7 and −12.1 m: answers, refusals and logs identical bit for bit. No row of tilt, `PlaneApart`, `LevelFlat` or `SlantTight` but two lines' own angle. |
| 2 | **Held** for no meeting lost | `fuzz_crossings`: 150 pairs × 9 kind pairs × 3 ε, both orders, 3 frames, against my own dense-sampling oracle; aspect to 20, spans up to 7 turns away, near-full and full turns, meetings to 1e-5 of the span from an end. `fuzz_t_joints`: an end 0 to 30ε off the other. Every definite answer is right; one flagged difference is a double crossing my oracle's sampling missed, and one is a crossing joined to an end's meeting at ε 1e-6. |
| 3 | **Broken** | M1 and m1. In the fuzzes the points and parameters were the caller's own, reversed arcs and turned planes included. |
| 4 | **Broken** | m1 for the bound, m4 for the edge definitely off. |
| 5 | **Broken as worded** | m3. The two constructors are the only doors, by inspection of the private fields. |
| 6 | **Held at ε 1e-9; fails loud at 1e-12** | `sketch_lowering`: radii 1e-3 to 1e6, sweeps 1e-6 to a full turn, both senses, read back to rounding. An arc shorter than ε reads as its ends, rightly. At 1e-12 and radius 1e6 it refuses or panics (m2). No angle is computed, by inspection. |
| 7 | **Held as far as run** | `dual_tangent`: the point's and both parameters' tangents agree with central differences to about 1e-8, both orders. 2,700 pairs near the band read the same in both orders (`order_near_the_band`), M1's scale aside. `from-computed-sites.sh` passes. **Not settled**: a wide box over a parameter, and `Sym`. By inspection the place is sound: any point serves, and only differences leave. |
| 8 | **Held** | 7,920 reads of `meet` (3,960 pairs in two seeds, `f64` and `Interval`), answers with full decision logs, byte-identical between the frozen head and the merge of the two bases. Lines with conics are 6 of 11 groups, coplanar, tilted and lifted by 0.01 to 100ε and freely. `LevelFlat` and `LevelArc` were read in 984 of them. `SlantTight` and `TouchZero` were **not** reached. The 418 `curve_pair` rows pass (one ignored). |
| 9 | **Held** | `fuzz_touches`: 60 touches × 8 kind pairs × aspect 2, 20, 200 × ε 1e-6, 1e-9, 1e-12, at `f64` and `Interval`. Each one answered is one touch, within 1.6e-8 of the drawn point. The refusals are typed (n3). Crossings as in claim 2. |
| 10 | **Held for this PR** | Kinds right in claims 2 and 9. The arcs' ends stand 2.0 K·ε apart as documented, and up to 2.7 K·ε for two ellipses of aspect 200 at ε 1e-6. n1 is the base's. |
| 11 | **Held** | Read, and the author's row. The one unlisted refusal is `Desync`, unreachable by inspection. |
| 12 | **Partly** | 14 mutants. Red: 5 (sweep off by 1e-10), 6 (root unread), 7 and 8 (span clearance), 12 (chart at a box). Green: 2, 3, 9, 10, 11, 13, 14, 16, 17. 3 is the likely fix, and 10 (no projection gap) is probably equivalent, since the clearance covers it. |
| 13 | **Sound, with one unreported** | Below. |

## Spec deviations

The five reported:

- *A face's edges are lowered too*: needed, and the reason holds. It is where m1 and m4 come from, and the PR does not say so.
- *The walk is no oracle for a touch*: true, and the drawn point is a fair substitute. My touches agree.
- *No second `Span` constructor*: an improvement, though it brings `joined`'s assertion (m2).
- *The far vertex is passed in*: right.
- *The chart stands at a point*: right; mutant 12 shows why.

Not in that list: the refusal of a spline or a spiric is under "For the reviewer" and is filed. **Unreported**: the spec has each candidate settled by its place, and the PR adds the gap, which is good, but does it in only some arms (M1).

## Rubric

- **Idiom and structure: 4.** The arms are shared and not copied, and the type is small. `read_placed` repeats `pair_both`.
- **Test quality: 3.** Wide over places, scalars and orders, with a log check that bites. But the holder's ends and the gap's side are not pinned (m5, M1).
- **Honesty of docs and comments: 3.** The PR body is open about limits. Three stated guarantees are false: the gap refuses past the band, no caller asserts coplanarity, and charting loses at most the zero.

## Style

Questions exercised: Q1 to Q8. The first three matter most.

1. **`Found::read_placed` is a second `pair_both`** (`curve_pair.rs`). Same gap on the same row, almost the same `side` closure, same three places. They differ in what a positive gap means and in the order of reading. M1 is the drift that this invites: `posed` normalises the point before one and nothing does before the other. **sure** (Q1)
2. **The candidate's `point` has no stated owner** (`pose.rs`, `Candidate`; `swapped`). Which span's point it is depends on the arm, and `posed`'s doc is the only place that says so. A type or a field that names the span would have stopped M1. Other readers of `c.point` after `swapped` are worth a look. **likely** (Q7)
3. **The module docs did not follow the code.** `curve_pair.rs` still says "One entry point (`meet`)" and lists how candidates are read without `read_placed`. `pose.rs`'s 800 lines of header describe the router and the slant and never say what `Given` skips. Its `line_beside_conic` and `conic_conic` say "(module docs)" for it. **sure** (Q4, Q5)
4. **`Coplanarity::Given` is a flag tested in four places** (`pose.rs`: `line_conic`, twice in `line_beside_conic`, `conic_conic`), beside `Slant::h: Option`, which says the same thing again. A caller could pass `Given` with a slanted pair, and nothing would notice. The split functions could be entered directly by the plane door, with no flag. **likely** (Q7)
5. **`conics_in_one_plane` takes `(coplanar, slant, arm)` as one tuple**, and `line_beside_conic` takes three tuples and an enum. They look grouped to satisfy an argument-count lint and not because they belong together. **likely** (Q7)
6. **`SketchSpan` and `InPlane` are one struct but for `edge`**, and `in_sketch` copies field by field. `InPlane { span: SketchSpan, edge }` would say it. **likely** (Q1)
7. **The `Desync` arm in `InOnePlane::meet` states an invariant the type could hold**: both spans were checked at construction, and the carrier is still a `Curve3`. The comment does the type's work. **unsure** (Q2)
8. **`turn_of` reads a sweep's sign off its number.** `Arc2::angle_swept`'s doc is at pains that the turn is handed in. Two other `turn_of`s exist (`topo/src/shell.rs`, `topo/src/tied_vertex.rs`) with other meanings. A shared "sense of this arc" door may be missing. **unsure** (Q1)
9. **There are now two lowerings of a sketch segment to a carrier**, this one and `sweep::swept::placed_segment_spec`. The spec leaves the question to the PR, and the PR does not take it up or file it. **likely** (Q1, Q6)
10. **`given` matches `(Some, Some)` and `_`** for a state that is always both or neither, since the pair's two sides each carry their own option. An enum on the pair would hold it. **likely** (Q7)
11. **`line_conic`'s doc gives `Given` a sentence that lists three steps in one breath**, and reads worse than the four lines of code. **unsure** (Q2)
12. **`a_root_whose_places_part_is_refused` tries only the order that works** (Q3, the premise that leaves out the failing case). **sure**

I looked for false premises left by the refactor of `Slant::lean` and `screened`, and found none.

## What I executed, and what I did not

Executed, in the `dev` profile at default ε: the 14 probes in `review_probe_rows.rs`, the `meet` comparison on both trees, the 14 mutants against `in_one_plane_rows`, `curve_pair`'s 418 rows, `from-computed-sites.sh` and `work.py lint`.

Not executed: the rest of geom-brep's suite, topo, profile and sweep, clippy, the doc gate, the suites at other ε, `Sym`, wide boxes, and hosted CI. The mutants were not run against rows outside `in_one_plane_rows`. Nothing was cut short by a limit. I saw no other review's branch or comments.
