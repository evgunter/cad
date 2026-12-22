---
id: two-caps-flush-on-one-constant-plane-are-not-shown-identically-zero
kind: issue
title: a pin subtracted flush with a plate's bottom leaves the two caps on the constant plane z = 0 'not shown identically zero': measure the plain case, then through a pattern
status: closed
opened: 2026-12-13
closed: 2026-12-21
priority: P1
cost: M
refs: [a-row-of-holes-lights-the-checks, a-seat-between-two-constructions-of-one-carrier-is-unproven, a-select-whose-two-arms-are-one-form-keeps-its-atom]
branch: coincide/flush-caps-on-one-plane
pr: 9730
---


Filed by a filer lane for the UX orchestrator, 2026-12-13, from exploratory drive 2 and a design review of it. The code was read in the tree at `3344c734d4`. Nothing was run by this lane, and nothing below has been measured.

## Finding

In exploratory drive 2 (`work/ux/a-row-of-holes-lights-the-checks.md`, "Drive 2 follow-up" items 1-3), the plate and the pin are each a free profile extruded off the one plane the GUI gives a free profile, so both bottoms lie on z = 0. The pin is patterned and subtracted. Each member's pin cap on the plate's bottom raises a caution:

> … the start cap of "Extrude 1" … continues on one carrier with member 0's copy of the start cap of "Extrude 2" …, joined at "Union 1" from Place 7675218c3c71, decided from values (a pair of planes its margins read as one, margin 0e0), is not proven structural: the two cells are two constructions, placed or reflected apart; with every variable a symbol, neither the carriers' verdict nor the deciding margin is shown identically zero within the door's budget — Recourse: build the cells as one construction of the same variables, …

The unfused run (item 2) leaves the same caution for the one member picked, and so does the run with the pin drawn on the plate's bottom face (item 3).

Both caps lie on their sketch plane, z = 0. No value written in the build moves that plane: the distances move only the far caps, and the pattern steps along x, within the plane. So the two carriers are one constant plane, and the residual between them is zero as a polynomial. The replay should prove this row. That it says "not shown identically zero" is a defect in the replay, unless the plane is not in fact constant in the replay's reading.

## Where the words come from

- The clause is `Unreplayed::Numeric` (`crates/editor-core/src/coincide.rs:346-349`). With the recourse "build the cells as one construction", it is `numeric(Undischarged::Otherwise)` (`crates/editor-core/src/coincide/replay.rs:442-456`): the tier read the form whole and did not reduce it to zero. It is not `OverTheBudget` and not `KeepsAnOpaqueAtom`.
- `prove_row` (`replay.rs:284-359`) first asks `carrier_verdict` (`replay.rs:548-584`). That reads both faces in the frame `Framed::computing_among` picks (`replay.rs:566`; `crates/editor-core/src/eval/framed.rs:456-474`: the first operand in its own space's coordinates, else the first operand) and discharges `seated_pair_decided`'s margin. If that fails, `prove_row` discharges the replayed row's own margin (`replay.rs:356-358`). Both failed here.
- "Two constructions, placed or reflected apart" means the two walks reached different origins through different chains of maps (`coincide.rs:534-537`). That is expected for a plate and a pattern member. It is why rung 1 does not prove the row, not why the replay does not.

## Candidate causes (both unverified)

1. **The computing frame of a family.** The member's cap is read through the pattern's member map and the placed copy (`Place 7675218c3c71`; in item 1 a second identity `Place` of the union). If the frame the pair is decided in carries the pattern's step as symbols that do not cancel, the residual is not reduced. For example, a direction that is normalised, or a pitch times an index read through a relative map.
2. **A cap carrier that is fitted rather than stated.** `swept.rs:941-957` states that a sweep's cap is its station's frame and that nothing is fitted, which argues against this for an extrude's own cap. Whether every copy on this path keeps that stated plane is unread. `a-seat-between-two-constructions-of-one-carrier-is-unproven`'s 2026-11-14 note says a fitted carrier would still meet the door's limit.

## The measurement, before any fix

This is the design review's smallest repro, as a test beside `crates/editor-core/tests/g_ring_closure_measure.rs` (its `a_seat_between_two_constructions_of_one_carrier_proves`, `:396`, is the nearest proven shape):

1. Two free extrudes, the second placed into the first's space at the identity and subtracted, their bottoms flush on z = 0. If this row is unproven, the defect is in the replay of two constructions on one constant plane, with no pattern involved.
2. The same with the tool made by a linear pattern of the second extrude and its union, fused and unfused. If only this case is unproven, the family's frame (cause 1) is the suspect.

Report each case's `Undischarged` arm and the residual's form.

## Priority and cost

P1. It blocks the recommendation on `a-row-of-holes-lights-the-checks` (P1, design): whether a correct row of holes raises cautions cannot be settled while the door may be failing to prove a trivially true row. A blocker takes the band of what waits on it (`work/README.md`, Priority). M: one measurement test with two cases, and a fix whose site is one of two named candidates. It goes to H if the cause is the replay's frame algebra for families in general.

## Measured (2026-12-21)

The GUI drive, re-run on main at `e91a1a51a3` (`crates/viewer/examples/drive.rs`, the script above, fused): `checks: 1 warning, 8 cautions, 1 note`, the same eight cautions. The saved document is two free extrudes (a 10 mm rectangle 3 mm deep and a 1 mm circle at x = −3 mm 10 mm long), the pattern a `Place` into the pin's own space whose bundle is `k·pitch` on the x slide and the constant `0` on every other freedom, its `Union`, the union's identity `Place` into the plate's space, and the subtract. No value moves either cap's plane.

The design review's repro, `crates/editor-core/tests/two_caps_flush_on_one_plane.rs`, before the fix:

1. **The plain case is unproven**, with no pattern: the pin stood in the plate's space and subtracted reads `SameOriented PlaneLadder unproven/Numeric/OneConstruction`, `Undischarged::Otherwise`. So the defect is the replay's reading of two constructions on one constant plane, not the family's frame.
2. The fused row (four plane rows) and one member stood alone (one) read the same.

Neither candidate cause. The kernel's verdict stands on three Zeros. The plane ladder's tilt and offset are `0` as forms and discharge. The third is the gap over the faces' boundaries (`geom_brep::plane_gap::FacesReach::sup`), read over the pin's circular rim through `ArcWindow::extent`'s crest test. Its form is a nest of `max` and `abs` around `select(min(π − 2·abs(atan(1)), 0), 0, 0)`: both arms the zero form, the decision exactly zero. The tier keeps such a `Select` as an atom (filed on DECIDE as `a-select-whose-two-arms-are-one-form-keeps-its-atom`). The row's own margin (`prove_row`'s second rung) carries the same bound. A polygon's boundary is read as points, so two rectangles flush prove (`g_ring_closure_measure::flush_tops_sharing_one_long_span_are_proven_at_every_length`), and a circle's rim does not.

## Closed

The door reads two planes whose verdict over their faces does not discharge over the ball enclosing them as well: `topo::boolean::seated_planes_over_ball`, the same ladder with no face read (`geom_brep::carrier_eq::pair_door_reading`). Its bound `‖n₁ × n₂‖·R + |e|` is zero as a form wherever the two carriers are one plane as forms, which is a theorem that they are one plane at every value. `replay::carrier_verdict` tries it only for a plane pair whose kernel verdict over the faces is left. All the flush cap rows of the repro prove (`CarrierVerdict`). The drive's four member-3 cautions stay: member 3 grazes the plate's side wall at the current values, which is item 4 and `the-pattern-tool-asks-nothing`, not this row.

A plane pair the ball leaves too is a coincidence of values, and its recourse is read off the ball's margin, the residual `|e|`, so two depths typed alike name the one variable edit at the end caps as their rim's fusions do (`OneVariable`); the row's reason (and so whether the recourse is one construction) stays the faces'.

Pinned by `two_caps_flush_on_one_plane::a_pins_cap_flush_with_a_plates_proves_one_carrier` (the plain case, every row), `two_caps_flush_on_one_plane::a_row_of_pins_flush_with_a_plate_proves_each_cap_one_carrier` (fused, every row, and one member), both red before the change, and `two_caps_flush_on_one_plane::a_pin_as_deep_as_the_plate_names_one_variable_at_its_end_cap` (end caps `OneVariable`, start caps proven). All three are in the slow set. The ball read itself: topo's `two_planes_are_read_over_their_ball`.

Sweep: the symbolic readers of a plane pair's verdict (`seated_pair_decided`, `carrier_pair_decided`, `pair_door_reading_over`, `FacesReach`, every `deferred::discharge` site in `editor-core`) and the door's tests asserting a plane row unproven. The hit list and dispositions are in the PR body.

