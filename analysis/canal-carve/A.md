# Review of PR 10424 (canal/carve) at 6e3c013d96a, by lane this-lane

## Verdict: APPROVE-WITH-FIXES

I found no wrong body. Every blend my probes built passed every validation tier, lay on the ball, and matched an independent volume wherever I measured one. The one thing to fix before merge is M1: an intact body is refused as "not intact, no way through", because of where the walls' seams happen to lie. The rest is minor.

HEAD was checked as 6e3c013d96a. My probes and plants were uncommitted edits in my own clone, and with no plant selected the planted build ran the unmodified code paths. All probe runs were optimised builds with debug assertions on.

## Findings, ranked

**M1. MAJOR. An intact body is refused as `BodyNotIntact`.** (`crates/sweep/src/blend/fitted.rs:387-423`) DEMONSTRATED, `sure`.
- **What happens:** when the two walls' seams meet the rim close together, their crossings can come in the other order on the trims than on the rim. The order check then answers "a fitted band's crossings out of the run's order … the body is not intact there. There is no way through". The sharp body is a valid at-rest body straight from the boolean.
- **How wide:** shaft R 10 mm, hole r 3, ball 1, hole-wall seam at rim azimuth 60°. The shaft-seam crossing refuses at 1.1, 1.15, 1.2 and 1.22 rad and builds at 1.04 and 1.24. So the window is about 10° wide, not a coincidence of measure zero.
- **Where else:** the tee (seam .3, pseam .62) refuses the same way, and so does the shaft at ε 1e-9. With 60 random seam pairs on the shaft with both rims asked for, 2 hit it; with 60 on the tee, none did.
- **Why it matters:** the surgery's own module text defines this class as "has met a kernel bug". The comment at the site says a failed order means "the reading is another rim's", which is false here.
- **The check itself is needed:** with it planted out, the three cases I ran refuse later as an uncertified description ("interval runs backwards"). No wrong body came out.
- It is in neither the PR's refusal table nor `work/`, and no row reaches it.

**M2. MINOR. Two seams meeting a one-vertex rim at its only vertex refuse, with an untrue reason.** (`fitted.rs:278`, `unwrap_or(0)`; message at `:595`) DEMONSTRATED, `sure`.
- **Case:** ball R 10 with pole z, hole r 4 along z at (1, 2) mm, hole seam at -30°. Both seams pass through the one rim vertex and are not coplanar.
- **Result:** `UnsupportedChain "a support's seam does not cross the band's edge on it exactly once"`. Moving the hole's seam to 0.4 rad or to 150° builds the same solid.
- This is an exact coincidence, so rare. It is the same class as M1: what the plan does when two seams share, or nearly share, a place on the rim.

**M3. MINOR. The PR says "any closed rim", but a support's seam that lies in the strip without meeting the rim refuses `RingClearance`.** (rule stated at `crates/sweep/src/blend/reach/grown.rs`, "Every edge of the supports against the strip on it") DEMONSTRATED, `sure`.
- **Shaft hole r 3:** seam offset asin .30 builds; .33 and .42 refuse (3 of the 60 random shafts).
- **Ball with a 2 mm hole:** 4.5 mm off centre (the PR's row) builds; 3.0 and 2.5 mm refuse. The same 3.0 mm part with its pole along x builds.
- The reach rule was already in main and refusing is safe. What is missing is the disclosure: the PR's opening sentence, its refusal table and the tracker row for unbuilt shapes do not mention it. To a user the same solid fillets or not by where an invisible seam lies.

**M4. MINOR. The kernel assertion on `Enters`/`Leaves` cannot see a lost sense.** (`crates/sweep/tests/a_fillet_along_two_crossing_cylinders_is_carved.rs`, the `told` set in `assert_blended`) DEMONSTRATED, `sure`.
- I made the kernel record `Enters` for both crossings. All 7 bodies' rows stayed green.
- So on these bodies the (edge, band) pairs are already distinct in the kernel record, and the sense adds nothing to what is asserted. The comment above it and the PR's "The kernel's rows now also hold that no two crossings share their record" both suggest otherwise.
- By reading, the Python rows are the only guard. I did not run them.

**M5. MINOR. Four decisions of the new code are held by none of the seven bodies.** DEMONSTRATED by plants, each leaving all 7 green, `sure` for these rows. Other suites were not run against the plants.
- **Closure choice** (`fitted.rs:275-278`), replaced by "always the first". It is needed: a two-crossing case then refuses.
- **Order check** (`:415-423`), removed.
- **`in_a_section`** (`:349`), the check that the witness is on the edge's own branch, removed.
- **Host rule** (`grown.rs:198`), reversed. That rule decides a persisted name.

**N1. NOTE. `Host` and `Mate` of a fitted band's trims can swap under a radius edit.** (`crates/sweep/src/blend/grown.rs:192-204`) Swap DEMONSTRATED at the kernel; effect on a document `unsure`.
- Tee with seam .3, pseam .4: at rod radius 3 mm the host is the rod; at 6 mm it is the pipe. The host is the first slot of the lowest-keyed edge.
- In every case I looked at, the swap came with a change in the rim's edge count, so the edge names inside `BandTrim` probably change too. The doc sentence says only that names do not hang on the order of the request, which held.

**N2. NOTE. `name_blend` can now refuse where it named before.** (`crates/editor-core/src/names/emit_blend.rs:258-283`) BY INSPECTION, `unsure` that it is reachable.
- It now reads the crossed edge's `edge_reading`, and an unsided edge gives `NamingError::Emission`. The PR does not mention this.
- On a seam-edge line the sense is spelled `Through`, while the PR text speaks only of `Enters`/`Leaves`.

**N3. NOTE. Refusals of a fitted band can name an "annulus".** (`crates/sweep/src/blend/cycle.rs:219, 232, 245, 324, 350, 423, 464, 475, 480, 494`) BY INSPECTION, `sure`. See Style.

## What became of each claim

**1. A wrong body is never returned: held.**
- **Shapes built:** tee, offset and oblique tees, shaft hole, oblique offset hole, cylinder∩rod, rod−cylinder, ball+rod, ball−hole with three pole placements, tilted-plane cuts both ways, and a coaxial control.
- **Measured at ε 1e-6:** band ≤ 0.17 ε off the ball, edges ≤ 0.33 ε off the contacts. Volume change agreed with my own quadrature within the pads wherever I took it.
- **Seam placements:** of 120 random pairs, 115 built and were valid. The other five are M1 and M3.
- **Scale and place:** ×100, ×0.1, a shift of about 130 m, and rotated frames all build.
- **ε:** 1e-9 builds. At 1.37e-12 the shaft and the ball build. The tee 37 m from the origin there refuses `NotFinished` (`SliverDihedral`), a typed ending.
- **Near the growth stop:** a ball equal to the 3 mm hole's radius builds with the right volume; 3.2, 3.3 and 3.4 refuse `Ungrown(Folds)`.
- **Later operations:** mirror and move are valid. Splits and booleans that miss the band are valid. Those whose operand reaches it refuse `CurvedBooleanUnsupported`/`CurvedPairUnsupported` on kind `Approx`. Meshes close.

**2. Seam vertices: held for wrongness, broken for refusals (M1, M2).** Coincident seams at a non-closure vertex build, both exactly and at ±1e-5 rad. Taking the wrong half-plane turns 6 of 7 rows red.

**3. Order and reach: held.** One request, ends first, run first and reversed all agree. At a gap just clear all build; just the other side all refuse `RingClearance`. The operand was never changed by a refusal. Reading the uncompleted body, or ignoring the reach, turns rows red.

**4. A trim running against the fit: held.** Reversing `back` turns all 7 rows red. Mirror twice and a rigid move restate the edges correctly. Reading certify, chord_join and edge_join found no missed consumer. No probe drew a chord along such an edge, because booleans refuse the band first.

**5. The shared carve against the merge base: held.**
- One probe built at both commits, at ε 1e-9: fillet and chamfer of every rim, two sizes, single, all and reversed, over 6 revolved profiles and 5 arc layouts × 2 seam turns of 6 coaxial solids.
- All 1052 output lines are identical. They cover keys, geometry, senses, volumes, refusals, and birth records less the new sense.
- Plane-ring chamfers (diabolo) are among them.

**6. Names: held as far as run.** Distinctness and radius edits at the document level rest on the PR's Python rows, which I read and did not run. See M4, N1, N2.

**7. Refusals: the table is incomplete and one refusal is untrue.**
- Missing: M1's order refusal, M2's, M3's `RingClearance`, and "two seams of one support meet a closed run at one vertex".
- No `unreachable!` and no panic was reached in any probe.
- Both rims plus the pipe's ends in one request refuse "a rim's second support carries rings of its own". That refusal text is in the merge base, so I take it as the exact arm's own limit.

**8. Tests: good.** Of 13 plants, 7 turn rows red: band sense, uncompleted body, reach ignored, half-plane, foot moved 1e-3 along the row, `back`, and the band faces left out of the final contact pass. Six stay green: the four of M5, the sense (M4), and slits left out of the birth record. For that last one I expect naming at the document to be the guard, `unsure`.

## Deviations from the spec
- The PR reports its own: unbuilt shapes filed, tee and shaft at 1e-6 and 1.37e-12 not run, changed expectations of three older rows, and `BandCross` changing for existing names.
- Not reported: M1, M2, M3.
- My release run of the tee and shaft rows at ε 1e-6 on this head passes. All 7 bodies took 40 s.
- Beyond what main states: I found no reliance on more than main's stated bounds. The PR restates the reach's bound more generously than it is (M3).

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 (context) turned up nothing to add.

| | rating | evidence |
|---|---|---|
| idiom and structure | 4/5 | `cycle::carve` really is one mechanism with two callers. Exact arms unchanged over 1052 lines. |
| test quality | 4/5 | An oracle written from the definition, and most plants go red. Held back by M4, M5 and one family of seam layouts. |
| doc and comment honesty | 3/5 | Bounds stated plainly in the module docs. Held back by M1's site comment, M4's comment and the stale names below. |

The ones that matter most are S1 and S2.

- **S1 (Q2, Q4), `sure`.** `fitted.rs:416-417`: the comment gives the failed order one meaning, "or the reading is another rim's", and the error class is chosen on it. The premise fails for two seams a few degrees apart. The strut's place is put "beside the other's" (`:387`) with no word on what that does to the order. Class: a comment that carries an unproved step, with the refusal built on it.
- **S2 (Q3), `sure`.** M4's assertion is written for a fault that its own bodies cannot show. A reader takes the sense as held in the kernel. Class: an assertion added beside a fix without being seen red.
- **S3 (Q4), `sure`.** `cycle.rs` is told as the neutral carve, yet ten operation labels and one refusal still say "annulus". The new caller never makes an annulus, so an `Op` refusal from a fitted tee would send its reader to the wrong rim. Class: names left behind by the move.
- **S4 (Q1, Q4), `sure`.** The moves are told twice: in `cycle.rs`, and still in the header of `surgery.rs` (about lines 85-111, "the same six moves"). They are counted differently there, and that code no longer lives in that file. Two tellings will drift.
- **S5 (Q1), `likely`.** The same four-line `cfg_attr(... allow(unreachable_pub ...))` stands four times across `reach.rs` and `reach/grown.rs`. It reads as noise before each item.
- **S6 (Q2), `likely`.** `fitted.rs`, doc of `sense`: "The fit's own normal is never far enough from the band's for the sign to turn" is a claim with no bound or pointer. The certified sign read below covers the fit's normal, not this sentence.
- **S7 (Q2), `likely`.** `fitted.rs:433-437`: `halves` takes the second order whenever the first half is not on `faces[0]`, without checking that it is on `faces[1]`. Everything around it refuses loudly, so this silent else stands out.
- **S8 (Q7), `unsure`.** `plan` runs from about line 256 to 494 as one function, divided by ruled comments. Its places-and-order part is where both M1 and M2 sit, and it is hard to read on its own.

**Q5, Q6:** the unbuilt shapes the PR names are filed with a done-when. M1 to M3 are not. I saw nothing over-built.

## What using the change showed about its scope
Ordinary parts fillet well and quickly, about 1.2 to 1.6 s a rim at ε 1e-6 in release. What a user will meet next, in order:
1. Seam placement deciding whether a part fillets (M1, M3).
2. No split or boolean through the band afterwards. The refusal is typed, and it is worth a line in the PR.
3. The hole's rims and the shaft's ends not being accepted in one call.

## Not checked
- Python, editor-core and the document round trip: read only.
- The interval scalar.
- Tee and shaft rows at 1.37e-12.
- `demos`, clippy, the source gates.
- A chord drawn along a reversed trim.
- Two fitted runs close to each other.

## Runs looked up
| run | commit | result |
|---|---|---|
| 52350959055, 52350889841, 52350924837, 52352705280, 52353675385 | 2ed8a23cc28 | success; differs from the head by one line of `.config/nextest.toml` |
| 52332655878 | 0391f8cbac5 | success; is 801a1128eff less one nextest line. 801a1128eff to the head touches `reach.rs`, `reach/grown.rs` and one test file |
| the head's own gate | 6e3c013d96a | "gate ok", but every real job (tests, lint, interval, slow set, demos, python) was **skipped** because it is a draft. The full gate has not run on this head |

## Isolation and leftovers
- **Other reviews:** the PR had no comments when I started, and I read none after.
- **Removed:** target directory and clones. Nothing was pushed or posted, and no tracker file was changed.
- No fact here came from stored memory.

