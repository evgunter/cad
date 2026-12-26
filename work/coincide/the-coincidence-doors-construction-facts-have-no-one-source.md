---
id: the-coincidence-doors-construction-facts-have-no-one-source
kind: issue
title: The coincidence door learns what a construction guarantees through a hand-written side channel (stated.rs: axis_of, lies_on, slides_along_its_generators) beside rung 3; it needs one consistent source
status: open
opened: 2026-11-18
priority: P2
cost: H
design: true
refs: [a-construction-s-identities-are-a-generated-cache]
---


Filed by the DOCTAIL orchestrator at Ev's request on `[ev]` PR 7073 (2026-11-18): "if there isn't a row already for 'figure out a consistent strategy to make this info available instead of having this one weird side channel' then could you add one?"

## The finding

The coincidence door (`crates/editor-core/src/coincide.rs`, `coincide/stated.rs`) proves that two cells coincide structurally in two ways.
- **Rung 3, the ratified way.** The coincidence is zero as a polynomial in the document's variables, computed from the operations' own output definitions. Ev's 2026-10-06 rule: coincidences are proved by "output definitions plus rung 3, not node theorems".
- **Hand-written minter statements.** These are facts the door reads off the operation that made a cell:
  - `axis_of`: a revolve's band is about its own axis;
  - `lies_on`: a rim lies on its cap;
  - `slides_along_its_generators`: an extrude's wall slides along its heading;
  - `stated::frame_z`: reads a traced frame's heading only through an `Axis` read.

  Each is a second description of what the geometry code computes. Ev allowed such a description only as a cache "generated from the symbolic evaluation and checked against it", added where the algebra is measured too slow or undecidable (`a-construction-s-identities-are-a-generated-cache`; D10 `[coincidence.door]`). Today they are hand-written and are not generated.

7073 adds a candidate fourth: an extrude's caps are normal to its heading. It is needed so that a traced profile drawn on a face's placement chart stays tangent by construction. The build first tries rung 3, on the box mitre's precedent (`dot(d, cross(d, t))` is identically zero). Ev allowed it to join the side channel if rung 3 fails, "since we'll be revisiting it later". This row is that revisit.

## What deciding it needs (`design`)

One consistent source for what the door may assume about a construction:
- **Measure rung 3 on each existing hand statement.** For example, coaxiality under FORK-S6-1's option (b), whose polynomial fold was unmeasured. Retire each statement rung 3 proves within budget.
- **For the rest,** decide the mechanism: a cache generated from the symbolic evaluation and checked against it (the parked row above), or something else.
- **One constraint:** the door must never certify a coincidence the geometry code does not hold. That is the information-flow risk of a second description.

Weigh with designers first.

2026-11-18 (DOCTAIL `tracing-reads-the-faces-chart-and-traced-frame-retires`): **the candidate fourth was not added: rung 3 proves it.** `coincide/replay.rs` `swept_along` reads the traced face at `Sym` where the profile reads it. It takes the face's cylinder axis into the sketch's coordinates and discharges its two components across the sketch's `z`. Every chart row discharges within the door's budget (256 terms), each in 2 to 5 ms of the door in a debug build, on DAGs of 107 to 613 nodes over at most 4 symbols. That includes a cylinder drawn on a frame spun by a free angle, whose cap's chart turns by the least turn. A spin about the frame's own `x` by a variable stays undischarged (`Otherwise`), as it should. The same reading also proves a frame read off a rim, where `stated::frame_z` reads no `Axis` one with the wall's. That is evidence that the first-rung heading statement (`frame_z` with `slides_along_its_generators`) may retire to rung 3 too. Its first-rung path stays for now, and a cheap first rung spends no replay where it proves.

- 2026-12-13 — (UX orchestrator, filed by a lane) **One more fact a construction guarantees that the door does not read: a sweep's cap lies on the face its profile is drawn on.** A profile drawn on a face stands in a `PoseDef::FaceChart` frame (`crates/editor-core/src/pose.rs:350-376`). The frame's `z` is the face's outward normal, and its origin moves only along the two axes the orientation leaves in the face's plane, so the sweep's cap at the sketch station lies on the face's plane by construction. The rung-1 walk does not follow the chart. `construction` (`crates/editor-core/src/coincide.rs:1507-1617`) ends a minted cap at `Origin::Minted` (the `_` arm, `:1591-1601`). The only minted role it carries onto a plane read off a face is a split's `SectionFace`, through `plane` (`:1460-1485`). `FaceChart` appears nowhere in `coincide.rs` or `coincide/`. So in exploratory drive 2's run 3 (`work/ux/a-row-of-holes-lights-the-checks.md`, "Drive 2 follow-up" item 3), the pin is drawn on the plate's bottom face and its cap there is still "two constructions" against the plate's bottom cap. Nothing was run to confirm that this walk is the reason. Read with this row's question: such a statement is one more hand-written fact of the kind this row asks to give one source, or rung 3 should prove it. Rung 3 did not prove the drive's case either (`two-caps-flush-on-one-constant-plane-are-not-shown-identically-zero`). Two things to settle before building it: the cap on the sketch station is `Start` only for a positive distance (`work/refs/a-negative-extrude-names-its-sketch-plane-cap-the-end-cap.md`); and a pattern member's copy reaches its origin through member maps the plate's cap does not have, so a translation in the plane would also have to count as fixing the plane, as a reflection fixes its plane today (`coincide.rs:1555-1566`).


## Read 2026-12-26 (nothing run)

The 2026-12-13 note's "`FaceChart` appears nowhere in `coincide.rs` or
`coincide/`" no longer holds as text: `plane` (`coincide.rs`) and three
matches in `coincide/stated.rs` name it. Its substance holds in `plane`:
`FaceChart` is in the arm that answers the pose itself (`Origin::Pose`),
beside `Slide`, `Spin` and `Through`; only `Flip` and `Plane` are followed
to a face. In `walk`, a minted cap still ends at `Origin::Minted`, and
`SectionFace` is still the only minted role carried on to its tool's plane.
So the walk still does not say that a cap lies on the face its profile is
drawn on.
