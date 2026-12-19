# Review of PR 9607 — U15, the march keeps a state within ε and lands with its doors re-posing

Frozen head reviewed: `fcb77e866f1103afe5a32a52c3a6ebc305db54a7` (`oneround/march-state`).
Merge base used for base-vs-head runs: `0f447bee6ec68da2fe53e9d155152035ec8d3e65`.

## VERDICT: APPROVE-WITH-FIXES

The frozen head cannot land as it stands, for two reds of its own: the
hosted `gate ok` is red on a rustdoc step this PR broke (MAJOR 1, four doc
links), and a row this PR rewrote is red at ε 1e-12, in the slow set the
nightly runs at every ε and the per-PR gate does not (MAJOR 3, one row).
Past those I found no soundness break and no class that newly refuses; what
I did find is that the unit's central numbers (the keep at ε, the arm
boundary at Kε, the slab bisection's reading, the anchor's inclusion of the
partner) are held by the code and by no row (MAJOR 2). All three are small
fixes; none needs the design reopened.

Isolation: I read no other review of this PR, no review branch, and no PR
comment summarising one. `review/` on the frozen head holds older reviews of
other PRs; I listed that directory's names once and opened none.

Everything marked *executed* below ran in release (`--cargo-profile release`,
which keeps debug asserts) in target dirs outside the worktree, one target
dir per worktree. One method error of mine is recorded under "What was
executed" so nobody trusts the runs it spoiled.

---

## MAJOR

### MAJOR 1 — the hosted gate is red on this PR's own doc links. DEMONSTRATED. (sure)

`crates/geom-brep/src/pair_section/spline_implicit/cells.rs:365` and `:370`
(``[`Self::first`]``, now `#[cfg(test)]`),
`crates/geom-brep/src/ssi/certify.rs:2788`
(``[`super::residual::ImplicitForm::residual`]``, deleted by this PR),
`crates/geom-brep/src/ssi/implicit_chart.rs:342`
(``[`SectionSystem::grid`]``, not in scope there).
The workspace rustdoc pass rejects all four and `geom-brep` does not
document, so `lint` fails and `gate ok` fails. The PR body's "Local runs"
lists gates, clippy and fmt as green and never ran this step.

Hosted run 50485881405 on `fcb77e866`, job `lint` (155778106675), step 17
"rustdoc (the doc gate's workspace pass)":

```
error: unresolved link to `Self::first`
error: unresolved link to `Self::first`
error: unresolved link to `super::residual::ImplicitForm::residual`
error: unresolved link to `SectionSystem::grid`
error: could not document `geom-brep`
##[error]doc-gate: rustdoc rejected the workspace pass (viewer at default features)
```

Read with `gh api repos/evgunter/cad/actions/jobs/155778106675/logs`.

### MAJOR 2 — four mutants on soundness paths survive every row of geom-brep. DEMONSTRATED. (sure for the survival; likely for the severity)

`crates/geom-brep/src/ssi/march.rs:337` (`MarchTol::keep`), `:354`
(`MarchTol::unsettled`), `:2162` (`push_boundary`),
`crates/geom-brep/src/ssi/pose.rs:110` (`Anchor::of_net`).
The PR's own mutants sit a decade away from the numbers they guard
(`settle-keeps-in-band` keeps all the way to Kε, `settle-certain-in-band`
reads every miss past ε as sign-certain), and
`a_state_not_kept_stands_on_its_residuals_arm` probes only 3ε and 20ε, so the
boundaries themselves are free to move. Planted as runtime switches
(`review/PR-9607/probes.patch`), each of these passes the whole geom-brep
fast set at ε 1e-9, 1e-12 and 1e-6 (3,142 rows each) and six of the PR's new
slow rows; the first three also pass the whole geom-brep slow set at the
default ε (552 rows), which I did not spend on the fourth (table under C7):

| Mutant | What it changes | Claim it un-pins |
|---|---|---|
| `keep-2eps` | a state is kept when its residual ≤ 2ε | C2: "kept when its f64 residual is within ε" |
| `certain-past-5eps` | a miss reads sign-certain from 5ε | C3: "undecided up to Kε, sign-certain past it" |
| `slab-any-outside` | the slab bisection reads any failed settle as "outside" | C3: "only a sign-certain miss is read as a fact" |
| `anchor-no-partner` | the anchor is chosen over the wall only; the partner's origin is subtracted unchecked | C4: "every subtraction exact" |

The code as written is right on all four by my reading; the finding is that
nothing would go red if it stopped being. `slab-any-outside` is the one that
would turn a refusal into a silently shortened branch. `anchor-no-partner`
survives because `Anchor::about` (`pose.rs:285`) subtracts with no exactness
check: the assert in `Anchor::of` covers only the points handed to it, so a
door that forgets a piece re-poses it rounded and certifies a pair that is
not the stored one, by up to half an ulp of the offset (5.7e-14 m at 900 m).

Rows that would kill them, for the fix pass to lift:

```rust
// in ssi::march::tests, beside a_state_not_kept_stands_on_its_residuals_arm
#[test]
fn the_keep_and_the_arm_stand_on_eps_and_k_eps_themselves() {
    let band = Band::new(1.0e-9, 1.0e-8).unwrap();
    let (e, k) = (band.zero(), band.escalate());
    let tol = MarchTol::of(band);
    let stalled = |r: f64| {
        let sys = Scripted::new(&[r, 2.0 * r, 3.0 * r]);
        newton_refine(&sys, sys.start(), tol)
    };
    // kills keep-2eps (and a keep at any multiple of eps above 1)
    assert!(stalled(1.5 * e).is_err(), "1.5 eps is not kept");
    assert!(stalled(0.9 * e).is_ok(), "0.9 eps is kept");
    // kills certain-past-5eps: just inside K eps is undecided, just past is certain
    assert!(!stalled(0.9 * k).unwrap_err().certain(), "0.9 K eps is undecided");
    assert!(stalled(1.1 * k).unwrap_err().certain(), "1.1 K eps is sign-certain");
}
```

For `slab-any-outside`: a `push_boundary` row over a `Scripted`-style system
whose settle at the first bisection point stalls at 3ε must return
`Err(StepRefinementFailed)` and push no state. For `anchor-no-partner`: the
battery fixture `plane far-origin x strip` (`probes.patch`,
`rv_far_pose_battery`) has a plane whose origin is 700 m from the wall; a row
asserting `exact(origin[axis], o[axis])` for the partner's origin on every
axis the anchor moved would kill it, and so would the same two-sum assert
inside `Anchor::about`.

### MAJOR 3 — a row this PR rewrote is red at ε 1e-12. DEMONSTRATED. (sure)

`crates/geom-brep/tests/m5_pr7_ssi.rs:3141`
(`a_wall_too_large_for_its_coordinates_refuses_at_its_accounting`).
The row sizes its wall as `ε·1e15` m and expects `CellBudget` at whatever ε
the run has. At ε 1e-12 that wall is 1e3 m, inside the session box, and
head certifies it, so the row panics. The base's row of the same fixture
(`…_refuses_by_its_scale`) is green at 1e-12; the row is green on head at
1e-9 and 1e-6. The answer is the better behaviour (refusal → answer); the
row's "far larger than the session box … at every ε" is what is wrong. The
PR put this row in the slow set, the per-PR gate runs the slow set at the
default ε only, and `nightly.yml` (`:870`–`:878`) runs it at every ε, so
this is a red on main the night after the merge. The body's "their failures
match base" was measured on the fast set.

```
$ CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p geom-brep --cargo-profile release \
    --profile ci --ignore-default-filter --no-fail-fast \
    -E 'test(/a_wall_too_large_for_its_coordinates/)'
head:  FAIL [   4.200s] geom-brep::all m5_pr7_ssi::a_wall_too_large_for_its_coordinates_refuses_at_its_accounting
       wide 1e3: expected the cell budget's refusal, got Ok(SsiOutcome { branches: [SsiBranch { carrier: Nurbs(..
base:  PASS [   0.013s] geom-brep::all m5_pr7_ssi::a_wall_too_large_for_its_coordinates_refuses_by_its_scale
```

Head here is the frozen head with my switches inert (`REVIEW_MUTANT=none`);
the row and the code it calls are untouched by my patch. Repeated twice.

---

## MINOR

1. **`ssi/march.rs:1949` (`settle`), the two-round stall also ends a Newton that has not begun to converge, and reads it sign-certain.** (likely)
   EXECUTED (`rv_stall_against_eight_corrections` in `probes.patch`). Against
   the base's eight plain corrections exiting at 0.01ε, on lattices of
   starts: plane × wavy wall 1,294 of 40,000 starts settle on base and
   refuse on head, sphere × wavy 1,599, torus × wavy 575, cylinder × wavy
   207, wavy × wavy (ℝ⁴) 412 of 4,000, cylinder × sphere (ℝ³) 198 of 4,000,
   torus × torus 40 of 4,000; every one a `Stall` read sign-certain. All of
   them start more than 2 cm off the locus on a metre-sized pair (none at or
   under 2 cm in 40,000), so a seed from the subdivision or a marched
   predictor does not meet it, and the PR's meter agrees (no suite row moved
   this way). It still is a way the settle refuses where it used to answer,
   which the body's four classes do not list, and the reading is "certainly
   off the locus" for a state Newton would have brought on.

2. **PR body, class 1 is wider than it says.** (likely)
   EXECUTED (`rv_far_pose_battery`, base and head). The body places the
   "instant refusal turned slow" class at a 10⁴ m sphere, "not naturally
   written". At ε 1.37e-12 (PR 9580's least) a sphere of radius 800 m and a
   cylinder of radius 600 m against a 1 m strip, both inside the box, refuse
   `TubeNotOneArc` after 2.0 s in release at every pose on head; base
   refused them at once (`SettlingUnresolvable` at the far poses,
   `EndNotOnLocus` for the cylinder at home; the sphere at home was already
   the 2 s refusal). Refusal to refusal, so no claim breaks, but the class
   reaches ordinary large radii, and deviation 7 (a partner whose origin is
   far from the wall falls back to zero) is why re-posing does not help them.

3. **The meter behind C1 cannot see what the gate also does not run.** (sure)
   `analysis/oneround/march-state/run-tallies.sh` tallies `--profile ci`,
   the fast set, of five crates at three ε. It is blind to the slow set
   (where every far-pose row lives), to demos and the Python suite, and to
   ε 1.37e-12. The hosted slow job ran 281 rows at the default ε only. I ran
   the whole geom-brep slow set on head at 1e-9, 1e-12 and 1e-6 (see C9) to
   cover part of that.

4. **Five disclosed deviations are narrowings with no scheduled follow-up.** (sure that none is filed in this diff; likely that they owe one)
   Deviation 5 (the ℝ³ quadric lane is not re-posed), 6 (stage 1 of the
   plane pose classification reads world coordinates), 7 (a far partner
   origin falls an axis back to zero), 8 (the re-posed path bypasses topo's
   shared chart and its `WrongLane` check) and 9 (the seven rows' ε sit
   below PR 9580's floor, "takes its constant when it lands"). The diff
   touches nothing under `work/`, and I found no issue file for any of them.

5. **`CARRIER_OFF_GRID` and `LoopTubeRefusal::OffAnchor` have no end-to-end row, and the anchor's snap has four different endings.** (likely)
   `ssi/ends.rs:221`, `pair_section.rs:3807`,
   `pair_section/spline_implicit/cells.rs:282`. Read only: both need a
   coordinate farther from the anchor than half the offset, which no in-box
   pair reaches once the anchor is chosen over the pieces; my 144 battery
   rows met neither. The same condition ("outside the anchor's reach") ends
   as `UnsupportedCertificate` for a carrier, as a `KERNEL_DEFECT` ending for
   a cell, as `Pinched{NODE_BOX}` for a node frame and as a silent `None` for
   a witness.

6. **The seven-row assertions do not pin the write-back.** (sure)
   `crates/geom-brep/tests/m5_pr7_ssi.rs:6366` asserts the carrier's middle
   within 1 m of `d`; `:6430` within 1e-9 m at ε 2e-13 (5,000 ε). The topo
   and spline-pair rows are tight (≤ 2ε). Exactness of the write-back is
   held by the unit rows alone: my `writeback-lenient` mutant is killed only
   by `pose::tests::a_write_back_that_rounds_panics`, and `box-nearest` only
   by `pose::tests::a_snapped_box_holds_its_box_and_writes_back_exactly`.

## NOTE

1. **`ssi/pose.rs:77` (`Anchor::of`) on an empty point set.** (unsure) The fold starts at `(+inf, -inf)`; `lo > 0.0 && hi <= 1.5 * lo` then holds and `near = +inf`, saved only by the `is_finite` guard over zero coordinates, which is vacuously true. Read only; I found no caller that can hand it nothing.
2. **`ssi/pose.rs:285` (`about`) on points the anchor was not chosen over.** (likely benign) `anchor.about(domain.center)` and the re-posed seeds round. The centre feeds only the pass key on the chart lanes and a seed is settled before use. Read only.
3. **The tangent fixture answers differently by door at a far pose.** (sure, off-target) Plane touching the strip's fold, moved to four far poses: `plane_nurbs_ssi` answers "no branches", the world `ImplicitSection` refuses `ExhaustivenessInconclusive`, and `pair_section` classes it `Escalated` where base classed `Unaccounted`. At home, any stored gap ≥ 1e-15 m already answers "no branches" (`rv_touch_gap`), and my moved fixture stores a gap of a rounding, so each door is consistent with its twin at home. Executed.
4. **`MarchShortOfFit`'s `off_domain` clause is unpinned.** (sure) My `short-ignores-offdomain` mutant (`ssi.rs:1770`) survives. It moves a rendering between arms, not an answer.
5. **`keep-strict` (`<` for `≤`) survives**, as an equal-at-the-boundary mutant will. (sure) Recorded for completeness.
6. **A sign-certain stall read as "outside" by the slab bisection is the ratified reading** (unit row, "The refusal"), and MINOR 1 is the measured size of what it can misread. (likely) Between two states one step apart the starts sit within a chord's sagitta of the locus, far under the 2 cm where stalls began.
7. **The deleted `SSI_SETTLE_MAX` doc recorded that states let through at 0.9ε escalated limb 2**; head keeps up to ε. (unsure) The base pins at 2.2e6 m and 520 m now certify (executed, rows pass), so I could not make this bite.
8. **`SeedRefinementFailed` ends as `End::lever(SEED_RECOURSE)` whatever arm its `unsettled` stands on** (`ssi.rs:1788`). (unsure) A sixth settle ending beside the five the unit names; read only.
9. **The unit row still reads `status: parked`, `blocked_on: [9022]`** on this head. (sure) Not this diff's to change, perhaps; noted.
10. **`pcurve_cache::circle_lane_rows::a_cone_sections_form_stays_within_its_bound` went red once at ε 1e-12 on head** ("draw 308 … off the exact one past its bound") **and green on two re-runs and on base.** (unsure, off-target) The diff's only change to `pcurve_cache` is one deleted line; the row is red on base and head at 1e-6. Reported because I saw it, not because I can tie it to this PR.
11. **Three `pair_section` node rows take most of an hour each at ε 1e-12 in release, on base as on head.** (sure for the timing; off-target) `two_loops_keep_their_sites_and_order_near_the_node` passed on head after 2,879 s and on the merge base after 3,180 s (76 s on head at the default ε), about 40 CPU-minutes on each. `near_the_node_no_site_reads_on_the_other_sheets_loop` and `one_loop_keeps_its_order_near_the_node` were unfinished at 48 CPU-minutes on head and at 43 on base when I stopped them. This PR did not move it, and it is past the nightly's 30-minute per-row end (`.config/nextest-nightly.toml`) on this box, so main may already be carrying it as a TIMEOUT at 1e-12.

---

## Per claim

| Claim | Result | How |
|---|---|---|
| C1 no class newly refuses | **stands (executed)**, with MINOR 1–3 | 144-row far-pose battery on base and head: 54 rows differ, none from an answer to a refusal; 40 are refusal → answer. geom-brep's fast set at three ε is green on head, and its slow set at three ε has no red that is not also base's except MAJOR 3's row, which is a refusal turned answer. |
| C2 the settle and the keep | **stands (executed)**; unpinned at the boundary (MAJOR 2) | Unit rows pass; `stall-3` killed by two rows. `march::settle` has one caller, `newton_refine`, which is `keep(settle(..))`; the two hand copies (`pair.rs:635`, `:726`, `boundary.rs:464`) call `tol.keep` themselves (read). |
| C3 refusal arms | **stands (read only for the arms; executed for the rows)**; unpinned (MAJOR 2) | `Unsettled::certain` is read as a fact only in `push_boundary` (grep over `certain()`; read). |
| C4 anchor exact or about zero | **stands (executed)**; the partner's inclusion unpinned (MAJOR 2) | Battery at six offsets incl. mixed signs and a sub-millimetre coordinate: no assert fired. Re-posed doors found: `plane_nurbs_ssi`, `pair_section` spline × implicit and spline pair, `ImplicitSection::read_about`, `Section::branch_about`; the ℝ³ lane is not (deviation 5). |
| C5 the write-back rule | **stands (executed)** | No panic in 144 battery rows × up to three doors, nor in geom-brep's fast and slow sets at three ε (every red there is a row's own assertion). `snapped_box` is outward by reading and by `box-nearest`'s kill. `CARRIER_OFF_GRID` / `OffAnchor`: not reached, read only (MINOR 5). The two `unreachable!`s in `pose.rs:237` and `pair_section.rs:2187`/`:2225`: no closed-form carrier is built in the spline × implicit arm (grep; read only). |
| C6 deviation 8, shared chart | **stands (read only)** | The re-posed path mints its chart from the posed wall per read and never consults the slot; I found no way for two lanes' charts to mix. Not executed. |
| C7 mutants | PR's five: **read only** (not rebuilt). Mine: 11 planted, 5 killed, 6 survive (4 on soundness paths) | Table below. |
| C8 standing rules | **stands (read only)** | The diff touches nothing in `crates/geom` or `crates/geom-core`. The only rounding quantity at `f64` is the two-sum's exact residual in `pose.rs`, an error-free transformation. The hosted gates step passed. |
| C9 the hosted run | **falsified for "green"**: MAJOR 1 on the hosted run, MAJOR 3 in what the gate skipped | Jobs read step by step, and the skipped slow set run locally at three ε, below. |

### C7 — my mutants

Runtime switches under `REVIEW_MUTANT` in a worktree of the frozen head
(`probes.patch`). "fast" is `-p geom-brep --profile ci` (3,142 rows), run at
ε 1e-9 for all eleven and at 1e-12 and 1e-6 for the survivors; "new slow" is
six of the PR's slow rows; "slow set" is all 552 geom-brep slow rows at the
default ε.

| Mutant | Site | Fast | New slow | Slow set | Killed by |
|---|---|---|---|---|---|
| `keep-strict` | `MarchTol::keep` `<` | survives ×3 ε | survives | not run | — |
| `keep-2eps` | `MarchTol::keep` 2ε | survives ×3 ε | survives | survives (552 pass) | — |
| `certain-past-5eps` | `MarchTol::unsettled` | survives ×3 ε | survives | survives (552 pass) | — |
| `stall-3` | `settle`, stall after 3 | **killed** | — | — | `a_state_not_kept_stands_on_its_residuals_arm`, `the_settle_keeps_its_lowest_state_and_stops_on_a_stall` |
| `slab-any-outside` | `push_boundary` | survives ×3 ε | survives | survives (552 pass) | — |
| `anchor-no-partner` | `Anchor::of_net` | survives ×3 ε | survives | not run | — |
| `box-nearest` | `snapped_box` not outward | **killed** | — | — | `pose::tests::a_snapped_box_holds_its_box_and_writes_back_exactly` |
| `carrier-unsnapped` | `carrier_snapped` | survives | **killed** | — | four far-pose rows (panic in the write-back) |
| `writeback-lenient` | `written_back` assert off | **killed** | survives | — | `pose::tests::a_write_back_that_rounds_panics` only |
| `point-unsnapped` | `snapped` | **killed** | **killed** | — | one unit row, four far-pose rows |
| `short-ignores-offdomain` | `SsiError::end`, `MarchShortOfFit` | survives ×3 ε | survives | not run | — |

The PR's five `SSI_MARCH_MUTANT` sites I read and did not rebuild; my
`carrier-unsnapped` and `point-unsnapped` kills confirm the far-pose rows
are live against the re-posing.

### C9 — the hosted run on `fcb77e866` (run 50485881405)

- `lint` (155778106675): fmt, clippy, gates succeed; **step 17 rustdoc fails** (MAJOR 1). `gate ok` fails on it.
- `test (kernel)` (155778106643): default-ε step and the 1e-6 / 1e-12 step each ran 15,340 rows with 2,949 skipped (the slow set); the one failure in each is main's `enclosure_mints::every_variant_of_held_is_a_named_mint`. Doc-tests green.
- slow set (155778106614): 281 rows at the default ε, all pass, the five new seven-row tests among them (6.5 s, 21.5 s, 2.5 s; topo 6.3 s, 1.1 s). Not run hosted: the slow set at 1e-12 and 1e-6, and slow rows in files the diff does not edit.
- demos tour at 1e-12, demos, Python suite, corrupt input, tools, mesh, sym, app tests, wasm viewer: success.

Run locally to cover what the gate skipped (head code with my switches
inert, release):

| Run | Rows | Result |
|---|---|---|
| geom-brep fast set, ε 1e-9 / 1e-12 / 1e-6 | 3,142 each | all pass |
| geom-brep slow set (all of it), ε 1e-9 | 552 | all pass, 433 s |
| geom-brep slow set, ε 1e-12 | 550 of 552 finished | **one red of this PR's** (MAJOR 3); two reds that are main's (`review_r1_rational_probes::probe_scale_extremes`, `::probe_sphere_octant`, same text on base); one fuzz row red once and green on two re-runs (NOTE 10); two node rows stopped unfinished, as slow on base (NOTE 11) |
| geom-brep slow set, ε 1e-6, less three node rows | 549 | 541 pass; the 8 reds are all red on base at 1e-6 too, and the two that reach the march fail with the same text on base |
| the nine march rows named in the body (frozen head, unpatched) | 9 + 17 unit rows | all pass |

Not run locally: topo's two new rows (hosted green at the default ε only),
sweep, step-import, editor-core, the Python suite.

---

## Spec deviations

Reported in the body (ten): all ten read against the tree and found as
described, with these remarks. Deviation 5's "its march reads its residuals
about the pair's point" describes nothing this PR built: `ImplicitPairR3`
(`ssi/system.rs:129`) is unchanged, and its residuals are each surface's own
form about its own frame. Deviation 9's test is written against a constant
that is not on main. Deviations 5–9 owe a follow-up (MINOR 4).

SILENT (found in the tree, not in the body):

1. **The two-round stall refuses starts the base's eight corrections settled** (MINOR 1). The body's "Within the march's own rows" mentions a jet row and a far-seed row changing step counts, not this.
2. **A second and third copy of the stop rule** with their own meanings of `Stall` and `Cap` (Style 1).
3. **`SSI_MARCH_MUTANT`'s `mutant()` and `MUTANT_SITES` are `pub` items of the shipped crate** (`ssi/march.rs:171`, `:187`), read on production paths such as `MarchTol::keep` and `Anchor::of`. The body presents the mutants as a test device only.
4. **The rustdoc pass was not run** (MAJOR 1); the body's list of local runs reads as the gate's whole.

---

## Style

Questions exercised: **Q1** (prose sweep and a constants look over the diff's added lines; three copies found), **Q2** (read; one comment reconciling two spellings), **Q3** (by mutation, above; and the seven-row assertions), **Q4** (word-exact grep over `crates docs scripts demos .config memories` for every deleted symbol and the deleted refusal's sentence), **Q5** (module docs of `ssi::pose` and `ssi::march` against their contents), **Q6** (the ten deviations against `work/`), **Q7**. **Q8 exercised in part**: `ssi/pose.rs` and `ssi/march.rs` (3,444 lines) read end to end; the largest touched files, `ssi/certify.rs` (7,541) and `ssi.rs` (6,489), were read only through the diff. Not exercised: `git blame` of comments against code (Q2's second bullet).

1. `crates/geom-brep/src/ssi/march.rs:1926`, `ssi/pair.rs:660`–`:726`, `ssi/section.rs:899`. Three hand-written lowest-residual settles. `pair.rs:679` says so in a comment ("keeping its lowest state and stopping on its own progress, as the march's settle"). They share `SettleStop` and not its meanings: in `section.rs` `Stall` is "the bracket's ends are adjacent floats" and `Cap` is the initial value of a 128-round bisection, while `SettleStop`'s docs (`march.rs:225`) define `Stall` as two corrections that did not lower the residual and `Cap` as `SSI_NEWTON_ITERS` spent. A refusal rendered from the section's settle says "spent its corrections" about a rule that has none. This is the lane's own trap: a unit that makes the stop rule one thing ships it three times. (sure)
2. `crates/geom-brep/src/ssi/march.rs:170`. The doc cites `tests/march_state.rs`, which does not exist; the killing rows are unit rows in `march.rs`, `pose.rs` and `ssi.rs`. (sure)
3. `crates/geom-brep/src/ssi/march.rs:171`, `:187`. A fourth copy of the house `mutant()` helper (`geom::one_foot::mutant`, `geom::projection_policy::mutant`, `topo::spline_trim::mutant`), `pub`, compiled into the shipped library and branched on in `keep`, `unsettled`, `settle`, `Anchor::of` and `SsiError::end`. Where else to look: every `option_env!` in `crates/*/src`. (sure that it is a copy; likely that it wants one home)
4. `crates/geom-brep/src/ssi/march.rs:268` beside `crates/geom-brep/src/roots.rs:134`. Two exported types named `Unsettled` in one crate, a struct and an enum, for two different settles. (sure)
5. `ssi/ends.rs:221`, `pair_section.rs:3807`/`:3841`, the node frame's `on_grid`, the witness's snap. Four spellings of one condition with four endings (MINOR 5); only one of them says "kernel defect". (likely)
6. `crates/geom-brep/src/ssi/boundary.rs:454`–`:462`. Each crossing's settle re-derives the anchor from the wall's whole net and evaluates `anchor.wall(wall)`, a clone and map of the net, to read one point. `ImplicitChartR2::new` and `ParametricPairR4::new` likewise clone and map their nets per construction, and the re-posed readings mint a chart per read (deviation 8). I did not measure a cost. (likely)
7. `crates/geom-brep/src/ssi/march.rs:1937`–`:1965`. `settle` evaluates the residual twice per round, once for the correction and once for the candidate, where the candidate's is the next round's. (likely)
8. `crates/geom-brep/src/ssi/pose.rs:285`. `about` promises "exact for every point the anchor was chosen over" and enforces nothing; whether a point was one of those is the caller's memory (MAJOR 2, `anchor-no-partner`). A comment doing a check's work. (sure)
9. `crates/geom-brep/src/ssi/pose.rs:237`, `pair_section.rs:2187`, `:2225`, `pose.rs:317`. Four `unreachable!`s whose premise is a sentence about what a re-posed door can list ("a closed form is never one"). True today by my grep; nothing ties them to the arms that build those carriers. (likely)
10. `crates/geom-brep/tests/m5_pr7_ssi.rs:6330` and `:6373`. The seven rows are written twice in one file, once inline and once as `SEVEN_ROWS`, and a third time as `ROWS` in topo's test file and again in the spline-pair row. (sure)
11. `crates/geom-brep/tests/m5_pr7_ssi.rs:6366`. `(mid.y - d).abs() < 1.0` cannot go red short of the carrier being written back somewhere else entirely (MINOR 6). (sure)
12. `crates/geom-brep/src/ssi/march.rs:718`, `:928`, `:1066`, `:1138`, `:1392`. `Exit::unsettled` is a trait method that decides an exit from the predicted state, and `MarchTol::unsettled` builds a refusal from a residual; `RectExit::unsettled` reads a position and no residual. One word for two things within one file. (likely)
13. PR body, "Mutants": "each is red at all three ε" for mutants whose distance from the guarded number is a decade (MAJOR 2). The table reads as coverage of the keep and the arm; it covers their existence. (sure)
14. `.config/nextest.toml`. The slow-set comment records 79.4 s and 25.3 s for two of the new rows "this box, opt 1"; hosted they took 21.5 s and 6.5 s, and release 11.6 s and 3.6 s. A dated measurement in a config comment, nothing re-takes it. (unsure whether the register covers it)
15. `ssi.rs:4269` and `ssi/handle.rs`. `Err(SeedRefinementFailed | SeedOffDomain) => continue` drops a seed's refusal, arm and all, and leaves the accounting to notice. It may be right; it is where an undecided settle stops being visible. (unsure)

## Rubric

- **Idiom and structure: 3.** `pose.rs` is small, exact and readable, and the deletion of `Readout` and the noise constants is clean (no stale citation survives the grep); against that, three stop rules, a `pub` mutant hook on production paths, and an exactness promise kept by callers.
- **Test quality: 2.** The far-pose rows are real and live (two of my mutants die only there), but six of eleven mutants survive (three of them through all 3,694 fast and slow rows), four on the unit's own numbers; a rewritten row is red at one of the three ε; and two of the new rows assert within a metre and within 5,000 ε.
- **Doc and comment honesty: 3.** The deviations list is long and accurate and the classes are stated with their base endings; against that, four doc links broke the gate, a doc names a test file that does not exist, deviation 5 describes a re-posing that was not built, and "gates green" omitted the step that is red.

## What was executed, and what was only read

Executed (release, target dirs outside the worktree):

- Frozen head, unpatched: 17 unit rows and 9 integration rows named in the PR body, all pass.
- `rv_far_pose_battery`: 12 fixtures × 6 offsets × ε {1e-9, 1.37e-12} = 144 rows, each through the world door, `pair_section` + `read_whole`, and `plane_nurbs_ssi` for planes; on head (416 s) and on the merge base in its own worktree (208 s with `rv_touch_gap`). No panic on either. 54 rows differ; none answer → refusal.
- `rv_touch_gap`: the tangent plane at stored gaps from 1e-15 m up, head and base.
- `rv_stall_against_eight_corrections`: 168,000 starts over seven systems, head's settle against eight plain corrections.
- 11 mutants: geom-brep fast set (3,142 rows) at 1e-9 for each; at 1e-12 and 1e-6 for the six that survived it and the baseline; six new slow rows for each; the whole slow set (552 rows) at the default ε for the baseline and three survivors.
- The geom-brep slow set with the switches inert at 1e-12 and 1e-6, and every red in it re-run on the merge base at the same ε.
- Hosted run 50485881405: the `lint`, `test (kernel)` and slow-set job logs read step by step.

Only read: the PR's five `SSI_MARCH_MUTANT` mutants; C6; C8; the reachability of `CARRIER_OFF_GRID`, `OffAnchor` and the `unreachable!`s; `ssi.rs` and `certify.rs` outside the diff; topo's `offset_derive` changes (its two rows ran hosted, not here).

A method error of mine, corrected: for a stretch all my worktrees shared one
target dir, and cargo's artifacts collided, so one mutant loop ran the merge
base's binaries. I detected it from the test totals (3,705 against the
head's 3,713), discarded those runs, and re-ran everything after it with one
target dir per worktree. Every number in this report is from a run whose
total matches its worktree (3,716 = head's 3,713 + my three probes).

`probes.patch` beside this report is the whole of my scratch diff against the
frozen head: the eleven switches, the stall probe, the far-pose battery and
the touch probe, for the fix pass to lift from.
