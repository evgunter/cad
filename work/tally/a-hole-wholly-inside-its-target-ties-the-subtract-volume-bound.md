---
id: a-hole-wholly-inside-its-target-ties-the-subtract-volume-bound
kind: issue
title: The tour's cut plate certifies no leaf of its real study (±0.05 mm, 512 leaves), where the uncut plate certifies 211
status: closed
opened: 2026-10-03
closed: 2026-12-26
priority: P1
cost: M
branch: tally/cut-plate-study
---


Found by SHOW's `the-plate-document-never-cuts-its-holes`, re-authoring
the tour's two-hole plate in its natural spelling.

## What

`demos/tour/src/plate.rs` `cut_plate`: an 8 × 4 × 1 mm blank, two
full-depth hole extrudes (r = 1.25 mm, at x = ∓`half_spacing`), each
subtracted by a `Boolean(Subtract)` with its flush caps declared
(`find_flush_candidates` → `declare_node`). At `f64` it builds, and the
Monte-Carlo lane answers over it (512 samples, the same web population
as the uncut study). The certified lane certifies NO box of it:

- `demos/tour/src/tolerance.rs` `cut_wall` (the live wall probe): the
  whole box at `1e-9` of the study, one leaf — `stackup` refuses
  `NothingCertified`, `0 certified`. The study's uncut document
  certifies that same box whole (asserted beside the wall).
- The real study (±0.05 mm, σ = 0.01 mm), 512 leaves: 0 certified, 512
  refused at the budget; the uncut document certifies 193.

## Cause, measured

A shape-report replay of the cut plate's whole box at
`Sym<Interval>` (`geom_core::sym::report`, the
`m10_8_harness::over_band_set` reading), the drive's own dials:

| box (fraction of the study) | over the band |
|---|---|
| `1e-3` | the first cut fails in the join: `Euler(Certification(Escalated { check: EndpointStart }))`, `carrier_endpoint_start` `[0, 8.0e-7]`, form `sqrt(?a + ?b + ?c)` over frozen atoms (1200 forms frozen) |
| `1e-6` | `point_in_arc_loop_conic_disc` `[-1.12e-9, 1.12e-9]` 6/114; `volume_backstop_violation` `[-1.39e-11, 1.39e-11]` 2/4 |
| `1e-9` | `volume_backstop_violation` `[-1.39e-14, 1.39e-14]` 2/4 |
| `1e-12` | `volume_backstop_violation` `[-1.55e-17, 1.54e-17]` 2/4 |

The enclosure is symmetric about zero and shrinks linearly with the
box: the margin is IDENTICALLY zero. Each hole lies wholly inside the
blank, so `vol(A ∖ B) ≥ vol(A) − vol(B)` holds with equality — one of
each cut's two bounds, hence 2 of 4. `boolean/ops.rs` `Posture::read`
reads a padded margin `Held` only when its lower end is certified
`Zero | Positive`, so a straddling tie is `Open` at every width, and
the symbolic tier does not discharge it (the volumes are flux sums
over forms the term budget freezes; 3700 forms frozen at `1e-9`).

This is the certified-scalar face of the family
`a-settled-declared-coincidence-crosses-a-tight-volume-bound.md`
names ("∖ ≥ A − B when B ⊂ A"): there the f64 result crosses the tie
by a settled gap; here nothing crosses it, and the interval lane
cannot say so on any box. Every hole, pocket or bore SUBTRACTED by a
tool that lies wholly inside the part is this shape. A hole sketched
as an inner loop of the part's own profile never reaches the bound
(no boolean): the same plate as one extrude of a profile with two
`LoopProgram::Circle` inner loops certifies the `1e-9` whole box
(and whole boxes up to `1e-2` of the study), and its wider frontier is
`work/profile/inner-loop-circles-bound-the-plate-study-at-arc-span.md`.

## A tool that overshoots refuses too, elsewhere

Measured by the PR 3922 review: hole extrudes at z = −0.5 mm, 2 mm
deep (no flush pair, so B ⊄ A and this bound is slack) still refuse
the `1e-9` whole box, `FlipCrossing` with `chart_bound_outer_span`
diverging 0 → 2 on both boolean nodes — a second certified-lane
frontier, independent of this tie, filed as
`work/charttail/an-overshooting-subtract-flips-chart-bound-outer-span-over-a-tiny-box.md`.
Overshoot is not the plate's spelling (its holes are its depth); it is
evidence that clearing the tie alone would not certify a cut part.

## The tie left the operation path; the wall stands (2026-10-27)

PR 5842, under `[ev]` PR 5780 (the boolean's volume relations are a test oracle, `topo::test_support::volume_relations`), deleted the volume backstop, so `volume_backstop_violation` no longer decides anything and the tie above cannot refuse a leaf. The wall stands anyway: `demo-tour certified`, built `--release` on that PR's head, still prints `wall 1 — … over 1e-9 of the study: REFUSED TYPED, Ok(Receipt { certified: 0, refused: 1, splits: 0 })`, and the real study's cut plate was not re-run. Some other decision refuses the `1e-9` whole box now; which is not measured. The shape-report replay above (`m10_8_harness::over_band_set` at `Sym<Interval>`) is the instrument to find it.

## Re-banded P1 (2026-11-25)

The tour's plate document waits on this row
(`reachhold/the-plate-document-never-cuts-its-holes`), which Ev raised to
P1, and a blocker carries the band of what waits on it
(`work/README.md`, Priority).

## The 1e-9 whole box certifies; the real study does not (2026-12-14)

Measured by SCALAR's PR 9203 (`one-foot-on-a-carrier`, the one admission of a carrier's foot, `geom::one_foot`), with `demo-tour` built at `ci-tour` on that PR's head and on PR 9200's head `7cb76104f`, the default ε:

1. **The `1e-9` whole box certifies, with the study's web.** At 9200's head the cut plate refuses it as before (`Receipt { certified: 0, refused: 1 }`, the one leaf's refusal the leaf budget). On 9203's head it certifies (`certified: 1`). The stackup over it reads the cut part's web as `[0.599999999840, 0.600000000160]` mm, the uncut study's `[0.599999999840, 0.600000000160]` mm over the same box. It contains the `f64` web at the nominal, `0.600000000000` mm, which is the study's nominal bit for bit. `demos/tour/src/tolerance.rs` `cut_wall` now pins these, in place of the wall probe.
2. **The decision that moved is `curve_carrier_gap`.** It is `geom::Foot::on_carrier`'s gap at a carrier's foot, decided in the band's zero. The instrument was the shape report (`geom_core::sym::report`) around the drive's one leaf at `Sym<Interval>`, over-band predicates counted:
   - **9200's head:** two predicates are over the band. `curve_carrier_gap` has 24 of its 140 reads over, with enclosures within `[0, 1.768e-3]` m. `period_near_mark` has 86 of 850, `[-2.16e-10, 2.16e-10]`.
   - **9203's head:** only `period_near_mark` (86 of 850) is over. All 140 `curve_carrier_gap` reads decide.
   - **Reading the numbers.** `1.768e-3` m is `r·√2` for the holes' `r = 1.25` mm, the chord from a half-turn window's middle to its end. The foot whose gap was read had stayed at its seed, in the window's middle, where the old `Curve3::polish` Newton step was kept only when the next gap was decided smaller. 9203's foot is the proved bracket at `Interval` (`one_foot::search`'s proved path), admitted through `decide_admit`.
   - **Not measured:** the caller of `on_carrier`.
3. **The real study does not move.** ±0.05 mm, σ = 0.01 mm, 512 leaves, parallel: **0 certified**, 512 refused, every refusal the leaf budget (`Budget(Leaves { max_leaves: 512 })`, 511 splits); the stackup refuses `NothingCertified`. The uncut study certifies 211 at this budget (the tour's stop 1).

This row stays open. The tour's plate document waits on the real study (`reachhold/the-plate-document-never-cuts-its-holes`), and that study still certifies nothing.

## What is left (2026-12-24, tracker clean-up)

The volume tie the id names is gone (PR 5842) and the `1e-9` whole box certifies (PR 9203), so "What" and "Cause, measured" above are history. The live defect is item 3 of the 2026-12-14 section: the real study certifies nothing. The last measurement had `period_near_mark` as the one predicate over the band.

## The study's box certifies whole where the two radii differ (2026-12-26, DEMOS)

Measured on `cut_plate` with one-leaf drives, default ε, `ci-tour` profile:

- **Equal radii, as the scene draws them.** From 1e-3 to 1e-1 of the study
  each leaf is `Parted` at a choice of the second `Subtract`
  (`PartedAt::Choices`, step 10). `certified_range` over `hole_a_r` alone
  proves nothing on either side, and where it proves a difference the turned
  choice is `topo::RimWedgeRead::Radius`, from Zero to Positive: the build
  compares the two bores' radii and records that they are equal.
- **`hole_b_r` drawn at 1.15 mm.** The whole real study (±0.05 mm, σ =
  0.01 mm) certifies in one leaf.
- **`hole_b_r` drawn at 1.20 mm.** Half the study certifies in one leaf. The
  whole refuses at the web's assertion, as it should: the web is drawn 0.15 mm
  over its floor there, and the study swings it by 0.16 mm.
- **The spacing alone, radii equal and held.** The proof runs from where the
  web's floor stands to where the wall reaches the plate's end
  (`demos/tour/src/tolerance.rs`, `spacing_range`).

So what is left of this row looks like one recorded coincidence, two radii
that are equal only as drawn, and not width. Why the second cut compares the
two bores' rims at all was not traced.

## Closed: the cut plate certifies what the uncut one does (2026-12-26)

Measured on main at `6a5a659ed20` and with the fix, `ci-tour` build, the default ε:

| | main | with the fix | the uncut plate |
|---|---|---|---|
| ±0.05 mm, 512 leaves | 0 certified | **215 certified, 297 refused** | 215 certified, 297 refused |
| largest box that certifies whole | between `1e-6` and `1e-3` of the study | `0.625` of the study (refused at `0.64`) | `0.625` (refused at `0.65`) |
| time for the 512 leaves | 380 s | 385 s | 73 s |

`0.625` is where the web first meets its asserted floor (`demos/tour/src/plate.rs`, `CERTIFIABLE_FRACTION`). `demo-tour certified` holds the cut plate to it whole at ε = 1e-6, 1e-9 and 1.37e-12.

**What refused it.** `period_near_mark` was not the cause. It is still over the band on the study's box (92 of 1,377 reads), inside questions that answer past it. On main, of the 512 leaves:

- 297 stopped on the web's assertion, as the uncut plate's do;
- 48 were refused as parted, and 167 as a flip of `RimWedgeRead::Radius` from Zero, all at the second cut.

The two holes have one nominal radius. The second cut's glue door (`boolean::verify_distinct`) asks whether the first hole's rim, on the drilled plate's cap, is the second hole's (`rim_wedge::shared_rim`, `same_circle`). The centres stand 3.1 mm apart, so every member answers no. But the radii were read first and stayed on the node's record: Zero at the nominal, undecided or of a definite sign over a leaf (`±6e-5` m over the whole study). A leaf whose record differs from the nominal's is refused, and no split of it helps.

**The fix.** Whether two circles are one is one question now (`geom_core::ladder::ask_identity`, `RimWedgeRead::OneCircle`), and the record holds its answer alone, as ERROR-DESIGN E6 asks of a reader that tries readings in turn. Nothing else over the study's box stays open but the assertion.

**Pinned** by `a_plate_whose_two_bores_share_a_nominal_radius_certifies_whole` (`editor-core`), `whether_two_circles_are_one_records_what_every_member_records` (`topo`) and the tour's `tolerance::cut_wall`, which certifies the whole box at `CERTIFIABLE_FRACTION` of the study. The cut the DEMOS section above did not trace is this one.
