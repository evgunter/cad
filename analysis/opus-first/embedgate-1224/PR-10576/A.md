
**Verdict: NOT-MERGEABLE-AS-IS.** I found no crossing passed as `Embedded`. But valid solids are still told `Crosses` in two undisclosed cases, one of them the error the body says is fixed.

All runs: f64, ε 1e-9, dev build. "Base window" means this head with `face_in_cover` switched off, not a build of main.

## Findings

**MAJOR 1. A face beside a cornered seam still reads `Crosses`, depending on where its loop is anchored.** `cover.rs:269-279`; sure; demonstrated.
- The lift starts at the loop's first half-edge. A generator on the seam is stored at `u = 0`, so a face over `[0.5, 1]` anchored there lifts to `[-0.5, 0]`. `before` is then true, and the face takes a lap over `[-0.75, 0.25]`, across the seam it only touches.
- On the PR's own `CORNERED` body, cut at (0, 0.5), three anchors of the second wall face read `Embedded`. The fourth reads `Crosses` at `(-1.16e-10, 0)` and `(0, 0)`, 7.4e-10 apart. That is "An error of mine, found by probing and fixed here".
- With weights 0.8 and period 1.1, the same anchor is refused for unequal weights; the other three are `Embedded`.
- `entity.rs`, on `LoopBoundary::Cycle::first`, says a door may move the anchor freely. The row uses one anchor. The unit test `a_face_beside_the_seam_stops_short_of_its_other_side` tries reaches in `[0, 1]` only.

**MAJOR 2. A closed wall whose loops wind keeps the original false `Crosses`.** `clearance.rs:6356-6361`; sure; demonstrated.
- I built a barrel with one wall face between two winding rims and no generator. Tier 3 passes it. The answer is `Crosses` at `(0,0)` and `(1,0)`, distance 0, in both channels and at both starting cuts tried.
- The `_ => Ok(None)` arm falls back to the whole knot domain, which is the defect this PR removes. The comment there and `ring_decks` both name the case.
- The body says each face across the seam "is now read `Embedded`", and lists the case neither as refused nor as a weak spot. I found no tracker row (searched by name only).
- It is a known shape: `a_seamless_spline_tube_reads_its_sense.rs` builds one.
- The same arm takes a face whose loops have no certified hull (by inspection).

**MINOR 3. A face on an open spline chart can now be refused.** `cover.rs:259-261`; sure of the behaviour, unsure how often it is reached; demonstrated.
- `loops` holds a stated image's control box, not its curve. A parabola bulging to `u = 0.05`, its control at `-0.1`, on a flat open patch gives "a face past the knot domain of a spline chart that does not close". On the base window it is `Embedded`.
- My body was a lamina on fixture facts. Tier 3 refuses it, and refuses the twin with its control inside in the same words. Images minted for a barrel's rim on an open patch were tight and gave no refusal.
- It contradicts "Every other spline face keeps its knot domain" and the issue's "no body whose splines do not close is read differently". The same loose box can put a face on a closed wall in a lap, or over a lap, when it is neither (likely, not run).

**MINOR 4. A whole-turn face with one cut off the seam runs very long.** `cover.rs:211-214`; sure; demonstrated.
- Cut at 0.3, tier 3 passes it. It is refused at 2,000 pairs, and at the PR's rows' cap of 65,536 it gave no answer in 15 minutes. Cut on the seam, it is `Embedded` in 1 s. On the base window it is `Crosses` in 3 s.
- Here the lap's two ends are the face's own cut, so "as far from the face as they can" means no distance. The widest row is 0.999 of a turn. The case is not disclosed.

**MINOR 5. `witness`'s point door can have a row.** `cell_region.rs:262`; sure; demonstrated.
- A face that uses an edge twice takes that door. On the body of finding 4, `witness` at `u = -0.5` and `1.1` answers `Inside`. With plain `eval_at` it answers `Undecided`, while `0.1` and `0.5` don't move. It is a few seconds, in-crate.

**MINOR 6. `closest_pair`'s change has no row, and the body doesn't say so.** `editor-core/src/clearance.rs:2391`; likely; by inspection.
- The body says one of "three places" lacks a row. The diff's editor-core test change is only the new argument, and I found no closed-spline-wall fixture in that crate's tests.

**MINOR 7. No topo row of this behaviour is fast.** `.config/nextest.toml`; sure; by inspection.
- All ten rows in topo's new file are slow-listed. `Side::windows(..).rects()` costs well under the full question and would pin the window, the anchor, the ring's lap and the typed refusals. The station row is about 3 s.

**NOTE 8. Docs left behind.** sure; by inspection. `clearance.rs:2785`, `:2872` and editor-core's `a_uv`/`b_uv` still say "stored chart" with no word of the cover. Only `Crossing::stations` was changed.

**NOTE 9. The half-gap has no allowance for the image's error.** `cover.rs:279`; unsure; by inspection. A face just over ε short of the domain's end gets a window ending about ε/2 past `loops`, while an image may be off by up to ε. Anything lost is inside the band.

## What held

- **Net (claim 2).** With both channels closed, a gap in each and rounding knots in one or both, the net held the wall at 61×61 stations over 15 windows. The worst miss was 1.4e-16, my f64 reference's own rounding. No row has both channels closed at once.
- **`held_past`.** With knots moved by 1e-3 and 1e-5, S, S_u, S_v, S_uu, S_uv and S_vv all stayed enclosed. The doc claims only the first partials.
- **Crossings (claim 3).** A wall crossing itself away from the seam reads `Crosses` in a face beside the seam (window `[0, 0.85]`) and in one across it (stations 1.245 and 1.380). Curls cut close to a window's end ended in budget refusals or my time limit; none that contains the crossing read `Embedded`.
- **Bands (claim 5).** Asked at 0.1 ε and 0.01 ε with a gap of ε/4, faces inside the domain are `Embedded` and those across it are refused, typed. My cuts on the seam were refused by tier 3, so those say little.
- **Rows go red** without the short stop, `ring_decks`, or the station's copy.
- **Stations (claim 4).** I found no reader of a crossing's stations that evaluates them on the stored chart. Editor-core prints them.
- **Analytic carriers (claim 7).** Unchanged by inspection: `ring_decks` returns early, and `band` is unread.

## Ratings

- **Idiom and structure: 3/5.** One net shared with the volume and one refusal type are right. But the answer depends on the lift's gauge, and "no window" and "can't tell" share one `None`.
- **Test quality: 3/5.** The geom-brep rows are sharp. The topo rows miss anchors, winding loops and whole turns, and none is fast.
- **Honesty of docs and comments: 3/5.** The weak spots are unusually open. But "fixed here" and "each such face is now read `Embedded`" are both false on valid bodies.

## Style

- **Q1 (likely).** Two repeats of a net, `cover.rs` `repeated_u` and `repeated.rs` `repeated_u`, share a name and `repeat_rows` but differ on the seam's row and on rounding. `chart_over` admits it charges neither.
- **Q2 (sure). Matters most.** The comment "An outer loop that winds bounds no part of the cover" (`clearance.rs:6357`) explains a fallback that gives the wrong answer. It should be a refusal or a reading.
- **Q3 (sure).** The corner row's premise leaves out the failing anchor. Look for the same in every row built by `walled`.
- **Q4 (sure).** Finding 8.
- **Q5 (sure).** `face_in_cover`'s doc reads well cold until its `None` paragraph, which lists three cases in one sentence. "Whatever `loops` left out" sits oddly beside a branch that relies on `loops`.
- **Q6 (sure).** The sharp corner and the two-face refusal both have rows. Findings 2 and 4 have none.
- **Q7 (likely).** The `Band` argument is needed, since closure is a decision. Four public or lane doors carry it for one carrier; holding it on `Side` would be simpler. Moving the lift into the principal window before classifying would remove finding 1.

## Not checked

- Other ε values, `Interval` bodies, windows read through a motion, and real imported files.
- A chart with a pole across the seam: my fixture did not build.
- A ring whose own lift crosses the seam, beyond the PR's own row.
- Two faces crossing exactly at the seam: the pair hit its budget.
- A build of main itself, and CI on this head.
