# Delta read 1 of PR 9607 — U15, after fix pass 1

Frozen head read: `b948bdfd16bf8340e01589a1aa22bd07e90c382d`. The pass is
`git diff fcb77e866 b948bdfd16` (19 files, +567 −169). My first report is
`review/PR-9607/report.md` beside this file.

## VERDICT: APPROVE-WITH-FIXES

All three of my MAJORs are fixed, each checked by a run and not by the
body's word. No MAJOR is new. What remains is one false sentence the pass
wrote into the body and into two test docs (MINOR 1, with the row that
shows it), a pin that covers the anchor's function and not the five doors
that call it (MINOR 2), and notes.

Isolation: the brief allowed me the other first review. I did not read it:
the one fetch I tried was refused by this session's permission layer, and I
left it there. The fix list (`march-state-fix-1.md` @ `e4f760a5636`) I read
whole; it quotes the other review's mutant names and row names, and that is
all of it I have seen.

Everything marked *executed* ran in release in a target dir outside the
worktree, on a scratch worktree of the frozen head carrying my runtime
switches (`probes.patch`, re-applied cleanly, plus the eight switches marked new
under Q2). "Inert" means `REVIEW_MUTANT=none`. The doc gate ran on the
unpatched head.

---

## Q1 — my own findings

| First report | State now | How checked |
|---|---|---|
| **MAJOR 1** rustdoc gate red | **fixed** | executed: `scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit` on the unpatched head prints `doc-gate OK`. |
| **MAJOR 2** four soundness mutants survive | **fixed for three, fixed in part for the fourth** | executed: `keep-2eps`, `certain-past-5eps`, `slab-any-outside` and `anchor-no-partner` are each red at 1e-9, 1e-12 and 1e-6, each by the row the body names. The partner's pin is on `Anchor::of_net`; the doors that hand it the partner are not pinned (MINOR 2). |
| **MAJOR 3** the wall row red at 1e-12 | **fixed** | executed: the row passes at ε 1e-12, 1.4e-12, 1e-11, 1e-10, 1e-9, 1e-8, 1e-7 and 1e-6 (Q4). |
| MINOR 1 two-round stall | **disclosed** as class 5, with my counts | read |
| MINOR 2 class 1 wider | **disclosed**, corrected | read |
| MINOR 3 the meter's blind spots | **disclosed**; and the lane ran the slow rows of its edited files at three ε | read; my own slow-set runs below agree |
| MINOR 4 deviations 5–9 unscheduled | **fixed**: 5–8 filed with schedules; 9 removed by moving the rows to admitted ε | read the four issue files; `work.py lint` ok (executed) |
| MINOR 5 off-anchor endings | **disclosed and filed**; no row added | read |
| MINOR 6 far rows' loose assertions | **fixed**: within 2ε of both moved surfaces at three stations | executed (the rows pass; `carrier-unsnapped` and `point-unsnapped` still kill them) |
| NOTE 4 `off_domain` unpinned | **fixed** | executed: `short-ignores-offdomain` red at three ε |
| NOTE 9 unit row parked | **fixed** (`status: dispatched`) | read |
| NOTE 10, 11 fuzz row, node rows | **filed / found filed** | read |
| SILENT 1 the stall | disclosed | read |
| SILENT 2 three stop rules | **fixed for the pair lane; the bracketed settle keeps its own loop with its text made true** (Q3) | read; fast and slow sets green |
| SILENT 3 `pub` mutant hook | not taken, said so | read |
| SILENT 4 rustdoc not run | fixed, said so | executed |
| Style 2 the nonexistent test file | fixed | read |
| Style 3, 4, 6, 7 | not taken, each named in the body | read |
| Style 10 seven rows written four times | **in part**: one `SEVEN_ROWS` in `m5_pr7_ssi.rs` now; still its own copy in `nurbs_nurbs_section.rs:492` and topo's `ROWS` | read |

## Q2 — the new rows

Executed: every switch below over the whole geom-brep fast set (3,147 rows)
at ε 1e-9, 1e-12 and 1e-6; inert, the set is green at all three.

| Switch | Result ×3 ε | Killed by |
|---|---|---|
| `keep-2eps` | red | `a_state_just_past_eps_is_not_kept` |
| `keep-1.5eps` (new) | red | the same |
| `keep-1.1eps` (new) | **survives** | — |
| `keep-strict` | survives (equal at the boundary) | — |
| `certain-past-5eps` | red | `the_refusals_arm_turns_at_k_eps` |
| `certain-past-9eps` (new) | red | the same |
| `certain-past-12eps` (new: undecided up to 12ε) | red | the same |
| `slab-any-outside` | red | `the_slab_bisection_narrows_on_a_certain_stall_and_refuses_an_undecided_one` |
| `slab-certain-refuses` (new) | red | the same |
| `anchor-no-partner` | red | `the_partners_origin_re_poses_exactly` |
| `door-no-partner` (new: the five doors hand `of_net` no partner) | **survives**, and the five new or rewritten slow rows too | — |
| `short-ignores-offdomain` | red | `each_ssi_ending_is_its_decisions` |
| `keeps-last` (new: `settle_with` keeps its last state) | red | four march unit rows |
| `stall-3`, `box-nearest`, `writeback-lenient`, `point-unsnapped` | red, as before | as before |
| `carrier-unsnapped` | survives the fast set, red on four far slow rows, as before | as before |

Does any new row pass for a reason other than its doc's?

- The five unit rows build their own `Band::new(1e-9, 1e-8)`, so "red at 1e-9 / 1e-12 / 1e-6" in the body's table is one result printed three times. True, and no evidence about the other two ε. (sure)
- `a_state_just_past_eps_is_not_kept` probes 1.2ε and 0.95ε, so a keep anywhere in (ε, 1.2ε) passes it (`keep-1.1eps`). The doc says so ("any multiple of ε above 1.2"). A probe nearer ε costs nothing; as it stands the number the unit is named for is pinned to within a fifth. (sure)
- The slab row reaches both arms and the bracket's landing; I found nothing loose in it.
- `on_the_moved_pair` holds the carrier within 2ε of each surface. It cannot see a write-back that rounds (half an ulp, 5.7e-14 m, against 2.8e-12 m), so the write-back's exactness is still the unit row's alone. Its doc claims placement, not exactness, so the doc is true. (sure)

## Q3 — `march::settle_with`

Read: `settle` is now `settle_with` with the system's residual and its
min-norm step, and `PairLane::settle_crossing` is `settle_with` with the
same residual and a step over its three free coordinates. The target, the
two-round stall, the cap of `SSI_NEWTON_ITERS`, keep-the-lowest and the
not-finite exits all live inside `settle_with` and no argument reaches
them. One rule. The pair lane gained the "state not finite" exit it did
not have. Executed: `keeps-last` and `stall-3` are red, and the pair lane's
rows in the fast and slow sets are green.

`section.rs` `settle_by` keeps its own loop (a bracketed bisection cannot
be `settle_with`), and `SettleStop`'s doc now gives both meanings of
`Stall` and `Cap`. Its target is `SSI_NEWTON_TOL · tol`, as the doc says
(`boundary.rs:457`). The rendered words ("stalled", "spent its
corrections") are true of it under the new doc. One thing still renders
loosely, on base's shape and not this pass's: both boundary settles attach
the root's stop to a state whose residual is re-read somewhere else (the
wall's evaluation in `boundary.rs:462`, the clamp into `q` in
`pair.rs:700`), so a refusal can read "its settle reached its target at a
residual of 3e-9 m". NOTE 2.

## Q4 — the wall row

Executed at eight ε. At ε ≤ 1e-10 the row refuses
`FloorUnresolvable { Accounting }` in 6 ms; from 1e-9 up, `CellBudget` in
5.8 s. The doc says "at 1e-12 the floor"; the turn is between 1e-10 and
1e-9. The body is 1e6 m wide at every ε now, a thousand boxes, so either
refusal is a right ending and an `Ok` fails the row: no window passes a
wrong answer.

Is the floor's refusal true for that body? By the doc's own arithmetic the
floor refuses where ε over the chart speed falls under the chart's
resolution: at ε 1e-12 that is a speed past about 9e3 m per chart unit. A
wall the size of the box (1.1e3 m per unit) is under it, and it certifies
at 1e-12 (my first report's MAJOR 3 was exactly that). So at the ε I ran,
the floor refuses nothing in the box. Read and computed, not swept.

## Q5 — the disclosures

Read against my first report's measurements: class 5 (the stall) carries
my counts correctly; class 1's extent is corrected; the meter's reach is
stated; class 6 (the slab's new refusal) is stated and its row exists;
items 10, 11 and 12 match the tree. Deviation 5's text is corrected.

Missing or wrong:

- **Item 8's disclosure is false** (MINOR 1).
- Nothing else newly refuses that I can find. Executed: my 144-row far-pose
  battery on this head reproduces the first head's rows exactly (0 of 144
  differ), so every base-against-head statement in my first report stands.
- On Ev's condition (does a public operation newly refuse geometry someone
  writes naturally): against base, no. Every in-box row I have that
  refuses on head refused on base. What head leaves refusing that reads as
  natural is deviation 7's datum plane, now filed, and NOTE 1 measures it.

## Q6 — the TRY result

**Not a fair statement, and a pose they missed fails.** MINOR 1 below.

## Q7 — defects the pass introduced

None found. Executed: geom-brep fast set green at three ε (3,147 rows);
geom-brep slow set at 1e-12 less the three node rows 547 of 549, the two
reds main's (`review_r1_rational_probes::probe_scale_extremes`,
`::probe_sphere_octant`, shown red on the merge base in my first report);
the whole slow set at the default ε 552 of 552; at 1e-6 less the node rows 543 of 549, the six reds all in the set I showed red on the merge base at 1e-6 in my first report.
Read: the pass adds nothing at `f64` that holds or combines a rounding
bound (its only `f64::EPSILON` is a test's fixture); nothing under
`crates/geom`, `crates/geom-core`, `.config`, `.github` or `scripts` is
touched; none of the deleted symbols is back (word-exact grep over
`crates docs .config`; the only hits are a dated dual-review log row).

---

## MAJOR

None.

## MINOR

### MINOR 1 — "plane × wall re-posing has no measured hazard at an admitted ε" is false. DEMONSTRATED. (sure)

PR body item 8; `crates/geom-brep/tests/m5_pr7_ssi.rs:6360` (`SEVEN_ROWS`'
doc: "for uniformity, not for a refusal measured at an admitted ε");
`crates/topo/tests/the_offset_door_reads_a_far_spline_pair_about_its_own_point.rs:8`–`:11`.
The lane's 22 cases all move the pair along `(0, d, d)` or
`(±990, ±990, ±990)` and all use the one cubic wall. A plane `z = 0.35`
cutting the folded strip of `implicit_chart_section.rs` (`strip()`, two
arcs), both moved by `(300.1, −520.7, 700.3)`, certifies two branches at
every door when re-posed and refuses `TubeNotOneArc` after 4.5 s at every
door when read in world coordinates, at ε 1.4e-12 and at 2e-12 (and
1.37e-12); at 5e-12 and 1e-11 both readings certify. The same holds with
the plane's origin 700 m off (`plane far-origin x strip`).

```
$ RV_ONLY="x strip" RV_EPS=1.4e-12,2e-12,5e-12,1e-11 REVIEW_MUTANT=<none|world> \
    cargo nextest run -p geom-brep --cargo-profile release --profile ci \
    --ignore-default-filter --no-capture -E 'test(rv_far_pose_battery)'
none  RV|1.4e-12|plane z=.35 x strip|[300.1, -520.7, 700.3]|world: ok b=2 r=0 (0.3s)|pair: counted n=2 nodes=0 [fit,fit] (0.0s)|door: ok b=2 r=0 (0.1s)
world RV|1.4e-12|plane z=.35 x strip|[300.1, -520.7, 700.3]|world: ERR TubeNotOneArc (4.5s)|pair: ERR/whole Unaccounted (4.4s)|door: ERR TubeNotOneArc (4.6s)
world RV|2e-12|plane z=.35 x strip|[300.1, -520.7, 700.3]|world: ERR TubeNotOneArc (4.6s)|pair: ERR/whole Unaccounted (4.5s)|door: ERR TubeNotOneArc (4.5s)
```

`world` is my runtime twin of `SSI_MARCH_MUTANT=world-coordinates` (the same
early return in `Anchor::of`). The three columns are
`ImplicitSection::of(..).all()`, `pair_section` read whole, and
`plane_nurbs_ssi`. The other 118 strip rows of that run answer alike under
both readings.

This is good news for the design: the plane × wall re-posing earns its keep
at an admitted ε, and the doors' `world-coordinates` mutant can be killed
on the plane × wall doors too. What is wrong is the sentence, now written
in the body and in two test docs, and that the plane × wall rows kill no
re-posing mutant at all (executed: the two m5 seven-row tests pass under
`world`). The row to lift, in `m5_pr7_ssi.rs` or
`implicit_chart_section.rs`:

```rust
/// A plane across the folded strip, both moved by (300.1, −520.7, 700.3):
/// two branches at ε 1.4e-12 and 2e-12. Red under
/// `SSI_MARCH_MUTANT=world-coordinates` (`TubeNotOneArc`).
#[test]
fn a_far_plane_across_the_folded_strip_certifies_read_about_its_own_point() {
    let o = Vec3::new(300.1, -520.7, 700.3);
    let wall = strip().map_points(|q| q + o);
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.35) + o, Vec3::unit_z(), Vec3::unit_x()),
    };
    for eps in [1.4e-12, 2.0e-12] {
        let band = geom_core::Band::new(eps, 10.0 * eps).unwrap();
        // the domain `rv_plane_door` in probes.patch builds, centred at (0, 0, 0.3) + o
        let out = ssi::plane_nurbs_ssi(&plane, &wall, domain_about(Point3::new(0.0, 0.0, 0.3) + o), band)
            .unwrap_or_else(|e| panic!("ε {eps:e}: {e:?}"));
        assert_eq!(out.branches.len(), 2, "ε {eps:e}");
    }
}
```

(`domain_about` stands for the three lines of `rv_plane_door` in
`probes.patch`; I have not compiled this row as written, only the battery
it is cut from.)

### MINOR 2 — the partner's pin is on `Anchor::of_net`, not on the doors that call it. DEMONSTRATED for the survival; BY-INSPECTION for the consequence. (sure / likely)

`crates/geom-brep/src/ssi.rs:4430`, `ssi/system.rs:223`,
`ssi/implicit_chart.rs:504`, `ssi/boundary.rs:454`,
`pair_section/spline_implicit.rs:443`.
`the_partners_origin_re_poses_exactly` calls `Anchor::of_net` with the
origin in hand, so it kills a mutant inside `of_net` and nothing at the
five places a door chooses what to hand it. `door-no-partner` (each of
the five passes `None`) survives 3,147 fast rows at three ε and the five
new or rewritten slow rows. Under it `Anchor::partner` (`pose.rs:302`) subtracts the
origin unchecked, and the door certifies against a partner moved by up
to half an ulp of the offset. The fix list ruled out an assert in
`about`, for the domain centre and the seeds; `partner` has no such
callers, and is where the promise "its frame's origin re-posed" is made.

## NOTE

1. **Deviation 7's datum plane, measured.** A plane through the world origin, tilted, cutting the strip 925 m away (`datum tilted plane x strip` in `probes-delta.patch`): at ε 1.4e-12 and 2e-12 `plane_nurbs_ssi` and the world `ImplicitSection` refuse `TubeNotOneArc` after 9 to 10 s, re-posed or not, while `pair_section`, which has the pivot, lists its arc in 0.8 s; at 1e-11 and 1e-9 every door answers. The merge base does the same with the wall at home and refuses at once with the wall far (`SettlingUnresolvable`), so head refuses nothing here that base answered. It is the filed issue's case with numbers: the two doors without the pivot spend 10 s refusing a datum plane that the third door answers. Executed, head and base. (sure)
2. **A stop attached to a residual read elsewhere.** `ssi/boundary.rs:462`–`:467`, `ssi/pair.rs:700`–`:708`. Described under Q3; it predates the pass. (likely)
3. **`keep-1.1eps` survives**; see Q2. (sure)
4. **`curve_face::conic_quadric::in_band_sweep::a_circle_of_radius_1500_places_its_roots_within_the_zero_band` went red three times in 57 fast-set runs** (once at 1e-9, twice at 1e-6, under three unrelated switches) and green in the other 54, inert runs included. (unsure, off-target) It reads as one of the varying-seed fuzz rows the body's item 16 cites; nothing in this diff touches `curve_face`.
5. **The wall row's doc places the floor's turn "at 1e-12"; it is between 1e-10 and 1e-9.** `crates/geom-brep/tests/m5_pr7_ssi.rs:3135`–`:3141`. (sure)
6. **Not re-run by the lane or by me at this head**: sweep, step-import, editor-core, the Python suite, the tallies; and no hosted run exists. I did not build topo, so its two rows and the body's claim that topo's wall × wall row is red under `world-coordinates` are read only; the geom-brep spline-pair row I did see go red under `world` (`TubeNotOneArc` at 520 m, ε 1.4e-12). (sure)

---

## Style (on what the pass added)

Questions exercised: **Q1** (the pass's own copies), **Q2**, **Q3** (by mutation, Q2 above), **Q4** (word-exact grep for the deleted symbols and for the sentences the pass rewrote), **Q5** (the new docs against the code), **Q6** (the filed issues against the deviations). **Q7**. **Q8 not exercised** this round: I read the pass's diff whole and no file end to end.

1. `crates/geom-brep/tests/nurbs_nurbs_section.rs:492`, `crates/topo/tests/the_offset_door_reads_a_far_spline_pair_about_its_own_point.rs:135`, `crates/geom-brep/tests/m5_pr7_ssi.rs:6362`. The seven rows' ε and distances are still three hand copies, and the pass edited all three by hand to the same fourteen numbers. When 9580 lands they change again, in three places. (sure)
2. `crates/geom-brep/src/ssi/march.rs:225`–`:245`. `SettleStop`'s doc now carries two definitions per variant, joined by "or". It is true; it is also a comment reconciling two rules that share a type, which is the shape Q2 of the lane asks about. (likely)
3. `crates/geom-brep/src/recourse.rs:578`–`:586`. `RefusedArm::Straddle` now means "two bounds straddle the band" or "there is no margin at all". Its name says the first. The handling is the same today; a reader matching on `Straddle` to mean a straddle is now wrong half the time. (likely)
4. `crates/geom-brep/src/ssi/pose.rs:455`. `the_partners_origin_re_poses_exactly` branches on `mutant("world-coordinates")` inside the test to skip two asserts. A row that reads the mutant switch to decide what to assert, as two older pose rows do (`:342`, `:476`). (sure that it does; unsure that it matters)
5. PR body, item 3's table. Three ε columns for rows that fix their own band (Q2). (sure)
6. `crates/geom-brep/tests/m5_pr7_ssi.rs:6342`. `on_the_moved_pair` rebuilds the moved pair from `d` to check the carrier, which is right; its three stations are the fourth spelling of "a tenth, a half, nine tenths" in the far rows (topo's two rows and the spline-pair row have their own). (likely)
7. The four filed issues each cite `file:line` and carry a schedule; the schedules are all "after PR 9607 merges, oneround", with no unit named. Whether that is a schedule in the lane's sense I leave to the dispatcher. (unsure)

## Rubric (the pass)

- **Idiom and structure: 4.** `settle_with` is the right cut and removed forty lines; the anchor's promise is still kept by callers.
- **Test quality: 3.** Every mutant I planted on the unit's numbers is now red by a row that reaches the branch; against that, the doors' partner is unpinned, the keep has a fifth of slack, and the plane × wall rows kill no re-posing mutant although a fixture that would exists.
- **Doc and comment honesty: 3.** The disclosures are thorough and match the tree; one of them is a measured negative that a seventh pose overturns.

## What was executed

- Doc gate on the unpatched head: OK.
- 18 switches and the inert baseline × 3 ε over the geom-brep fast set (57 runs of 3,147 rows).
- The five new or rewritten geom-brep slow rows (the three seven-row tests, the far plane × wall row, the wall row) under `none`, `world`, `carrier-unsnapped`, `point-unsnapped`, `door-no-partner`, `keep-1.1eps`.
- The wall row at eight ε.
- The far-pose battery (144 rows) inert and under `world`; the strip fixtures again at four ε, inert and under `world` (120 rows each); the tilted datum plane at four ε on head, inert and under `world`, and at two ε on the merge base.
- The geom-brep slow set inert at 1e-12 (549), at the default ε (552) and at 1e-6 (549).

Only read: `settle_with` and its two callers; `section.rs`; the issue files; the body. Not read: the other first review.

`probes-delta.patch` beside this file is my scratch diff against
`b948bdfd16`: `probes.patch` re-applied, the eight new switches, the battery's
`RV_EPS` list and its two datum-plane fixtures.
