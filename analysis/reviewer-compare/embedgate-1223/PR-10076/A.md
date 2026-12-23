# Report A

**Verdict: APPROVE-WITH-FIXES.** Head 32dcdd02e8c. I found no wrong certificate. The fixes are one looser enclosure, unpinned margins, false or stale text, and a DESIGN question. I saw nothing of the other reviewer's work.

Line numbers are the head's; `inj` = `crates/topo/src/injective.rs`.

## What I ran
- **Claims 1–3, module level.** Seeded `sign_on` readings beside an apex: horns, near-horns (apexes within the band, and `R` a hair over `r`), other spindles; `r` up to 1e3, smallest 1e-6 or 11ε; posed frames; planes leaned, moved, turned, or random; both corner orientations; `u` offsets near π. About 38k certified readings (4.3k from the cusp alone) at ε 1e-6, 1e-9 and 1e-12, judged by a separate 40-digit script. None had the sheet on the wrong side by more than 1.0ε. Corner concessions stayed within 1ε of the meridian.
- **Bodies, cap against sheet.** `r` = 1e-6 (default ε), 1e-3 (1e-12) and 1 (turns 2 and 3.6, bulges off by 1e-3 to 1ε; not every combination finished). Every answer up to turn 3.1415 was `Embedded`. Turn 3.6 always refused.
- **A cap sharing the cusp alone.** I renamed the moved cap's other cells, then turned or leaned it by 0.3 down to 1e-6. Every finished ask (partial, mostly the needle) refused or read `Crosses`.
- **Claim 5.** 120k random cells on faces with ulp-wide limbs, seams, whole-turn shifts and parameters to 1e6, on a cylinder and a torus. Against the old reading, no cell newly loses part of a face; about 830 `Local` reads became readable.
- topo `injective::*` and `clearance::*`: 960 pass. `work.py lint` and `cargo fmt --check` are clean.

## Findings

**MINOR 1. `BesideApex` encloses more loosely than the reading it replaces, with no fallback** (`inj:21803-21812`, `21648`). Sure; run. `radial` and `parallel` are enclosed per component and then dotted, so a wide `u` cell loses the correlation of `cos u` and `sin u`. `Surface::jet_along` (`crates/geom/src/surfaces/along.rs:72`) already reads `n·û` and `n·û′` as one harmonic, and its doc warns of exactly this loss. The corner arm returns without trying the old quotient. At equal seeds, 26 of 4,392 corner readings certified before (ε 1e-9), and 14 of 3,535 (1e-6), now read nothing, on cells about 1.1 to 12 rad wide, horns included. 11,020 and 8,214 were gained, and no sign differs. So "nothing changes except from refused to certified" is false per reading. I saw no body lose its certificate; the cost there is extra splits.

**MINOR 2. The second-order margin is pinned by no row I ran** (`inj:22834`, `21832`). Sure; run. The PR body says each guard was removed in turn and a row went red every time. Against `beside_apex_rows`, the rounding row, and the two sweep rows (`a_cap_is_parted…`, `a_horns_cusp_turns…`), these stay green:
- `curves_off` dropped from the carrier arm, so any curvature passes;
- the `rise > 0` guard defeated (`|rise|` used instead).

These do go red: the cancelled corner, the cusp reading, `on_sheet`, `beside_one`, the check on `A`, the reach fallback, the corner's orientation, either end forced or missing, and curvature returned as a rate.

**MINOR 3. The rounding row's doc claims a red it cannot give** (`inj:28337-28339`). Sure; run. It says "red, vacuous, if the cell's own span is read where the clip has room". Always reading the cell's own span leaves that row and both sweep rows green. The clipped span lies inside the cell's, so the own span can only find more edges reaching. In the fuzz that mutant lost nothing and only read `Local` more often (5,079 against 4,943). The branch buys completeness, not soundness; the comment at `inj:7995-8004` and this doc say otherwise.

**MINOR 4. "No ratified text changes" needs a second look** (`docs/DESIGN.md:1200-1229`). Likely; by inspection. At the cusp the cap and the sheet both leave along the axis. DESIGN calls a shared leaving ray the body's tangency, lists where it can happen, and says the question refuses where tier 3 has not read it. This case is not in the list: a cusp cell off the meridian shares no edge, and the sheet has no tangent plane there. The certificate rests on the cell's own reading, not on a tier 3 fact. It looks sound to me, but the text either refuses it or omits it. Ev should see that.

**MINOR 5. A tracker row is now false.** Sure; by inspection. `work/embedwalk/three-refusal-sites-of-the-embedding-ask-are-reached-by-no-built-body.md:60-80` still says `singular_ends`' sheet arm reads a vertex at both apexes as no one end, refuses `Structural`, and is reached by no built body. The PR changes all three and leaves the row alone.

**NOTE 6. What the cusp-only reading concedes along the axis** (`inj:21824`). Sure; run. The wrong side is held within ε in depth, but the points conceded can lie far along the axis: up to 3e5 ε from the cusp at ε 1e-6, and 1.8e11 ε at 1e-12 (large `r`, leaned planes). That follows DESIGN's order-two rule (depth). Where the pair shares the meridian, those points are within about 2ε/|n·û| of it. For a pair sharing the cusp alone they are not near anything shared. I built no such body that certified. One sentence in the doc would help.

**NOTE 7. The test door checks edges only** (`clearance.rs:10236`, `10272`). Unsure; by inspection. A collapsed side at a listed vertex is zero by membership, no value read, so a face moved off a shared apex vertex is trusted by key too, and the door does not panic. I slid caps and sheets along the axis with only the cusp key shared (24 asks): the 8 `Embedded` were truly apart. With the panic disabled, turning a cap ±1e-6 about the axis reads `Embedded` both ways, so the panic, and dropping the row, are right.

## Ratings
- **Idiom and structure: 3.** Small, well-placed reading, but it re-derives `jet_along`'s harmonics more loosely.
- **Test quality: 3.** Most mutants die; the sagitta margin and `rise` guard do not.
- **Honesty of docs and comments: 3.** Limits and the dropped row are disclosed, but "each guard" and one row's stated red are false.

## Style
- **Q1, matters most, sure.** The duplicate in MINOR 1. Look for other per-component `û(u)` dots beside `jet_along`.
- **Q1, sure.** `Boundary::ends_at` (`inj:1341`) shares its name with an unrelated `ends_at` (`inj:11544`).
- **Q1, sure.** `cusp_profiles` in `the_football_revolves.rs` writes out again the quarter-arc profiles two other tests there hold.
- **Q2, likely.** `BesideApex`'s doc is longer than its code, and part of it restates `sign_on`'s.
- **Q3, sure.** MINORs 2 and 3.
- **Q4, sure.** MINOR 5. Also `sign_on`'s "One side" bullet (`inj:21410`) still says the sign is the derivative's across the side; at a collapsed side it may now be the second-order reading.
- **Q7, likely.** `.skip(1).step_by(2)` picks two profiles by position; a reordering would silently change the test.

Exercised: Q1–Q5, Q7, Q8.

## Not checked
- Bodies at `r` = 1e3: mine failed to build or failed tier 3, so that radius is covered only at `sign_on`.
- `ends_at`'s `None` when neither end is at its point: no mutant result.
- Face extents wider than the face, built by hand; forced extra ends refuse.
- Posed (sphere) cells and spline charts in the reach fuzz.
- topo's and sweep's whole fast sets, clippy, the other gate scripts.
- The claim that PR 10025 merged in clears the two caps.
- The nextest timings.
