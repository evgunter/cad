# Delta read 1 of PR 9607 (U15, `oneround/march-state`): `fcb77e866` → `b948bdfd16`

Brief: `march-state-delta-1.md` on `oneround/briefs` @ `4685301883`. I
reviewed frozen head `b948bdfd16bf8340e01589a1aa22bd07e90c382d` detached, in
my own worktree (`git rev-parse HEAD` confirmed it), with
`CARGO_TARGET_DIR=/home/user/review-target`. "Compiling geom-brep" and
"Compiling topo" appeared before each run I trust. I read the fix list
(`march-state-fix-1.md` @ `e4f760a5636`), the other first review
(`oneround/review-march-state-fbbc23f7` @ `7ea6840e11`) and the PR body's
"Fix pass 1" section. I read no branch under `analysis/` and moved none of
the lane's branches. The conflict with main in the unit row is outside this
read.

## VERDICT: APPROVE-WITH-FIXES

The pass fixes what both reviews found:
- the rustdoc gate is clean (red on `fcb77e866` and green here, by the same
  command);
- the wall row holds at every ε;
- every reviewer mutant I re-planted dies on the row meant for it, at three ε;
- the pair lane's settle is now the march's rule.

No MAJOR remains. Two MINORs are left. Both concern a test or a sentence, not
the code's behaviour:
1. **The TRY disclosure is false.** I found plane × wall poses, inside the box
   and at the admitted ε, that refuse in world coordinates and certify when
   re-posed. The PR body, `m5_pr7_ssi.rs` and topo's test header say no such
   pose exists. A row to lift is below.
2. **The new slab row never tests narrowing.** Its cliff sits on the first
   midpoint, so a sign-certain stall read as *inside* still passes it. A
   sharper row to lift is below.

## Findings

### MAJOR

None.

### MINOR

**MINOR 1. A plane × wall pose in the box refuses in world coordinates at the
admitted ε, so the "no measured hazard … kept for uniformity" disclosure is
false.** DEMONSTRATED. Confidence: sure.

Where the false statement appears:
- PR body, Fix pass 1, item 8: "DISCLOSED: plane × wall re-posing has no
  measured hazard at an admitted ε; it is kept for uniformity";
- `crates/geom-brep/tests/m5_pr7_ssi.rs`, the `SEVEN_ROWS` doc: "for
  uniformity, not for a refusal measured at an admitted ε";
- `crates/topo/tests/the_offset_door_reads_a_far_spline_pair_about_its_own_point.rs`,
  header: "read about its own point for uniformity".

What I ran: a plane through the wall's middle, tilted toward the wall's own
normal (normal (−0.3, 1, 0.1) or (−0.3, 1, 0.03)), against
`certifiable_cols()`'s wall. The lane's 22 poses did not include this tilt.
- At home, both tilts certify at ε 1.4e-12 and 2e-12.
- Moved by (0, 900, 900), (0, 990, 990), (990, 990, 990) or (−990, 990, −990),
  all inside the box, `plane_nurbs_ssi` certifies one branch re-posed in
  1.6–3.0 s.
- Under `world-coordinates` it refuses `TubeNotOneArc { rungs: 20, cause:
  Undecided }` after 27–34 s. That happens in 16 of the 16 far cases for
  these two tilts.
- A steep plane (normal (0, 0.97, 0.24)) at (990, 990, 990) refuses the same
  way at 1.4e-12. In all, 17 of 40 far probe cases refuse.
- The stock tilt and an x-facing plane certify both ways.

The re-posing is therefore load-bearing for plane × wall at the admitted ε.
The fix is to correct the three texts and to lift the row below, which
passes re-posed and fails under `world-coordinates`. With it, the plane ×
wall doors get a killing row at an admitted ε. Today only
`a_far_plane_wall_pair_certifies_wherever_it_sits_in_the_box` goes red
under that mutant, and it runs at ε 1e-12, below 9580's floor (NOTE 3).

```
REVIEW_MUT=none              review_delta_probe_grazing_plane_wall_far: 50 of 50 OK branches=1   (55 s)
REVIEW_MUT=world-coordinates PROBE n=(-0.286,0.953,0.095) off=(0,900,900) eps=1.4e-12 29.29s ERR TubeNotOneArc { rungs: 20, cause: Undecided(…) }
                             … 17 of 50 ERR TubeNotOneArc Undecided, all far, all at 1.4e-12 or 2e-12 (514 s)
REVIEW_MUT=none              review_a_plane_grazing_a_far_wall_certifies_read_about_its_own_point  PASS  3.6 s
REVIEW_MUT=world-coordinates review_a_plane_grazing_a_far_wall_certifies_read_about_its_own_point  FAIL 26.9 s
```

**MINOR 2. The slab row's "narrows onto the cliff" cannot fail, because the
cliff is the first midpoint.** `crates/geom-brep/src/ssi/march.rs`,
`the_slab_bisection_narrows_on_a_certain_stall_and_refuses_an_undecided_one`.
DEMONSTRATED. Confidence: sure.

Why the narrowing goes unchecked:
- The cliff is at `x = ½`, which is `push_boundary`'s first midpoint. That
  point settles, so `best` is the state at exactly ½.
- Every later midpoint lies past the cliff. Whatever the bisection does with
  a sign-certain stall there, the end it pushes is still ½, and
  `x <= 0.5 && 0.5 - x <= step` holds.

I planted `r-slab-certain-inside` in `push_boundary`
(`Err(u) if u.certain() => lo = m`), which reads a sign-certain stall as
inside without keeping a state. It survives every lib `ssi::` row: 261 of
261 pass at the default ε, at 1e-12 and at 1e-6.

The row below moves the cliff to `x = 0.3`, so the first midpoint lies past
it. It passes unmutated and kills `r-slab-certain-inside` and
`r-slab-certain-refuses`. The lane's row still kills
`r-slab-undecided-outside`, so both rows are needed: either sharpen the
lane's row or add mine beside it.

```
REVIEW_MUT=r-slab-certain-inside  lib ^ssi:: — 261 tests run: 261 passed   (×3 ε)
REVIEW_MUT=none                   review_the_slab_bisection_narrows_onto_a_cliff_off_its_first_midpoint PASS
REVIEW_MUT=r-slab-certain-inside  review_…_off_its_first_midpoint FAIL; the lane's slab row PASS
REVIEW_MUT=r-slab-certain-refuses both FAIL
REVIEW_MUT=r-slab-undecided-outside the lane's row FAIL; review_… PASS
```

### NOTE

**NOTE 1. Item 11's figure is half the worst case.** Confidence: likely.
`critical.rs` `NodeFrame::on_grid` → `Anchor::snapped_box`. Each end of each
axis is rounded outward, by less than one ulp of its world coordinate. At
900 m that is ulp(900) = 1.14e-13, so the width grows by up to
2.27e-13 m, not "under 1.1e-13 m". That is 16% of ε at 1.4e-12: a node box
between about 0.84ε and ε wide at 900 m can now refuse `Pinched { NODE_BOX }`.
Read, not executed.

**NOTE 2. The wall row accepts either refusal at every ε, though its doc
says which ε gives which.** Confidence: sure.
`m5_pr7_ssi.rs`, `a_wall_too_large_for_its_coordinates_refuses_at_its_accounting`.
Run at each ε, the 1e6 m wall refuses as the doc says:
- 1e-9: `CellBudget { budget: 200000 }`;
- 1e-6: `CellBudget { budget: 200000 }`;
- 1e-12: `FloorUnresolvable { lane: Chart { speed: SupSpeed(1130884.6) },
  floor: Accounting, width: 8.84e-19, fault: BelowResolution { resolution:
  1.11e-16 } }`.

At 1e-12 the refusal is true: ε over the chart's speed is 1,000 times
smaller than an `f64` chart parameter can resolve, so no accounting can be
read. No window passes a wrong answer, since the row accepts only
refusals. But a swap of the two refusals between ε would also pass, so the
row pins less than its doc claims. Matching on ε would close that.

**NOTE 3. The one plane × wall row that kills `world-coordinates` runs below
9580's floor.** Confidence: sure.
`a_far_plane_wall_pair_certifies_wherever_it_sits_in_the_box` is red under
`world-coordinates` (executed: FAIL at 18.8 s). It hard-codes `band_at(1e-12)`,
below 1.37e-12. The plan to move "the seven rows" to `EPS_MIN` when 9580
lands does not name this row.

**NOTE 4. Two premises still cite the old ε.** Confidence: sure that both
predate the move.
- The unit row (`work/oneround/the-march-keeps-…md`) still says "Landed
  without the re-posing, seven in-box rows near the least ε would trade
  today's instant refusal for a slow undecided one". That was measured at
  2e-13. At the admitted ε those seven plane × wall rows certify in world
  coordinates, as the lane's TRY found.
- `.config/nextest.toml` l. 31–34 still times the seven rows "ε 1e-9 …
  79.4 s, 25.3 s, 8.8 s" from before the ε move.

**NOTE 5. After the settle, the pair lane clamps and re-reads its residual,
but keeps the stop from before the clamp.** Confidence: unsure that it
matters. `pair.rs` `settle_crossing`. A crossing can refuse
`EndNotOnLocus` with stop `Target` and a residual past ε, once the clamp
into `q` has moved the state. This was true before the pass. Read.

**NOTE 6. The seven rows' list is still written three times, and the pass
moved each by hand.** Confidence: likely. The copies are `m5_pr7_ssi.rs`
`SEVEN_ROWS`, the inline `rows` in `nurbs_nurbs_section.rs`, and topo's
`ROWS`. The move to `EPS_MIN` will need all three again.

## Ask 1: my first report's findings, on this head

| Finding | Status | Evidence | Confidence |
|---|---|---|---|
| MAJOR 1, rustdoc gate (`cells.rs`, `implicit_chart.rs`, `certify.rs`) | FIXED | Same command on both heads (below): red at `fcb77e866` with 4 errors, green at `b948bdfd16`. `certify.rs`'s sentence now names `crate::implicit_residual` on the re-posed partner (read). I did not re-run the whole workspace pass. | sure |
| MINOR 1, keep at ε and arm at Kε | FIXED | `r-keep-1.5` red only on `a_state_just_past_eps_is_not_kept`, and `r-arm-1.9` red only on `the_refusals_arm_turns_at_k_eps`, at 1e-9, 1e-12 and 1e-6 | sure |
| MINOR 2, slab arms unpinned | FIXED IN PART | `r-slab-undecided-outside` and `r-slab-certain-refuses` are red on the slab row at three ε. The narrowing half is vacuous (MINOR 2 above). Class 6 is disclosed. | sure |
| MINOR 3, seven rows below the floor | FIXED (ε moved). The TRY disclosure is false (MINOR 1 above). | executed | sure |
| MINOR 4, R3 lane misdescribed | FIXED | body item 6 and deviation 5 corrected; issue filed (read) | sure |
| MINOR 5, second settle loop | FIXED | `pair.rs` goes through `march::settle_with` (Ask 3); `settle-keeps-last` now reaches it (read) | sure |
| NOTE 1, four off-anchor spellings | DISCLOSED and FILED | `an-off-anchor-reading-ends-four-ways-…md`, with citations | sure |
| NOTE 2, node width after the snap | DISCLOSED | figure half the worst case (NOTE 1 above) | likely |
| NOTE 3, `Straddle` misused | FIXED | `recourse.rs` doc now states the no-margin case; deviation 1 reworded (read) | sure |
| NOTE 4, meter blind to keep and stops | DISCLOSED | body item 5 | sure |
| NOTE 5, `SeedRefinementFailed` | DISCLOSED | body item 12 | sure |
| NOTE 6, write-back content unpinned | FIXED | m5 rows hold the carrier within 2ε of both moved surfaces (executed: pass at three ε) | sure |
| NOTE 7, partner in the anchor | FIXED | `r-anchor-no-partner` red only on `the_partners_origin_re_poses_exactly` at three ε | sure |
| NOTE 8, unit row `parked` | FIXED | `status: dispatched`, no `blocked_on` | sure |
| NOTE 9, fuzz reds | FOUND FILED | body item 16 cites the existing items (read) | likely |

The fix list's other items:
- 14 (`march.rs` cite, `off_domain` roster row): FIXED by reading. I did not
  plant `short-ignores-offdomain`.
- 15: NOT TAKEN, and the body says so.
- 16: FILED.
- 2, the wall row: FIXED. See Ask 4.

## Ask 2: do the new rows kill their mutants?

I applied my first read's runtime switches (`REVIEW_MUT`) to this head
cleanly (`git apply -3`), plus one new switch, `r-slab-certain-inside`. Each
mutant ran against every lib `^ssi::` row (261) at the default ε, 1e-12 and
1e-6:

| Mutant | Red at default / 1e-12 / 1e-6 | Killed by |
|---|---|---|
| `r-keep-1.5` | red ×3 | `a_state_just_past_eps_is_not_kept` |
| `r-arm-1.9` | red ×3 | `the_refusals_arm_turns_at_k_eps` |
| `r-slab-undecided-outside` | red ×3 | the slab row |
| `r-slab-certain-refuses` | red ×3 | the slab row |
| `r-slab-certain-inside` (new) | **survives ×3** | none (MINOR 2) |
| `r-anchor-no-partner` | red ×3 | `the_partners_origin_re_poses_exactly` |
| `r-margin-4` | red ×3 | `a_piece_past_the_margin_…`, `an_axis_read_about_zero_moves_nothing`, `the_partners_origin_…` |
| `settle-keeps-last` | red ×3 | 4 march rows, including both new ones |
| `settle-keeps-in-band` | red ×3 | 5 march rows, including the slab row |
| `settle-certain-in-band` | red ×3 | 5 rows, including `each_ssi_ending_is_its_decisions` |
| `ending-certain-unread` | red ×3 | `each_ssi_ending_is_its_decisions` |
| `r-box-nearest` | red ×3 | `a_snapped_box_holds_…` |
| `r-writeback-no-assert` | red ×3 | `a_write_back_that_rounds_panics` |
| `r-snap-skip` | red ×3 | `a_point_on_the_grid_writes_back_exactly` |
| `r-carrier-snap-skip` | passes the lib rows ×3 | lib rows only; my first read showed the far integration rows kill it |
| `world-coordinates` (far rows, default ε) | red | `nurbs_nurbs_section` seven rows, topo's `a_far_wall_pair_…`, m5 `a_far_plane_wall_pair_…` (1e-12). The m5 seven rows and topo's plane × wall row pass, as their docs now say. |

**Rows that pass for a reason other than their doc:**
- the slab row's narrowing half (MINOR 2);
- the wall row's choice of refusal (NOTE 2).

The keep, arm, margin and partner rows each test what their docs say:
- The keep row's stall sits at 1.2ε and its pass at 0.95ε.
- The arm row brackets Kε at 9.5ε and 10.5ε.
- The partner row places the origin 700 m out on x, which is past 1.5× of
  300.1. On y it sits at 820.7 / 519.7 < 2, so Sterbenz alone would make
  that axis exact, but the row's offset assertions catch the mutant anyway.

Unmutated, the 45 rows (the march, pose and endings unit rows, the five
seven-row tests, the far plane-wall row, the wall row and topo's two rows)
pass at each ε: 45/45 at the default ε, 1e-12 and 1e-6. That matches the
lane's 45/45.

## Ask 3: `march::settle_with`

**Stands (read).** `settle` is now `settle_with(residual, min-norm step)`.
The only parameters are the residual and the correction. Target, the
two-round stall, the cap of `SSI_NEWTON_ITERS`, `NotFinite` and
keep-the-lowest all live in `settle_with`, and the pair lane cannot change
them.

The pair lane passes a step over its three free coordinates, with zero in
the fixed one. That is the copy's old step, so its corrections are
unchanged. It also gains the march's finiteness check on `x`. Before, a
non-finite `x` was caught one read later, through a NaN residual.

`section.rs` `settle_by` keeps its own bracketed iteration. Its renderings
are now true:
- `Stall` is returned only when the next iterate falls outside the open
  bracket, which `mid_param` of adjacent floats gives.
- `Cap` is the 128-round count, and "spent its corrections" reads loosely
  but truly for it.

`SettleStop`'s doc states both meanings.

## Ask 4: the wall row

The claim holds at every ε (executed, NOTE 2):
- 1e6 m, sized from `SESSION_BOX_EXTENT`, at every ε;
- `CellBudget` at 1e-9 and 1e-6;
- `FloorUnresolvable { floor: Accounting, fault: BelowResolution }` at 1e-12.

Each refusal is right at its ε. The 1e-12 one is a true refusal for this
body: the accounting width ε / 1.13e6 = 8.8e-19 lies below the chart
parameter's resolution of 1.1e-16. A certification still fails the row.
Only the choice between the two refusals goes unpinned.

## Ask 5: the disclosures

The disclosures are true and, as far as I can find, complete, except for two
wrong statements:
- the TRY statement (MINOR 1);
- item 11's figure (NOTE 1).

Checked against the code (read):
- class 5, the two-round stall;
- class 1's extent, as the other review measured it;
- the meter's reach;
- class 6, the slab refusal (no suite row reaches it, as in my first read);
- items 10 and 12.

Missing classes: the pass changes no behaviour beyond the settle refactor.
`settle_with` keeps the pair lane's rule, plus a finiteness check that ends
on `NotFinite` one read earlier. The rest of the diff is tests, docs and
issues. I found no new class.

Natural geometry newly refused: none that I measured.
- Classes 5 and 6 need a start more than 2 cm off the locus, or a stall
  that no row reaches.
- Class 1 is refusal → refusal.
- The grazing poses certify on this head. The hazard there is in
  world-coordinate reading, which the head does not do.

## Ask 6: the TRY result

Not fair (MINOR 1). Grazing planes against the far wall refuse in world
coordinates at ε 1.4e-12 and 2e-12, at 900–990 m along any of the tried
directions. A steep plane at (990, 990, 990) refuses at 1.4e-12. The lane's
poses moved and scaled the pair, but tilted the plane only once, to
(0.3, 1, 1).

## Ask 7: defects the pass introduced

None found beyond MINOR 2 and the notes.
- **No rounding bound held at `f64`:** the pass adds no tolerance arithmetic.
  `on_the_moved_pair` compares against 2ε in a test.
- **Nothing deleted came back:** `git diff fcb77e866 b948bdfd16 | grep '^+'`
  finds none of `SSI_SETTLE_MAX`, `Readout`, `SettlingUnresolvable`,
  `DOMAIN_SCALE`, `PARTNER_SCALE`, `*_NOISE_ULPS` or
  `ImplicitForm::residual`, and `git grep` at the head finds none of the
  first three under `crates/`.
- **No new door:** the pass adds no door to `geom_core::running`.
- **No duplicate added to close a duplicate:** the settle copy was removed,
  not re-copied.

## Style (delta only)

I exercised Q1, Q2, Q3, Q4, Q5, Q6 and Q7. Q8 only in part: I read the
delta's changes to `march.rs` whole, along with `settle`, `settle_with`,
`SettleStop`, `push_boundary` and the march test module around the new rows.
The largest file the delta touches, `ssi.rs` (two roster entries), I read
only through its diff, not end to end.

1. **(Q3)** The slab row's narrowing assertion cannot fail while the cliff
   is at the first midpoint (MINOR 2). Sure.
2. **(Q3)** The wall row matches either refusal at every ε, while its doc
   assigns them by ε (NOTE 2). Sure.
3. **(Q5)** The PR body, the `SEVEN_ROWS` doc and topo's header promise "no
   measured hazard … uniformity" (MINOR 1). Sure.
4. **(Q5)** Item 11 gives "under 1.1e-13 m at 900 m"; the bound is two ulps
   (NOTE 1). Likely.
5. **(Q4)** The unit row's seven-row sentence and `.config/nextest.toml`'s
   timings were measured at the old ε (NOTE 4). Sure.
6. **(Q1)** The seven rows' list is still in three places, each moved by
   hand (NOTE 6). Likely.
7. **(Q1)** `settle_with` is one rule with two closures, which is the
   form I would have chosen. `settle_by` stays a separate iteration that
   shares `SettleStop` under a doc giving both meanings. That is what the
   fix list allowed. Sure that it is acceptable.
8. **(Q2)** `the_partners_origin_re_poses_exactly` branches on
   `march::mutant("world-coordinates")` inside a unit row, so the row asserts
   less under that mutant. It is the house pattern, but it means the row
   cannot report on `world-coordinates`. Unsure that it matters.
9. **(Q6)** The four deviations 5–8 are now filed with schedules. Each
   schedule says "measure first" or "only with a row", which matches the
   evidence. Sure.
10. **(Q7)** The roster entry `"march short of fit, missed off the wall"`
    duplicates its case's construction by hand in the roster's second table,
    the house pattern for that roster. Unsure.

## The run

No hosted gate exists for `b948bdfd16`. Run 50523713861 ("merge ref") has one
job, 155894518554, which fails by design:

```
##[error]PR #9607 conflicts with its base 'main' (mergeable_state: dirty), so GitHub has no merge ref for b948bdfd16… and CI created NO run for this push: no gate ok will appear.
```

That red is the conflict's, and the lane's merge of main is outside this
read. All the evidence above is from local runs.

## What I executed and what I only read

Executed, all release, at `b948bdfd16` with my switches inert unless named:
- **Rustdoc**, the geom-brep part of the doc gate's workspace pass
  (`RUSTDOCFLAGS="-D warnings -A rustdoc::private_intra_doc_links" cargo doc
  -p geom-brep --no-deps --document-private-items --keep-going
  --all-features`), on clean source:
  - at `b948bdfd16`: exit 0;
  - at `fcb77e866`: 4 unresolved links and "could not document `geom-brep`".
- **45 rows**, unmutated, at three ε: 135 of 135 pass.
- **15 mutants × 261 lib `ssi::` rows × 3 ε**: 45 runs, table above.
- **`world-coordinates` over the 7 far rows** (default ε): 3 red.
- **Grazing probe**: 50 pose × ε cases, unmutated and under
  `world-coordinates`.
- **Grazing row**: unmutated PASS, `world-coordinates` FAIL.
- **Sharper slab row**: under none and 3 slab mutants.
- **Wall-row probe**: at three ε.

Not executed:
- the whole doc gate (other crates, extra roots);
- slow rows beyond the 7 far rows;
- geom-brep and topo `--profile ci`;
- sweep, step-import, editor-core;
- the Python suite;
- the tallies;
- `short-ignores-offdomain`;
- anything on the merge base.

Only read:
- `settle_with` and `settle_by`'s renderings;
- the PR body's disclosures against the code;
- the issue files the pass filed;
- `recourse.rs`'s `Straddle` doc;
- `certify.rs`'s sentence;
- the `off_domain` roster row.

## Rows the lane can lift

In `crates/geom-brep/tests/m5_pr7_ssi.rs` (it uses the file's
`wall_from_cols`, `certifiable_cols`, `wall_domain` and `band_at`):

```rust
/// **A plane grazing a far wall certifies, read about the pair's own
/// point.** A plane tilted toward the wall's own normal, through the
/// wall's middle, with the pair moved by `(0, d, d)` at the admitted ε:
/// re-posed, each certifies one branch whose carrier lies on both moved
/// surfaces within 2ε. Read in world coordinates the far rows refuse
/// `TubeNotOneArc`, undecided, after about 30 s. Red under
/// `world-coordinates`.
#[test]
fn a_plane_grazing_a_far_wall_certifies_read_about_its_own_point() {
    let n = Vec3::new(-0.3, 1.0, 0.1);
    let n = n / n.norm();
    let a = Vec3::new(1.0, 0.0, 0.0);
    let u = (a - n * a.dot(n)) / (a - n * a.dot(n)).norm();
    for (eps, d) in [(1.4e-12, 900.0), (2.0e-12, 990.0)] {
        let off = Vec3::new(0.0, d, d);
        let wall = wall_from_cols(certifiable_cols()).map_points(|p| p + off);
        let at = Surface::Nurbs(std::sync::Arc::new(wall.clone())).eval(0.5, 0.5);
        let plane = Surface::Plane { frame: geom::Frame::new(at, n, u) };
        let dom = SsiDomain { center: at, ..wall_domain() };
        let out = ssi::plane_nurbs_ssi(&plane, &wall, dom, band_at(eps))
            .unwrap_or_else(|e| panic!("ε {eps:e} at {d} m: expected certified, got {e:?}"));
        assert_eq!(out.branches.len(), 1, "ε {eps:e} at {d} m");
        let b = &out.branches[0];
        for t in [0.1, 0.5, 0.9] {
            let q = b.carrier.eval(b.params.0 + (b.params.1 - b.params.0) * t);
            let on_plane = geom_brep::implicit_residual(&plane, q).abs();
            let on_wall = wall.project(q).best.expect("the foot").distance;
            assert!(
                on_plane <= 2.0 * eps && on_wall <= 2.0 * eps,
                "ε {eps:e} at {d} m: {on_plane:e}, {on_wall:e}"
            );
        }
    }
}
```

In `ssi::march::tests`, beside the lane's slab row (it uses that module's
`Cliff` and `unit_ctx`):

```rust
/// **The slab bisection narrows onto a cliff off its first midpoint.**
/// The cliff at `x = 0.3`: the first midpoint, ½, lies past it and stalls
/// at 20ε (past K·ε), which is read as outside, so the bracket's high end
/// comes down and the end lands within a bisection below 0.3. Red under
/// a sign-certain stall read as inside, or as a refusal.
#[test]
fn the_slab_bisection_narrows_onto_a_cliff_off_its_first_midpoint() {
    let band = Band::new(1.0e-9, 1.0e-8).unwrap();
    let e = band.zero();
    let ctx = unit_ctx(band);
    let mut states = vec![[0.0, 0.0, 0.0]];
    let sys = Cliff { at: 0.3, past: 20.0 * e };
    let r = push_boundary(&sys, &mut states, [0.0; 3], [1.0, 0.0, 0.0], &ctx, |_| true);
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(states.len(), 2, "the end is pushed: {states:?}");
    let x = states[1][0];
    let step = 0.5_f64.powi(i32::try_from(SSI_SLAB_BISECTIONS).unwrap());
    assert!(x <= 0.3 && 0.3 - x <= step, "the bracket narrows onto the cliff: {x:e}");
}
```

The new switch, in `push_boundary`'s match, before the sign-certain arm:
`Err(u) if u.certain() && mutant("slab-certain-inside") => lo = m,`.
