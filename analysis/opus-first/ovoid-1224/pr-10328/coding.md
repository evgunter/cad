# Blind coding: reports A and B on PR 10328

Instrument: `DUAL-REVIEW-PROTOCOL.md`, rule 6. "(part)" means that some of the finding matches and the rest does not;
such a finding counts as bilateral, and its unmatched rest is listed in section 2. Defect class of a refusal whose
text is wrong: contract-API. "Demonstrated" is taken from what the report says; nothing was re-run.

## 1. Correspondence

### Report A

| A | sev. | subject | coding | counterpart |
|---|---|---|---|---|
| M1 | MAJOR | panic at `one_region.rs:218`, face with two loops | BILATERAL | B-M1 MAJOR, same severity |
| M2 | MAJOR | `validate.rs:9659`, poles dropped in silence | BILATERAL | B-M2 MAJOR, same severity |
| m1 | MINOR | poison curvature read as an undecided margin | BILATERAL | B-M3 item 2, **MAJOR** |
| m2 | MINOR | mass properties call a spheroid a NURBS | BILATERAL | B-M3 item 1, **MAJOR** |
| m3 | MINOR | `point_in_solid`, ray misses, kind not named | BILATERAL | B-M3 item 3, **MAJOR** |
| m4 | MINOR | residual decides Zero far off once `κε` is not small | UNILATERAL | same line as B-m6, another defect (section 5) |
| m5 | MINOR | chart's twin known on a sphere alone | UNILATERAL | |
| m6 | MINOR | five live mutants | BILATERAL (part) | `singular_ends`, `translated_surface`: B-m2 MINOR. `v_lever`: B-n3 NOTE |
| m7 | MINOR | body's account of main's red rows is stale | BILATERAL | B-n1 **NOTE** (and B's claim 12) |
| m8 | MINOR | mesh `UnsupportedSurface` reached by no test | BILATERAL | B-m7 (part) MINOR; B style 4 |
| n1 | NOTE | `slit.rs` calls a spheroid a spline | UNILATERAL | same class as B-M3, a site B does not name |
| n2 | NOTE | `overlap` says that the face does not resolve | UNILATERAL | same class as B-M3, a site B does not name |
| n3 | NOTE | `reads_rings` wildcard, wrong advice | UNILATERAL | |
| n4 | NOTE | `validate.rs:9649`, whole surface for a sphere only | UNILATERAL | |
| n5 | NOTE | no row past 10:1 or away from 1 m | UNILATERAL | near B-m1, another gap |

### Report B

| B | sev. | subject | coding | counterpart |
|---|---|---|---|---|
| M1 | MAJOR | panic at `one_region.rs:218` | BILATERAL | A-M1 MAJOR |
| M2 | MAJOR | `validate.rs:9659` | BILATERAL | A-M2 MAJOR |
| M3 | MAJOR | refusals that misdescribe a valid spheroid | BILATERAL (part) | items 1, 2, 3: A-m2, A-m1, A-m3, all **MINOR**. Items 4 and 6 unmatched; item 5 is no defect |
| m1 | MINOR | bounds pinned only at equal radii | UNILATERAL | |
| m2 | MINOR | census fixes with no row | BILATERAL (part) | `singular_ends`, `translated_surface`: A-m6 MINOR |
| m3 | MINOR | `chart_mints` false, no row red | UNILATERAL | |
| m4 | MINOR | `shares_content_by` can forget the polar radius | UNILATERAL | |
| m5 | MINOR | centre is `-inf`, not poison, at `f64` | BILATERAL (mention) | A's claim 5 row, which gives it **no severity** |
| m6 | MINOR | factor `1 ± κδ` false inside at large `κδ` | UNILATERAL | same line as A-m4, another defect |
| m7 | MINOR | new refusals that no row reaches | BILATERAL (part) | mesh half: A-m8 MINOR |
| m8 | MINOR | `offset_axial::surface_residual` answers zero | UNILATERAL | |
| n1 | NOTE | two tracker rows called open are closed | BILATERAL | A-m7 **MINOR** |
| n2 | NOTE | `singularity_noun` would say "of a sphere" | UNILATERAL | |
| n3 | NOTE | ten other live mutants | BILATERAL (part) | `v_lever`: A-m6 MINOR |
| n4 | NOTE | residual's size near the centre is no clearance | UNILATERAL | A's claim 5 touches the reader question only |
| n5 | NOTE | body's check table lists rows as queued | UNILATERAL | A-m7 mentions one queued job, for another reason |

### Style (numbered in report order)

| A style | coding | counterpart |
|---|---|---|
| 1 two hand-kept lists of doors | BILATERAL | B style 2, first half |
| 2 `matches!` on a kind | BILATERAL (part) | B style 2, second half, `validate.rs:9659` only |
| 3 `polar_arm_inf` is a function one must know to ask | UNILATERAL | near B style 9 |
| 4 new wildcards, `incidence_chart` and `polar_arm_inf` | BILATERAL | B style 9 |
| 5 `max(a, c)` repeated | UNILATERAL | |
| 6 near-equal witnesses | BILATERAL (part) | B style 7, `Display` only |
| 7 `sphere_poles` named for one kind | BILATERAL | B style 15 |
| 8 `chart.rs:133` contradicts itself | UNILATERAL | |
| 9 `implicit_residual` doc, "near" unstated | UNILATERAL | goes with A-m4; near B style 10 |
| 10 `ChartKind::Spheroid` drops its radii | UNILATERAL | |
| 11 `AnalyticRow::new` answers `MissingEntity` | BILATERAL (part) | B style 5 |
| 12 `Unimplemented`'s sentence | BILATERAL | B-M3 item 1 |
| 13 over-long doc lines | BILATERAL | B style 14, file lists overlap in part |
| 14 two worded copies of a refusal | BILATERAL | B style 6 |
| 15 `chart_region`'s advice | UNILATERAL | |

| B style | coding | counterpart |
|---|---|---|
| 1 `is_analytic` no longer implies a lane | UNILATERAL | its symptom is A-m1; the cause is B's alone |
| 2 premises about "the curved kinds" | BILATERAL | A styles 1 and 2 |
| 3 rows compare with a sphere | UNILATERAL | goes with B-m1 |
| 4 `a_spheroid_has_no_analytic_row` | BILATERAL | A-m8 |
| 5 refusal told five ways | BILATERAL (part) | A style 11 |
| 6 near copies of one sentence | BILATERAL | A style 14 |
| 7 `SpheroidMiss` display copied | BILATERAL (part) | A style 6 |
| 8 order of calls rests on a comment | UNILATERAL | |
| 9 new wildcard arms | BILATERAL | A style 4 |
| 10 `implicit.rs:47`, `:55` | BILATERAL (part) | `:47` is B-m5, mentioned in A's claim 5; `:55` is B-m6, unmatched |
| 11 `offset_axial.rs:3920` | UNILATERAL | goes with B-m8 |
| 12 viewer leaves the kind out | UNILATERAL | |
| 13 a "has a lane" predicate | UNILATERAL | goes with style 1 |
| 14 long lines | BILATERAL | A style 13 |
| 15 `sphere_poles` | BILATERAL | A style 7 |

## 2. Unilateral findings

| finding | sev. | class | demonstrated by execution |
|---|---|---|---|
| A-m4 | MINOR | contract-API | yes, measured |
| A-m5 | MINOR | code | no |
| A-n1 | NOTE | contract-API | no |
| A-n2 | NOTE | contract-API | yes |
| A-n3 | NOTE | contract-API | no |
| A-n4 | NOTE | code | no |
| A-n5 | NOTE | test-gap | no |
| B-m1 | MINOR | test-gap | yes, live mutants |
| B-m3 | MINOR | test-gap | yes, live mutant |
| B-m4 | MINOR | test-gap | yes, live mutant |
| B-m6 | MINOR | doc | yes, measured |
| B-m8 | MINOR | code | no (only the refusal in front of it was run) |
| B-n2 | NOTE | contract-API | no |
| B-n4 | NOTE | doc | no |
| B-n5 | NOTE | claim | no |

Unmatched rests of bilateral findings, not counted above:

| rest | raised under | class | demonstrated |
|---|---|---|---|
| A-m6: `closed_surface` "not closed" lives | MINOR | test-gap | yes |
| B-M3 item 4: pcurve refusal's text | MAJOR (as one class) | contract-API | yes |
| B-M3 item 6: STEP refusal's text | MAJOR (as one class) | contract-API | no |
| B-m2: `pcurves_rings` `arms` on the upper bound | MINOR | test-gap | yes |
| B-m7: `WallBendError::Unread` has no row | MINOR | test-gap | no |
| B-n3: nine mutants other than `v_lever` | NOTE | test-gap | yes |

## 3. Tally, rule 6 (a) to (e)

**No finding would enter the tally if the pair counts.** Neither report holds a unilateral MAJOR.

| MAJOR | (a) unilateral | (b) class | (c) dedup | (d) demonstrated | enters |
|---|---|---|---|---|---|
| A-M1 = B-M1 | **no** | code | one defect | yes | no: both raised it as MAJOR |
| A-M2 = B-M2 | **no** | code | one defect | yes | no: both raised it as MAJOR |
| B-M3 | **no** | contract-API | one class, by B's own words | yes, but for item 6 | no: A raised items 1, 2 and 3 as three MINORs |

B-M3 is the pair's one MAJOR that the other report holds only at MINOR. Rule 6 codes that as bilateral with a
severity divergence. Its unmatched items 4 and 6 are not findings of their own: B raises one class (c).

**(e), cut short: both reports say so.**

- A: "the disk ran low, so the review was brought to an end early". Its mutants ran against chosen rows only.
- B: "the review was closed at the orchestrator's request with these open", which lists claim 9's comparison, and
  several suites were stopped by a time limit.

Whether that is "interrupted or truncated" is for the orchestrator. The tally is empty either way; only the pair count
turns on it. A discloses that it saw folder names and build command lines of other lanes, and no findings.

## 4. Counts

| | A | B |
|---|---|---|
| findings | 15 (2 MAJOR, 8 MINOR, 5 NOTE) | 16 (3 MAJOR, 8 MINOR, 5 NOTE) |
| bilateral | 8 (2, 6, 0) | 8 (3, 3, 2) |
| of these, in part or by mention | 1 | 5 |
| unilateral | 7 (0, 2, 5) | 8 (0, 5, 3) |
| unilateral, demonstrated | 2 (m4, n2) | 4 (m1, m3, m4, m6) |
| unilateral, not demonstrated | 5 | 4 |
| style, bilateral / unilateral | 9 / 6 | 9 / 6 |

Distinct bilateral defects: 9 (A's eight, and B-m5). Severity differs in 5 of them: A-m1, A-m2 and A-m3 (MAJOR in B),
A-m7 (NOTE in B), and B-m5 (no severity in A). In A-m6 one of the three shared mutants is a NOTE in B.

## 5. Where I was unsure

- A-m4 and B-m6: both are about `implicit.rs:55` at large `κδ`. A says that the bound holds and its use in the band fails; B says that the bound fails inside and is true in the band. Coded as two defects; as one, each side loses one demonstrated unilateral MINOR.
- B-m5: A states the `-inf` in its claims table and does not raise it. Coded bilateral by mention; a strict reading makes it a unilateral, demonstrated MINOR (doc).
- B-M3 item 4: split out as a finding of its own at MAJOR, it would meet (a), (b) and (d). I did not split it, since B raises one class and gives the item no severity.
- A-m1 and A-m2 could be read as defects of the code and not of the refusal's contract; nothing in the tally turns on it.
- A-m6's `closed_surface` and B-n3's `simply_connected_kind` may be one gap under two names; I could not check the code.
- A-n1 and A-n2 belong to B-M3's class, but B names neither site; coded unilateral.
- B-n4 is an observation more than a defect.
