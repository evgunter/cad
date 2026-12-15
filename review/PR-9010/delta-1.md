# Delta read of PR 9010's fix pass (`pads-deleted`)

Frozen head `d2e8fcd25e305702a8f01cc268914b863d534eb9` (`git rev-parse HEAD`
printed it before anything ran). First review read `1ef47085bec4`
(`review/PR-9010/report.md` on `oneround/review-pads-deleted-fd9745ef`).
Fix list `briefs/pads-deleted-fix-1.md`. Own target dir, `Compiling
geom-brep` seen before each mutant run. No `analysis/` branch read.

Context the fix list does not carry: item 2's stop fired (ten of
nineteen sites over the floor), and the orchestrator ruled at 00:29Z
(`work/oneround/log.md`, "PR 9010: the stop fired"): the ten keep main's
charge, one design row for them, the unit is the nine that fit. I judge
the pass against the fix list as amended by that ruling.
`torus.rs`, `cones.rs`, `cone_torus.rs`, `circle_torus.rs`,
`curve_face/pose.rs`, `ssi.rs`, `topo/src/solid_contain.rs`,
`tests/conic_sizes_are_decided.rs` and two gate count files are now
byte-identical to main (they left the PR's diff).

## VERDICT: MERGEABLE-AFTER

1. **Merge main and re-run.** The head conflicts with `origin/main` at
   `e31ee4e302` in four files: `curve_pair/pose.rs`, `implicit.rs`,
   `scripts/gates/bare-rounding-sites.tsv`, and cpair's window-oracle row
   (`git merge-tree --write-tree HEAD origin/main`). The merge also takes
   main's clevis fix `42fc0310e3f`, which the closure red needs.
2. **Write item 3's obligation where the re-posing will read it.** Add one
   line to the coaxial tube's row in
   `world-difference-chains-exceed-the-admission-floor-at-the-diagonal.md`:
   audit #17 refuses only because main's charge overflows (`d = inf`, so
   the floor is `inf` and the margin is NaN). So the site's re-posing has
   to bring a size-read refusal with it, and
   `the_audits_open_sites_refuse_past_the_range` goes red without one.
   Also say in the PR body why no size-read refusal was added (see
   "Item 3" below): the body says nothing about audit #17 at all.
3. **Item 6, the skew term.** `along_b`'s `16ε·(sa + |k|·sb)` is kept
   "as main has it", and no row goes red without it (demonstrated below).
   Either add a row that does, or move the term to the ten's design row.
   Its own table line puts it at about 6 F, and it is the same shape as
   the ten.

## Per item

- 1 (M1) **FIXED**, sure. Main's charge is back at `torus.rs:726`. The row
  `torus_gap::sphere_gap_reads_no_wrong_side_at_the_least_eps` is green;
  with the charge set to `T::zero()` it is red ("a gap of 1.3e-13 m
  (inside ε) read definitely apart"). The re-posing is filed in the
  design row (the ruling's form, not a P2 row), with the reviewer's pose
  and figures.
- 2 (the table) **FIXED**, sure. The table is in the body: 22 lines, each
  marked measured or argued. The stop fired and the orchestrator ruled.
  The ten are filed together as
  `world-difference-chains-exceed-the-admission-floor-at-the-diagonal`.
- 3 (M2) **FIXED by restoring main, with the stated deviation**, sure.
  See "Item 3" below. "reads finite margins and builds" is gone from the
  body. There is no other audit site this unit touches now (the audit
  file equals main), and the body does not say so.
- 4 (MINOR 5) **FIXED**, likely. `pads_at_the_least_eps.rs` has six rows.
  Each of them reads a definite answer at least once (probe below), so
  none passes by refusing everything. The wrong-sign mutant on the
  cylinders' discriminant and slope reds
  `crossing_cylinders_at_the_nest_levels_escalation_edge_refuse` (1 of 79
  matching rows). `seg`'s property row now reads both `fine_band()` and
  `least_band()`. Caveats: NOTE 1 below.
- 5 (P8, P3) **FIXED** (measured, in the body, not in the tree), unsure:
  read only. The profile pose was restated in the box, and the foot's
  charge decides nothing at 1e-12. `RayHit::pair` was 18 of 18 right
  against main's charge, which is the charge that stays.
- 6 (MINOR 4, Style 12, 13) **PARTLY DONE**, sure. The `up` lifts and
  `up` itself went under table line 20. `along_b`'s doc no longer says
  "raised past its rounding". `the_bend_term_bounds_its_real_value` went.
  `2ε·|m|` keeps its row. The skew term is **NOT DONE**: it was kept with
  no row (verdict item 3).
- 7 (MINOR 1, NOTE 3, Style 11) **FIXED**, sure. The gate prints "768
  sites, 262 in production". The tsv sums to 262 prod / 506 test on the
  head against 272 / 507 on merge base `991ad00ba9`, and the row deltas
  match the body. The `harmonic_roots_as` 4u is stated (table line 13).
- 8 (MINOR 2, Style 9) **FIXED**, sure. `past` is in the hit list and on
  certread's row, with the no-home note.
- 9 (docs) **FIXED or moot**, sure. `Iv`'s doc and `Cell::new`'s doc are
  rewritten; `Cell::new` now states that the end's own value is the
  extreme. `BRACKET_SEED` has a `const` assertion. `fine_band`'s
  "`10⁶` m" is true again, because the restored seg family draws to
  `10⁹` m. The `st_coaxial_tube_floor` suffix is moot: `torus.rs` equals
  main, where every sibling `_floor` is back.
- 10 (Style 4) **moot**: `solid_contain.rs` equals main.
- 11 (Style 6) **FIXED by restoration**, unsure. Main's segment charge and
  its note "with the foot's charge cut to a sixteenth, the second family
  reds it" are back. I did not re-run that mutant.
- 12 (Style 2) **FIXED**, sure. Line 446 of
  `site-rounding-charges-owed-a-re-posing.md` has the corrections, and the
  unit row strikes what did not go.
- 13 (NOTE 4) **FIXED**, sure (in the body). The new origin row
  `a_wall_point_on_the_partner_at_the_origin_is_bracketed`: read only.
- 14 **FILED**: `work/inside/no-row-reads-the-reach-margins-rounding-terms.md`.
  15 **FILED**: `work/green/main-red-a-node-is-listed-and-carried-to-at-every-scale-refuses-at-1e-12.md`,
  and both inherited reds are named in the body.
  16 **FILED**: `work/germ/circle-sphere-rows-restate-the-root-slack-by-hand.md`.
  `work.py lint` passes.
- NOTE 5 **NOT TAKEN**, with the orchestrator's reason. The body says
  where the battery lives.

## Item 3: does the deviation hold?

**Yes, for this head.** Main's coaxial charge is back
(`torus.rs:583`, `s + rounding_charge(ring.size() + radius.get() + d)`).
`Vec3::norm` is the naive `sqrt(norm_squared)`, and `Ring::size()`
includes `R + r`. So every intermediate of `cut` that can overflow
(`d`, `d + r`) makes the charge's argument overflow too. The floor is
then `inf` and the margin is NaN, which escalates as `Invalid`. I found
no pose where `cut` is wrong and the charge is finite. Main's audit
block is back verbatim and is green on the head.

**What goes wrong without the refusal (DEMONSTRATED).** Drop only the
tube's charge (`583: s`), which is what the site's re-posing will do.
The audit row then goes red with M2's wrong answer:

```
CAD_TOLERANCE_EPS unset; cargo nextest run --profile ci -p geom-brep --test all \
  -E 'test(/torus_gap::|pads_at_the_least_eps|conic_sizes_are_decided/)'
FAIL conic_sizes_are_decided::the_audits_open_sites_refuse_past_the_range
  a coaxial sphere crossing a torus past the range escalates its pose:
  Ok(Built(PairSection { pose: SphereTorus(... radius: 1.5e308 ... ring: (1.7e308, 1e308) ...
16 run: 15 passed, 1 failed
```

So the size-read refusal is owed when the charge goes, not before. Today
the row guards it. But no tracker text says so: grep finds no
"audit"/"past the range" in the design row or the unit row (verdict
item 2).

## New findings from the delta

- **MINOR 1 (DEMONSTRATED).** `window.rs` `along_b`'s skew term has no
  row. With `16.0` replaced by `0.0`, geom-brep's `ci` set gives 2,861
  passed at the default ε and at 1e-12. At 2e-13 it gives the same 44
  reds as the unmutated head, which also gives 44 at 2e-13 (the suite is
  not built for that ε). This is item 6's open term. Its table line (≈ 6 F,
  "argued") is the shape of the ten.
- **NOTE 1 (BY-INSPECTION).** `pads_at_the_least_eps.rs`'s module doc says
  "Each row states a pose with its centres at opposite corners". Only the
  two cylinder rows and the sphere × cone row do that. The coaxial-torus,
  apex-on-torus and cylinder × cone rows are local to one corner (the
  coaxial row has `q = 0` exactly). Also, `CLEAR = 5Kε` puts every
  non-cylinder pose four bands past the escalation, so those rows catch
  gross errors and cannot see a floor-sized rounding. Since those sites
  keep main's charge, this costs nothing today. The doc should say what
  the rows do. Q5, likely.
- **NOTE 2 (BY-INSPECTION).** `a_cones_apex_by_a_torus_across_the_box_reads_off_it`
  decides "on" with `format!("{s:?}").contains("ApexContact")`. If the
  variant is renamed, the row can no longer go red. Q3, likely.
- No door was added to `geom_core::running`, and no `geom-core` file is in
  the PR diff. No new rounding charge was written: the delta's added
  `rounding_charge` calls are main's lines restored (`seg.rs`
  `segment_clear_of_circle`, `torus.rs`).

## Class moved (Q4 of the brief)

Main and the head now differ only at the nine fitting sites and the
bracket seed. I ran no battery of my own. The rows above and the
reviewer's measured families now read main's charge. The bracket's new
`None` (a point within `2⁻³¹` of the window's narrower side, or an
infinite side) is stated in the body. I found no unstated moved class.
Read only.

## Style (delta only)

Questions exercised: Q3 (each new row checked for a definite read; the
probe output is below), Q4 (docs of restored and deleted sites), Q5
(module doc, NOTE 1), Q6 (the item 3 deviation, judged above; the skew
term's "kept as main has it", MINOR 1), Q8 (`pads_at_the_least_eps.rs`,
the largest file the delta adds, read end to end; `torus.rs` read around
both sites). Q1, Q2 and Q7: nothing new beyond NOTE 2.

Probe of the six rows' reads (temporary `eprintln!` in `read`, reverted):
coaxial Apart/Cross; apex built/built; cyl × cone Apart/Cross;
sphere × cone Apart/Cross; nest-edge Refused/Refused (the row asks for a
refusal); square cylinders Touch/Apart/Cross.

## The run (CI `48913694353`, closure `48913694404`, frozen head)

- `test (kernel)` green: 3,764 at the default ε, then 3,647 and 3,647 at
  the two further ε, plus doc rows. Topo is out of scope now, because
  `solid_contain.rs` equals main.
- `slow set` red: one row,
  `curve_pair::pose::window::oracle::a_window_reading_the_dense_distance_contradicts_is_pinned_red`.
  It is main's, held by
  `work/green/main-red-the-window-oracles-pinned-red-reads-radius-as-a-size.md`
  (the reviewer reproduced it byte-identical on the base). `gate ok` is
  red through it alone.
- `closure tests` red: `pncad::all
  the_north_star_audit_has_a_row_for_every_tour_stop`, main's clevis
  red, fixed on main by `42fc0310e3f`, which is not an ancestor of the
  head. The merge in verdict item 1 takes it.
- lint, tools and mesh are green.

## Executed / read

Executed on the head: the nine named rows (green); the probe of the six
least-ε rows; mutants (sphere_gap charge → row red; coaxial charge →
audit #17 red with a wrong build; cylinders' discriminant and slope pads
with the wrong sign → nest-edge row red; skew `16ε` → 0 → nothing red at
three ε); geom-brep `ci` at 2e-13 unmutated (44 red, the baseline); the
bare-rounding gate; tsv sums on the head and the base; `work.py lint`;
`git merge-tree` against current main; the hosted job lists and failing
logs.
Read only: item 5's two measurements, the bracket row, the ruled-cone
deletions, the census and certread edits, and the restored seg family's
mutant claim.
