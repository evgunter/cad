# Review of PR 11074 at `3d82b8d6b5`

**Verdict: NOT-MERGEABLE-AS-IS.**

- The change fixes the wrong bodies it names. But a cut of a target whose own pieces overlap now sometimes returns a **wrong body with no refusal**, where the merge base refused.
- It also turns several right answers into refusals. The PR body does not disclose most of these.

Paths below are relative to `/root/.local/share/cad-work/rev-11074-m/cad`. Scene notation: `(b x0 x1 y0 y1 z0 z1)` is a brick, `(s r x y z)` a ball, `+` assembles, `u` unites.

## Findings

### MAJOR

**M1. A cut of overlapping pieces returns a wrong body (claim 1).** DEMONSTRATED, confidence sure.
- **Smallest case:** `(- (+ (b 1 2 0 3 1 5) (b 0 3 0 3 0 4)) (+ (b 0 3 2 3 0 5) (b 1 2 1 3 2 3)))`.
  - Head returns two solids of volume 31. The rule gives 30.
  - Head cuts each target piece alone correctly (7 and 23), so its own answers break `(p ⊔ q) − t = (p − t) ⊔ (q − t)`.
- **It does not depend on aligned coordinates.** `(- (+ (b 1.36 3.65 0.95 3.66 0.58 3.58) (b 0.17 3.94 1.04 3.93 0.42 3.57)) (u (b 0.46 3.66 1.7 3.44 0.1 3.83) (b 0.92 3.53 1.6 2.3 0.96 3.12)))` gives 22.976, and 22.412 is right. The tool there is a single solid.
- **Hit rate:** 30 wrong bodies among 3,853 that built (0.8%), over random draws in general position with a two-solid target and a two- or three-solid tool.
  - All 30 are too large.
  - For 23 of the 24 with a two-solid tool, the excess is exactly the pocket that one tool solid alone cuts in one target piece.
  - I re-ran those 24 with the tool united first: 22 were still wrong and 2 refused.
- **Merge base:** all 30 refuse there (`Join` or `JoinDesync`), so these are new silent wrong answers. The base is not clean either: it built almost nothing in this class, and at least one body it did build was wrong.
- **Cause, by inspection (likely):** one run keeps each tool wall once, but a wall inside both target pieces is needed twice.
  - The PR's own row `work/bypiece/a-boolean-of-a-body-whose-solids-overlap-refuses.md` states this limit and lists such cuts as still refusing.
  - The guard, `held_once` in `crates/topo/src/boolean/shell_witness.rs`, returns at once for anything but `∩`.
- The PR body says "This PR cures the wrong answers".

**M2. A cut by two solids that only touch now refuses, where the base built it right (claim 3).** DEMONSTRATED, sure.
- `tool_parts` (`crates/topo/src/boolean/nary.rs:1589`) runs the pair's union and passes its refusal on with `?`.
- `(- (b -1 2 -1 1 -1 1) (+ (s .5 0 0 0) (s .5 1 0 0)))` gives 10.9528 at the base, which matches the closed form 12 − π/3. Head gives `ToolFuseRefused` (`CurvedPierceUnsupported`).
- The same happens for:
  - balls touching along z or −x, and three balls in a row;
  - a ball tangent to a rod;
  - crossed tangent rods, and the same rods at 45°;
  - touches that lie in the target's hole, away from its material.
- It depends on the pose: balls touching along y still build.
- `crates/topo/README.md` says a touch "is the tool's own decision, carried on and not decided again". Here it is decided again.
- The PR body discloses only the "a few ε apart" case. It says that case refused before, but four 4ε-gap brick scenes, with the gap outside the target's material, built right at the base.

**M3. A definite `OnBoundary` for a point that is partly inside (claim 2).** DEMONSTRATED, sure of the reading. I found no Boolean that goes wrong because of it.
- **Setup:** solids `[0,1]³` and `[.5,2]×[-1,2]×[-1,2]`, and the Interval point x∈[.3,.7], y=.5, z=1.
- `BodyMaterial::place` answers `Ok(OnBoundary)`, and **nothing is left in the record**. At f64, x=.7 reads `In`.
- `held_by` (`crates/topo/src/solid_contain.rs:1950`) passes over the second solid's in-band refusal. `place_reached` stands undecided reads only where the solid's side is `Ok`.
- The doc's reason at line 1828 ("no deeper than the band in the first") is false for a wide point.

### MINOR

**m1. False `SolidsOverlap` (claim 6).** DEMONSTRATED, sure.
- `(& (+ (b 0 2 1 2 0 1) (b 0 1 0 2 0 1)) (b 0 2 0 1 0 1))`: only the second piece holds any of `t`, and the first touches it along a face. The base gives 1.0, which is right.
- Head refuses, and its message says the material is held "once with each of them", which is untrue.
- `held_once` counts a shell that reads all-On or undecided as held.
- Operand order matters: one such pose refuses as `A ∩ t` and builds as `t ∩ A`.

**m2. `ToolSeatUnread` where the base built right (claim 3).** DEMONSTRATED, sure.
- `(- (b 2 4 1 4 0 1) (+ (b 1 2 2 3 0 2) (b 0 2 0 3 0 1) (b 2 3 3 5 0 1)))` gives 5.0 at the base.
- An overlap outside the target triggers the union. A record to a third solid then maps to no single cell in `onto_material`.
- The message gives an unrelated reason, and the README does not list this one.
- It hit 2 of 300 and 1 of 135 lattice draws compared with the base.

**m3. The answer depends on the order of the tool's pieces.** DEMONSTRATED, sure.
- Take `t=(b 0 10 0 10 0 10)`, `p=(b 0 4 -3 -1 1 3)`, `k=(b 1 3 -1 2 1 3)`, `q=(b 2 3.5 -2 1 1 3)`. Order p,k,q builds 991, which is right. Orders q,k,p and p,q,k refuse `ToolFuseRefused`.
- `p` and `q` overlap only outside the target, so their pair is left unjudged. Both still land in one group through a seat.
- The base refused every order. DESIGN `[operations.operators]` calls this kind of order dependence a kernel defect.

**m4. In a document, most cuts by overlapping or seated pieces still refuse their names (claim 5).** DEMONSTRATED, sure.
- Of 17 tool/target poses, 11 refuse at naming, and all 11 build when the tool is `x ∪ y`.
- Four are the disclosed `UnsupportedSeamVertex`. **Seven are `Naming(SharedRim { found: NotAdjacent })`**, on an edge rather than a vertex. Neither the PR body nor the filed row mentions it. The simplest case is a strip cut over the crossed bars' divided top.
- None of the seven built at the base. In two of the vertex cases the base returned a wrong body (136 for 136.75, and 136 for 137), so refusing there is an improvement.

**m5. The drawn sweep will go red at random on main.** BY-INSPECTION, likely.
- `a_boolean_of_drawn_overlapping_bricks_is_the_per_piece_one` draws two-by-two `Deep` cuts from a random seed and asserts the rule on whatever builds. M1 lies in that space.
- My one run at effort 100 (seed 7) passed. At the rate I measured, that is the likely outcome.

### NOTE

**n1. Planted faults.** I planted 12. I ran them only against the 7 rows of `a_boolean_of_overlapping_solids` and 134 `topo` library rows.
- Only removing `held_once` went red (two rows).
- These stayed green:
  - an undecided solid treated as not holding the shell (`held_once`);
  - the target left out of the pair test;
  - `lost` rows emptied after each step;
  - undecided reads not stood;
  - an `On` answer that ignores a refusal outside the band;
  - `turned_over` dropped.
- The `sweep`, editor and `a_vertex_*` rows did not run under faults, so some of these may be caught there.

**n2. CI has not run at this head.** The PR is a draft and every hosted job was skipped. Its suite claims rest on a local run at `855849a1c2`, one commit earlier. I did not re-run the full suites.

## Claims

| # | Result |
|---|---|
| 1 | **Falsified** (M1). No wrong body from a one-solid target, from `∩` or from `∪`, or in about 220 curved scenes |
| 2 | **Falsified** at Interval (M3). Cavities, islands and nested guests were right or refused |
| 3 | **Falsified** (M2, m2) |
| 4 | Held for results: no wrong body. It does cause m3 |
| 5 | Kernel read-back held: no bad naming key in any scene. Through documents, only partly (m4). Where the cut built, a further slot cut and a union also built. The fillet probe never ran, because its base cut refused naming. Picks not tested |
| 6 | **Falsified** (m1) |
| 7 | Held, by inspection only. The premise put into `a_vertex_read_by_two_sector_passes` is weaker, since it allows a null vertex key |
| 8 | Held. 1,200 one-solid scenes gave identical answers. 64 far-apart tools cost the same CPU time (11.1–11.3 s against 10.9–11.5 s). 16 overlapping tools take 0.5–3.2 s optimised. Log decisions not compared |
| 9 | Not falsified. Near-parallel code is under Style |

**How it was measured**
- About 25,000 brick scenes at f64 on head, checked against an exact grid oracle for volume, area, solids and shells. Smaller sets ran at the base.
- 1,232 scenes at Interval matched f64 in outcome and in solid and shell counts. Their volumes were not measured.
- 500 scenes each at ε=1e-6 and 1.37e-12 gave results identical to the default ε.

## Using it

- For a one-solid target the feature works well. Cuts by loose overlapping bricks nearly always build and are right, and several wrong base answers are cured (Steinmetz bars, overlapping balls, shells over cavities).
- For a target that is itself an overlapping assembly, a user cannot tell a right result from M1's wrong one.
- Refusals are typed and most suggest something useful. The exceptions are m1 and m2, whose messages describe a situation the user does not have.
- In a document, writing `x ∪ y` is still the only reliable way to cut by crossed pieces.

## Style

I exercised Q1, Q2, Q3, Q4 and Q7. The first two matter most.

1. **Q4, `crates/topo/src/boolean/nary.rs:1488`, sure.** "No step decides a carrier pair of its own" is not true for a pair that `reaches` skips, or one that only touches, when a third solid puts both in one group. The fold then reads that pair with no verdict. m3 is the visible result.
2. **Q3, `crates/topo/tests/a_boolean_of_overlapping_solids.rs:466`, sure.** The drawn sweep accepts any refusal for every `∩`, every target of two or more pieces, and every lattice cut. A right answer turning into a refusal cannot go red there, and M2, m1 and m2 are of that kind.
3. **Q1, `crates/topo/src/boolean/material.rs:327`, `:1427`, `:1083`, `:1504`, likely.** `lost_after` with `lost_in`, and `images` with `lies_in`, are pairs that do nearly the same read-back over different key spaces. The settling logic also resembles the editor's `names/borders.rs`.
4. **Q7, `crates/topo/src/boolean/material.rs:206`, likely.** `Through` holds more than fifteen parallel maps, and "is this cell exactly one of the tool's" is worked out from several of them in different arms. A reader has to rebuild the invariant between the maps from comments.
5. **Q2, `crates/topo/src/boolean/material.rs:556`, sure.** The comment "A vertex the zip kept for two it fused…" runs straight into an unrelated comment and describes no code beside it.
6. **Q3, `crates/topo/src/boolean/material.rs:645`, likely.** `ToolFuseRefusal::Touch` is raised in one place. The only test that names it builds the value by hand to check its wording, so nothing I found reaches it through a cut.
7. **Q1, `crates/topo/src/solid_contain.rs:2068`, unsure.** `SolidFaces::of_body` survives only as a test fixture beside `BodyMaterial::of`, so tests and callers form a body's faces by two routes.

**Ratings**
- **Idiom and structure: 3/5.** `BodyMaterial` gives the point question one clear home, but the read-back is 1,852 lines held together by parallel maps.
- **Test quality: 3/5.** A real per-piece oracle, but refusals pass silently and most planted faults survived the rows I ran.
- **Honesty of docs and comments: 3/5.** Limits are often filed carefully, but "cures the wrong answers", "not decided again" and "no deeper than the band" are each contradicted by a run.

## Branch, and what I did not get to

- **Branch:** `bypiece/review-11074-k7wq3x`, commit `a67b5a0b8b934d795f595c6862f58cdfb95fecf7`, pushed.
  - `crates/sweep/tests/rev_scenes.rs`: its `findings` test holds M1, M2 and m1–m3 as rows. Six are red; the other three are controls that pass.
  - `crates/sweep/tests/rev_points.rs`: M3, red.
  - `crates/editor-core/tests/rev_doc_probes.rs`: m4; it prints and does not assert.
- **Not done:** picks; log-decision comparison; planted faults against the `sweep`, editor and `a_vertex_*` rows; Interval volumes; the viewer and Python.
- **Isolation:** a process listing showed me the command line of a test binary named `all-mut2`, not mine and presumably another reviewer's planted-fault run. I read none of its output.
- **Cleanup:** I deleted my target directory, both extra worktrees and the copied binaries. Scenes and results are still in `/root/.local/share/cad-work/rev-11074-m/notes`.
