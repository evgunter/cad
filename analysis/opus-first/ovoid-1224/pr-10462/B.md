# Review of PR 10462, `InOnePlane` (C5's plane instance)

Frozen head `57bf59f0a1c4f2e3bc889a57312a83a24ed19072`, checked out by hash. The PR's own changes were read as the diff against the merge tree of the two base PRs (`68fd4630c7`).

## Verdict: NOT-MERGEABLE-AS-IS

1 MAJOR, 5 MINOR, 5 NOTE. No fault was found in either base PR.

The MAJOR is narrow: the charting of a tilted short arc. Away from it I found no wrong answer, over some 37,000 decided readings against an oracle of my own, and `meet` is unchanged on 84,000. The rest of the unit is sound, and I would expect to approve it once the MAJOR is settled and MINOR 1 to 3 are fixed.

## MAJOR

### 1. A short arc that the validator reads on its face is met silently wrong: a meeting is missed, and another is made up

`crates/geom-brep/src/curve_pair/plane.rs:15-19` and `:310-347` (`Chart`). DEMONSTRATED at the door and at the validator's read of one edge. Not run through a whole body.

A circle or an ellipse is charted as a conic of the same size about its projected centre. That moves its image by up to `r(1 − cos τ)`, `τ` the tilt of the whole carrier. The module doc says that what charting drops is rounding, "and up to the band's zero where the edge stands off its face". That bounds the height of the edge's points, and not `τ`: a short arc can be tilted far about its chord and never leave the zero.

Input: `r = 1`, chord 0.005, ε 1e-9, tilted 2.88e-4 rad about the chord. Its greatest height is 0.90 ε. Its charted image moves 41.5 ε.

| the arc and | truth | `InOnePlane`, debug assertions off | `meet` |
|---|---|---|---|
| a line that runs 20.7 ε on past it | they meet, 0.90 ε apart | **`Ok`, no meeting** | one crossing |
| a line that stops 20.7 ε short of it | apart | **`Ok`, one crossing** | no meeting |

Both orders do the same. So do `r` 0.5, chord 0.01, ε 1e-7 (32 ε) and `r` 1, chord 0.0003, ε 1e-12 (3,200 ε). With debug assertions on, `Span::joined` panics on these instead, so a debug build is loud and a release build is not.

**A body at rest can hold this edge, as far as its face is concerned.** The validator's check 5 (`topo`'s `edge_on_plane`) reads it by `read_edge_incidence_held`, over the edge's span, and admits all of these arcs. That reader's doc says so on purpose: "An arc on its face whose circle leaves the face past the arc's ends is on the face here" (`pcurve_cache.rs`, `read_edge_incidence`). The mint's own `read_incidence` takes the whole turn and refuses each of them, so the two reads differ on just this class. How often an operation or an import makes such an edge I did not settle.

Searching for the greatest tilt that the validator's read admits, over 180 combinations of ε, `r`, aspect and span, 63 move the image by more than 0.05 ε, and many by hundreds. For a circle of radius 1 it passes the zero below a half-span of about 0.04 at ε 1e-6, and 0.007 at ε 1e-9.

No caller reads the door yet. It blocks all the same, because it is the failure that the brief names, the readers planned for this door are the validator's and the census's own, and the module doc tells their authors that this case is covered.

## MINOR

### 1. No row pins a root's place on the first span

`curve_pair.rs:961`, `in_one_plane_rows.rs`. DEMONSTRATED (mutant 2).

With `a.place_param(c.ta)` replaced by `Place::Inside`, all 11 rows pass. The same change to `b`'s place goes red only in the unit row `a_root_whose_places_part_is_refused`. So a door that reports a meeting off the end of the first span would pass the suite. No fixture has a root that is on one carrier's span and off the other's. This is the failure that the brief names as the danger. The code is right today: 11,364 crossing readings in my random pairs hold no such case.

### 2. No row pins "ends as their holder has them", nor a full turn's missing ends

`plane.rs:287-299` (`InPlane::span`). DEMONSTRATED (mutants 9 and 10).

Dropping the holder's vertices, so that each end is the carrier's own point, leaves every row green. So does dropping `endless`. The first is a "What it builds" item of the spec, and the ruled text of C5. Every fixture's vertex is its carrier's own end to rounding.

It matters: with two edges' own ends each 0.9 ε from one shared vertex, unnamed ends refuse 230 of 400 pairs, and named ends read one meeting at the vertex, exactly, in 400 of 400. That is a ready fixture.

### 3. `read_placed` reads no gap where a line comes first and a conic second

`curve_pair.rs:965`. DEMONSTRATED for the margin, BY-INSPECTION for the missing guard.

The gap is `|b(tb) − c.point|`. For `(line, conic)` the pose's `c.point` is the conic's own point at `tb`, so the gap is zero by construction. The other order measures the real distance. For a line 0.6 ε over a circle, at ε 1e-9:

| order | margin on both sides |
|---|---|
| line, circle | `0.0` |
| circle, line | `6.0e-10` |
| `meet`, either order | `6.0e-10` |

So the doc's "the gap between the two places is the pair's own, which a meeting reports and which backs the arm's root" is false in one order, for the commonest pair. `posed`, a few lines above, takes `a.carrier().eval(c.ta)` first for this reason and says so. I found no wrong place that follows: in 6,600 near-touch readings, no reported point was more than 1.5 ε off either span.

### 4. At `Interval` and ε 1e-12 the door refuses plain line crossings that `meet` decides

`curve_pair.rs:965-972`, `plane.rs:270` (`stood`). DEMONSTRATED.

60 random pairs of each kind per plane, crossing at a wide angle, spans up to 20 m, line origins up to 30 m from the crossing:

| pair at `Interval`, ε 1e-12 | flat plane | tilted plane |
|---|---|---|
| line × line, door refuses and `meet` answers | 7 | 20 |
| line × circle | 3 | 10 |
| line × ellipse | 4 | 5 |

The refusals that I printed are all on `PairWalkRead::PairGap`, with enclosures like `[0, 1.7e-12]`. None occurs at `f64`, nor at ε 1e-6 or 1e-9. The refusal is loud, so it is safe. But the PR body's table says "decided, with the same answer" for lines and circles at both scalars, and says that standing the chart at a point cured the pairs that `meet` answers and the door refused. It cured the author's fixtures. Reading the root by `Found::read` instead does not help, so the width comes from the charted carriers. It wants a row or a tracker item before profile validation and check 9 move here.

### 5. "No caller asserts it" is not so for a sketch

`plane.rs:5-10`, `:204` (`in_sketch`), `:118` (`SketchSpan::of`). DEMONSTRATED for the end, BY-INSPECTION for the sketch.

- `SketchSpan` names no sketch, so `in_sketch` takes spans of two sketches on two planes and answers. The caller asserts that they share one, and neither function says so.
- `of` takes the far vertex as an argument and checks it only by `joined`'s debug assertion. A line from (0.5, 1) to (0.5, 2), given the end (0.5, 0), reads in release as meeting the x axis at (0.5, 0), a metre from that line.
- `SketchSegment::Arc` already stores its far vertex `b`. `of` ignores it and takes `end`, so an arc has two sources for one point, and nothing compares them.

## NOTE

1. **An edge definitely off its face is answered as if it lay in it.** DEMONSTRATED. A line 1 m over the plane crosses one in it, and the point given is the first edge's, so the two orders give points 1 m apart. `meet` says no meeting. That follows from C5, and the validator's `PlanarBoundaryResidual` is what catches it. But no caller is told that moving from `meet` to this door gives up that catch. An edge square to the plane refuses with an invalid margin on `EdgePairPose::Tilt`, a row that has nothing to do with it.
2. **`parted` changes no row in the plane arm** (mutant 12). `spans_apart` answers whatever it would have.
3. **The precedence of an end's own point over the carrier's in `given` is unpinned** (mutant 7), for the same reason as MINOR 2.
4. **At a near touch within the zero, the two orders can name different ends of one contact** (`stop, on` against `on, start`). DEMONSTRATED, and it is the ends-first rule, as in `meet`.
5. **`Charted::held` puts any plane under any key**, so `on_record` has a door by which a caller does assert the plane. BY-INSPECTION. It says so itself. The module header does not.

## Each claim

| # | claim | result | what I ran |
|---|---|---|---|
| 1 | no height, tilt or offset is read | **held** | Read every path from both constructors. A line lifted by 1 mm and by 1 m gives the same answer and parameters. |
| 2 | no meeting is lost by placing roots | **held** (MAJOR 1's loss is the chart's, and not the root's place) | Random pairs with a planted crossing, and an oracle by sign changes of the implicit form: aspects to 1,000 and to 1,000,000, spans that start up to 4 turns away, full turns, ends down to 30 ε from the root, all nine ordered kinds, ε 1e-6, 1e-9, 1e-12. 10,969 and 21,093 decided readings, no miss. 3,886 decided touches, no miss. |
| 3 | no false meeting, none at a wrong place, parameters the caller's | **broken** by MAJOR 1's arcs, held elsewhere | The same runs check each point's distance to both spans, and each parameter against its point. One flag at aspect 57,000 was my oracle's: the true distance is 1.2e-14. |
| 4 | charting loses nothing that matters | **broken** | MAJOR 1, NOTE 1. A line charts within rounding of its projection. |
| 5 | two constructors are the only doors | **held for records, broken for sketches** | MINOR 5. The fields are private. |
| 6 | the lowering of a segment is exact | **held** | Radii 1e-3 to 1e6; sweeps ±1e-6, ±0.3, 3, −π, ±2π, 2π − 1e-6 and 2π − 1e-9, both senses; 50 starts, 3 crossings each. The point is within 1.3e-15·r of the truth. At `r` 1e-3, ε 1e-9 and sweep 1e-6 the arc is 1e-9 m long, and its end answers. No angle is computed. |
| 7 | the chart's origin is right | **held** | At `Dual<f64>` the plane and one edge move: point and parameter tangents equal a central difference to all 6 printed digits, on the 5 pairs that met. The gate passes. The order changes only NOTE 4. The `Sym` lane was only read. |
| 8 | `meet` is unchanged | **held** | Two populations, 48,000 and 36,000 readings, base tree against head: answers and whole decision logs are byte-identical. The second is mostly near-level pairs (4,763 answers with a meeting, 8,676 refusals). |
| 9 | right where `meet` refuses | **held** | On the tilted plane at `f64` the door alone decides 252 of 360 ellipse crossings and 229 of 360 touches (circle × ellipse and ellipse × ellipse). Where both answer they always agree, kind included. |
| 10 | kind and span clearance come through | **held** | Every touch's arc ends, on the caller's parameters, lie on both curves within 25 ε, in a sketch and on a record. Mutants 13 and 14 go red. |
| 11 | refusals are honest | **held** | Read, and the author's row. Nothing reaches the walk. NOTE 1's `Tilt` refusal is odd but loud. |
| 12 | the rows can go red | **partly broken** | 15 mutants: 10 red, 5 survive (2, 7, 9, 10, 12). |
| 13 | the differences from the spec are sound | **mostly held** | Below. |

## Spec deviations

- *A face's edges are lowered too*: sound, and better than the letter. Its cost is MAJOR 1 and MINOR 4, and neither is reported.
- *The walk is no oracle for a touch*: sound. My own touch oracle agrees with the drawn points.
- *No second `Span` constructor*: sound.
- *The sketch constructor takes the far vertex*: needed for a line, and redundant for an arc (MINOR 5).
- *The chart stands at a point*: sound. The body overstates what it cured (MINOR 4).
- **Not reported**: the spec asks for a span that keeps its ends as its holder has them. It is built, and no row reads it (MINOR 2).
- **Not reported**: the spec sends a line and a conic through "`route`'s projection gap" and then the level arm. The code runs `parted` and then `spans_apart`. That is right after #10340.

## Rubric

- **Idiom and structure: 4.** The two shared arms are split cleanly, and `InPlane`/`Chart` is a small, readable idea. `read_placed` repeats `pair_both`.
- **Test quality: 3.** Wide over kinds, scalars, orders and places, with a real oracle for crossings. But the first span's place and the holder's ends, two parts of the contract, can be deleted with every row green.
- **Honesty of docs and comments: 3.** The PR body is candid, and gives the reviewer the right premise to attack. The module header's two strongest sentences ("no caller asserts it", "up to the band's zero") and the gap's doc are each not quite so.

## Style

Questions exercised: Q1 to Q8. The ones that matter most are marked **(!)**.

- **(!) `read_placed` is a second `pair_both`** (Q1, `curve_pair.rs:956-985` against `:860-900`). Sure. The same gap margin, the same row, and the same `side` closure from `Place` to `Hit`, copied. They differ in what an off gap means and in how records of places are kept: one supersedes them, the other leaves them on the log. The class is "a reading of a pair by its own parameters". There are now three composers of it (`read_pair`, `read_posed`, `read_placed`), and I would look there for the next.
- **(!) "One entry point (`meet`)" is no longer true** (Q4, `curve_pair.rs:24-25`). Sure. `InOnePlane::meet` is a second. The same header's first bullet lists how each candidate is read, and leaves out the new way.
- **`pose.rs`'s module docs do not know that a plane can be given** (Q4, `pose.rs:10-340`). Sure. Every new function says "(module docs)" for its argument, and the module docs describe only the pair whose tilt was read. "Read on both spans, the slant included" (`:112-114`) is now one of two cases.
- **Coplanarity is passed twice in the line's arm** (Q7, `pose.rs:1969-1999`). Likely. `planes` is a parameter, and `Slant::h` is `None` exactly when it is `Given`. `place` then branches on `planes`, `flat` on `h`. Either alone says it, and nothing holds the two together.
- **A walk's row is recorded by a door that never walks** (Q5, `curve_pair.rs:966`). Likely. A refusal here says `PairWalkRead::PairGap`, so a reader of the log or of the refusal's words is sent to the walk. The PR body says that nothing falls through to it.
- **Tuples stand in for arguments** (Q7, `pose.rs:2503-2509`, `:1945-1951`, `curve_pair.rs:536`). Unsure. `(coplanar, slant, arm)` groups a kind, a length and a lever that belong together only by the argument limit. It is the file's habit and not this PR's invention.
- **`Chart::vector` is `Frame::in_plane` for a direction** (Q1, `plane.rs:310-312`). Likely. A frame has the point's form and lacks this one, so the pair of dot products is written here again. I would look for others.
- **`given` branches on a pair of options that only ever agree** (Q7, `plane.rs:253-261`). Likely. Both spans have an edge or neither does, by the constructors. The `_` arm quietly covers the two mixed cases, which a type with two variants would not have.
- **"Neither door holds a carrier with no closed form" returns `Desync`** (Q2, `plane.rs:234-237`). Unsure. An invariant told in a comment at a fallible site. The carrier is a `Curve3` where a three-way conic type would make it so.
- **The row `no_tilt_or_height_is_read` watches two names** (Q3, `in_one_plane_rows.rs:732`). Likely. It lists `Tilt` and `PlaneApart`. A reading of the height under any other row (`Offset`, `Swing`, `Closest`) would pass. It can go red, and it guards less than its title.
- **`every_way` never varies a parameter's start** (Q3, `in_one_plane_rows.rs:122-150`). Sure. Lines and arcs always run from 0, so "it keeps every parameter" is tested only where 0 is the answer. My runs with a phase of their own and turns away found nothing wrong.
- **The spline and spiric gap is filed and marked *not yet*** (Q6). Nothing owed. MINOR 4 is the one narrowing that has no row.

## What I executed

- The `curve_pair` rows of geom-brep, `ci` profile, at the default ε on the frozen head: 378 passed.
- `in_one_plane_rows` with 15 mutants, switched by one environment variable (`review/mutants.patch`).
- Probes on this branch: `crates/geom-brep/tests/probe_probe.rs` (random pairs), `probe_aim.rs` (aimed inputs), `probe_cmp.rs` (old against new) and `probe_common/`. Most ran optimised with debug assertions off, and the tilted arcs with them on as well.
- `from-computed-sites.sh` and `work.py lint`: both pass.

**Not executed**: the rest of geom-brep's suite; the slow set; topo, profile and sweep; the suites at ε 1e-6 and 1e-12 (my probes cover those bands); clippy, fmt and the doc gate; `Sym`. The known failure at 1e-12 that the body names was not checked. Near touches, where most pairs refuse (5,093 of 6,600), are covered more thinly than crossings.

**Isolation**: no other review's branch, report or comment was fetched or seen.
