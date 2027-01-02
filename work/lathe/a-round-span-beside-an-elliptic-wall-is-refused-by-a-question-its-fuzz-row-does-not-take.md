---
id: a-round-span-beside-an-elliptic-wall-is-refused-by-a-question-its-fuzz-row-does-not-take
kind: issue
title: A round span beside an elliptic wall can be refused in band by the miss, which its fuzz row panics on at ε 1e-6
status: closed
opened: 2027-01-02
closed: 2027-01-02
priority: P2
cost: E
---


`curve_face::conic_elliptic_rows::a_round_span_is_apart_where_it_is_past_the_escalation`
(`crates/geom-brep/src/curve_face/conic_elliptic_rows.rs`) draws a fresh seed
each run, and is red on some of them at ε = 1e-6. Two of some tens of runs:
one on PR 11910's branch, and one on main at 7be8f2974de, which that branch
does not differ from here. Main's panic is at line 168:

    InBand { rung: WithinBand, diag: PoseMargin(Indeterminate { margin:
    6.750707537520226e-6, band: { zero: 1e-6, escalate: 1e-5 },
    predicate: "geom_brep::WithinBandRead::Miss" }) }

The row's `said` takes an `InBand` refusal at the rung `Extreme` alone, and
panics on any other. The branch's run printed no seed, and neither does the
panic, since it comes before the case's `what` is made.

**Done when** the seed is found (print `test_utils::fuzz::replay()` in that
panic first), and either `said` takes that rung's refusal as the gap that it
is, with the row still asking how near the wall the span is, or the door stops
refusing there.

## Closed

The refusal is right, and the row takes it as the gap it is. It is given where the
span's five sample points all lie within `Kε` of the wall and one of them is past `ε`:
the span runs beside the wall over its whole length, and whether it lies on it is what
the band can't tell. The row goes on asking how near the wall such a span is, and its
panic prints the seed. The seed of the two red runs was not found. A conic `5 ε` off
the wall all round stands for it
(`a_conic_on_the_wall_lies_on_it`), and read alone it gives that same refusal.
