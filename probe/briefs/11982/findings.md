# PR 11982, review at 6ba8b882678: decisions of the orchestrator

NOT-MERGEABLE-AS-IS, 1 MAJOR, 4 MINOR, 3 NOTE. The report is below, whole (the implementer's branch has it at b3d4635a052).

| Finding | Decision |
|---|---|
| MAJOR 1, the clearance of a slight taper reads rounding as distance | TAKEN. `ConeRun` (each end against the wall at its own height) in place of the squared form divided back. It stands if no drawn solid comes out wrong at `f64`, on the reviewer's shafts as they stand and turned, both orders, ∪ ∩ −, three ε; and if no case that it still drops certifies over a box. The 8,966 drawn cases that drop all escalate or refuse at `Interval`: that is what `crates/geom-core/README.md` asks of an ill-posed formula. If a turned solid comes out wrong, narrow cones keep main's reading and the PR helps the rest |
| MAJOR 1, the body's claim that neither margin takes off a rounding | The sentence goes. The body states the limit (slope, extent, ε at which a crossing is dropped at `f64`), and `work/oneround/a-line-against-a-cone-forms-its-quadratic-from-the-apex.md` carries it with its numbers |
| MINOR 1, the rows cannot see it | TAKEN: a row for each decade of slope, red on 6ba8b882678 where it dropped, and a `sweep` row of solids. One of them is quick enough for the fast set (NOTE 3) |
| MINOR 2, a `topo` row that tests nothing it names | TAKEN: re-posed so that the ball at half its radius turns it red, or retired if the new rule leaves it no subject |
| MINOR 3, two mutants survive | TAKEN: a row for `cone_factor` without `\|h\| sin α`, if the factor outlives `ConeRun`; a row for the one answer given although a rung left something open |
| MINOR 4, one box of 2,121 that main closes is open here | Look for the reason, for an hour at most. If what stays open is a question that no answer rests on, it is let go, and the box closes. If it is a true cost, the body says so (one lost, 2,414 gained) and it is a P2 row in `work/boxwidth` with the box. It does not hold the PR |
| NOTE 1 | The filed row's table starts at 30 ε |
| NOTE 2, `EdgeInFace` at seed 240 | A line in that row or one of its own with the seed, P3, `work/oneround` |
| Style: the squared form | Goes with MAJOR 1 |
| Style: the `Moot` arm rests on a comment that names its callers | TAKEN: a type or a parameter that a third caller has to give (who aims the ray again, who walks) |
| Style: `Moot` covers two claims | TAKEN: two words, or a doc that says why one is right |
| Style: one line read three times, a dummy factor in `one_way`, the wildcard over `line_method` | TAKEN, all three |
| Style: the stale sentence in `r2_generator_parallel_schedule_member`; the audit's row for the lead | TAKEN, both |
| Style: doc length | Shorter where the code now says it; the rounding is named where it decides |

After the fixes: my read, then a DELTA by the same reviewer: the solids of MAJOR 1 and his needle draw again on the new head, the turned shafts, his 8,000 boxes main against head.

---

# Review of PR 11982 at 6ba8b882678

**Verdict: NOT-MERGEABLE-AS-IS.** There is one MAJOR: on a cone of slight taper the new clearance reads rounding as distance. Bodies that overlap by 16 ε and more are then silently taken as apart, where main refuses. Away from that, the rule held in everything I drew: 1,980 op runs on solids lost no body of main's.

## MAJOR 1. The clearance misses crossings of a slightly tapered cone, and wrong bodies follow
DEMONSTRATED, sure. `line_quadric.rs` `cone_stand_off`, through `pose.rs` `off_the_cone`.

**Cause.** `cone_stand_off` reads `G = (w·â)² − |w|²cos²α`, formed from the apex, over `cone_factor`. `G` rounds at about `u·h²`, and the factor is about `2ρ`, so the margin is off by about `u·ρ/slope²`. Commit 29523b8ff41 removed the charge that held it. Main's `Miss` comes from the depth rung, which is still charged.

Worked example: slope 2.4125e-5, radius 2.848, a level chord sunk 16.5 ε at its middle, ε 1e-9. `G` over the factor there is +1.6e-8 (inside) in exact arithmetic and −3.3e-7 (outside) in `f64`.

**Solids, public API.** A shaft of height 1 and a 0.2 × 0.2 × 0.6 bar laid level across it, its corner edge sunk 16 to 10,000 ε. 30 poses per slope decade, both orders:

| ε | Slope | Wrong `intersect` runs, head | Main |
|---|---|---|---|
| 1e-9 | 1e-5 to 3e-5 | 4 of 60 | all refuse |
| 1e-9 | 1e-6 to 3e-6 | 16 of 60 | all refuse |
| 1.37e-12 | 1e-4 to 3e-4 | 4 of 42 | all refuse |
| 1.37e-12 | 1e-5 to 3e-5 | 2 of 2 | all refuse |
| 1.37e-12 | 1e-6 to 3e-6 | 4 of 26 | all refuse |

- `intersect` gives `Empty`, and `union` gives two solids with their volumes added.
- None was wrong at slope 1e-4 and up at ε 1e-9, nor at 1e-3 and up at the least ε.
- An upright edge that crosses the same wall gave no wrong body. Some runs turn main's `CurvedPierceUnsupported` into `ClassificationInvariant`, a kernel fault's name (6 of 44 at slope 1e-6).

**Door, `f64`.** Runs with one exact crossing, 11 to 10,000 ε deep, about 32,000 a cell. "Dropped" is a `Miss`, or a `One` whose root is off the run:

| Slope | ε 1e-9 | ε 1.37e-12 |
|---|---|---|
| 1e-1, 1e-2 | 0 | 0 |
| 1e-3 | 0 | 143 |
| 1e-4 | 1 | 4,972 |
| 1e-5 | 1,804 | 10,871 |
| 1e-6 | 8,859 | 11,541 |

Main drops none. It refuses nearly all of them below slope 1e-2.

**On a cure.** `[simple.conditioned]` forbids a charge, but it also asks that a reading be well conditioned where it is decided, and this one is not. I tried the residual `|h| sin α − ρ cos α` at the run's ends. It returned the ε 1e-9 chords to refusals, but **it is no fix**: it misses large crossings in other poses, because it mixes the residual with `G`'s dip.

**Two corrections to my earlier messages:**
- I said that this variant drops no crossing. That holds of the needle draw alone.
- I cited `validate_pseudomanifold` rejecting the union as a sign of error. It rejected every body of several solids that I flagged, right ones too, so it shows nothing. The lone `Empty` and the two solids are the evidence.

## MINOR
1. **The rows cannot see MAJOR 1.** DEMONSTRATED, sure. The exact-arithmetic row draws slopes from 1e-2, and `a_slope_of_rounding…` from 1e-1. The needle row goes down to 1e-6, but only at ε 1e-6 and only for a ruling that misses. The body's "neither margin adds or takes off a rounding", justified by the factor being a conditioning term, is the claim that fails.
2. **A `topo` row went vacuous (Q4).** DEMONSTRATED at the door, sure. `partial_rows.rs` `a_trimmable_cones_generator_rung_is_levered_over_its_balls_run` says it is red with the ball at half its radius. I read that line over both runs: each answers `One` at −1.41421, ahead of the lead. The row now tests nothing it names.
3. **Two mutants survive all 678 `curve_face` rows.** DEMONSTRATED, sure. See claim 8.
4. **One box that main closes is open here.** DEMONSTRATED, sure; 1 of 2,121. Tangent pose, tilt ±1e-8, `Sym<Interval>`: left open on `ConeAcross`, box and nominal both `[joinedStop, touch]`. The body says none is lost.

## NOTE
1. `JoinDesync` also comes at 30 ε off the ruling (3 of 6 such documents). The filed row's table starts at 1e-7. Main refused these too.
2. `EdgeInFace` came once, a countersunk disc less a tube (seed 240). Main refused it. I did not chase it.
3. All seven changed or new `sweep` rows listed in `nextest.toml` are on its slow list, so the fast set holds no solid-level row of this change. Likely.

## The claims
1. **Factor and one root: holds in real arithmetic.** The factor is convex along the line, so its greatest is at an end. In `f64` the clearance fails, as above.
2. **Root on the locus: held.** About 74,000 `One` answers in one draw of 300,000, slopes 1e-3 to 1e3, runs 1e-6 to 1e3 m, three ε. No root on the run stood more than 1 ε off, and no `One` dropped a crossing past 1 ε.
3. **Nappe: held.** Both `topo` readers send `One` down `Two`'s path (by reading). Runs 0 to 10,000 ε off the apex gave no wrong answer.
4. **One record: held.** 30,000 boxes over parallel, on-generator, near-apex, tangent and free poses, ±1e-10 to ±1e-2, `Interval` and `Sym<Interval>`: 17,007 closed, none parted from a member in answer or verdicts. 2,065 stayed open though every sampled member read alike, about 1,500 of them on `Clearance`. On one seed of 8,000, main closes 2,121 and head 4,534.
5. **`Moot`: no third caller found, by reading.** Outside tests, `cone_door` is reached only through `cast_ray` (from the walk) and `aimed_ray`, each inside an attempt.
6. **Solids: 330 documents, 1,980 op runs, main against head.**
   - Main's 834 answers (bodies and empties) are all kept, with equal volumes.
   - 724 refusals became answers.
   - My grid flagged two new documents. Both are coaxial, and an integral in one variable gives the kernel's volumes (3.388731, 7.096858).
   - Cutting each result again added up, but for one ring 30 ε thick that refuses.
   - Not reached: V-grooves in flat plates, and solids over a box.
7. **Changed pins: read, not run.** Their oracles are independent of the kernel. The hyperbola refusal (`GermSectionOpenConic`) also appeared in my hunt, 84 runs.
8. **Mutants, `curve_face` rows only.** I ran no `topo` or `sweep` rows under them.
   - Red: the stand-off's dip halved (13 rows).
   - Survive: `cone_factor` without `|h| sin α`; the one answer said although the rungs left something open.
   - Survive, but no gap shown: `Apart` not counted as `Shown` in `line_cone_read` (it also moved none of 8,000 boxes); a ray's `Moot` read as `Unsaid` (only `topo`'s rays would show it).
   - Equivalent: the one-way slope's sign dropped, since `− |A|ℓ` already excludes it.

`a_box_of_spans_that_start_on_the_plane_answers_as_every_member` goes red about once in 80 runs, on main at the same seed too. It is already filed.

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q7. The first two matter most.

- **Q7/Q1, `cone_stand_off`** (sure). The clearance goes through the squared form and divides it back to a length, where `ρ cos α − |h| sin α` is that length. This is MAJOR 1's root.
- **Q2, the `Moot` arm in `line_cone_roots`** (sure). Its soundness rests on a comment in `geom-brep` naming two `topo` functions. Nothing enforces it, and a third caller would not know.
- **Q7, `Answers`** (likely). Its doc keeps explaining each word twice, "of a clearance". `Moot` now covers both "no member can be shown it" and "the reader does not care", which are different claims.
- **Q1, one line read many times** (likely). A crossing edge builds `line_cone_quadratic` in the stand-off, in the rungs and in the root, and `one_way` runs twice. The body's cost table shows about double for two crossings.
- **Q7, `one_way(&centred, run, T::one())`** in `cone_root_read` (sure). A dummy factor is passed to get `least`, and `clear` is then meaningless.
- **Q7, `line_method`** (likely). `_ => cone_roots_read` is a wildcard over a three-way enum, so a new form would silently read two roots.
- **Q4, `bool2_r2_probes.rs` `r2_generator_parallel_schedule_member`** (sure). It still says "the arm abandons that ray and the schedule retries". Its sibling in `bool2_r1_probes.rs` was updated.
- **Q5, `predicate-dimension-audit.md`** (sure, older than this PR). The lead's row says "levered by the run's length"; the code uses the reach from the foot.
- **Doc length** (unsure). `one_way`, `cone_stand_off` and `cone_root_read` carry proofs longer than their bodies. None mentions rounding, which is what fails.

## Ran, and only read
- **Ran:** `geom-brep`'s `curve_face` rows at head and under mutants; my door, needle and box probes; the solid hunts on both trees. Main is the merge base ee765e78084.
- **Only read:** the PR's `topo`, `sweep` and `editor-core` rows, and the hosted runs.
- **Kept, not pushed:** commit 001802fbaf1 in `/home/user/rv-11982`. It holds `crates/geom-brep/src/curve_face/rv_rows.rs`, the mutants behind `RVMUT`, and `probe/rv-11982/` (`needle` with `CHORD=1` reproduces MAJOR 1). Main's tree is `/home/user/rv-11982-main`; targets are in `/home/user/rv-11982-target`.
