# SMOOTH leaves the tracker — 2026-12-25

SMOOTH opened 2026-11-22 in PROFILE's cut of Ev's ruling on PR 7251: a path
that carries on smoothly from a leg end is always written `.tangent()`. It
closes on the exit walk below, which Ev ratified by signing off the PR that
adds this note.

## The walk

| the plan's criterion | how it is met |
|---|---|
| no `tangent_arc_to`, `continue_to`, `TangentArcTo` or `ContinueTo` in `crates`, `demos`, `tools` or the Python stub, outside `RETIRED_VERB_TAGS` and quoted history | a search finds them in `RETIRED_VERB_TAGS` (`editor-core/src/eval/mod.rs`), in the tests that a document naming one is refused (`unreadable_by_this_build.rs`), and in the old documents under `bool13_goldens` |
| no verb that takes a bearing has a row at a leg end | `profile`'s `arc_spec_census::no_verb_that_takes_a_bearing_has_a_row_at_a_leg_end` holds it over the table |
| `docs/PATHS-DESIGN.md`'s *Not yet* table names no row of SMOOTH | its rows are REPEAT's, PROFILE's and SPLINEWALL's |
| the refusal of a joint within tolerance of smooth gives both remedies of §4 item 1 | `JUNCTION_TURN_LEVER`: lengthen the leg, or continue smoothly (`tangent`). `profile/tests/junction_turn_lever.rs` follows them |

## What it built

| unit | PR |
|---|---|
| `arc-to-gains-the-end-mode` | 10846 |
| `the-fused-verbs-take-end-and-radius-at-every-directed-tip` | 10802 |
| `tangent-arc-to-retires-into-arc-to-end` | 10860 |
| `a-tangent-tip-is-its-own-state-and-line-to-is-checked-from-it` | 10810 |
| `arc-tos-self-aiming-modes-are-checked-from-a-directed-tip` | 10865 |
| `continue-to-and-the-bare-leg-end-rows-retire` | 11049 |
| `path-recourses-spell-the-builders-methods` | 11115 |

Every row is closed and none moved. What SMOOTH found on others' ground was
filed there as it was found. The design is `docs/PATHS-DESIGN.md`, and how a
refusal names a step is `crates/profile/src/path/words.rs`. SMOOTH's paths
are all PROFILE's too.

Rows in other programs still cite `work/smooth/<row>`. The rows, the program,
the plan and the log are recoverable at
`e523e10cd662d4f9097ebbeb82225555ea14b4ec`:

    git show e523e10cd662d4f9097ebbeb82225555ea14b4ec:work/smooth/<FILE>
