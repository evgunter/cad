---
id: pieced-arc-contact-reads-on-the-curve-beside-curve3-on-carrier
kind: issue
title: PiecedArc::contact decides that a point is on a spiric or spline edge by its own ball walk, beside Curve3::on_carrier
status: open
opened: 2026-12-25
priority: P3
cost: M
refs: [point-to-carrier-distance-is-spelled-seven-times]
---


Cut from `point-to-carrier-distance-is-spelled-seven-times` at its re-read on 2026-12-25.

`PiecedArc::contact` (`crates/topo/src/pieced_arc.rs`) reads whether a point is on a spiric or spline boundary edge by its own walk over balls, with rows of its own, where `Curve3::on_carrier` answers for the whole carrier. First settle whether the two ask one question: the arc's is about a span, and `geom_brep::curve_pair`'s `CarrierSpan::contact` composes that from the carrier's reading.

## Read 2026-12-26 (nothing run)

Do the two ask one question? No, not `PiecedArc::contact` and the carrier's reading alone. `contact` answers for a span and with three answers: `End` (either end within the band), `On`, `Off`. The ends come first, and the walk over balls (`pieces_contact`) runs only where both are decided clear.

The like question is `CarrierSpan`'s (`geom-brep`, `curve_pair/span.rs`, `read_steps`): ends first (`ends_read`), then the foot's `on_carrier`, then the place along the span, with `Place::End`, `Inside` and `Past`. Those match `End`, `On` and `Off`.

Two differences a merge has to settle:
- `CarrierSpan::contact` needs `T: StoresFoot` and a parameter `near` to seed the foot. `PiecedArc::contact` takes neither, and `region::pieced_edge_hit` is only `T: Decide` with no seed to pass.
- The refusals differ. `ArcRefusal::Unsettled` (depth or budget spent) becomes `UncrossableCarrier` in `pieced_edge_hit`, where the span gives `SpanRefusal`.

Callers outside tests: `region::pieced_edge_hit`, and the `Spiric` and `Spline` arms in `containment.rs`. The next step is whether those callers can carry `StoresFoot` and a seed.
