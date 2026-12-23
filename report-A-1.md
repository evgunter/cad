# Designer A

Marks: [M] measured by me, [R] read in the code or docs, [I] inferred. Confidence: sure / likely / unsure.

**Decision.** Run the whole sweep on `Interval`, in code that is not generic, and let generic code reach it through one general door in geom-core. The door takes the pose's value, hands over its enclosure, and returns a selection and never a scalar. All the hand charges in `gap.rs` go. *Reason:* bare `f64` gets this selection wrong, the charges refuse poses that are plainly clear, and `Interval` readings get it right on everything I ran.

**The swap alone is not the fix.** The same sweep moved to `Interval` line for line refuses about as often as today. The search's own coordinates must stay exact points, with only the readings made in `Interval`.

## 1. Corrections to the premise

1. **DL5.3 already admits this case.** "A selection reached through the value view may rest on certifying arithmetic at the value scalar: it holds no certificate, and its refusal refuses the build" (PR 7898, approved 2026-11-30). `ScalarLanes::within_band` is a working instance, and `AtRestPolicy` already requires `ScalarLanes`. What is missing is a route from code bounded only `Decide`. [R] sure
2. **`T: Decide` code can already read a bracket.** `SpanLocate::structure_bracket`, a supertrait method of `Decide`, answers at every scalar (a dual's value part) and is called in about 40 files. The obstacle is in the rules, not the language. [R] sure
3. **The recorded wrong verdicts at 1e-6 are not the gap's.** `no_tube_circle_pose_at_scale_reads_the_wrong_verdict` fails at `0xb8c56b2ac7806cae` and `0xee4fd632c70c5a14`, and I found a third seed, `0x5d7a5685124eff83`. At 60 digits each pose has a local *maximum* of the core distance between two minima, and its gap is 0.29, 0.71 and 0.36 ε. "Tangent" is therefore correct. The test's oracle (`circle_values`) misses that critical value. [M] sure
4. **`critical_gap` is not all that turns the square_search row red at 1e-12.** Over 25 seeds, 32 mismatches in 14 seeds come from another row, `section_torus_square_wall_fold_half`, which no change to the gap moves. [M] sure
5. **Not established:** which scalars reach `critical_gap` in production. My answer does not turn on it. Duals reach it by type, through `boolean_op_with<F: FinishedBody>`. [R]

## 2. Measurements

Modes: **base** = main; **raw** = `f64`, charges zero; **iv-1** = the sweep transliterated to `Interval`; **iv-2** = `Interval` readings at exact search points.

Constructed line × core poses at ε = 1e-12 (core distance 3e-11..1e-7 m, R 0.8..2, true answer known by construction, centre within 1 m of the origin):

| pose | n | base undecided | raw undecided | iv-1 undecided | iv-2 undecided |
|---|---|---|---|---|---|
| tangent | 300 | 281–285 | 0 | 40 | 0 |
| 20 ε off | 289 | 94–102 | 0 | 97 (centre at origin only) | 0 |
| 200 ε off | 253 | 45–59 | 0 | 3 of 125 (centre at origin only) | 0 |

No mode gave a wrong definite verdict on this family. With the centre 30 m out, iv-2 leaves 1 of 300 tangent poses undecided, reading 1.5 ε; I take that to be the rounding of the stored pose. [M; the cause I]

`torus_gap` and `cone_torus_pose` suites (22 tests, effort 1, fresh seeds):

| mode | 1e-12 | 1e-9 | 1e-6 |
|---|---|---|---|
| base | pass | not run | 1 red (a "tangent" on the row in 1.3; I did not re-check this pose) |
| raw | **4 red** | not run | **1 red** |
| iv-1 | did not finish in 110 s | not run | pass |
| iv-2 | pass | pass | 1 red (the oracle miss, 1.3) |

I checked one raw failure at each ε at 60 digits, and **both are real errors**: "tangent" where the gap is 49 ε (`0x07fdb1468eb6fe55`), and "transverse" at 9.33 ε, inside the band (`0xadbcb3945753342f`, ε = 1e-6). [M]

`square_search` at 1e-12, 5 recorded and 20 arbitrary seeds: mismatches naming the gap are **8 in base and 0 in iv-2**. [M]

**Why iv-1 fails:** the bisected cell's half-width is computed as `(hi − lo)/2` from ends that are themselves intervals, so its width grows at each halving. It reached ±4e-10 for a cell of that size. [M]

**Cost per sweep** (21,000 sweeps, opt-level 1): median 43 → 375 µs, mean 0.34 → 3.9 ms, worst 21 → 281 ms. [M]

## 3. Recommendation, as a final state

**The sweep.** `critical_gap` takes its core, spine and radii at `Interval` and is not generic. `Reading`'s error fields, `Radial`'s, and every `rounding_charge` in the file are gone. Angles and cell widths are exact floats, and each reading encloses the distance at an exact angle. Each branch is still a `decide` at the band, under the same row names.

**What it returns:** transverse, tangent with its margin, or `Indeterminate`. `Gap::Tangent.at` (a core point typed `T`) goes. The torus × torus and cone × torus arms ignore it [R], and at a dual it claims a zero tangent for an angle the search chose, which DL5.3 forbids.

**The door.** One function in geom-core, callable from `T: Decide`, roughly `over_enclosure(pose, ask: fn(Pose<Interval>) -> S)`:
- It maps the pose to its value channel, encloses it, and calls `ask`.
- `ask` is a plain `fn`, so it captures nothing of `T`.
- `S` holds no scalar. The existing marker `HoldsNoScalar` is the candidate bound, with the decision's diagnostics (`MarginDiag`, `Indeterminate`) admitted beside it as reports.
- Poison refuses.

**When it may be used.** Only where the answer is a selection *and* no well-conditioned pose of the question is known. Each use states which quantity is ill-conditioned and why it cannot be re-posed. A gate lists the uses. This is what stops the door becoming a way round `[simple.conditioned]`.

**One sentence per scalar:**
- `f64`: the stored number is the point, and the enclosure carries all rounding after it.
- `Interval`: its own enclosure goes in, unchanged.
- `Probe`: its `f64`'s answer. The inner decisions no longer give `f64` margin samples, so the row owes `k_stats` a statement, as `within_band` makes one (`answered`). [I]
- `Sym`: its numeric channel's answer. A structural zero is lost, so any question it settles is asked at `T` before the door. [I]
- `Dual`: its value part's answer, so a dual selects exactly what its base build selects.

**What each rule then says:**
- **DL5.1 (read):** unchanged. **DL5.2 (re-entry):** unchanged; nothing re-enters.
- **DL5.3:** one clause widened. Today: "A selection reached through the value view may rest on certifying arithmetic at the value scalar: …" (PR 7898). Proposed: "… may rest on certifying arithmetic at the value scalar, **or over the value's enclosure at `Interval`**: …", the rest unchanged.
- **README, "No site holds a rounding bound"** (PR 8299, merged 2026-12-15): keep every sentence. After "What must account for rounding is evaluated at `Interval`, whose enclosure is the bound." add: "**Code generic over the deciding scalars hands the question its value's enclosure and takes back a selection (DL5.3); today's means is `over_enclosure`. A search made there keeps its own coordinates exact: only what it reads is enclosed.**"
- **`Bounds` scope rule and `bounds_allowlist`:** no change and no entry. No `T` gains a bracket bound, `pair_section` stays `T: Decide`, and "brackets never decide" holds because each branch is a `decide`.

These two sentences bind future work, so they need Ev's sign-off.

## 4. Argument

- **The ill-conditioned quantity is the slope, not the gap.** The distance is a good number in metres. The sweep must also prove a cell has no turn, from `G′/(2D)`, which divides by the distance `D` between the cores. For tubes of nearly equal radius whose cores nearly touch, `D` is near zero. That is an ordinary pipe joint, not a corner case. [R, I] likely
- **Reading it as exact at `f64` is wrong in fact**, by the two 60-digit checks above. [M] sure
- **The enclosure is tight enough** at the smallest ε tested, 1e-12. [M] sure for a cylinder near the core's tangent; likely for a torus partner; unsure for a cone, which only the suites covered.
- **The door's type enforces DL5.3.** Neither a `T` nor a bracket comes back, so no tangent can be invented and no caller can decide by comparing ends.

## 5. Alternatives, and why each loses

1. **Sharper or proved hand charges.** A second enclosure arithmetic, written by hand. PR 8299 retired that.
2. **Trust `f64`, charges deleted.** Measured wrong.
3. **Re-pose at `f64`: compute the critical angles as roots, then read the distance at each.** *The strongest rival*, because the distances themselves are well conditioned and missing one of two nearly equal roots does little harm. It loses because the claim needed is "no other critical value exists", a completeness claim about a root finder (degree 4 for a line; I expect 8 for a circle or cone), which `f64` cannot support near a multiple root. likely; not built.
4. **A `critical_gap` method on `ScalarLanes`, with `pair_section`'s bound raised.** Sound, and the fallback if a general door is unwelcome. It loses because the trait gains a method per question, every per-scalar body does the same thing, and `Decide`-only callers (`route_pose`, `closed_candidates`) must be narrowed for a reason that is not about meaning. It also cannot serve sites outside geom-brep.
5. **`Real::Value: CertifiedBounds`.** Rejected in PR 7898: any generic body could read a bracket with no bound the gate sees.
6. **`T: Decide + Bounds` with a ledger entry.** Spreads bracket reads through generic code, one ratification per site.
7. **`Certifies` on `pair_section`, or `Real::certified`.** The first shuts out duals, which the scope rule says belong in construction; the second runs nothing at a dual, which still needs the selection.

## 6. Cost, and what would prove it wrong

- The mean sweep is about 11 times slower, and a refusing one can take 0.28 s. I did not measure a whole boolean. A two-stage reading (`f64` first) would bring a rounding bound back, so I would not add one.
- **It is wrong if** a pose clear by well over 10 ε still refuses in iv-2, or iv-2 gives a wrong definite verdict against an oracle that finds interior maxima. A cone partner near its apex, and world offsets in the hundreds of metres, are where I would look.
- **The general door is wrong if** the gap turns out to be its only user. Then take alternative 4.

## 7. The other hand-written charges

- **Most stay owed a re-posing.** The 2026-12-11 census finds a well-conditioned pose for most of its rows, and the door is not for those.
- **The door serves a selection left ill-conditioned after re-posing.** In the census's open questions: the needle cone's apex gap (Q1), perhaps the torus walk's remainder (Q5), and a dual's volume sign, said to have "no `Interval` lane" (Q11), which would then have one. [I] likely
- **It decides nothing for** rounding held in stored data (Q6–Q9) or for a value that must come back as a number.
- **Gap unit U6 changes:** its plan to read `D′` from the unit offset still divides by a small `D`, so it does not remove the need here. [I] likely

## 8. Confidence

Sweep at `Interval` with exact search points: **sure**. A door that returns only a selection: **sure**. The door general rather than a `ScalarLanes` method: **likely**. No `f64` re-posing does the job: **likely**.

## 9. Found off the question

1. `circle_values` in `tests/torus_gap.rs` misses interior maxima (1.3). The filed row on the gap's first-order charge cites its result as a wrong verdict and needs correcting.
2. **Any search written generically and run at `Interval` risks the widening in section 2.** The gap at `T = Interval` has it on main today. Other bisecting sweeps deserve a check; I did not look. [M for the gap; I for the rest]
3. `structure_bracket` lets `T: Decide` code compare bracket ends without the bounds gate seeing it; `boolean/contact_verify.rs` and `cover.rs` do. I did not judge whether any such use is wrong. [R]
4. `site-rounding-charges-owed-a-re-posing` cites `scripts/gates/bare-rounding-sites.tsv`, which is not in this checkout. [R]

Nothing is pushed and the probe is reverted. I have it as a patch if you want the numbers reproduced, and I am here for another round.
