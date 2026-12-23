Report A

**Verdict: NOT-MERGEABLE-AS-IS** (head 63dc0c30). Claim 1 is falsified through the PR's own new path. If the dispatcher rules MAJOR-1 an accepted concession (main has the same lever on two-line corners), this drops to APPROVE-WITH-FIXES.

Method: fixture-level probes through `departure` on my own two-arm plane faces; truth in a separate Python script (planes' common line, log-spaced samples); head against a real build of the merge base d4735d979; ε = 1e-6, 1e-9, 1e-12; 19 env-switched mutants. Line numbers are the frozen head's.

## Findings

**MAJOR-1. A face offset within ε is levered by a shallow separator into a real crossing, and certified** (sure, demonstrated). `injective.rs:21510-21519`, `22951`.
- Directed pose at ε=1e-6: planes 1e-4 rad apart, F's rim a line, G's rim bending onto F (5/m), G lifted 0.9ε off its own plane, vertex still listed. Head: Certified in cells of half 5 mm and 1 mm. The faces share a segment 202ε long, 9 mm (9,000ε) from the vertex. At 1/m: 41ε long, certified at half 20 mm too. Main: Split.
- Drawn battery (1,500 pairs, offsets 0.3–3ε): pairs certified on head but not on main that truly meet beyond 1.5ε from the vertex: 9 at 1e-9, 7 at 1e-6, 6 at 1e-12. Worst: lift 0.86ε, overlap 620ε long, 840ε out (`cut=Parted`, all four piece pairs under planes anchored at the vertex). One is a pure in-plane slide of 0.82ε beside a 0.11 rad gap: overlap 5.5ε.
- Main certifies the two-line analogue (lift 0.9ε at 1e-4 rad: common points 10,600ε out), so the lever predates the PR; the PR extends it to curved rims.
- So the body's "Why no crossing pair passes" is false as argued (the two corners differ by up to ε across the plane), and claim 5's "nothing else adds to it" holds for the corner's place only, not for where the faces meet.
- Not shown on a finished body.

**MINOR-2. Claim 7 is false** (sure, demonstrated at fixture level; no real walk counted). `injective.rs:22693`, `22961-22963`. Main `Refuse` at the first cell, head `Split` at every one of 26–30 halvings:
- a valid 90° pose with rims of radius ≥ 50 m at ε=1e-12 (`leaves_line` fails at each depth);
- 15 of 300 drawn pairs at 1e-9, rims of radius 150–500 m (`reach_holds_only` fails);
- 49 of 300 near-slit corners 1e-7–3e-7 rad open, which `leans_in` admits and no quadrant holds. So a near-slit is not "declined" (claim 2), only never presented.

**MINOR-3. Five conditions the PR adds are guarded by no row in topo's lib fast set** (sure, run: 4,640 pass under each).
- `quadrant`'s new `origin` set to `None` (`17483`): green at all three ε.
- `held_at` ignoring which vertex the pin is at (`4228`): green at all three ε.
- `leans_in` removed (`17089`); the decided-convex decline removed (`17084`); the two-lines decline removed (`17043`): green at default ε.
The sweep row may guard the pin; I did not build sweep.

**MINOR-4. A slide past ε is still unread under a face's carrier** (sure, demonstrated; same on main). `injective.rs:21515` (`_ => true`). Corners slid 2.3–2.6ε along their own face certify on head and main under `Psi::Carrier`, the faces meeting 2.2–2.7ε from the vertex (overlaps under 1ε). The module doc's wording ("a plane through the vertex's stored point") is accurate; claim 4 as dispatched is not, and the body's "old order-zero reading" survives there.

**MINOR-5. The rows' oracle cannot see MAJOR-1** (sure, by inspection and run). `cut_corner_rows.rs:176-186`: `meet` samples the common line at steps of 2e-5 m, 20,000ε at default ε. No drawn face is offset (`:423`), and the one lifted row (`:287`) is the 90° pose, where the lever is 1.

**NOTE-6. What held.**
- Claim 3 (sure, inspection and run): `det(axis, ray) = det(away, ray) = sin(θ/2)`, so each piece is under a straight angle at every θ; a decided `leans_in` against both enclosures puts the ray strictly in the sector. Ray negated or skewed: reflex and drawn rows red.
- Claim 2's cover and strip argument (likely, inspection): I found no hole. Either piece left out: red.
- Claim 6 (sure, demonstrated): over 1,500 pairs at three ε, five certificates lost against main, each with a slide of 1.10–2.14ε.
- The PR's four-row mutant table reproduces. `with_end_pins` made a no-op turns `a_corner_a_rounding_past_straight…` red at 1e-12 only, as the body says. Lib fast set 4,640 green at three ε; `work.py lint` clean.
- The valid 90° pose certifies at radii 1e-6 to 1e3 m at default ε.

## Ratings
- Idiom and structure: 3. A second ray-into-the-face derivation, and an `Origin` whose anchor type says "line" on a curve.
- Test quality: 3. The four stated mutants bite, but five added conditions are unguarded and the oracle is 20,000ε coarse.
- Honesty of docs and comments: 3. The mutant table and "stricter, nowhere looser" are true; the safety paragraph and the 1.41ε framing overclaim.

## Style
- **(matters) Q4, stale docs** (sure). `injective.rs:4194-4196` says `origin` is set on a plane's two-line corner pieces and `None` elsewhere; `quadrant` now sets it on every quadrant, on any chart (`17483`). `Origin`'s doc (`4200`) and `Anchor::Through` ("the line edge's line", `24596`) are given a curve's key; only `on_plane: false` keeps `corner_on_its_anchor` off it. Class: every doc that names who mints an `Origin`.
- **(matters) Q1** (likely). `present_cut_corner` (`17031-17125`) re-derives `present_plane`'s normals'-sum ray and its `leans_in` test (`9478`, about `9957-9990`) with local `unit`, `dot` and `arm`. The two differ in the apex: the stored vertex there, each edge's end here, which is what creates the strip. Two homes for one rule.
- Q2 (unsure). `17008`: "pieces not parted here are parted in no smaller cell" is enforced by nothing. `Cut::Unread`'s doc (`22938`) says a smaller cell cuts the same pieces, but it is also returned where the uncut face is unpresented (`22973`).
- Q3 (sure). MINOR-5; also `:434`'s count guard is the only thing keeping the drawn row from passing on nothing.
- Q5 (unsure). The new concession (slide within ε, 1.41ε) is in the module docs and the tracker row, not on the README's "embedding question".
- Q7 (unsure). `cut_apart` runs for every vertex-alone cell before the ordinary piece pairs (`22657`), building both faces' chart curves each time. `Cut` has three states, one of them two meanings.
- Q1 (likely). `cut_corner_rows.rs` carries its own xorshift (four copies in the crate), `dot` and `along`.
- Q6 (unsure). Dropping PR 10028's reading "when the gate takes it" has no row.

Exercised: Q1–Q7; Q8 only around the touched functions.

## Not checked
- The sweep row and its three bodies; any finished body; split counts in a real walk.
- Ellipse rims; cylinder faces.
- Pins on moved, mirrored or gathered bodies beyond reading `rest_facts.rs` (they are copied as lengths).
- topo's integration tests (the 5,771 figure), clippy, fmt, gates, slow sets.
- Main's tip: I compared with the merge base.
- I saw nothing of the other reviewer's work.

Scratch is in the session scratchpad as `scratch`; the checkout is back at the frozen head.
