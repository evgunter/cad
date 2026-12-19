---
id: two-caps-flush-on-one-constant-plane-are-not-shown-identically-zero
kind: issue
title: a pin subtracted flush with a plate's bottom leaves the two caps on the constant plane z = 0 'not shown identically zero': measure the plain case, then through a pattern
status: open
opened: 2026-12-13
priority: P1
cost: M
refs: [a-row-of-holes-lights-the-checks, a-seat-between-two-constructions-of-one-carrier-is-unproven]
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
