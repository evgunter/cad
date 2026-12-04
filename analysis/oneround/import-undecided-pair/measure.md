# ONEROUND import measurements (measure lane) — M1 and M2

Tree: `origin/main` at `636e5bdfce48ef87c17d804d4e7354f24812c9e1`, worktree
`/root/.local/share/cad-work/oneround-impmeasure` (`~` is `/root` here; detached, nothing committed, left in place; target dir removed).
Run tolerance as read from `Tol::witness()` with no `CAD_TOLERANCE_EPS` set: **ε = 1e-9 m, K = 10** (RUN).
Marks: RUN = executed here and read off the output; READ = read in the source. Local build, not hosted CI.
Commands (RUN):
- `CARGO_TARGET_DIR=/home/user/oneround-impmeasure-target CARGO_PROFILE_DEV_OPT_LEVEL=1 local-scripts/with-build-slot.sh --hold 3600 -- cargo build -p step-import --example orm_posts --example orm_census`
- M1: `target/debug/examples/orm_posts <outdir>` (and once more with `ORM_KEEP_BOTH=1`)
- M2: `target/debug/examples/orm_census <file>`, one process per file, over `git ls-files | grep -iE '\.(step|stp|p21)$'`

Instrument: eprintln and pure readings (`Decide::sign_within`, never the recording funnel; no
mutation) in `crates/step-import/src/one_record.rs`, plus two example drivers. Patch kept at
`/root/.local/share/cad-work/oneround-impmeasure-scratch/instrument.patch` (applied, uncommitted, in
the worktree); logs beside it (`m1final/`, `m2c/`, `m2_1e-6/`, `m2_1e-12/`, `m2_plain/`, exports `m1final/posts_s*.step`).

## M1 — the kernel's own export of a "two posts" body

Body (RUN): base `[0,4]×[0,2]×[0,1]`, post A `[0.5,1.5]×[0.5,1.5]×[1,2]`, post B
`[2.5,3.5]×[0.5,1.5]×[1,2+s]`. Each box is `profile::Open…line_to` → `ConstructedProfile::validate`
→ `sweep::extrude(Distance)`; the solid is `topo::union(union(base, A), B)`. No test-support door.
Export `step_string(.., &StepOptions::default(), tol)`; import `import_step(.., &ImportOptions::default(), tol)`.

Native build, identical at all four s (RUN): Ok, 1 solid, 16 faces on 16 surface records;
the two tops wear **2 records** and share **no edge**. Export Ok at all four: 16 `PLANE`,
16 `ADVANCED_FACE`, `UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.0E-9)…)`.

| s | top gap the stage read | import at default options (verbatim) |
|---|---|---|
| 0 | 0e0 → Zero | Ok solid, eps_in=1e-9; 16 faces, 13 records; tops on **1** record (join: kept #221, joined #329, moved_by=0e0) |
| 0.5ε = 5e-10 | 5.000000413701855e-10 → Zero | Ok solid; 16 faces, 13 records; tops on **1** record (moved_by=5.000000413701855e-10; both imported tops at z = 2 exactly) |
| 5ε = 5e-9 | 4.999999969612645e-9 → InBand | **Err** `Interpretation { id: 329, refusal: Ambiguous { reading: "step_one_record", gap: 4.999999969612645e-9, k: 10.0, run_eps: 1e-9 }, file: FileCoincidence { eps_in: 1e-9 } }` |
| 50ε = 5e-8 | 5.000000014021566e-8 → Apart | Ok solid; 16 faces, 14 records; tops on **2** records, step kept |

Its rendered message (RUN, verbatim): "step import: entity #329: the distance 4.999999969612645e-9 m
(step_one_record) lies in the band the file is read at (from the larger of its declared ε_in = 1e-9 m
and this run's tolerance 1e-9 m), where it is undecided whether the two are one. Recourse: re-export
the file, or, if this distance is intended, import with ε_in below 4.999999969612645e-10 m (re-export
with a smaller declared uncertainty, or pass the override) and tighten the tolerance below
4.999999969612645e-10 m, or, if it is not, import with ε_in ≥ 4.999999969612645e-9 m".

At 5ε the instrument's extra readings (RUN): group #329 reads Zero against no other record of
the solid facing its way (two candidates: #221 InBand, the base's top Apart); its face shares
0 edges and 0 vertices with #221's faces. That is the case the design question describes.

Every row also reports two joins at moved_by=0 (#369 onto #261, #408 onto #300): the posts' side
walls at y = 0.5 and y = 1.5, exactly coplanar by my choice of extents. They are the 16 → 14.

ε_in override on the 5ε file (`ImportOptions::eps_in`, RUN):
- Tighter, 1e-12 and 1e-10: the same `Ambiguous` refusal; the band stays zero=1e-9, escalate=1e-8 (floored at the run's ε).
- Looser, 2e-9: the same refusal; band zero=2e-9, escalate=2e-8.
- Looser, 1e-8 and 1e-6: Ok; the tops are joined onto one record, moved_by=4.999999969612645e-9, both imported tops at z = 2.

Extra, not asked (RUN): with the instrument's `ORM_KEEP_BOTH=1` switch (the InBand arm acts as
Apart, unconditionally; not the conditioned rule in question), the 5ε file imports Ok at default
options and at ε_in 1e-12, 1e-10, 2e-9: 16 faces, 14 records, tops on 2 records at z−2 = 0 and
4.999999969612645e-9. The other three rows print the same as without the switch.

## M2 — corpus files reaching the InBand arm

Corpus (RUN): every tracked `*.step`/`*.stp` (no `*.p21` exists): **119 files** — 100 under
`crates/step-import/tests/fixtures/` (incl. `wild/`, `freecad/`, `occ*/`), 19 under
`crates/step-export/tests/fixtures/`. PR 7074's "91 files" was the same walk at an earlier tree
(READ, PR body); I found no committed census tool (`git log --all -S'91 files'` did not finish in
120 s and was stopped), so the corpus is the tracked set today.

| figure (default options, ε = 1e-9, K = 10; RUN) | files |
|---|---|
| corpus | 119 |
| import today | 102 (100 solid, 2 wireframe) |
| refuse today | 17 (0 panics) |
| refused at `STEP_ONE_RECORD` | **0** |
| reached the stage (`one_record` entered) | 110 (100 solid imports + 10 that refuse later) |
| did not reach the stage | 9 (7 refuse earlier; 2 wireframes have no shell) |
| ≥ 1 InBand reading among the readings the loop takes | **0** |
| ≥ 1 InBand reading among ALL pairs (incl. those the loop skips) | **0** |
| the case in question (InBand, no Zero anywhere, no shared edge) | **0** (no file names) |
| InBand candidate standing before a Zero one (refused only by order) | **0** |

Readings behind the zeros (RUN):
- The loop took 3528 readings: plane 34 Zero / 556 Apart; round 34 Zero / 2904 Apart;
  959 round pairs gave no gap (two kinds, or no reach) and were not read.
- All pairs of same-facing groups on two records, read on each shell before any join:
  plane 41 Zero / 666 Apart / 0 InBand; round 34 Zero / 4255 Apart / 0 InBand / 1291 no gap.
- 27 files have at least one reading; 9 have at least one Zero join (`c0-knot/c_prism`, `freecad/fuse_boxes`,
  `iso-rect/{cross,tee,xsplit}`, `wild/adafruit/{64_Halfsize_Breadboard,805_slide_switch}`, `nist_ftc_09`, `TAIL_TURBINE`).
- Distance from the band: the largest Zero gap is 8.67e-19 m (8.7e-10 of the band's zero); 30 of 34
  plane Zeros and all round Zeros are exactly 0. The smallest Apart gap is 2.0× the band's upper edge
  (`wild/adafruit/931_OLED_128x32_I2C.step`, 2e-4 m against (1e-5, 1e-4)), then 2.5×
  (`64_Halfsize_Breadboard`), 3.76× (`nist_ftc_09`); round nearest 25× (`dm1-id-214`).
- In all 110 reaching files the stage was entered once per `CLOSED_SHELL`: no shell went unread.
- Controls: the M1 5ε file prints both the loop's `inband` line and the all-pairs `pair-inband`
  line (0 and 0.5ε print Zero, 50ε Apart); and the 119 outcome lines are identical on an
  uninstrumented build of the same tree.

The 17 refusals (RUN; none names `step_one_record`):
- before the stage (7): `arc-trim/w_comp`, `occ/side_cut_ring` (Topology); `poleguard/{poleband,poleband_eps12,polefrustum}`
  (Interpretation, circle radius unread); `wild/occ-oss/b123d_nema17_bracket` (UnsupportedEntity); `wild/stepcode/io1-cm-214` (Syntax).
- after the stage (10): `band/band_c180`, `wild/stepcode/dm1-id-214` (TierInvalid); `band/{band_d180,band_d_invcyl}`,
  `wrap-tip-review/cone_with_two_struts_to_its_apex` (Topology); `halfcap/{halfcap_eps6,halfcap_eps7}` (SingularityUndecided);
  `wild/nist/nist_ftc_09_asme1_rd` (Interpretation `step_snap_relation`); `wild/stepcode/TAIL_TURBINE` (NotYetSupported);
  `wrap-tip-review/hole_on_a_tilted_axis_sphere` (Interpretation `step_built_sense`, NaN).

Extra, not asked (RUN): the same census at `CAD_TOLERANCE_EPS=1e-6` (101 import, 18 refuse) and
`1e-12` (103 import, 16 refuse): 0 InBand readings (loop and all pairs) and 0 `STEP_ONE_RECORD` refusals at both.

Edge information (READ + RUN): the stage has it. `SolidSpec` faces carry their loops' `EDGE_CURVE`
ids, so the instrument counts edges and vertices shared between the group's faces and the in-band
record's faces. No corpus file exercised it; M1's 5ε file did (0 and 0).

## Not measured, and what the figures rest on

- Only the tracked corpus. STEP texts that tests synthesize in memory are not files and are not
  counted; `one_record_reads_facing_at_the_faces.rs` and `two_records_of_one_round_surface_become_one.rs`
  assert `step_one_record` refusals on such texts (READ). No file from outside the repo was read.
- The 7 files refusing before the stage have unknown readings at it.
- M1 is one body, one construction route, axis-aligned, plane tops only, at ε = 1e-9 only; the
  round-surface twin (`one_round_record`) was not given a native body. Five override values were tried.
- `ORM_KEEP_BOTH` shows only that this one file passes the rest of today's import with both
  records kept; no corpus file reaches the arm to try it on. Local opt-1 build throughout.
