# PR 9580, delta read 1

Read on the frozen head `738dd97d0c4e7fcdc1950ea8da29652b2f33346d`
(`oneround/ev-admission-floor-wip`), against my first report at
`1050bbf5ad92`. Brief: `briefs/admission-floor-delta-1.md`.

## Verdict

**APPROVE-WITH-FIXES.**

The four MAJOR findings of my first report are fixed, and seven of the
brief's eight claims survived what I threw at them. Claim 8 did not: ten
rows that main added in the last days still key a guard to the literal
`1e-12`, so the guard is silently absent at the least ε (Δ1). It is a
re-key and a re-measure, and nothing else stands between this head and a
merge. Claim 7 holds as far as I could push it: I found no body someone
would draw that main builds, this refuses and `COUNT.md` leaves out.

Counts: 1 MAJOR, 5 MINOR, 6 NOTE, 9 style.

## What was run, and what was only read

Everything ran in a detached worktree of the frozen head, with my own
target directory. I did not repeat the suites at three ε or the tour.

| check | result |
|---|---|
| geom-brep family rows, exact-pose row and the ladder row, at 1.37e-12 | 3 of 3 pass |
| family rows with each point drawn at its own carrier's radii (harness patched, see claim 1), effort 5, at 1.37e-12, 1e-9, 1e-6 | pass; worst 21.52 u·D of 32 |
| the lane's door mutants D2a, D3, O1, O2, T2, re-run from `mutants4.py` at 1e-9 and 1.37e-12 (geom-core, geom, geom-brep, topo, profile rows; sweep's not run) | red at both ε, in the rows `BODY.md` names |
| six door mutants of my own (Y1–Y4, Y7 and T2 above) | five red at both ε; Y1 survives (Δ2) |
| three faults planted in the sphere–torus site, geom-brep `ci` profile plus the family rows, 1e-9 | two red, one an equivalent rescale (claim 2) |
| body probes in sweep at 1e-9, with the door on and with it switched off to stand in for main | see claim 7 |

Only read, not run: the other 21 rows of `mutants4.py`'s table; the
state of the first report's read-only sites (a read-only sweep by a
subagent, whose cited lines I spot-checked at five sites); the importer
(claim 6); the merges' resolutions (`git show --remerge-diff`, the five
merges of main).

## The eight claims

1. **No reading between two admitted carriers passes the budget: holds
   (sure, DEMONSTRATED).** The draws in `test_utils::admission` give each
   of the two points the sum of all three lengths as its radii, which is
   narrower than the door: the door admits a torus with `R + r` and a
   sphere with its own radius, each alone. I patched the harness to draw
   each point at its own carrier's radii and to let each be up to the
   box's half-extent. The held families read at most 21.52 u·D of 32 at
   1e-9 and 20.80 at the least ε. See N1 for the draw, and N2 for the two
   cone families.
2. **The family rows call the sites' own formulas: holds (sure,
   DEMONSTRATED).** `critical_gaps` with `h · 1.000001`, the fault that
   got away, is red in `each_site_reads_its_exact_pose`. `sphere_gap`
   with `near.max(far)` is red in four `torus_gap` and `sphere_torus_ssi`
   rows. `sphere_gap`'s gap scaled by `1.000001` stays green, and should:
   a margin decided against zero does not move when it is rescaled.
3. **The door is pinned: holds for the list, with one hole beside it
   (sure, DEMONSTRATED).** All ten of my first survivors (O2, D2, S1, O1,
   T3, D3, E3, S3, S4, T2) are in `mutants4.py`. The five I re-ran are
   red at both ε, T2 included, which was red only at the least ε before.
   The script holds 26 mutants, not 23. A mutant that is not in it
   survives: Δ2.
4. **Every door asks the extent, after the box, with one predicate: holds
   (likely, BY-INSPECTION plus O1, O2, T2).** `certify`'s check 0, the
   finished-body gate and the placing door each call
   `geom_brep::session_box::stored_past_reach` after the box's own
   refusal has returned. `in_session_box` has three callers in
   `validate.rs` and one in `finish.rs`; `in_session_box_at` one. See N4
   for what the fold skips.
5. **The refusal's words and recourse: hold as Ev was told them
   (likely, BY-INSPECTION).** The probe's refusals read as written: a
   centre, the excess in metres, the bound, and the ε that would read it
   (1.02e-9 for an arc 2% past the bound). The class is `Refusal::Limit`
   at both doors. See N5 for the one tension with the clause.
6. **The importer holds a ruling at the foot of its point: holds (likely,
   BY-INSPECTION).** `generators_through` (`step-import/src/build.rs:1288`)
   puts a cylinder's line at `p + radial·(r − ρ)` and a cone's at `p` less
   its residual along the ruling's in-plane normal. I checked the cone's
   algebra on both nappes: the normal is square to the ruling, so the
   line is the same line and only its origin moved. Not run.
7. **`COUNT.md` leaves out no natural body: not falsified (likely).** At
   1e-9 the bound is 731 km, and the only carriers a drawn part puts past
   it are those with a radius past about 365 km, which `COUNT.md` and the
   PR body both state. I looked for carriers the kernel makes itself that
   a user never sized: section lines of nearly parallel planes (unions of
   bricks tilted 1e-3 to 1e-7 rad build), parts moved 600 m, and unions
   of two arc prisms whose centres stand on opposite sides at 0.1, 0.3
   and 0.45 of the bound (all build). Nothing new is refused. One figure
   in `COUNT.md` reads differently on my probe: N3.
8. **No row that ran at 1e-12 stands down now: false (sure,
   BY-INSPECTION).** Δ1.

## State of each first finding

| first finding | state |
|---|---|
| M1 rows keyed to 1e-12 | **fixed** at every site I named (the ladder row run; the rest read). The class recurs in main's newer rows: Δ1 |
| M2 family rows were hand copies | **fixed** (claim 2) |
| M3 reach door unpinned | **fixed**; one new survivor, Δ2 |
| M4 each stored length asked alone | **fixed** by the stored-extent door (claim 1) |
| m1 composed-frames read-back printed, not held | **not taken, reason holds**: the row's doc says the read-back is two chains and prints it. The README has no sentence for it |
| m2 door reads the reach from the band it is handed | **filed**: `work/oneround/the-reach-door-reads-the-reach-of-the-band-it-is-handed.md` |
| m3 two docs said the reach is asked before the box | **fixed** (`certify.rs:483`, `validate.rs:1104`) |
| m4 `BODY.md` "6.9×" | **fixed**: the floor grew 6.93×, the reach halved |
| m5 `BODY.md` against the tree on the kink row | **fixed** as `BODY.md` states it (read) |
| m6 undisclosed stand-downs at the least ε | **partly**: three fixed (mesh `chords.rs`, `share_nothing_rows`, `asm4_split_inline`), the offer rows keep their other assertions. Six not done: Δ3 |
| m7 `arc_held_rows` duplicates | **fixed**, with a guard row |
| m8 README's list narrower than the code | **fixed**: the bullet is rewritten for the extent |
| n1 the cone's apex scales with the wall | **moot**: the apex is not asked (Ev, 2026-12-22) |
| n2 a moved body's edge carriers not asked | **fixed** (T2 and the lane's I4a, I4b) |
| n3 splines' net not shown in the box | **filed**: `splines-and-approx-surfaces-list-no-stored-lengths.md` |
| n4 eleventh site has no family; lengths to 200 m | **filed** (`window-along-b-skew-term-has-no-admission-family.md`); the in-the-box draw now reaches a kilometre |
| n5 `check_rigid`'s doc sentence | **fixed**: scoped to one motion about the box's centre |
| n6 decisions taken before the door | **not taken, reason holds**: stated in `topo/src/session_box.rs`'s header and filed (`the-session-boxs-undecided-margins-admit.md`) |
| 22 style findings | not re-counted one by one. Read as fixed: the module headers, the stale test name, the truncating `of` (now an assertion), the field docs, the kink row's match, the count asserted. Not taken with a reason in `BODY.md` item 12 that holds: the reach's three entry points, `band_row`, history prose, two rows' own poses. Kept with a stated reason: two `least_eps` parsers, `.config/least-eps` rounded and pinned within 0.2% of ε_min. Carried below: S1, S2 |

## MAJOR

**Δ1. Ten of main's newer rows key a guard to the literal `1e-12`, and
the guard is absent at the least ε.** sure, BY-INSPECTION. Both lookups
match the run's ε by `==`, so at 1.37e-12 they find nothing and the row
passes without its bar.

- `crates/sweep/tests/common/differential.rs:300`, `guard_at`:
  `.find(|&&(at, _)| at == tol.eps())`. Its tables: three in
  `verbs_germarms2.rs:266–274`, three in
  `verbs_cylcyl_r1_review_probes.rs:251–259`, one in
  `a_near_right_angle_drum_pair.rs:45`. Each has a `(1e-12, …)` entry.
  It came in with main's `3517f2c741` (2026-12-22), before the lane's
  last merge.
- `crates/topo/src/near_run_bodies/mod.rs:100–117`, `cells_at_1_1`:
  `("pole", 1e-12, 158, 239)`, `("tilt", 1e-12, 155, 174)`,
  `("tilted1", 1e-12, 179, 220)`. The bar at `:278` is skipped where the
  lookup returns `None`.

This is M1's class again, in rows the first sweep could not have seen.
The fix is the one the lane used elsewhere: key by `eps_row` and
re-measure at 1.37e-12. A lookup that returns `None` at an unlisted ε is
what let these through, so the two helpers want to fail on a row the run
is at and the table lacks.

## MINOR

**Δ2. Nothing pins that the door reads all three coordinates.** sure,
DEMONSTRATED. `Stored::reach` with the `z` term dropped
(`v.x.abs().max(v.y.abs()) + self.radii`,
`crates/geom/src/stored_extent.rs`) leaves every door row green at 1e-9
and at 1.37e-12, the family rows included. The kinds row's point is
`out(d) = (d, −d/2, d/4)` (`geom-brep/src/session_box.rs:525`), largest
on `x` at every kind. Sweep's rows were not run under this mutant; they
move bodies along `y` only, so I expect them to stay green for `z`. One
more kind in the row with the largest coordinate on each axis in turn
closes it.

**Δ3. Six least-ε stand-downs have a comment at the site and no line in
`BODY.md` or `work/`.** likely, BY-INSPECTION (read by the sweep; I
checked the first and third myself). `BODY.md` item 11 covers the offer
rows and three fixes, and is silent on these:

- `topo/src/validate.rs:19125`: at the least ε either of two predicates
  passes the row.
- `topo/src/census.rs:17228`: accepts "on the arc" at the least ε and at
  1e-6.
- `profile/src/seg.rs:4180`: the large pair's `circle_side` refusal is
  the expected value.
- `topo/src/rim_wedge.rs:2366`: asserts `EdgeKindUnread` and continues.
- `sweep/tests/verbs_germarms2_interval.rs:230`: returns on `Incidence`.
- `sweep/tests/tilted_sphere_pair.rs:642, 711`: its work item
  (`work/lathe/a-section-circle-enclosing-…`, line 27) still says the
  pose builds at 1e-12.

Each is a change of what a row holds at the least ε. A sentence each in
`BODY.md`, and the stale work item corrected, is all it needs.

**Δ4. Seventeen rows print `SKIPPED (<row name>)` at the least ε while
running all but one clause.** likely, BY-INSPECTION.
`the_offer_stands_down` now gates only the offer's assertion (good), but
it still reports the whole row as stood down through
`vacuity::stood_down`, and its doc (`test-utils/src/least_eps.rs:44`)
still says a row "says so … and returns". Seventeen of its 22 call sites
are rows whose subject is not the offer. A count of stood-down rows at
the least ε is therefore too high by those.

**Δ5. `BODY.md`'s "Fix pass 1" section describes a door that no longer
exists.** sure, BY-INSPECTION. It names four tests and two identifiers
the stored-extent commits removed
(`every_carrier_kinds_stored_lengths_are_asked_against_the_reach`,
`eps_admitting_length`, `stored_lengths.rs`, and others).
`mutants.py:52` and `mutants3.py:14` patch a file that is gone, so they
cannot run. The Mutants section says the table was taken on
`c11e6f26e8`; the last commit before the merge says it was re-run. The
section is read by whoever reviews next, so it wants a line saying which
parts the extent door superseded, and the two dead scripts removed.

**Δ6. The names still say "reach" where the door asks the scaled box.**
likely, BY-INSPECTION. `stored_past_reach`, `faces_past_reach`,
`PastReach`, `PastRoundingReach`, `SESSION_BOX_STORED_REACH`,
`STORED_REACH_RECOURSE`, the rows `…_asks_the_reach_after_the_box` and
`…_carried_past_the_reach_…`, and the README heading "Stored lengths"
all name the first design. The bound is `E·R/D`, a factor `2√3` under
the reach, and `eps_admitting_extent`'s own row exists because reading
one for the other is off by exactly that. A rename is mechanical and can
follow the merge as its own change; say so in `BODY.md` if it does.

## NOTE

**N1. The draws are narrower than the door, and still hold.** sure,
DEMONSTRATED. `at_corners` and `in_the_box` admit each point with the
sum of the draw's three lengths, and `up_to_the_box` keeps that sum under
the half-extent. The door admits a torus with `R + r` up to the
half-extent and, separately, a sphere with a radius up to it. Drawn that
way the families read 21.52 u·D at worst, so the claim stands; the
harness's module doc ("each point the door's") says more than the draw
does.

**N2. The two cone families hold only for an apex inside the scaled
box.** likely, BY-INSPECTION. `cone_sphere` and `cone_apex_torus` draw
the apex with the door's predicate, and the door does not ask an apex.
The README says a reading from a far apex is outside the promise, and Ev
decided it. The rows' label "held" is true of the draw, not of every
cone the door admits.

**N3. Main's own limit on a large arc sits lower than `COUNT.md` says.**
likely, DEMONSTRATED on this head with the door switched off, which is
not main. A prism with an arc side of radius 512 km builds; at 731 km and
at 951 km it is refused by the cylinder's rung 3
(`AnalyticRung3(KernelLimit { operand: Cylinder })`), for chords of 2 m
and 200 m. `COUNT.md` puts that limit near 1,000 km. If main agrees with
the switched-off door, the band the door newly refuses is 366 km to
somewhere between 512 and 731 km, which is narrower than the count
states. It errs on the safe side.

**N4. The fold skips a face whose surface is not proven and an edge that
is not certified.** unsure, BY-INSPECTION
(`topo/src/session_box.rs:660, 677`). Both are `continue`. If either can
occur on a body that then finishes, its carrier is never asked. I did not
find such a body.

**N5. The recourse offers a looser tolerance where moving the geometry
answers.** unsure, BY-INSPECTION. `[tolerance.recourse]` offers
loosening "only by a limit of the kernel's own approximation that nothing
else would answer". Here "draw the piece nearer the origin, with shorter
radii" does answer, and the words also give the ε that would read it.
The PR body told Ev the refusal names a looser ε only as the last
resort with the kernel-bug words, and Ev approved, so this is not a
reason to hold the merge.

**N6. `COUNT.md` counts 1e-9 and the least ε only.** sure. The bound is
linear in ε: 73 km at 1e-10 and 7.3 km at 1e-11, where a round piece's
radius is held to about 3.7 km. The PR body gives Ev the 5 km mirror's
threshold (ε ≈ 1.4e-11), so the scaling is disclosed; the count has no
row for a run between the two.

## Style

Questions exercised on the delta: Q1 (parallel roles), Q2 (comments
doing the code's work), Q3 (can the test fail), Q4 (premises
invalidated), Q5 (promises not kept), Q6 (disclosed deviations). Q7 and
Q8: I would have built the extent door this way, and I had the PR's
comments, `BODY.md` and `COUNT.md`.

- **S1 (Q5).** `certify.rs:6250`: check 0's doc still says "the lengths
  the carrier stores against the run's rounding reach".
- **S2 (Q1), read by the sweep.** `near_run_bodies/mod.rs:126`'s ignored refresh tool and
  `germ_sphere_torus_placements.rs:287`'s `#[ignore]` text say "ε 1e-12"
  where the row is keyed to the least ε; four assert messages do the
  same (`a_lofted_cylinder_less_a_ball_…:67`, two in
  `a_partner_across_a_lofted_wall_…`, `a_sliver_whose_wall_closes_…:60`).
- **S3 (Q3).** `session_box_reach.rs`'s
  `a_round_piece_near_the_middle_…` hard-codes `r == 365e3` at the
  default ε and computes `2r < b` otherwise; one expression,
  `2r + 300 < b`, serves both and would move with the bound.
- **S4 (Q1).** `admits_stored` labels every point it asks `Centre`. The
  label is unread there, but a refusal surfaced from it would misname a
  line's origin.
- **S5 (Q2).** `stored_past_reach`'s doc is 25 lines for a 30-line body;
  the paragraph on non-finite extents belongs with the filter it
  describes.
- **S6 (Q3).** `extent_verdict` accepts any refusal whose words hold "a
  centre" or "an axis point"; it does not check which, so a row that
  expects the axis point passes on a centre.
- **S7 (Q4).** `test_utils::admission`'s module doc says the draws'
  points are "the door's"; they are the door's at a larger radius (N1).
- **S8 (Q6).** `BODY.md` item 12's reason for keeping the kinds list
  hand-written ("a row's own choice of pose") is what let Δ2 through:
  the list chooses one axis.
- **S9 (Q1).** `at_least` and `at_default` in `session_box_reach.rs`
  compare ε by `==` beside `test_utils::eps_row`, which exists for that.

Rubric on the delta: idiom 4, tests 4, doc honesty 3.
