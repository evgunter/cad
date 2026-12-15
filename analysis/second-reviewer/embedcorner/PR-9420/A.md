# Review r1 of PR #9420 at frozen head `a3a3ae1a9b`

## Verdict: APPROVE-WITH-FIXES

I found no unsound read. The fixes are to pins and to text: the unit row and the needle row claim more than they pin, and the PR body overstates in three places.

Line numbers are at the frozen head, in `crates/topo/src/injective.rs` unless another file is named.

## What the probes showed

All four are hosted `probe.yml` runs on instrumented copies of the frozen head. Each run is red by design: every probe test ends in a deliberate panic so that its output is printed.

- **Adversarial unit cases (run 49650305113):** 91 cases on the plane fixture. Every one whose face reaches across the graph is refused.
  - A straight `O′` tangent at `V′`, or turned outward by 1e-3 down to 1e-12 rad, is `Local`.
  - A curved `O′` that dips inside and crosses the continuation past `V′` inside the cell is `Local` (four shapes); one tangent and bending outward is `Local`.
  - A wall wholly across the arc, or across either continuation, is `Local`.
  - On arcs of radius 1e2, 1e4 and 1e6, `O′` outward by 3e-7 rad and `O` outward by 2e-7 rad are both `Local`.
  - Ends fattened by 1e-12, 1e-9 and 1e-7: the reflex and tangent cases stay `Local`.
  - The sound cases read: baseline, a curved `O′` tangent and bending inward, and the three large radii.
- **Needle and oblique cut, far reading on and off on one tree (runs 49650323010, 49652446416, 49653887798):**

| body | far reading | verdict | splits | certified | cornered |
|---|---|---|---|---|---|
| needle 10° | on | Embedded | 380 | 105 | |
| needle 10° | off | Embedded | 398 | 108 | |
| needle 3° | on | Embedded | 306 | 80 | |
| needle 3° | off | Embedded | 337 | 83 | |
| needle 1° | on | Embedded | 228 | 52 | |
| needle 1° | off | `Uncertified{4v3, 7v1, 3v3, Departure}` | 253 | 53 | |
| oblique cut, f64 and Interval alike | on | Holds | 12 | 12 | 6 |
| oblique cut, f64 and Interval alike | off | Holds | 18 | 18 | 12 |

- The needle makes 31, 31 and 36 successful far readings at 10°, 3° and 1°, so the new path runs at each angle.
- The oblique cut makes 2 successful far readings at each scalar.
- The re-pinned floor is a real improvement, not a masked loss: 18 certified pairs fall to 12 at both scalars.

## Claims

1. **Soundness of the two-ended reading: not falsified.** DEMONSTRATED on the plane fixture (above); BY INSPECTION otherwise.
   - `D` holds no boundary because `O′` is read against the tangent over every column, as `O` is.
   - An `O′` that continues `E`'s conic is refused (`Local` in the probe).
   - `O′ = O` is already refused by `th.corner.lens`.
   - Dropping `ends_at` for a far reading is conservative: `Along::ending` then cuts nothing.
   - Every far refusal, `Structural` included, is mapped back to the original `Local`.
   - The continued span has the same turn cap as `through_of`.
2. **MF2: the check is unreachable, so it is not a missing pin.** DEMONSTRATED (run 49650305113).
   - With `run.is_some()` dropped, six fixtures where `O` is a run and `O′` leaves inward all stay `Local`. Each one reaches the run arm's `!rest.is_empty()` refusal (5897).
   - The reason: the run arm re-clears with `clear(.., None, None)` (5850), which does not admit `O′`. `V′` is in `R`, so `O′` is in reach as a wall beside that does not end at `V`.
   - `O′` cannot be an analytic seam, since that would put a second edge at `V′`, which `far_through` refuses.
3. **MF10 to MF14.**
   - MF10 and MF13 cover each other: BY INSPECTION, at any scalar.
     - With `V` and `V′` both on the run read, all of `E` is on it, so any other run is continuation only.
     - A column-lift of `E` would need columns a turn wide, which the under-a-turn span cannot cross.
     - With MF13 off, `V′` is still in `R` on some run, and `apart` refuses that run.
     - Enclosures only widen the refusals.
   - My fixtures do not separate the two: every long-arc case is `Local` with both switches off, refused earlier.
   - MF11: the argument holds.
   - MF12: redundant with `corner.lens`.
   - MF14: sound; the wording is finding 6.
4. **`far_read`: it cannot put a corner into a reading.** BY INSPECTION. It only removes a `Structural`; every reading keeps its own checks. Its cost is finding 5.
5. **Pins: partly vacuous.** Findings 1 to 3.
6. **Interval scalar.** The oblique cut makes 2 far readings at Interval, on the cylinder (DEMONSTRATED). The needle at Interval was not probed.
7. **Text.** Findings 2 and 6. No DESIGN.md, crate README, `memories/` or `docs/prompts/` change. The production `.lo()`/`.hi()` count is the same at the merge base and the head.

## Findings

1. **MINOR: three of the unit row's five refusals do not fail for the reason the row names.** `a_planes_short_arc_between_two_corners_is_read_from_both_ends`, doc bullets at 40300–40317.
   - **`O` turned out:** the row says "Red if the far end is read where `O` is not read alone". The lane's own MF2 runs are green (49629494127, 49630686631). BY INSPECTION, the fixture's `O` runs along `+x` with no advance on the column axis, so `line_onward` refuses before the far block and it is not a run at all.
   - **`O′` shared:** the row says "Red if `far_through` reads a shared `O′`". The lane's own MF11 runs are green (49629698531, 49630958037).
   - **The arc a turn less 0.02:** it stays `Local` with `apart` and the `V′`-on-run check both switched off (DEMONSTRATED, 49650305113). Neither is what refuses it.
   - Only the reflex case (MF1) and the crossing wall (MF9) are pinned.
   - Four of the refusals assert `!matches!(.., Read::Of(..))`, which a `Read::Pair` would also pass.
2. **MINOR: the needle row does not pin the plane arm, and the claim "on both faces" is false there.** `crates/sweep/tests/band_turn_overrun_fillet.rs:1264-1272`, the PR body, and the closed row's Resolution.
   - DEMONSTRATED (49653887798): with `far_through` disabled on `Surface::Plane` alone, the needle is `Embedded` at 10°, 3° and 1° with identical receipts.
   - With it enabled, no far reading succeeds on a plane at any angle; about 120 plane attempts per angle refuse. Every success is on the cylinder.
   - So "Red if either face of that pair reads the arc from one end alone" is false for the plane face.
   - I did not find why the plane attempts refuse on a built body when the unit fixture reads.
3. **MINOR: the far reading on a non-plane chart has no unit row and no refusal row.**
   - It is what certifies the needle and the oblique cut, yet every refusal pin is on a plane.
   - It makes `leaves_curve`'s order-two arm reachable on a periodic chart. The old comment at 12691 said only a plane's chart reaches it.
   - DEMONSTRATED (49652446416): 20, 17 and 15 order-two readings onto the face on a non-plane chart at 10°, 3° and 1°; none with the far reading off.
   - The calculus is chart-generic and the metre lever is an upper bound, so I believe it is sound. It is unpinned.
4. **MINOR: the needle row's stand-down is wider than its stated reason.** `band_turn_overrun_fillet.rs:1292`.
   - `Err(e) if band.zero() != 1e-9` stands down any angle on any build error at any non-default band, finer ones included.
   - The comment says "a coarser band", and the sibling at line 1401 uses `> 1e-9`.
   - At ε = 1e-12 a build regression at 10° would pass green. Nothing floors how many angles are asked.
   - BY INSPECTION.
5. **NOTE: `far_read` does not ask whether the cell holds the far vertex.** 8823–8867, used at 9013.
   - A cell holding `v` alone is typed `Local` although nothing reads it at any depth. That is also true where `O` is decided a run at `V`, or `O′` is decided reflex.
   - Such a corner now splits to the depth floor instead of `Structural`.
   - No instance in the needle: `far_read` alone kept 68, 67 and 84 corners from `Structural`, and all of those cells held the far end (49652446416).
   - The tour walk was not re-measured for this PR, as PR 8126's was; CI skipped that job.
   - `beside_curve`'s doc (9084–9091) still says "otherwise a smaller cell may hold … the corner alone".
   - BY INSPECTION.
6. **NOTE: three overstatements in the PR body.**
   - MF2 is called the one unpinned "soundness" guard. It is unreachable defence (claim 2).
   - MF14 "only changes which refusal type is reported". The mutant could also return a reading. It is sound because the far reading replays the `O`-at-`V` logic that was `Structural`.
   - "Any open curve shorter than a turn with both ends in the cell qualifies". On a plane, arcs of 2 to 5 rad with both ends in the cell are all `Local` (49650305113). The reading also needs a monotone graph past both column ends.
7. **NOTE: the row's Resolution says `graph_read` "does three things".** The code and the PR body have four; the `V′`-on-run check is missing from the row.

## Style

I exercised Q1 to Q7. Q8 was not done: I read about 4,000 lines of the 63k-line file around the change, not all of it.

- **Q1, sure.** "The one other edge at a vertex" is spelled four times: `far_read` (8833–8840), `far_through` (9292–9299), 13479, and `far_corner` (14585–14592). `FarEnd` and `FarCorner` are parallel structs. `far_through` copies `far_corner`'s first lines with different refusals: it also refuses `O′ = O`, a closed `O′` and a shared `O′`.
- **Q1, sure.** `far_read` restates `far_through`'s premises by hand with `V` and `v` swapped, and nothing ties the two lists together. If `far_read` is the looser, a corner is `Local` for ever; if the tighter, it is `Structural` though readable. This PR closes "no reading reads it" and mints a predicate that must track a reading. I would look at `corner_read` and `beside_read` for the same shape.
- **Q1, likely.** In `graph_read` the far-end on-run check (5595–5611) copies the near-end one (5587–5592). The straight-or-curved dispatch for `O′` (5817–5844) copies `O`'s (5660–5751). `far_o` (5516–5524) copies `far` (5506–5512). The comments "as `O`'s is, on the same terms" are the only link.
- **Q2, likely.** `far_through`'s doc (9242–9273) carries the whole soundness argument in prose, longer than the function. One sentence of it is false as a pin: the `O`-read-as-a-run sentence, per finding 1.
- **Q3, sure.** Findings 1, 2 and 4. The positive unit case asserts `Read::Of(..)` and not that `R` holds both ends, which its doc claims.
- **Q4, likely.** `curve_onward`'s doc (12865–12868) says the curve's other end is put "past a column end". Under a far reading it is inside the columns. The run arm stays safe only through the `run.is_some()` refusal and the re-clear. The doc rotted; the code is right.
- **Q4, unsure.** `unread_corners` asks `far_read` on sphere poses too (9021). I did not check that a posed presentation can take the far path. If it cannot, that is finding 5's cost again.
- **Q5, likely.** `far_through`'s doc says "as `through_of`'s cap keeps one continuation". `through_of` also caps the continuation at the edge's own length, and `far_through` does not: a 6e-6 arc is continued a quarter turn each way. It works; the doc reads as if the two caps were the same.
- **Q6, likely.** The Interval gap is disclosed under "Not verified" with no `work/` row. Finding 3's gap is not disclosed at all. The comment "twelve pairs, six of them at a corner" (`self_intersection_proves_injectivity.rs:5673`) is a measurement; only the six is guarded.
- **Q7, unsure.** `present_curved_as` now wraps its whole body in a `read` closure to call it twice, a 300-line re-indent, and `Through` became `Copy` to carry `far`. A `far: Option<FarEnd>` field on a struct whose other flags (`conic`, `stops`, `notch`) must all be false when it is set is an invariant held by `far_through`'s early return, not by a type.

## Runs

- **Mine:** 49650305113 (topo unit probe), 49650323010, 49652446416 and 49653887798 (sweep).
- **The lane's, conclusions spot-checked:** 49629494127, 49630686631, 49629698531, 49630958037 (green); 49629540766, 49630877458 (red).

No foreign comments are on the PR. Both probe branches are deleted and the workspace is removed (`clean-lanes.sh`, 452M freed).

## Usage

About 1 h 40 min wall time. Token count not known.
