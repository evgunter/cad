X = review A (R1), Y = review B (R2).

# Correspondence coding, reports X and Y

DEM = demonstrated by execution, INSP = by inspection. Severity is as each report states it.

## 1. Bilateral findings
| # | Defect | X | Y | Match |
|---|---|---|---|---|
| B1 | Union result depends on operand order: the graft's re-certify refuses ordinary tangent bodies, some of which the base builds | M1 MAJOR, DEM | M1 MAJOR, DEM | full |
| B2 | The tracker row's "Tried" note is void: `written` was applied to an unfinished reader, so the run was never read | in M1 MAJOR; the void trial INSP, the finished-reader run DEM | M2 MAJOR, DEM | full |
| B3 | With the graft fixed, the refusals move on to the rebased run (`RebasedCarrier`): more than one door to fix | in M1 MAJOR, DEM | in M2 MAJOR, DEM | full |
| B4 | The closed row's "at every door that writes an edge" is false: graft, rebased run and `attach.rs:374` stay at the plain reach | m4 MINOR, INSP | m2 MINOR and style 3, INSP | full |
| B5 | `ROUNDING = 2^-40` pads readings at `f64`, against the "no rounding bound" rule; inherited from the meter | n1 NOTE, DEM | claim 10, "broken literally", no severity, INSP | full |
| B6 | A split that narrows a strip beside a near-tangent crease is refused as not at rest; the base builds it, the meter refuses it too | n2 NOTE ("right by the rule"), DEM | in M3 MAJOR (second bullet), DEM | **partial** |
| B7 | `written` is silently a no-op on an unfinished reader | style Q5, top | style 1, top | full |
| B8 | `classify_dihedral` family: near-duplicate public doors, one kept only for tests | style Q1 | style 6 | full |
| B9 | One reading spelled two ways: `wedge_reach(..).written(Stored(e))` against `edge_wedge_reach_over` | style Q1 | style 5 | full |

## 2. Partial matches that affect the tally
- **B6 against Y-M3.** Y's headline is the general defect: a stored class goes stale when a door
  changes a face's width without touching the edge. Its lead case is `replace_face_offset` returning
  Ok with a body invalid at rest. X's n2 has only the split symptom, calls the refusal right by the
  rule, and complains of its lateness. X names neither the stale class nor the offset door, and its
  claim 1 reports no body invalid at rest. Decision: the split case is bilateral (B6), the headline
  is unilateral to Y. Other reading: one underlying defect, X raised it as a NOTE, so M3 is
  bilateral with a severity divergence and leaves the tally.
- **X-M2 against Y-M1/M3.** All are losses against the base. X-M2 is the profile itself refusing to
  extrude (`SliverJoin`); Y never raises that, and says only that rounded profiles now extrude where
  they did not. Decision: unilateral. No serious other reading as to match.
- **Y-M4 against X-m1/m2.** All are test gaps shown by surviving mutants. X mutates the shared
  reading; Y reverts the doors' call sites. Decision: different gaps, unilateral each way. Other
  reading: one "new reading is under-tested" finding, so M4 would be bilateral. Weak.

## 3. Unilateral findings
### X
| Defect | Severity | Class | Evidence |
|---|---|---|---|
| M2: near-tangent joints at ordinary sizes that the base extrudes are refused (meter too), and the body's table omits them | MAJOR | code (and doc) | DEM |
| m1: the parallelism's bound from above has no row (Y's claim 2 reports 7 rows red for what reads as the same mutant: a contradiction) | MINOR | test-gap | DEM |
| m2: a split piece read at its middle, not its own station: no row goes red | MINOR | test-gap | DEM |
| m3 and style Q3: the lune row's tier-3 arm is dead, its `Width` compared with nothing | MINOR | test-gap | DEM |
| m5: `describe_as_intersections` skips any error, not the in-band one | MINOR | test-gap | INSP |
| in n1 and style Q2: at `Interval`, `conic_again` shortens the run, against `ROUNDING`'s doc | NOTE | doc | DEM |
| n3: a slow row is red, and the body names none of its 83 | NOTE | doc | DEM |
| claim 3: `kev_describing` gives `Merged { gone }` against the variant's doc | none given (NOTE) | doc | INSP |
| deviations: `max_residual` for a tangency changes meaning, unreported | none given (NOTE) | doc | INSP |
| Q4: the lever `1/κ_rel` stated alone in three places, now stale | style | doc | INSP |
| Q4: `walls_inside` doc still says the edge's chord | style | doc | INSP |
| Q4: `certify.rs:690` sends the reader to a test-only function | style | doc | INSP |
| Q6: the reason for the plain reach at "one face on both sides" does not justify it | style | doc | INSP |

### Y
| Defect | Severity | Class | Evidence |
|---|---|---|---|
| M3: a stored class goes stale when a door changes a face's width; the offset returns Ok with a body invalid at rest | MAJOR | code | DEM |
| M4: 13 door call sites can go back to the plain reach with every row run still green | MAJOR | test-gap | DEM (survivors) |
| in M1: `block ∖ profile` refuses too, reported nowhere | in a MAJOR | code | DEM |
| in M2: finishing the graft's reader alone turns 15 rows red, so it is not the fix | in a MAJOR | code | DEM |
| in M2: the row's untraced second door looks to be `attach.rs:374` | in a MAJOR | doc | DEM |
| m1: a cap offset that the base does is refused, `CarrierLaneUnsupported` | MINOR | code | DEM |
| m3: a tangent chord is described and certified at two reaches | MINOR | code | INSP |
| n1: `reads_across` falls back to the plain reach on an uncertified edge; undisclosed, untested | NOTE | doc / test-gap | DEM |
| n2: `edge_wedge_reach_over` can read a run mixing old boundary and new carrier | NOTE | code | INSP |
| ergonomics: the refusal does not tell the user that swapping operands helps | none given (NOTE) | contract-API | INSP |
| 2: `Across` and `SpecEdge` are parallel types with a hand-written map | style | code | INSP |
| 4: `SpecEdge::stored` is `unreachable!` for `Minted` | style | contract-API | INSP |
| 7: `Across::Through` ignores its station | style | contract-API | INSP |
| 8: `at_an_end` does nothing on anything but `Edge` (near B7, another condition) | style | contract-API | INSP |
| 9: `walls_inside` passes `.across(e)` where `beside()` fits | style | code | INSP |
| 10, 11, 12: probe leftovers; a broken doc paragraph; duplicated test closures | style (3) | code / doc / code | INSP |

## 4. Tally candidates, criteria (a) to (d)
- **X: 1. M2.** Doubt on (b): X addresses it to "the integration and the body, not this diff", and
  half of it is an incomplete account. The refusal is measured, so I class it code. Read as
  account-only it is excluded, and X has 0.
- **Y: 2. M3 and M4.**
  - M3 meets (a) to (d) on its headline. If B6 is taken as a match for the whole, it goes out.
  - M4: doubt on (d). The rule names "a surviving mutant gone red". Y shows survivors and no row
    that kills them at those 13 sites. I count survival as demonstrated; read literally, M4 goes out.
- By dedup (c), `block ∖ profile` belongs to B1 and the two M2 parts to B2/B3: none counts.
- Range: X 0 to 1, Y 0 to 2. As coded: X 1, Y 2.

## 5. Totals
- Bilateral: 9 (8 full, 1 partial), 3 of them style.
- Unilateral X, 13: 1 MAJOR, 4 MINOR, 4 NOTE, 4 style.
- Unilateral Y, 18: 2 MAJOR, 3 parts of bilateral MAJORs, 2 MINOR, 3 NOTE, 8 style.
