REVIEWER REPORT, PR 8613 (part 2 of 2)

## Spec deviations
- Reported by the PR: `on_their_rows` (not in the item); census key collision; tess-meter probes; no frames.
- SILENT: greater faces exist (MAJOR 1, MINOR 2); the corner and window are read off image ends, not the lift; the lattice arm still reads straightness off carrier kinds (`carried_by_a_line` in `developed_runs`) though the item says image forms; 1,248 unmatched census rows; the retired fan-census and slit-ball rows.

## Rubric
- Idiom and structure: 4. Route is plane or chart, one choice of emitter; but the walk's shape is decided twice and corners are read where the lift already answers.
- Test quality: 3. Ports are faithful; the two new mechanisms survive removal in every suite I ran, and a surviving census lost its rows.
- Doc and comment honesty: 3. In-crate sweep is good; several sentences now false (below).

## Style
Questions exercised: Q1, Q2 (greps run over the touched files), Q3 (mutants), Q4, Q5, Q7; Q8 only in part — `trimmed.rs` read at its header, the diff, the emitters, polygon and singular code, not end to end.
- Q1, sure. The fix mints the defect it closes: the item retires `loop_polygon` for "its own tie rules at poles", and `trimmed.rs:2553 on_their_rows` is a new mesh-own tie rule at poles (nearest periodic copy). Sibling: `one_location_per_branch`.
- Q1, likely. Two spellings of "straight side" in one file: `straight_row` (lift form, walk) and `carried_by_a_line` (carrier kind, `trimmed.rs:728`, lattice).
- Q1, sure. `walkable` decides the walk's shape, then `walk_face` re-derives it and `unreachable!`s on disagreement (`trimmed.rs:3822`); `straight.get(ek).copied().unwrap_or(false)` defaults silently.
- Q4, likely. `walkable`'s doc says a face whose apex the band cannot decide takes the lattice; `face_polygon` runs first and `singular_vertices` refuses that face `SingularUndecided`, so the `Err(_) => Ok(false)` arm looks dead since the call moved from the route.
- Q5, sure. `tessellate`'s `# Errors` still lists "a curved face whose iso domain is not its own UV rectangle" (`tessellate.rs:177`).
- Q5, sure. `chart_table.rs` header says the table states the pole guard; the code is `trimmed::repeat_columns`, and the floor's predicate is `trimmed::on_one_meridian`.
- Q4, sure. `topo/src/pcurves/lift_agreement_rows.rs:237` still names `mesh::walk`'s `unwrap_tie` as the pinned exception and searches for its spelling; that row's own "what this guard cannot see" describes `on_their_rows`.
- Q4, sure (class; look in every crate's prose about mesh). `geom-brep/src/props/mod.rs:106`, `props/curved.rs:281` and `:794` (`curved::iso_rectangle_shape`), `sweep/src/test_support.rs:887`, `step-import/tests/split_iso_side.rs` ("available to the walk"), `mesh/tests/review_m2_pr6_walk_shapes.rs:102`, `mesh/tests/all.rs:215`.
- Q7, sure. `pub mod walk` (`lib.rs:315`) now exports nothing public, and holds no walk.
- Q1, sure. One lane, two names: `trimmed`, `Lane::Trimmed`, `TrimmedFace`, "the trimmed lane's steps" (`trimmed.rs:547`) beside "the chart lane"; "the walk" means the ruled walk in some comments and the loop traversal in others (`trimmed.rs:941, 1214, 2425`).
- Q7, unsure. `TessellateError::write`'s `_at` is read by no arm now; `Routes`/`Routed`/`Lane` carry a two-valued choice the surface kind already makes.
- Q3, unsure. `the_one_slit_band` dropped its participation assert (a meridian point between two rows), so its reach assertion may no longer be about its subject.
- Q6, likely. The measured claim "the lift stores π/2 exactly" is true of revolve rows and false of the evaluated ends the lane reads; nothing guards it.
- Q2, unsure. `.config/nextest.toml` records 1.63 s for the K-stream row the PR times at 0.39 s.

## Executed
- Differential probe, my own crate, release, against merge-base a567e859fd and the head: 8,502 + 4,530 meshes a side, with a pre-split counter and debug prints in scratch copies.
- The same probe with `on_their_rows` off and with its nearest-copy rule off.
- Mutants on the head against the full mesh suite: `on_their_rows` off, floor off, zero-speed bypass off; `on_their_rows` off and nearest-copy off against 43 sweep/step-import rows.
- The unit's `compare.py` on its data, plus my own strict join.
- CI check runs and the kernel job log for 57dafdda579.

## Read only
The item, page, plan, PR body; diffs of mesh `src`, gates, bindings, step-import and sampled tests; the census instrument's source. Not done: the census re-taken with its instrument, the suite and tour times, admesh, any render, tiers on the refused bodies, `trimmed.rs` end to end.

## A row worth keeping
`revolved_about_y([(0,−1) bulge 0.02, (0,1) bulge 0], Full and Partial(π+0.5))` at δ 0.3 and 0.01: meshes, `check_mesh`, `check_winding`. It is red without `on_their_rows`. And MAJOR 1's boss, pinning the sphere face at 26 triangles at δ 0.3, for whatever fix reads the corner from the lift.
