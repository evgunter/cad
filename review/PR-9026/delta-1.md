# Delta read of PR 9026 (`mesh-cert`), fix list 1

- **PR**: 9026. FROZEN head `2f50074686d2e843df8be2c10cb1dd7cb67910bd`; the checkout was at that sha
  (`git rev-parse HEAD`). The first review read `6ee6ff9a97` (branch `oneround/review-mesh-cert-c21a45cf`
  @ b53b283387, `review/PR-9026/report.md`, probes in `probes.rs`).
- **Fix list**: `briefs/mesh-cert-fix-1.md` on `oneround/briefs`.
- **Read first**: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md`, the first review in full, the
  fix list, the PR body. The delta: commits 5459e8c71 (merge, plus the re-read rewrite), 666880410,
  cae78db49, 6f9928e84, 5dca1144e (merge of main), 2f5007468 (state sync).

## VERDICT: MERGEABLE-AFTER

The MAJOR is fixed. The re-read now raises every face that reads over δ in one go, so a body is
read at most twice. On the first review's probe (16 grooves at n = 41) the head takes **2 readings**,
and the cost against main goes from 12.5× to **2.0×**. All other fix-list items are fixed or filed,
and the three mutants the list names are now killed. The hosted run is green. What remains:

1. **Item 7 (the orchestrator's ruling)**: the `[mesh.sizing]` sentence for the raise, in the lane's
   later push. The PR body still says the sentence "is taken to Ev separately and is not in this
   PR". That paragraph has to be re-written when the sentence lands.

Nothing else blocks the merge. The NOTEs and the Style findings below are recorded, not gating.

## Per finding and fix-list item

| # | Item | State | Where | Conf. |
|---|---|---|---|---|
| fix 1 / MAJOR 1 | every tied face is raised in one pass | **FIXED** | `crates/mesh/src/tessellate.rs` `tessellate_impl` (l. 440-465), `read_once`'s `over` (after the lane map, l. ~692). The bound "a body is read at most twice" is in the doc and the body. The timing-free row `tessellate::patch_tests::a_body_with_several_tied_faces_is_read_twice` counts readings through a `#[cfg(test)]` thread-local. Probe below: 2 readings, 81.8 ms against main's 40.1 ms. | sure |
| fix 2 / MINOR 3 | a row with more than one tied face | **FIXED** | `crates/mesh/tests/sizing_theorem_rows.rs` `a_body_with_several_tied_faces_raises_each` (the review's row, lifted). M2 is red on it and on the reading-count row (below). | sure |
| fix 3 / MINOR 4 | pin the sphere's re-posing | **FIXED** | `crates/mesh/src/cert.rs` `a_spheres_certificate_keeps_its_digits_far_from_the_origin`. I checked its corners exactly on the sphere, and its 60-digit deviation (below). M1b is red on it and on nothing else in `cert::`. | sure |
| fix 4 / MINOR 2 | `[mesh.winding]` re-worded | **FIXED** | `crates/mesh/README.md` l. 35-39: "refuses typed, under its own variant, rather than returning a triangle whose winding its corners' rounding decides". The certificate comparison is gone (grep finds no "same rule as the certificate"). | sure |
| fix 5 / MINOR 5 | dead `dist_point_triangle` / `dist_line_triangle` | **FIXED** | Deleted from `cert.rs` (with `dist_origin_*` and their rows). The one outside caller, `tests/m7_nurbs_trimmed.rs`, now holds its own oracle (l. 147). This is stated in the body. | sure |
| fix 6 / MINOR 6 | "What moved" adds the sphere lattice | **FIXED** | PR body, "The sphere lattice" bullet, with the review's figures. | sure |
| fix 7 / NOTE 7 | `[mesh.sizing]` sentence | **NOT TAKEN** (the orchestrator's ruling: no question to Ev; the lane adds the sentence in a later push). I did not judge the README. | — | — |
| fix 8a / NOTE 9 | `sizing.rs` √(1 − s²) | **FILED** | `work/oneround/site-rounding-charges-owed-a-re-posing.md`, a new bullet naming `mesh::sizing::sphere_face_widest_cos` and the review's NOTE 9. It cites the function path, not a `file:line` (`sizing.rs:568`). | sure |
| fix 8b / NOTE 8 | `axis_beside` doc overclaims | **FIXED** | `cert.rs` `axis_beside` and `cert_cylinder`/`cert_sphere` docs now say the foot is a stored point that rounds at its own distance from the world's origin. NOTE 8's other half (the `pub` certificates err by η either way for an off-surface corner) was not on the fix list and stands as documented ("assumes the corners are on …"). | sure |
| fix 9 | merge main, re-derive gate counts, state sync last | **FIXED** | 5dca1144e merges main at 907fb945c. `mesh::lens` (new on main) reads `rounding_allowance`/`coordinate_scale` from `mesh::validate`. Main's `circle_sagitta` is re-posed to `2ρ·sin²(span/4)` in the merge, and the body discloses it. The gates step is green on the hosted run. 2f5007468 (row → review) is the last commit. | sure |

## The MAJOR's probe, re-run

The first review's grooved shaft (k bands of radius 1 between bands of radius 1.5, revolved about y,
δ = 1 − cos(π/n)). I ran it as a probe appended locally (not committed) to `sizing_theorem_rows.rs`
in two detached worktrees, the frozen head and `origin/main` at c8d68ba1f. Each had its own
`CARGO_TARGET_DIR`, and I saw a `Compiling mesh` line in each. Best of 5, `--test-threads 1`, mesh
at opt-level 2, the same box, run one after the other:

| k | n | main ms | head ms | head / main | main tris | head tris | head readings |
|---|---|---|---|---|---|---|---|
| 4 | 29 | 6.6 | 13.5 | 2.0 | 892 | 908 | — |
| 8 | 29 | 14.1 | 25.7 | 1.8 | 1 932 | 1 964 | 2 |
| 8 | 41 | 19.9 | 39.4 | 2.0 | 2 736 | 2 768 | — |
| 16 | 11 | 9.4 | 18.6 | 2.0 | 1 540 | 1 604 | 2 |
| 16 | 29 | 26.8 | 58.3 | 2.2 | 4 012 | 4 076 | — |
| **16** | **41** | **40.1** | **81.8** | **2.0** | 5 680 | 5 744 | **2** |
| 16 | 31 (no tie) | 30.0 | 30.4 | 1.0 | 4 324 | 4 324 | 1 |

The reading counts come from a local unit probe beside the PR's own row, `READINGS` around
`crate::tessellate(&grooved(k), …)`: `k 16 n 41 readings 2`, `k 16 n 31 readings 1`,
`k 16 n 11 readings 2`, `k 8 n 29 readings 2`, `k 4 n 11 readings 2`. Each tied band still takes +4
triangles (one chord more on each rim). Every head mesh is within δ (worst sampled ratio ≤ 0.9736
on the tied rows). Main reads them at 1.000000 through the allowance this PR deletes.

What is left of the cost is one more whole-body pass for any tied body. That is the stated bound,
and it is attained: about 2× on the tied rows, nothing on the untied ones. The PR body states it
("A body with any tied or refusing face costs exactly one more reading").

### The second reading's refusal is typed and reachable

I made a local `#[cfg(test)] eprintln!` of the reading count and the result at the end of
`tessellate_impl`, and ran the three forced cells the body names. Counts are cumulative per thread:

```
a_face_left_slivered_refuses_typed_through_tessellate:   DRREADINGS 2 -> Some(CertificateExceeded { face: FaceKey(3v1), bound: 0.004861128339054076, requested: 0.002586047619477458 })
a_face_takes_both_cures_fold_first_on_two_counts:        DRREADINGS 3 -> 5: Some(CertificateExceeded { face: FaceKey(3v3), bound: 0.05386492354526506, requested: 0.04 })
an_over_delta_first_guess_is_corrected_and_refuses_typed: DRREADINGS 2 -> Some(CertificateExceeded { face: FaceKey(1v5), bound: 0.03736275186022077, requested: 0.01 })
```

Each refusal is the second reading of its call, typed `CertificateExceeded` with a numeric bound,
and each row asserts that variant. None of them asserts the count of 2 (NOTE 2).

### Mutants (frozen head, local, reverted)

- **M2** (raise only the fold's reported face: `over.extend(work.iter().filter(|_| false)…)`):
  **KILLED** by both rows. `a_body_with_several_tied_faces_is_read_twice`:
  `n 11: four bands mesh: CertificateExceeded { face: FaceKey(7v1), bound: 0.040507026385502715, requested: 0.04050702638550263 }`;
  `sizing_theorem_rows::a_body_with_several_tied_faces_raises_each`: the same refusal.
  `a_face_read_past_delta_in_the_last_bit_takes_one_chord_more` stays green, as it should with one face.
- **M1b** (`cert_sphere` returns `r − plane`): **KILLED** by
  `a_spheres_certificate_keeps_its_digits_far_from_the_origin` alone:
  `3.5622032430637773e-4, not 3.5622032435312685e-4`. The other 65 `cert::` rows pass.
- I checked the pin's oracle offline. All three scaled corners satisfy x² + y² + z² − 1 000 005² = 0
  exactly. The foot of the origin on the plane is inside the triangle, and the 60-digit
  `R − dist(origin, plane)` = `0.364769612137601898859…`, which is the row's literal.

## New findings from the delta

### NOTE 1: the second reading refuses a face it never raised. BY-INSPECTION. likely (as code); unsure (that any body reaches it)

`tessellate.rs:456-461`. The second reading is given `&mut HashSet::new()` as its `over` and refuses
on any `CertificateExceeded`. That includes a face that was not over δ on the first reading, or
whose over-δ never surfaced there. There are two ways this can happen:

- The fold stops at the first refusal in arena order. A face after it whose **join split** would
  read over δ (the comment's "a split where the patches join can make") is never split on the first
  reading, so it is not in `over`.
- A neighbour of a raised face reads differently with the raised edge's extra chord.

On the first review's head such a face was raised in a pass of its own. On the frozen head it
refuses. The fix list asked only that "a face that still reads over δ **after its raise** refuses",
and the `CertificateExceeded` doc reads "a face still over δ on that second reading", which covers
both cases without naming them. **This is not a class newly refusing against main**: main has no
re-read, and its walk refused (or absorbed through the allowance) every such face. I found no body
that reaches it, so it is a NOTE. If the lane wants it closed, it either says this in the doc or
unions the second reading's `over` into one more reading under the same set rule.

### NOTE 2: no row pins the count of readings on a refusing body. BY-INSPECTION. likely

The three forced cells reach the second reading's refusal (above), but none counts readings. A
mutant that reads a third time with the same set would refuse identically and survive. So would one
that reads again whenever `over` is non-empty: the set stops growing, so it terminates. Only cost
tells them apart. `a_body_with_several_tied_faces_is_read_twice` pins 2 on a body that meshes.

### NOTE 3: `StepNotPositive`'s doc still names an `acos`. BY-INSPECTION. sure

`crates/mesh/src/types.rs:183`: "(`sqrt` of a non-negative ratio, or an `acos`)". The merge
re-worded the same sentence in `sizing.rs` (`ceil_count`'s doc, l. 848) to "an `asin`" when `sagitta_step` went
to the half-angle form, and left the copy in `types.rs`, which this PR also edits. This is the
class-not-instance shape: one of two copies of a sentence fixed.

## Style (delta only)

Questions exercised: Q1, Q2, Q3, Q4, Q6, Q7, Q8. Q5 was read over the `tessellate_impl` /
`CertificateExceeded` docs only. For Q8 I read `tessellate.rs`'s production half end to end
(l. 1-1085; the file the delta's code change touched; `cert.rs`'s production half was read whole by
the first review, and the delta there is deletions and docs).

1. **Q1. One fixture, two copies.** The four-band grooved shaft is written twice: once in
   `crates/mesh/tests/sizing_theorem_rows.rs:441-456` (the lifted row, inline) and once in
   `crates/mesh/src/tessellate.rs` `patch_tests::grooved` (l. ~1609). The second goes through
   `sweep::revolve` with its own axis and profile. The two rows assert different things (triangles
   within δ; readings and wall counts) about the same body. sure.
2. **Q1. A fourth point–triangle distance.** `tests/m7_nurbs_trimmed.rs:147` now holds its own
   `dist_point_triangle`, the oracle that kept `cert`'s alive. The mesh tests already have
   `common::dist_to_surface`/`sampled_deviation`, and `cert`'s tests a searched `depth`. A
   test-side copy is cheaper than a dead `pub` production one, but it is another copy. unsure.
3. **Q7. An out-parameter that is thrown away.** `read_once(…, raised, over: &mut HashSet<FaceKey>)`:
   the second call passes `&mut HashSet::new()` and discards it. `over` is filled even when the fold
   then refuses on a different variant, and then it is ignored. Returning the over-δ set beside the
   result, or letting the second reading take no out-param, would say this in the type. likely.
4. **Q7. A test counter inside the production function.** `read_once` begins with
   `#[cfg(test)] patch_tests::READINGS.with(…)`. Production code names a test module. It is
   compiled out, so it is harmless, but a production path now depends on a test module's name. unsure.
5. **Q3. Carried from the first review, not on the fix list.** `sizing_theorem_rows.rs:510` still
   asserts `try_far_cylinder(1e6).is_err()`, so any error, a kernel defect included, passes the
   1e6 m arm. sure.
6. **Q2. Doc claims a count the code meets, one comment over.** `tessellate_impl`'s doc says "Every
   face of the first reading that reads over δ is raised together, so a body is read at most twice".
   The inline comment adds the fold's own first refusal. The bound is correct, but "every face over
   δ" is the lanes' faces plus at most one split face, not every face whose split would read over δ
   (NOTE 1). likely.
7. **Q4. The PR body's `[mesh.sizing]` paragraph** says the sentence is "taken to Ev separately".
   The orchestrator has ruled otherwise, so the body is stale until the lane's later push.
   sure (the ruling is the dispatch's).
8. **Q6.** The filed `sphere_face_widest_cos` bullet names a function path and no `file:line`
   (CLAUDE.md's issue convention asks for citations). sure, nit.

## The hosted run, step by step

CI run **49494383860** on `2f50074686`: **success**. Closure run **49494383774**: **success**
(`closure tests (outside the gate)` green; `closure red reported on the PR` skipped, as it should be
on green).

| job | result | steps |
|---|---|---|
| change filter | success | all steps green |
| test (app) | success | 6 opt-0 build, 8 the tests this diff adds or edits (0.25 s bar), 10 build, 13 default ε (817 run, 817 passed, 125 skipped), 15 ε 1e-6 and 1e-12 (259/259 each), 17 doc-tests, 18 slow-set names: all green. 19 "failing tests" skipped (nothing failed). The log shows `a_spheres_certificate_keeps_its_digits_far_from_the_origin`, `a_body_with_several_tied_faces_is_read_twice`, `a_body_with_several_tied_faces_raises_each` and `a_face_read_past_delta_in_the_last_bit_takes_one_chord_more` passing at all three ε. |
| slow set (the tests this diff adds or edits) | success | 11: 31 run, 31 passed (1 slow), incl. `the_n_gon_far_from_the_origin_meshes_at_n_or_one_more_chords` (1.34 s) |
| lint (fmt, clippy, gates) | success | tracker lint, self-tests, ruff, actionlint, **gates**, rustfmt, clippy --all-features, rustdoc: all green |
| viewer app feature | success | all green |
| python suite | success | clippy, wheel, suite: green |
| mesh budget meter + certificate falsifier | success | `mesh --features budget` green |
| interval, demos ×2, corrupt input, step export, sym instrument, tools | skipped by the change filter | A grep of `demos/`, `tools/`, `benches/`, `interval-transcendentals/` finds no use of `RoundingUnresolved`, `cert::ROUNDING_ULPS` or the deleted distance helpers. |
| gate ok | success | |

**No red.** Main's clevis audit red, which the first review attributed, does not appear (fixed on
main by 42fc0310e3f, merged in).

## What I executed, and what I only read

Executed (own `CARGO_TARGET_DIR`s `…/scratchpad/th` for the head, `…/scratchpad/tm` for main, in
detached worktrees; a `Compiling mesh` line was confirmed before each run):

- The grooved timing probe: 7 rows, best of 5, on the head and on `origin/main` c8d68ba1f.
- The reading-count unit probe: 5 rows, head.
- The reading counts of the three forced refusal cells, through a local `eprintln!`.
- Mutant M2 against `a_body_with_several_tied_faces_is_read_twice`, `a_body_with_several_tied_faces_raises_each`
  and `a_face_read_past_delta_in_the_last_bit_takes_one_chord_more`.
- Mutant M1b against every `cert::` unit row (66).
- An exact check of the sphere pin's corners and its 60-digit deviation (Python `decimal`).
- The hosted runs 49494383860 and 49494383774, read job by job and step by step. The `test (app)`
  and `slow set` logs were grepped for the new rows and the summaries.

I did not re-run the full mesh suite locally; the hosted run covers it at three ε.

Read only: the delta's diffs (`tessellate.rs`, `cert.rs`, `types.rs`, `README.md`,
`sizing_theorem_rows.rs`, `m7_nurbs_trimmed.rs`, the census row), `tessellate.rs`'s production half,
`sizing.rs`'s `circle_sagitta`/`sphere_face_widest_cos`, and the PR body.
