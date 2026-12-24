# Review of PR 10371 (`onecopy/walk-touch-spread`) at `d16c60b0382`, against `108c4161cf1`

## Verdict: NOT-MERGEABLE-AS-IS

One MAJOR. The bound is right and the code computes it, but the hold does not reach the census reader that the row names. A meeting refused on its spread is still handed out in `MeetRefusal.found`, and the census reads `found` as an answer. Nothing regresses there; the row is closed on something that did not change. The fix may be small, but it needs a choice, because the loft's stacking door relies on that same `found` entry.

I saw no other review of this PR, and no other session's notes on it. The PR has no comments, reviews or threads.

**The gate.** At this head the hosted run shows `gate ok` = success with every test, lint and interval job `skipped`; only the change filter and the merge ref ran. So the green check is evidence of nothing, and the verdict rests on the author's local runs, which I did not repeat. The body does not say that the hosted jobs were skipped.

## The claims

1. **The bound: held.** I derived it independently, constants included.
   - Convexity: the box's part on the spans is convex and holds 0, so `g·J(x)x ≤ 0` at a span's end and at a box side alike.
   - `w·J₀x ≤ σ_w·|J₀x|`, since `J₀x` lies in the tangent plane. Dividing by `y` is safe, since `y ≥ μ|x|`, and `y = 0` forces `x = 0`.
   - `1 − |cos φ| ≥ sin²φ/2` gives `μ`.
   - Numerically: about 153,700 random pairs of circular arcs, in and out of plane, with cut spans. No violation, worst `|x|`/bound 0.993. So it is nearly tight.
2. **One reading to two: holds for pairs, broken as worded for points.** The pairs lie within `r₁ + r₂` of each other. The reported *points* need not lie within the zero, in two cases:
   - *Two operand orders* report points on different carriers, so the gap adds. Shallow crossing at slope 0.02, height 0.9 zeros, each witness 0.34 zeros off: both orders are answered, 1.13 zeros apart (demonstrated).
   - *An end of one reading.* The full span is answered at the crossing. The same carrier trimmed 5 zeros past it is answered `AtEnd`, 5.00 zeros away, although the closest pair is on both spans (demonstrated).
   - I also looked for a near-touch lens answered at either of two crossings: 50 combinations of ε, radius and dip, 48 meets each. Every one refused.
3. **The code computes that bound: held**, by reading. `ρ = 2e`, both curvatures over it, doubled, read in the zero band. Charging nothing for rounding is right by `[simple.conditioned]`. One part of that clause is not met (MINOR 4).
4. **`curvature_near`: held.** I tried to break it with random splines: degree 1 to 5, rational and not, knots of every multiplicity, `u` at knots and near ends, both one-sided windows. Truth was measured by marching arc length.
   - About 66,500 bounds as the code routes them (2,900 on the new branch), and 45,800 with the new branch forced. None too low; worst true/bound ratio 0.9998.
   - The check can fail: with `A/v²` in place of `A/(v/2)²` it found 59 violations.
   - All at `f64`. At `Interval` I only read the code and spot-checked it.
   - All of its readers rest on it as an upper bound. In `window` and `crosses` one that is too small would prune, or prove a crossing, wrongly.
5. **`C′` across unreported knots: held.** `crease_runs` reports every interior run of multiplicity ≥ degree. Below that the homogeneous net is C¹ with positive weight, so the rational curve is too. The runs above agree.
6. **Holding `Undecided` only: mostly held.** The filed numbers reproduce: 1.93, 2.43 and 8.81 zeros for the sphere circles, 1.91 for the thin ellipse. The witness's doubled bound is 5.77, which is 2√2 × 2.04. *Not settled*: slanted closed-form `Undecided` meetings. The body gives no reason beyond "not the walk's", and no row holds them. 360 line × circle poses at `Interval` gave me none.
7. **The plane touch: held.** The pin fires on a true pose. By reading, the basin proof is the stronger condition, so only the slack can refuse there. I did not search for needless refusals.
8. **Outcomes that moved: incomplete, and the crease loss is overstated.** No finished body can have the crease (MINOR 1). `ring_path` has an outcome that is not listed (MINOR 2).
9. **The pins: each tabled red was seen, for the stated reason.** Removing `SpeedNear` also turns the crease unit test red. The first pin is worth keeping, as the only guard against over-refusal. But the bound's own terms are not pinned (MINOR 3).
10. **The decision log: held where I looked.** One narrow case is a NOTE.

## MAJOR

**M1. The held meeting still reaches `Declared::confine`** (demonstrated).
- `walk.rs`, `placed`, returns `found: met.points` with the refused meeting inside.
- `curve_pair.rs:469-476` says that `found` holds meetings *decided before* the refusal, which a consumer may read as an answer.
- `census/curved.rs`, `meetings_of`, does so: any non-empty `found` is returned as the interiors' meetings, with nothing pushed. Pass 5′ (`census.rs`, `pair_curved_edge_edge`) builds its spot from the first one and calls `confine`. That is the reader the row and the body name.
- Shown through `interior_meeting`, on the PR's own touch (`y = kx²/2`, `z = kx²/2`, both orders, default ε):

| radius (zeros) | `meet` | the census's two points | errors |
|---|---|---|---|
| 32 | refuses, `TouchSpread` | 1.12 zeros apart | 0 |
| 100 | refuses, `TouchSpread` | 3.50 zeros apart | 0 |
| 320 | refuses, `Exhausted` | 11.20 zeros apart | 0 |

- With the walk's hold removed, the census reads the same points.
- The third line is the wider class: `found.finish(..)?` and the walk's budget refuse before `placed` runs, so their `found` carries unheld meetings as well.
- The coplanar touches do not have this: their hold refuses in the pose, before the touch is a meeting.
- Dropping the entry is not free: `loft/stacking.rs:564` reads `found` to refuse verified contact.

## MINOR

1. **The crease row describes a shape that no finished body has** (read). `work/onecopy/a-crossing-at-a-splines-crease-…md` names "a polyline, or an import with full knots at its corners". DESIGN `[topology]` says every edge carrier is C¹ strictly inside its cell. The import splits edges at creases (`knot_split.rs`, `split_edges`, before any face's `meet`), the loft cuts its walls there (`loft.rs:1137`), and tier 3 reports `CreasedCurve` (`validate.rs:1328`). step-import's 12 knot tests pass on this head. So the loss is confined to raw pairs of curves; its P2 and its "shape" paragraph should say so. I built no body through the editor's doors.
2. **An unlisted outcome in `ring_path`** (read). `spline_crossings` read an `Undecided` meeting as `Ok(None)`: the path says nothing, and another is asked. A spread in the gap is now `Escalated`, which `meet_refused` returns as an error. A refusal past the band still reads `None`.
3. **Neither correction term of the bound is pinned** (demonstrated). Deleting `G·K/μ`, or `K·ρ/√2`, leaves all 41 tests I ran green (`placed_rows`, `touch_spread_rows`, `kind_rows`, `truth_rows`, `one_spline_rows`, the crease test). The grid test's circle bends square to `h`, so the gap never couples. The gap term matters: without it, random pairs violate the bound by up to 457 times. A ready pose, in zeros: tangents `(1, 0.02, 0)` and `(1, 0, 0)`, gap 0.9 along `z`, `K = 5.5e-4`, `ρ = 20`. `beside` answers `None`; with the gap dropped it answers `Some(0)`.
4. **`beside` divides by `μ` before deciding it** (demonstrated, `polish.rs`). At an exact touch (`μ = 0`, `G = 0`) the margin is `0/0`, and it escalates with an invalid margin. The docs say that a touch refuses, and that a narrower enclosure may settle an undecided divisor; here none can. `[simple.conditioned]` asks for the vanishing quantity to be decided first.
5. **"So they lie within the zero band of each other"** (`pose.rs`, "Two readings") needs the gap between two orders, and the end case. "A touch's spread", just above it, already states the first.

## NOTE

- `curvature_near`: where the net's floor is definitely not positive and `SpeedNear` is undecided, the fallback is not finite, and `placed` refuses on `Meter` rather than escalating, with the undecided reading superseded. Read, not reached: on the cusped net, widened inputs gave an unbounded enclosure, which should escalate.
- `EdgePairPose::TouchSpread` has no row in `docs/predicate-dimension-audit.md`. That is older than this PR, but the PR adds rows for its other three decisions and widens this one.

## Ratings

- **Idiom and structure: 4.** One bound with one home, and both arms go through `placed`; it loses a point for the refusal's `found`.
- **Test quality: 3.** Every named red is real, but the bound's two correction terms can go unnoticed, and no pin reads through a consumer.
- **Honesty of docs and comments: 4.** The lost answer, the corrected row and the unrun suites are all disclosed. The crease row's shape and the "within the zero" sentence are wrong.

## Style

Questions exercised: Q1 to Q8.

- **(matters most) Q5: `MeetRefusal.found` promises decided meetings, and now also carries ones refused for their place.** `curve_pair.rs:469-485`, `walk.rs` `placed`. The type cannot say which it is. Probably a class: look at every reader of `.found` over a `meet` refusal, `singularity.rs:661` and `walk.rs`'s one-spline parts included. *sure*
- **(matters most) Q2: the proof's premises are held by prose.** `beside(gap, curvature, span)` takes three bare scalars that must be about one pair and one box. The caller pairs them by hand, and the 60-line proof is in another file. *likely*
- **(matters most) Q1: the speed argument is in the tree twice.** `Curve3::one_way` (`geom/src/curves/on_carrier.rs:1217`) proves speed at a point less `accel_hi_over` times the run, at a quarter; `SpeedNear` proves it at a half. Neither names the other, and the bounds' home is `geom::carrier_speed`. *likely*
- **Q1: `2e` has several spellings.** `kind::arc_level` is exactly `escalate_width · 2`, `placed` writes it out again as `span`, and `pose.rs:3039` has another `arc_level`. The proof's `ρ = 2e` is tied to none of them. *sure* that they are separate, *unsure* that they should be one.
- **Q1: `placed` repeats `window`'s and `crosses`'s opening**: read both carriers, take `ders1`, sum two `curvature_near`, build `Along::two_sided`. That is three copies of one step, with `angle_past_turning` close to a fourth. *likely*
- **Q1: the doubling is done in three places**: in `placed`, at the subdivision's call (`touch.spread + touch.spread`), and not at all in `angle_spread`'s two calls. `spread_held` wants "the most two readings can lie apart", and each caller has to know that. *likely*
- **Q7: `spread_held(Option<T>)`** makes three callers write `Some(..)` for one caller's `None`. *unsure*
- **Q7: `closed` picks the arm to hold by `WindowSpans::Held`**, a fact about the window's extent, standing in for "touch of the other's plane". A new `Tangent` with a held window would be held silently, and one with `MayPass` would silently not be. *likely*
- **Q7: `placed` takes a filter closure with two callers**, one of them `|_| true`. *unsure*
- **Q4: `TouchSpread`'s own doc**, "the points a touch may lie at are one" (`pose.rs:910`), now also covers crossings that are no touch. *sure*
- **Q8: `pose.rs`'s module docs grow by another long section**, much of it about the walk, which lives in `walk.rs`. *likely*
- **Q3: the grid test's `read > 150`** counts poses, and says nothing about which term was exercised. *sure*
- **Q6: slanted `Undecided` meetings are left as they were, with no row.** *sure*

## Deviations from the rulings

**Disclosed:** `m₋` is not held and the row's text is corrected; the crossing at a crease is lost and filed P2, which the ruling allows; crossings at a proved angle are filed and not held; slanted `Undecided` meetings are left, without a schedule; the other crates' suites were not run.

**Not disclosed:** refused meetings still reach readers through `found` (M1); the `ring_path` outcome (MINOR 2); that no finished body can hold the crease (MINOR 1); that the hosted jobs were skipped at this head.

Nothing was pushed or posted. My probes and mutants are reverted.
