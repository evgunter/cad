# Review of PR 10373 (`onecopy/census-line-pairs` @ `0151a58394`) — FULL

## Verdict: NOT-MERGEABLE-AS-IS

The core of the arm is sound: in about 100,000 seeded readings against exact rationals (K = 10 and 2.5, both orders, `f64` and `Interval`) the head missed no meeting, claimed no false run and missed no run, where the merge base missed thousands of runs. Two things stop the merge, and both are local to fix:

1. The new seeded row fails about 1 run in 18 at the gate's default effort.
2. `Beside::Ends` drops a crossing that the base found: loudly at K = 10, silently at K ≤ about 1.3.

I read no other review, branch or note about this PR. All line numbers are at the frozen head.

## How I checked

- **Probe against the base.** I built `geom-brep`'s lib tests at the head and at merge base `68dcf723d7` with the same probe module, and ran the same seeds through both. The probe used the PR's own exact oracle plus three generators of mine: near-parallel skew pairs in 3D, T and L junctions at an end, and the file's `draw`.
- **Bodies.** A separate test target, built at head and base: 432 scripted and 9,000 random boolean operations on a 2×1×1 block. The other operands were triangle, quad, L and pentagon prisms, standing on it, sunk in it, beside it and turned on it, with 0–0.8ε shears and offsets.
- **Mutants.** 19 mutants of `pose.rs`, each against the 386 `curve_pair` tests.
- **Readers.** A read-only sweep by a subagent, which I spot-checked.
- **Not run.** The ci suites, as instructed. Wide `Interval` enclosures and joined spans were not probed.

## Claims

1. **Each answer of `beside` and `line_line` is sound — held, except `Ends` (claim 2).**
   - Run: the distance is the norm of an affine function, so the two end readings bound it. No false run in the probe.
   - Apart (`held_off`): for a unit `toward`, `off·toward` is affine, so it is least at an end, and ‖off‖ is at least that. It changes by at most `rate` per metre, so `least − rate·pad ≥ Kε` holds every point of `a` within `pad` of the overlap past Kε of line `b`. Points beyond are `pad − noise` apart in projection. Sound in 3D.
   - Crossing "whatever the tilt reads": sound, because the candidate is only offered and is then read on both spans. For non-parallel lines the ends plus the nearest point are complete, coplanar or not. `s ≥ ~9ε/L` there, which is no worse conditioned than the old definite tilt.
   - Not settled: `crossing()`'s `1/s²` at a wide `Interval` enclosure.
2. **`Beside::Ends` needs no candidate because the facing ends were read — broken.** MAJOR 2 and MINOR 1.
3. **An overlap length in the gap goes to the tilt — held.** The tilt's answers are a read candidate or whole-span `Coincident`. A collinear overlap reads `Ends` at 0.5ε, `Refused` from 2ε to 9.9ε, and `Run` from 10.1ε. I found no contradictory pair of definite answers.
4. **A gap offset escalates only where the tilt decides no crossing — held in effect.** An overlap end is a span end, so a gap offset is an end in the gap, and `Found::finish` refuses on it. All 13 crafted short-beside-long cases with a far offset between 1.001ε and 9.9ε came out `Refused` in both orders and both scalars. The recorder side of this path is wrong (MINOR 2).
5. **The run's middle and `Pose::Run`'s margin and sense are enough — held with two notes.**
   - No reader needs more (claim 7). The sense agreed in both operand orders everywhere.
   - The margin on `Hit::On` is the lo end's offset reading, not the middle's on-carrier reading (NOTE 2).
   - Nothing pins "the middle" (MINOR 4, mutant M9).
6. **Order independence beyond a refusal — held at K = 10 and 2.5.** No definite-against-definite disagreement in about 56,000 pairs. At K = 1.3 there was one: `Ends` against `Run(Same)`.
7. **The reader table — right in substance, incomplete.**
   - Unnamed readers, all one level out from named ones and all taking only the overlap:
     - `topo/src/census.rs:15504` `shared_edge_run` and `:15771` `shared_interior_witness`, both line×line reachable through `curved::interiors_meeting`;
     - `topo/src/boolean/reduce.rs:4826` `interior`, `:5112` `lying_on`, `:4394` `spline_face`.
   - `twin_edge` checks both end vertices before it trusts `shares_a_run` (`reduce.rs:4686`). I read this myself.
   - `stretch_reading.rs`: the table's "cuts at vertices" does not describe it (NOTE 4).
8. **Bodies — first half held on my probe, second half not settled.**
   - All 1,760 bodies that built on the base are line-identical on the head: same kind, face count, volume, tier 3 and tier 3′.
   - 75 operations changed, every one a refusal to a different refusal. 48 were `Crossing(OnEdge)` escalations that became `CurvedPierceUnsupported`.
   - None of my shapes newly builds. So I could not examine the author's 79, or the 70 that the census leaves undecided. Whether shipping a body that the census then declines is acceptable is not settled by me.
9. **The rows go red — partly.**
   - Killed, 14 of 19: run arm off; crossing arm off; `held_off` false, without its pad, with a quarter pad, toward `lo`, `min`→`max`; `Ends` → tilt; `Ends` everywhere; a gap overlap as a run; one Zero end as a run; both-past as Apart; gap offset always escalates; tilt levers swapped.
   - Survived, 5: see MINOR 4.
   - The seeded row is flaky (MAJOR 1). It failed to kill the crossing-arm, `held_off` and `Ends` mutants on the seed it drew.
   - `parallel_margin_rows`: one premise is fitted (MINOR 3). The `meet_rows` changes follow from the rule.
10. **The line and conic arm reads exactly as before — held for answers and decision order, not bit for bit.** NOTE 1.

## MAJOR

1. **The seeded row reds the gate about 1 run in 18.** `lines_beside_rows.rs:452`, demonstrated.
   - `every_reading_of_two_lines_holds_of_the_segments` failed 17 of 300 runs at default effort, each on its population floor `runs * 20 > read` ("12, 52 of 240", "0, 64 of 240").
   - It draws 30 pairs per ε (`:417`). Runs arrive four readings at a time, and the seed is random per process. No workflow pins `CAD_FUZZ_SEED`.
2. **`Beside::Ends` offers no candidate, and a meeting the base found is lost.** `pose.rs:1787`, `:1936`, docs `:84-88`; demonstrated.
   - The doc says a meeting is "within the zero of both ends that face each other". It is not. With the projections' gap read Zero, a meeting can sit up to ε inside the end along the line and up to ε across it, so the end is up to √2·ε from the other span.
   - Case: `a` = (0,0,0)–(1,0,0), `b` square to it at x = 1 − 0.9ε, lifted 0.99ε, ε = 1e-9. Exact distance 0.99ε.
     - K = 10, 2.5, 2.05, 1.5: base `Ends` (a·b order), head `Refused`. The end reads 1.34ε, in the gap.
     - K = 1.3 and 1.2: head `Nowhere` at `f64` and `Interval`. This is silent.
   - In the fuzz, 118 T-junction readings at K = 10 went from `Ends` to `Refused`. The PR body says the ends "answer" there, and does not disclose this.
   - The silent case needs K ≤ √2. The code admits K > 1 today, and this crate's rows build bands at K = 1.5. The ratified floor of K > 2 (`work/onecopy/ks-admitted-floor-rises-above-2.md`) would close the silent case but not the loud one.

## MINOR

1. **`curve_pair::pose` is a public path into the arm with no ends read.** `pose.rs:1048` → `closed(arm, a, b, &[], band)`; read. It is re-exported at `curve_pair.rs:67`. For an L or T at an end it now returns `Pose::Generic([])`, where it used to return the crossing candidate. Only tests call it today.
2. **A pose refused by a gap offset leaves no escalation on the log.** `pose.rs:1798`, `:1807-1809`, `:1942`; demonstrated.
   - Short span, offsets 0.2ε and 1.5ε at the overlap's ends: `pose` returns `Escalated(Offset, 1.5e-9)`. The bracket holds verdicts `[Parallel Zero, Gap Negative, Tilt Zero, Offset Zero]` and `escalations []`.
   - `beside` drops its detached record whenever it answers `Open`, and `line_line` then refuses by the `why` from that record. The `Overlap` verdict is dropped too.
   - `k_stats::splice_superseded`'s doc names this hazard: such a node "would read, to the driver, as a node that decided".
3. **`parallel_margin_rows.rs:446` has a premise that the rule does not give.** Demonstrated. With `if s * l / 2.0 <= e` removed the row is red: θ = 1e-3, l = 10, half a step above `E + 2·rate·e`, at `Interval`, reads `Generic` with `parallel: [Negative]`. So `held_off` does not certify skew lines whose in-plane drift is large against their height; `normalize(lo + hi)` loses it. The final answer is still no meeting. `held_off`'s doc (`pose.rs:1811-1819`) states no such limit.
4. **Behaviour left unpinned.** Demonstrated by surviving mutants.
   - M9: the run's witness at the overlap's lo end in place of its middle (`pose.rs:1922`).
   - M12: `Ends` never `Coincident` (`:1935`).
   - M13: the gap offset's `why` dropped (`:1798`).
   - M15: the sense's lever inflated a million times (`:1920`).
   - M18: `Route::Level` read as `Coincident` whatever `whole()` says (`:1946`). The rows that pinned the level and shallow-corner branch now pass through `Ends`, so that branch and `Unsettled::Meter` have no row for two lines.

## NOTE

1. **`screened`'s `half` is regrouped.** `pose.rs:1640`. It was `(length·0.5 + noise) + 2e` and is now `length·0.5 + (noise + 2e)`. 22% of 200,000 random triples differ in the last bit. So the line×conic `Parallel` margin, and its K sample, are not bit-identical to the base. I did not find a verdict that flips.
2. **`Hit::On.margin` for a run is the lo end's offset reading on both sides.** `curve_pair.rs:530-533`. `jointly` keeps `self`'s reading, so it can understate the middle's distance. Read.
3. **`beside`'s offsets are anchored at both spans' named starts.** `pose.rs:1910-1913`. `one_line` and `off` read against the carrier. For `Span::joined` ends that is up to 2ε of difference. Read, not probed.
4. **`topo/src/boolean/stretch_reading.rs:56-63`** rests on "every stretch … holds the one meeting the pass reports". Along a shared run the pass reports none, and more pairs reach that now. The subagent read the outcome as a hold, not a wrong side. Not run.
5. **Pre-existing, not this PR.** On T junctions `meet` answers `Ends` at exact distances of 1.02ε to 1.38ε: 122 readings on the base, 66 on the head. The new seeded row would fail on these, but its generator draws no T junction.
6. **The census's own line reader and the table now differ on a short partial overlap.** `census.rs:7316-7320` says the crossing reading "meets them at a point". The table says a run. PR 2 presumably closes this.

## Ratings

- **Idiom and structure: 3.** `beside` is small and its enum reads well. But `Route` now carries two variants that `route` can never return, and `line_line` ends in an eight-arm match over `(routed, undecided)`.
- **Test quality: 2.** The fixed rows kill 14 of 19 mutants. The oracle row is flaky and too thin at default effort to kill the arm mutants, and five behaviours are unpinned.
- **Honesty of docs and comments: 3.** The two reviewer choices are disclosed plainly. The `Ends` sentence is false, "no reader needs…" skips five readers, and "Ok → refusal" on T junctions is not mentioned.

## Deviations from the ruling

- **Disclosed.** An overlap length in the gap goes to the tilt. An offset in the gap escalates only where the tilt poses no crossing. Both are improvements on my evidence.
- **Not disclosed.**
  - "Where there is no such overlap the ends answer" is implemented as "no candidate", which loses answers the base gave (MAJOR 2).
  - The ruling says "a reader that needs one curve over both whole spans must be able to ask for that by type". `Pose` has the two variants, but `Meetings::shared` is one `Option<Sense>` for both, so a reader of `meet` cannot ask.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. The four that matter most are marked ★.

- ★ **Q7, the recorder in `beside`** (`pose.rs:1783-1809`), sure. A hand-rolled detach, then a splice only for some answers, with the escalation carried out as a bare value. `curve_pair.rs` already has `OpenDistance { first, records }` with `stands()` and `passed()` for exactly "an escalation held until its reader settles it". This is a second, weaker spelling, and it is the cause of MINOR 2. Class: every `detached` whose result can carry an `Indeterminate` out. I would look at `first_road` callers next.
- ★ **Q1, two lines are read five ways under three predicate names** (`pose.rs:1638`, `:1776`, `:1820`, `:1736`, `:1690`), sure.
  - `EdgePairPose::Offset` now names the middle's distance in `route`, the four ends against carriers in `one_line`, and the overlap ends against the named starts in `beside`.
  - `EdgePairPose::Parallel` names two margins, in `screened` and in `held_off`.
  - For a positive overlap `held_off`'s margin is never below the screen's, so the screen's parallel argument is subsumed there.
- ★ **Q1, `Pose::Run` beside `Pose::Coincident`** (`pose.rs:979-1000`, `curve_pair.rs:527-551`), likely. For two lines `Coincident` is now reached only at overlaps under Kε. The two variants take different roads in `closed`: one skips `Found` and `finish`, the other goes through witnesses. A whole-span collinear pair reads `Run`, so "one curve over both spans" is no longer what tells them apart.
- ★ **Q4, docs resting on "one curve over both spans"**, sure for the first three, likely for the rest. The diff fixed `face_reading.rs` only.
  - `geom-brep/src/curve_face.rs:307-309`: "whose carrier the meeting reader read as the span's own curve".
  - `geom-brep/src/curve_pair.rs:1111-1118`: a run "takes about twice that"; two lines no longer go through `finish`.
  - `geom-brep/src/curve_pair.rs:728-738` and `:460-463`.
  - `topo/src/census/curved.rs:606-609`.
  - `topo/src/census.rs:6771-6772` and `:7316-7320`.
  - `topo/src/boolean/stretch_reading.rs:56-63`.
  - `topo/src/boolean/reduce.rs:5149-5151`.
- **Q2**, `pose.rs:1933-1934`, sure. The comment "which were read before the pose" is an invariant that nothing enforces, and it is false through `pose()`.
- **Q2**, `pose.rs:1897`, unsure. "Asked beside an answer that stands without it, so only a yes is kept": I could not tell what a dropped "no" costs the log.
- **Q3**, `lines_beside_rows.rs:452`, sure. The floor is on how many draws ran, and not on the claim. At 30 draws it is the assertion that fails.
- **Q3**, `lines_beside_rows.rs:441-444`, likely. `Inside` and `Ends` are held only to `apart ≤ ε`. A crossing given to an end, or a meeting moved, passes.
- **Q5**, `pose.rs:1811-1819`, sure. `held_off`'s doc promises that it holds passing lines apart. It does not where the drift dwarfs the height (MINOR 3).
- **Q6**, likely. The conic row `the-curve-pair-conic-arms-refuse-a-run-along-a-short-arc` is filed, which is right. The "79 build, 70 undecided by the census" measurement has no row and nothing that takes it again, and the probe is not committed.
- **Q7**, `pose.rs:1944-1945` and `line_conic`'s `Route::Apart | Parallel` arms, sure. These are dead after the split, and `Route` mixes what the screens say with what the tilt says.
- **Q7**, `pose.rs:1939-1955`, likely. `(Ok(Route::Crossing), _)` ahead of `(_, Some(why))` makes the order of the arms carry the policy.
- **Q8**, unsure. The pose module's header grew another nested list for two lines. The router section above it still describes the screens and the tilt as one router.

