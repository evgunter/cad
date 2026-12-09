# Review of PR 8550 (topo: the coincidence token is minted only by a class reading of the cells it moves)

Head reviewed: d6d99c79e6194a5d579ee24034b964b2dd0f625d. Probes and mutants are pushed to `topo/review-8550-63d0e574` (commit faf17047da; review artefacts, not for merge). `/home/user/topo-rv8550-R1-target` is deleted.

## Verdict: APPROVE-WITH-FIXES

The design is implemented as PR 8544 words it, all four minters go through one `mint`, the curved bound is sound, and the 38 closure rows behave as claimed. Three things need fixing or pinning before merge: the plane arm mints past ε under a curved edge (M1), neither reading and none of three rules is pinned by any row (M2), and the "held, so an uncertified boundary is a kernel defect" claim is stated flatly although the PR's own filed row falsifies it (M3).

Line numbers for `one_record.rs` are the PR head's (`git show d6d99c79e6:crates/topo/src/one_record.rs`).

## MAJOR

**M1. The plane arm reads a planar face with a curved edge only at the vertex and seven edge samples, and mints past ε. (sure; executed)**
- Site: `crates/topo/src/one_record.rs:435-445`. The edge loop reads `CERT_SAMPLES - 2` interior points; an uncertified edge is skipped outright (`continue`, line 437).
- The doc at line 345 and README `[topo.one-record.verdict]` (`crates/topo/README.md:2094-2096`) only claim corners bound "a face with straight edges". Nothing refuses or bounds the other case, and no row is filed for it.
- Executed at the mint: `one_record::rows::r1_a_disc_tilted_between_its_circles_samples_mints_past_eps` on my branch. A disc of radius 1 in a brick top is read against a record tilted 1.05ε at the rim.
  - Tilt axis through a sample: refuses `InBand`, naming the edge.
  - Same tilt turned 22.5°: `mint` returns a token, with the rim 1.05ε off the kept record.
- Reachable at a real door: with a trace on, `neighbours_across_a_closed_edge::a_disc_declared_on_its_hosts_plane_merges_across_the_circle` mints through exactly this branch.
- Size: a full circle undershoots by cos 22.5° (true up to 1.082 × read). A spline edge or an uncertified edge has no bound at all.
- At a two-face merge the pair door's own sound bound has already read the link, so the gap bites on classes of three or more, or wherever a pair door is not the gate. That is the case this PR exists for.
- This makes README `[topo.one-record.act]`'s sentence "The reading held every moved cell within ε" (`README.md:2139`) false for such faces.
- A sound instrument is already in the file: the curved arm's cover ball, or the edge covers step-import's plane reading uses.

**M2. Neither reading, nor three of the rules, is pinned by any row. (sure; executed)**
Runtime mutants (`R1_MUTANT`) were run over every row the PR adds (47 integration and 71 lib tests, plus the slow-set fold row) and over the 38 closure rows.

| Mutant | Effect | Result |
|---|---|---|
| `keepfirst` | pre-PR behaviour | 6 red (five `a_glued_class_is_read_whole` rows incl. the fold, plus `a_forged_record`); the rows do see the defect |
| `nocell` | cell reading removed | all green |
| `nodesc` | description reading removed | all green |
| `nocell,nodesc` | both removed | 6 red |
| `noworn` | worn-outside record that fails is passed over | all green |
| `agree` | facing ignored | all green |
| `nosamp` | edge samples dropped | all green |
| `novert` | vertices dropped | only `a_bump_in_band_refuses_typed_naming_its_crest` red, on the named cell's identity |
| `bound0` | curved bound reads 0 | all green, including the 38 closure rows |
| `boundnone` | curved bound unread | 38/38 closure rows red (`Unread` Cylinder/Sphere/Torus); topo green |

So the curved arm is pinned for availability only; its refusing side is pinned nowhere, which is the PR's own stated work order.

Rows that should pin it — two are written, pass at head, and go red under the right mutant:
- `one_record::rows::r1_a_cylinder_sheet_is_read_over_its_region_against_a_shifted_record`: 0.5ε holds, 3ε is `InBand` naming the face, 30ε is `Definite`. Red under `bound0` and `boundnone`.
- `one_record::rows::r1_a_record_worn_outside_that_does_not_hold_refuses_the_class`: red under `noworn`.
- Still owed: a door-level curved lever scene. I suggest three stacked coaxial rods, C continuing a tilted B, expecting `BooleanError::ClassUnheld { Definite, cell: Face }`.
- Still owed: a row where only one reading is non-Zero, one each way. A vertex stored about ε off its own plane, opposite to the tilt, separates them.
- Still owed: a facing row.

**M3. The fix can still answer in the kernel-defect wording it was written to retire, and four texts deny that. (sure; executed)**
- `half_dome(5, 0.1)` through `merge_coplanar_faces` refuses `OneRecordUncertified`: "…enclosure [9.999999999999992e-10, 1.0000000000000009e-9] cannot be classified… this is a kernel defect; report it". The class reading held at the band edge and the write gate then escalated.
- The implementer filed this as P3: `work/topo/a-cell-the-class-reading-holds-at-the-band-edge-escalates-its-certificate.md`.
- Yet README `[topo.one-record.act]` (`README.md:2139-2141`) and the docs on `Body::one_record`, `MergeCoplanarError::OneRecordUncertified` and `BooleanError::OneRecordUncertified` all state "held ⇒ certifies ⇒ kernel defect" without qualification.
- This is the "fix reproduces the defect it closes" shape: the old sibling row was exactly a kernel-defect text on valid input. With M1 the same text is reachable a second way.
- Either the mint and the gate read with one instrument, or the texts say what is true today and the row is ranked above P3.

## MINOR

**m1. A `ClassUnheld` raised in the Boolean's output merge is not typed `class_unheld`. (likely; inspected)**
- `From<MergeCoplanarError>` (`crates/topo/src/boolean/mod.rs:10175`) wraps it as `BooleanError::Merge`: kind `Merge`, text "coplanar-merge output stage refused: …", ladder `Err(Aborts)` (`mod.rs:5656`).
- So an input-to-blame refusal stands to a ladder as a kernel abort on that route.
- The same nesting occurs in `SplitFinishError::Merge` and `StepImportError::Merge`.
- `crates/sweep/src/revolve/partial.rs:319-325` maps other merge errors to `unreachable!`.
- For contrast, the glue route is typed correctly (executed): the fold scene with C of length 30 gives kind `ClassUnheld`, ladder `InBand`.

**m2. The `Unread` arm's text blames the input and offers ε. (sure; inspected)**
- `one_record.rs:276-288`: all three arms end "the input's geometry is to blame. tighten ε…", while `refusal()` ranks `Unread` as `Limit`.
- `Unread(kind)` is also what a failed cover ball produces, so "a Cylinder description has no bound over a face's region" can be printed for a kind that has one.

**m3. Claim 6's "untracked" is partly wrong. (sure; executed)**
- All three slow-set reds reproduce on a merge-base build (bf478b5cd9), so they are not this PR's:
  - `euler::tests::a_fan_mev_rebases_…`
  - `face_normal::tests::no_source_file_folds_the_bit_by_hand`
  - `boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section` at seed 0x1022c6bc9704cb1c
- The first and third already have open `work/green/` rows (fan-mev; square-wall-arm, same site, a different seed).
- The census red names `sweep/src/blend/battery.rs`, `topo/src/injective.rs` and `topo/src/offset_axial.rs`. `battery.rs` is in open row `work/green/main-red-three-source-census-rows-trail-main-at-5f7f0ff4c.md`; the other two appear untracked.

**m4. README `[topo.one-record.kept]` says "first-written", but a merge's class order is arena order. (likely; inspected)**
- `README.md:2113`; `run_token` iterates `surgery.faces()`.
- The PR deleted the sentence that said arena-first is not first-written.

**m5. `kept_of`'s doc is no longer true as written. (sure; inspected)**
- `one_record.rs:133-137` still says it "reads no value… cannot choose by rounding", but it now chooses among records a value reading filtered (`mint`, lines 534-554).
- An in-band candidate is silently passed over when a later record holds.

## NOTE

- **Claim 1 (minter exclusivity) holds as code.** `OneRecord::retiring` and `Retired::new` are private, and `run_token`/`one_record_of_run`, `OneRecordTokens::of_result`, `one_record_across` and the `cfg(test)` `merge_coplanar_faces_glued` all call `mint` (grep-confirmed). As worded it is over-broad: caller-stated doors (`Rechart::shared(..).with(..)`, `FaceSurface::Shared`, raw `kef`/`kfmrh`) still leave faces on one record with no reading. The true invariant is "no value-decided act".
- **Claim 3 (`displacement_over` soundness) holds. (executed)** 1.74M sampled points over tilted, flipped and slid axes found no counterexample. Worst true/bound: sphere 1.0000, cylinder 0.9877, cone 0.9919, torus 0.9897. Derivations were re-done by hand. The bounds are loose but equal the pair door's, so they add no refusal on a decided pair. Cover containment and the F50 margin were inspected only.
- **Claim 5.**
  - Head CI: kernel job default-ε 7858 passed.
  - Closure job at 0e56a004fe: exactly 38 FAIL (35 sweep, 3 editor-core).
  - At head locally: 38/38 pass.
  - New rows and probes pass at ε default, 1e-6 and 1e-12.
  - The 11 734-test three-ε sweep was not re-run locally; it was too slow on the shared slot.
- **Claim 8.** The four DESIGN.md clauses on the head are byte-identical to 8544's (md5), and `work.py lint` passes. The two looser bounds (cylinder and torus offset not localised) are acceptable: sound, and no extra refusals measured. README tense is fine apart from M3, m4 and m5.
- **Forged-record row.** Its refusal now reads "faces whose every link reads one carrier" although the link was forged.
- **Per-operation compounding** is not built: filed P1 `work/topo/one-operation-compounds-its-acts-class-reads.md`, disclosed. The P0 row is therefore only half closed, and the PR body should say so in those words.
- **Boolean glue** keeps the census record only; a disclosed deviation.
- **`half_dome(4, 0.1)` at 1.0ε** refuses on a third path: "the join of two edges meeting at a vertex on one curve refused (Escalated)".
- **Hosted CI on head** is red only through the three slow-set rows of m3.

## Style

Questions exercised: Q1, Q2, Q4, Q6, Q8. Q3, Q5 and Q7 raised nothing.

- **Q1 (a second "does this record hold").** Yes, in part.
  - The curved arm reuses `carrier_eq::reading` (one home), but under a second predicate name, `class_description_over_region`.
  - The plane arm is a second spelling: corner and sample offsets beside the door's `plane_pair_bound`. It is the weaker of the two (M1).
  - `glued_pair_rows.rs:290-304` pins the two instruments disagreeing: the door is in band, the class holds, and it builds.
  - `recharted_onto`'s certificate is a third reading (M3), and step-import's edge-cover plane reading a fourth.
- **Q2/Q6.** `ClassReading`'s non-carriage through the façade is argued at length at its declaration where the existing convention would do.
- **Q4 (stale text).**
  - m4 and m5 above.
  - `work/importgate/step-imports-round-one-record-join-reads-axes-not-cells.md` (12-06) criticises "one carrier levered against another, which PR 8544 rules out", yet the 12-09 curved arm (169ee76b06) is exactly that.
- **Q8.** I read `one_record.rs` whole; it is not the largest touched file. `boolean/mod.rs`, `boolean/ops.rs` and `merge_faces.rs` were read at the touched regions only.

## Lane isolation

I read no other review branch, reviewer directory or late PR comment. The only glimpse was the build-slot status and process table, which showed another lane's cargo command lines (`cargo test -p topo -p geom-brep --no-run`, `cargo test -p sweep -p editor-core --test all --no-run`).

One operational note: the disk filled machine-wide mid-run (os error 28) and killed two of my builds; I re-ran them after freeing my own incremental directories.