# Review of PR 10374, "a section sweeps along a screw", at 58cbc227c

**Verdict: APPROVE-WITH-FIXES.** The certificate, the readings off the flat section and the volumes held against everything I tried. One MAJOR: the question "do two turns meet" measures the gap along the axis. Bodies come back with vertices 0.09 ε apart, and the kernel's own census refuses them.

**The hosted gate has not run on this commit.** GitHub had no merge ref for it (`.config/nextest.toml` conflicts with main). Its only hosted run is "merge ref", which failed for that reason (run 51599624080). The last hosted CI on the branch was green at 4ca2f5fa88, an ancestor; `screw_fit.rs`, `radius.rs` and `sweep/src/screw.rs` changed after it. This verdict therefore needs a green gate on the head that merges. The branch has since moved to 5355a71ae9, which I did not read.

I read nothing of the other reviewer's. Probes: branch `newverbs/review-screw-oshqwz-probes` (`crates/sweep/tests/review_screw.rs`, `review/oracle.py`, `review/mutate.py`, `review/mutants.log`).

## Findings

### MAJOR

**M1. Turns well under ε apart are served as clear.** DEMONSTRATED.
`crates/sweep/src/screw.rs:588` (`turns_apart`), `crates/topo/src/screw_turns.rs:41`.

- **Cause.** The two sections are compared in the plane that holds the axis, one climb apart along it. Between nearly parallel walls the true gap is smaller by `2πr/√(climb² + (2πr)²)`. So "decided past the band" for the sections is not decided for the walls.
- **Pose.** `Beside`, a six-cornered blade with corners `(r∓w, −h)`, `(r+1.2w, 0)`, `(r±w, h)`, `(r−1.2w, 0)`, where `w = r/4` and `h = ½(climb − gap)`. Same result at 0.05 and at 1 turn:

| ε | r | climb | gap along axis | least vertex gap | `validate_pseudomanifold` |
|---|---|---|---|---|---|
| 1e-9 | 1 mm | 1 m | 20 ε | **0.094 ε** | 12 findings, first `UnrecordedContact VertexVertex` |
| 1e-9 | 1 mm | 1 m | 100 ε | 0.47 ε | 12, the same |
| 1e-9 | 1 cm | 1 m | 20 ε | 0.94 ε | 24 |
| 1e-9 | 2 mm | 0.1 m | 20 ε | 1.89 ε | 36, `CensusEscalated` |
| 1e-6 | 1 mm | 1 m | 100 ε | 0.47 ε | 20, `UnrecordedContact` |
| 1.37e-12 | 1 mm | 1 m | 100 ε | 0.47 ε | 12, `UnrecordedContact` |

- Every one passes tier 3 and is handed back as a finished body.
- **It is also written down for the next unit.** `work/newverbs/the-self-crossing-check-reads-a-screw-wall-turn-by-turn.md:34-35` says a gap decided past the band "leaves the walls apart". A self-crossing check built on that would pass these bodies.
- **What I did not show:** walls that actually cross. My one attempt was inconclusive.
- The poses are steep (climb much greater than 2πr) with a hairline gap. An ordinary spring is not affected: at r 5 mm and climb 2 mm the factor is near 1.

### MINOR

**m1. The same poses with a plain rectangle are refused for an internal reason.** DEMONSTRATED. Without the middle corner, a construction chord fails to certify ("the minted edge's description does not certify: the stored parameter interval…"). The author is told nothing about turns that nearly touch.

**m2. A shell tells the author that a screw's wall is "already a fitted offset".** DEMONSTRATED on a rod and a spring, for `shell` and `shell_open`. `crates/geom-brep/src/offset.rs:314`, `:437`, `:524`. The refusal is typed and safe; its reason was true of every `Approx` before this change and is false of a screw.

**m3. The kernel cannot read its own file of a screw past about a turn and a half.** DEMONSTRATED. Export succeeds. Import of what it wrote:

| turns | rod | spring |
|---|---|---|
| 1.4 | ok, 14.7 s | ok, 34.6 s |
| 2 | refused, 9.1 s | refused, 67 s |
| 3 | refused, 12.3 s | refused, 90.5 s |

Each refusal has two verdicts, the first "a face's boundary could not be mapped onto its surface: the stored boundary does not match the face". I did not find the cause, nor check whether a comparable spline body fails the same way on the merge base, so this may be an older importer gap that the unit exposes. The PR body and `crates/step-export/src/lib.rs:73` speak only of writing.

**m4. A section many climbs tall is slow and nothing reports it.** DEMONSTRATED. At 0.01 turn: 50 climbs tall builds in 14.3 s (tier 3 another 8.7 s), 60 in 24.9 s (11.6 s), 100 in 38.8 s. The guard is empty. Three of five stack samples were inside `ScrewNet::narrowest`/`skew`: `contact.rs:83` and `:97` call `slack()` and `skew()` for each of 8 parts of every section span, and `narrowest` (`measure.rs:208`) rebuilds the whole knot vector each time. That part is quadratic in the section's spans. The other two samples were in the section's fit and its certificate.

**m5. The 512-climb limit refuses with an untrue reason.** DEMONSTRATED at 520 and 650 climbs. `crates/sweep/src/screw.rs:841` answers "a screw's wall cannot be fitted to 1e-9 m within 16384 spans". No fit was tried, and 1e-9 is ε and not the fit's target. The real limit is on how many copies are compared.

**m6. The recourse is wrong for some causes.** DEMONSTRATED. `ScrewFitError::recourse` (`screw_fit.rs:184`) always says "fewer turns, a smaller section, or a coarser tolerance".
- At ε 1.37e-12, five of 60 random walls about axes 100 m from the origin were refused `Strays`. Moving the part nearer the origin is not offered.
- At `Interval`, a climb of 2 mm + [0, 1e-11] is refused at 4.97e-9 m, and the cause is the interval's width.

**m7. The PR body's account of what grows is not whole.** DEMONSTRATED. It names only the ray. In release at ε 1e-9:
- **The mesh is what dominates a long body.** At δ 1e-5: rod of 20 turns 3.8 s, 80 turns 18.3 s, 160 turns 43 s; spring of 80 turns 68.6 s. It is linear in the turns, so this is honest work, but it is the largest stage and it is not mentioned.
- Import of a STEP file grows (m3).
- `point_in_solid` on a 40-turn spring took 2.9 s and then refused ("no test ray from it settled"). At 20 turns it answered in 0.44 s. The guard was silent.
- `validate_pseudomanifold` refuses rods of 10 turns or more and springs of 20 or more as `CensusUnsupported … Exhausted`.

**m8. The limits are not where a caller meets them.** BY-INSPECTION. `screw_sweep`'s doc (`screw.rs:673`) says "any positive number" of turns. The limit is about 680: `MOST_SPANS` is private and the number is in the PR body only. That the body starts at the axis' origin is in the module's docs and in none of `screw_sweep`, `turns` or `ScrewSection`.

**m9. Sixteen of 39 mutants survive the screw tests**, among them the mirrored climb and the guard itself. See claim 9.

### NOTE

- **n1.** `certify_screw` (`screw_fit.rs:975`) measures the net in the frame's coordinates and does not charge how far the frame is from square, which `measure.rs`, `contact.rs` and `span.rs` all charge. It is about 1e-16 of the reach. 200 skewed walls against the oracle: worst 0.137 of the bound. BY-INSPECTION, not broken.
- **n2.** A twisted bar with a narrow slot (`Across`, 5 cm bar, climb 1 mm, slot 1000 ε, walls 3.2 ε apart) is served. The census escalates (16 findings) and `mass_properties` refuses it. The module doc's reason for asking nothing of `Across`, that its validation proved it simple (`screw.rs` module docs), has the same gap as M1. DEMONSTRATED.
- **n3.** A V groove whose turns touch at the crest is refused `TurnsMeet`, so a cutter of standard form cannot be written `Beside`. The refusal is true. DEMONSTRATED.
- **n4.** A split plane at 1.01 of the rod's height, 14 µm clear of it, is refused as "may meet" the wall. A loft at the same ratio splits. DEMONSTRATED, cause not looked for.
- **n5.** The comparison over up to 512 copies looks unnecessary. A connected plane curve that meets itself moved by `k` climbs also meets itself moved by one (Hopf's universal chord theorem). One copy would then do, and `heights`, `MOST_COPIES` and m5 would go. My mutant with one copy survives, as this predicts. BY-INSPECTION; I have not proved it for `Around` or inside the band.

## The ten claims

1. **The certificate holds: HELD.** 180 random walls (60 at each ε; lines, arcs, discs; both hands; axes at 0, 1 and 100 m; 0.03 to 17.3 turns). 175 certified, 5 refused. An 80-bit oracle checked 170 of the 175; the largest nets were skipped. Worst distance over certified bound 0.922. Every stored pole is compared with the product, so "every other span is that one moved" is shown and not assumed.
2. **What is read off the section is right: HELD where reached.** 238 random sections against Pappus at three ε: none outside its bound, no general route. A round-wire spring holds its exact volume. Cusps, lunes, tangent joints and both hands are served with sane volumes. The formulas for flux, area and their slack check by reading. The mesh's chord bound I checked only by reading and through the suite's meshes.
3. **No self-crossing body comes back: BROKEN at the band** (M1, n2). No body with walls that plainly cross came back. Untrue or internal reasons: m1, m5.
4. **A screw on the general route is reported: BROKEN.** Costs that say nothing: tall sections (m4), `point_in_solid` on long springs, STEP import. By reading, the readers of `spline_chart()`/`fit()` that never call the guard also include the pcurve joints and closings, the census, boolean boxes, clearance and the injectivity check. The PR body discloses only the ray.
5. **Every certifying scalar: HELD as far as reached.** `f64`, `Interval` and `Sym` by the suite; a dual refused typed by the suite. `Interval` climbs up to 1e-12 wide build and wider ones refuse. I did not check that a wide interval's volume contains every member's.
6. **Other verbs are safe: HELD, with false words.** Split, booleans, fillet, chamfer and shell answer or refuse typed. No panic and no wrong body. Turned, mirrored across and mirrored along the axis: description and fit agree to 5.7e-11 m, the hand flips under mirrors, volumes agree. Exceptions: m2, m3. Copy-out not run.
7. **The two side fixes: HELD by reading.** `mint.rs` offers the same candidates in the same order, lazily. `side_reader.rs` makes the normal unit, and I found no other production caller that passes an un-normalised one. I did not compare lofts with the merge base. No screw test fails without the `side_reader` fix; one takes about three minutes instead of seconds.
8. **The interface suits its next users: PARTLY.** The spring is short and right. Tap and die refuse typed, which the README discloses. The three stances are clear. The limits are not stated where they bite (m8).
9. **The tests can fail: PARTLY.** 39 mutants against the suite (12 of its 15 tests; the three start-angle ones skipped) and geom's 7 `screw_fit` tests. 23 killed, 16 survived. I did not run topo's, mesh's or step-export's own suites on them; no other test file sweeps a screw except the ellipse-refusal one.

   | Survivor | Reading |
   |---|---|
   | 43: a mirror keeps the climb's sign | **Real gap.** No test moves or mirrors a screw body |
   | 37: the guard records nothing | **Real gap.** Every assertion is "no report", so a dead guard passes |
   | 28, 31: `joined` or `beside` always true | **Real gap.** No test has turns meeting only at arc ends, or lines at a shared corner |
   | 27: an outline not read against itself | **Real gap** |
   | 33: the 512 limit removed | Untested refusal |
   | 35: arcs left out of the section's height | Untested |
   | 5: the Taylor remainder dropped | Untested term of the proof |
   | 7, 8, 11, 19, 20: skew, slack, the measure's pad, the across term and the span's pad, each zero | Untested slack; tiny on these bodies |
   | 22: the pole beside a joined end not moved with it | Untested |
   | 39: an edge's way ignored in a crossing's sign | Untested, perhaps never reached |
   | 26: one copy only | Probably equivalent (n5) |

   Mutant 40 (`side_reader` not unit) is counted as killed only by my 100 s limit. It passes at 178 s.
10. **The numbers can be had again: HELD; the account of growth is not whole** (m7). Its times reproduce (rod of 20 turns 0.43 s against 0.32; 40 turns at 1e-6 18.1 against 17.2). The volume 459.144080095 ± 3.8e-6 mm³ reproduces exactly.

## Deviations

- Disclosed: no dual; the ray visits every turn; "about a second" holds at the default ε only; no cutting of a screw's wall; one commit that does not build; the 2^14 spans (in the PR body).
- **SILENT:** the 512-climb limit and its borrowed refusal (m5); import of the kernel's own file refused (m3); census and point membership giving out on long bodies (m7).

## Scores

- **Idiom and structure: 4.** One reading (`ScrewNet`) serves the certificate, the measure, the contact and the stretch. Marked down for the second certificate family beside the offset's.
- **Test quality: 3.** Exact oracles for volume and one test per reading, and the main terms are pinned. But the guard, the mirror and most of the turns' question can break unseen.
- **Honesty of docs and comments: 4.** The PR body discloses its own misses and its numbers are true. Marked down for M1's sentence, the borrowed refusals and a few stale comments.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 and Q8 gave nothing. The four that matter most are marked ★.

- ★ **`crates/sweep/src/screw.rs:841` (Q5), sure.** A refusal is borrowed for a cause that it does not describe. `TooManySpans` says a fit was tried and failed, and none was. The same class: `ScrewFitError::recourse` gives one remedy for four causes.
- ★ **`crates/geom-brep/src/offset.rs:314` (Q4), sure.** "Already a fitted offset" was true while the offset was the only `Approx`. This change made a second one and left the sentence. The class is every message and comment that reads `Approx` as "offset".
- ★ **`crates/topo/src/copy_out.rs:207-211` (Q4), sure.** The comment says the offset fit "is the one door that makes an approximating surface". The screw is now another, and line 447 of the same file returns this very variant for it. `ApproxLaneUnsupported` then speaks of a fitted offset.
- ★ **`crates/geom/src/surfaces/screw.rs:130-135` (Q5), sure.** The promise is that a wall that falls to the general way "is seen and not only slow". It is seen only where a reader opts in and only in a test build. The unit's row and the PR body state it without that limit.
- **`crates/sweep/src/screw.rs:552-553` (Q2/Q4), sure.** `reach` is documented as over "the segments and `end`, an open outline's last point". There is no `end`. `revolve/axis.rs:379-381` says the caller reads the last end of an open chain, and this caller does not. The value is harmless, since that end stands at the start's radius.
- **`crates/geom/src/surfaces/screw_fit.rs:457` (Q2), sure.** `turn_strays` explains a parameter `spans` that it does not have.
- **`crates/topo/src/validate.rs:9436-9462` (Q1), likely.** `offset_read_tally` now also counts screws. The held certificates are two parallel cases with two parallel readers, and the lane is a second accessor beside `offset_fit_lane`, implemented five times in `props.rs` (`:10325`, `:10482`, `:10643`, `:10823`, `:10997`). A third fitted kind would add a third of each.
- **`crates/geom/src/surfaces/screw.rs:150` (Q7), likely.** The report is a process-wide list behind two locks. A stage running outside `general_routes_of` on another thread is charged to whichever test is inside it. The code says that it is the process's, but not that this can blame the wrong test.
- **`crates/sweep/src/screw.rs:588-660` (Q7), likely.** Counting copies up to the section's height carries a height reading, a limit, a cast and a refusal. One copy seems to decide the same thing (n5).
- **`crates/geom/src/surfaces/screw_fit/contact.rs:83-99` (Q7), sure.** Two constants of the wall, its slack and its skew, are derived again for each part of each span, through a rebuilt knot vector. The cost is m4, and nothing at the call shows it.
- **`crates/geom-brep/src/screw_contact.rs:85-93` (Q3), unsure.** The edge's way is proved and multiplied in, and no test fails without it. Either a case is missing or the walk never runs an edge backwards.
- **`crates/sweep/tests/sections_swept_along_a_screw.rs:126-238` (Q3), sure.** All the guard's assertions are of absence, so nothing shows that the guard can fire.
- **`crates/geom/src/surfaces/screw_fit/contact.rs:133`, `crates/geom-brep/src/patch_bound.rs` `screw_cells`, `crates/geom-brep/src/pcurve_cache.rs` `screw_stretch` (Q2), sure.** Doc lines run on well past their neighbours, as if edited and not re-wrapped. Cosmetic.

## What I ran, and what I did not

Release builds, on 4 cores. All bodies at ε 1e-9 unless a line says otherwise.

- Certificate against the oracle: 180 walls at three ε, and 200 skewed walls.
- Volumes: 250 random sections drawn at three ε, 238 built, 12 refused by the profile.
- Turn gaps at three ε; slots; cusps and lunes; axes 0 to 1e6 m out; moves and mirrors; tall sections; wide `Interval` climbs; tap, die and spring programs.
- Verbs, STEP round trips at 1.4, 2 and 3 turns, and stage times over 1 to 160 turns.
- 39 mutants, and the unmutated suite once: 15 of 15, with geom's 7 of 7.

Not run: the existing suites beyond those, which are the gate's; copy-out; lofts against the merge base; `Sym` and duals beyond the suite; volume containment over wide intervals; the `probe` arm; clippy and the doc gates; topo's, mesh's and step-export's suites under the mutants.

Started 16:00 UTC, reported 17:06 UTC, 2026-12-24. No time lost to a queue. One mutant build took 14 minutes.
