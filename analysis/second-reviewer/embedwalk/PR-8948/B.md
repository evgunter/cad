# Review of PR 8948 (`embedwalk/radial-depth`, frozen head `2f7c18cc1b`) — reviewer r1

**Verdict: APPROVE-WITH-FIXES.** I found no counterexample to soundness, by inspection or by execution. The fixes are test-quality and doc items; none blocks on correctness.

I was interrupted by the WSL crash mid-task. The hosted runs I had dispatched had all completed and are read below. Two things were cut short by it: my local clone never finished, so all reading was done through the GitHub API at the frozen sha, and the review rows were not run at ε 1e-6.

## Findings

### MAJOR
None.

### MINOR

1. **`least_off`'s soundness (taking the least over the points) is pinned by no row in the PR.** `crates/topo/src/clearance.rs`, `least_off` (final `.reduce(Interval::min)`) and `radial_rows::a_polygons_least_distance_from_a_line_is_read_on_its_edge`. DEMONSTRATED, `sure`.
   - Mutant: `.reduce(Interval::min)` → `.reduce(Interval::max)`, run 48754436626.
   - All four `radial_rows` and all three new `sweep` gate rows stay green under it.
   - Only my own review rows go red. Example: "cylinder, set outside, case 0: parted against c = −4.0e-9 where the sampled separation is 5.0e-9; still parted against it plus 1.7e-1".
   - Why it survives: in the square row every corner reads the same value along `n`, so min equals max. The three carrier rows read a `Hull::Chart` partner, so they never reach `least_off`.
   - The row's doc says "Red if the direction is read off a corner, or the bound off the ball". That is a power claim; nothing guards the unsound direction.

2. **No row pins that a plane part is read whole in this arm.** `clearance.rs`, `hull_points`, the `Hull::Part` arm. DEMONSTRATED, `sure`.
   - Mutant: `pieces.iter().take(1)…`, which reads only the first piece and is unsound. Run 48754565306.
   - All 16 tests are green, including the drum gate row, which is the only PR row that reads a part through this arm.

3. **The cone row cites a symbol that does not exist.** `work/embedwalk/coaxial-cone-walls-a-thin-gap-apart-have-no-depth-that-parts-them.md`, the new dated section, says cones are left out "on purpose (`level_of`)". No `level_of` exists at the head; the readings are `Surface::level_over` and `lies_at_a_level`. BY-INSPECTION (grep of `clearance.rs`, `cover.rs`, `readings.rs`), `sure`.

### NOTE

4. **Claim 2 (soundness) holds on everything I checked.** BY-INSPECTION plus the runs below, `likely`.
   - **Cylinder wall:** `Cover::wall`'s level is `|R|` times the Gram bounds, over the base cover's heights. `Slab::line_range`'s bound about a foreign line (`inner·|â·d| − D`) checks out.
   - **Sphere and torus shell:** `Tube::range` and `circle_range` read `inner − reach_to`, and `reach_to` is a valid upper bound on the other core's distance.
   - **Spindle:** `shell_inner` is 0 where `|R| < |r|`, so only its far end (`≤ r`) is used, which is true.
   - **Point set about a circle:** read through `Core::through` from the line range and the support, so the non-convexity is handled; `least_off` returns `None` there.
   - **`least_off`:** sound for any `n ≠ 0`, including a one-box `Hull::Box`; `n` is an exact `f64`.
   - **Capped cells:** cap points are sphere points (`crates/topo/src/cover.rs`, "A sphere": face points past `v₀`), so meeting the box with the shell is sound.
   - **Cells through the axis or centre:** these give `n` near zero or filtered out, and a bound at or below zero.
   - **Rounding direction:** the gap is the interval difference, and only `Positive` is read.

5. **Claim 3 (no pads) holds on my reading.** BY-INSPECTION, `likely`.
   - `boxes::sweep_pad`'s derivation (`crates/topo/src/boxes.rs:272-298`) charges the sweep's ON-classification within `zero`, vertices within ε of their carriers, and `escalate` for candidate range. None of these is read by a cell-level reading of carrier points.
   - `docs/DESIGN.md` (the embedding question, "How those distances are read") says "Between cells of the two faces themselves a distance only clears", with no pad.
   - The existing box and support arms are on the same unpadded footing.
   - The residual exposure is the plane part's ε concessions, which the module docs already disclose. A radial far end is read at the part's corners, so it leans on in-plane concessions more directly than a support along a normal does. That exposure was not measured.

6. **Claim 1 holds.** BY-INSPECTION, `sure`. The arm is last in the `||` chain for the lower bound and after `support(hi)` for the upper, and it is gated on `lies_at_a_level`. The upper-bound call passes `self.injective` for `parts` although `parted_on_faces` is not asked there; this is harmless if the injectivity question has no upper bound, which I did not confirm.

7. **The gap between root and cell readings stays open.** The face-level root reading refuses the 20ε drum (`20ε − 24ε`) while the cell reading parts it. The two disagree only in strength, not soundness. The open row `the-depth-gap-lives-in-the-census-and-its-pad-is-not-derived-for-the-clearance-engine` is the right home, and the PR says so.

8. **`least_off`'s direction search loses power on a face-interior nearest point.** It reads points and segments only, so a triangle or quad whose nearest point to a centre lies inside the face reads below the true distance. This is sound and costs only power. It is also O(n²) in the hull's points per site per undecided pair, which matters for a spline net or a many-cornered part against a levelled carrier. The PR's cost section does not mention it. BY-INSPECTION, `likely`.

9. **Claims 5 and 6, as far as I ran them.** The seven new rows are green at ε 1e-6 (48749592579) and 1e-12 (48749620054). The census row is green at the head (48751023506). I did not re-run the PR's own mutants, the slow-set comparison, or the main-red baselines.

10. No GitHub comments are on the PR, foreign or otherwise.

## Style (not gating)

- **Q1, parallel role:** `parted_about_loci`'s `hull` closure repeats `parted_on_faces`'s "part or whole cell" closure (`clearance.rs`, the two functions about 120 lines apart). They differ on an empty part: one parts the pair, the other falls back to the whole cell. `sure`.
- **Q1:** `Surface::lies_at_a_level` and `Surface::level_over` are two exhaustive matches over one partition (`crates/geom/src/cover/readings.rs`). The compiler forces both arms but not their agreement. `sure`.
- **Q1:** `hull_points` for a part takes every quad's corners of every piece, where `part_support` takes the meet of a piece's quads. These are two readings of one structure, and the new one is the looser. `likely`.
- **Q1:** the `let mid = |i: Interval| …` closure now has five production spellings in `clearance.rs` (lines 2872, 2980, 2986, 5537, 5723) and three test ones. `sure`.
- **Q2/Q5:** the module-doc sentence listing the funnel sites now ends "three lower bounds of the separation" after naming five sites. It reads correctly only if the two box sites are silently excluded. `likely`.
- **Q3:** the carrier rows' "never parts past the closed-form gap" holds only on coaxial or axis-aligned fixtures. My general-frame rows suggest that would have been cheap to widen. `likely`.
- **Q5:** `locus_cover`'s doc says "`None` where a hull holds a coordinate that is not a finite number". It is also `None` when `Cover::net` gets no points, which is unreachable today. `unsure`.
- **Q6:** "A cell's level cover is not memoised" and "a partner plane cell read whole still reads its near end off the ball" are disclosed without a row or schedule of their own. The second is half-covered by the narrowed `the-depth-gap-is-asked-of-whole-faces-not-of-cells`. `likely`.
- **Q7:** the level cover for a sphere or torus ignores `within` (`level_over` returns the whole shell). The signature promises "over what `within` holds" for all kinds. `unsure`.
- **Q8 not exercised:** I did not read `clearance.rs` (11,169 lines) end to end, only the new code and what it calls. `git blame` (Q2 postdating) was not run because there was no clone.

## Spec deviations
None beyond finding 3 and the disclosed items under Q6.

## Rubric

| Aspect | Score | One line |
|---|---|---|
| Idiom / structure | 4 | Small, gated, reuses the cover's readings; minor duplication of the hull closure and the level match. |
| Test quality | 3 | Gate pins and carrier rows are real and go red with the arm off, but two unsound mutants of the new code survive every PR row. |
| Doc / comment honesty | 4 | Soundness and pads arguments match the code; one stale symbol, one garbled count sentence. |

## Runs (all on scratch branches `embedwalk/review-8948-r1-*`, now deleted)

| Run | What | Result |
|---|---|---|
| 48749592579 | new rows, ε 1e-6, slow | 8/8 green |
| 48749620054 | new rows, ε 1e-12, slow | 8/8 green |
| 48749652435 | census without `slow` | "no tests to run" (the row is in the slow set; my dispatch error) |
| 48751023506 | census, slow | green |
| 48751723625 | my review rows | compile error (missing trait imports; mine) |
| 48752614108 | 8 review rows + `radial_rows`, default ε | 12/12 green |
| 48754663419 | same, ε 1e-12 | 12/12 green |
| 48754436626 | mutant: `least_off` max for min | 3 of my rows red, all PR rows green |
| 48754565306 | mutant: part's first piece only | 16/16 green |

My review rows are about 1,900 cell pairs in random general frames: point sets and parts inside and outside a cylinder, sphere and torus tube; nested and neighbouring sphere, cylinder and torus pairs with closed-form gaps from half an escalation width up; sampled general-position pairs; and spindle sheets. Each asserts the arm never parts against the sampled separation less 0.9 of the escalation width, and each closed-form family parted at least one pair. The rows are in `/home/evan/.local/share/cad-work/review-8948-r1/api/fuzz.rs`.

## Not verified
- The slow-set failure lists against main, and the main-red baselines.
- The PR's own two mutants.
- Cost (claim 7).
- The `from-f64` and nextest gates themselves.
- My review rows at ε 1e-6.
- Any `sweep`-level counterexample search through real plane parts with their ε concessions; my part hulls were synthetic one-piece quads.
- Non-orthonormal or wide-interval frames (placed bodies read through a motion).
- A local `cargo check`.

## Cleanup
- All six scratch branches are deleted (confirmed none remain).
- **The clone is not removed.** `local-scripts/clean-lanes.sh /home/evan/.local/share/cad-work/review-8948-r1/cad` refused it: the crash left it a partial clone with no `HEAD` (852 MB, no commits or work of mine). I did not force-delete it; it needs a manual `rm -rf` or your say-so.
- The `api/` directory beside it holds only API-fetched files and my review rows.
- Scratch commits were made through the git data API, fast-forward only, with no trailer.
