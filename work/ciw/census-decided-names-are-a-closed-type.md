---
id: census-decided-names-are-a-closed-type
kind: unit
title: decide* takes a closed decision type per door family, and the recourse rosters are deleted
status: dispatched
opened: 2026-12-11
priority: P4
cost: X
points: 12
design: true
refs: [8965]
branch: ciw/census-decided-names-shape
pr: 9460
---

From PR 8965 (Q7b, Ev: direction approved, no `[ev]` PR needed unless the design is unclear). `geom_core::k_stats::decide*` takes a closed decision type per crate (as `profile`'s `Gate` does) instead of `name: &'static str`, and `Indeterminate::predicate` holds that type; tests compare the variant. This implements DESIGN's recourse clause (ii), "never a lookup by predicate name". It deletes the eight `tests/recourse_roster.rs`, `crates/test-utils/tests/predicate_name_coverage.rs` and `test_utils::source::{predicate_census, roster_violations}`, and with them topo's roster. Run designers on the type's shape first (designer C's sketch: a sealed `trait Decision { fn name(self) -> &'static str }` implemented by each crate's closed enum).

**2026-12-15, the designers' pass.** One Opus and one Fable designer, one reconciliation round. They agree on the shape: a `Decision` trait and a `decisions!` macro in geom-core, a fieldless enum per door family (not per crate), and one erased `Copy` token in `Indeterminate`. They also agree on migrating behind a temporary `From<&'static str>`, crate by crate, each crate's roster deleted in its last PR. They split on whether each predicate row carries its subject words or the door's decision does. The per-module scope and that split are asked of Ev on the `[ev]` PR this row's `pr` names.

**2026-12-17, Ev's answers (PR 9460).** Per module (one enum per door family, in topo per home); the words belong to the door's decision (option A); the K stream carries the typed token and derives each key from the type; and a decide door returns its family's typed `Escalation<D>`. The plan is the PR body's "What lands".

**2026-12-17, step 1 (on this PR).** geom-core gains `decision.rs`: the `Decision` trait, the `decisions!` macro (key `<crate>::<Enum>::<Variant>`), the erased `Predicate`, `Escalation<D>` (private fields, minted only by the funnel through a sealed token) and `Names`, what a door takes. The `k_stats` doors take `N: Names` and return `N::Escalation`: a decision gets its `Escalation<D>` back, and a `&'static str` still gets the bare `Indeterminate`, so no unconverted site changes. `Indeterminate::predicate` holds the key as text until the close-out, which swaps it to the token when the string arm goes. `predicate_name_coverage.rs` is deleted. The doors outside `k_stats` (`ladder`, `solved`, `period`, `unit_vec`) take names until geom-core's own conversion.

**2026-12-17, step 2 begins: geom-core's doors take a decision.** Every geom-core door outside `k_stats` that decides under a caller's name (`UnitVec3::{new, new_scaled, levered}`, `decide_unit_direction`, `RigidMotion`'s orthonormalizing and turning doors, `solved::{decide_reaching, decide_reaching_signed, decide_admit}`, `Period::decide`, `Extent::{forward, forward_by_arc, decide_signed}`, `Rounded::divisor`, `ladder::{decided, read_identity, data_beneath_sum}`, `Rung::{decide, decide_magnitude}`, `k_stats::{decide_across, decide_across_reported, gate_measured, read_in_turn, read_in_turn_after}`) takes `N: Names`. A door whose own error leaves the family erases through `Names::erase`; `decide_across` hands back `N::Escalation`. A string still names, so no caller changes. `TurnRows` keeps its `&'static str` rows until a crate converting a turn site needs it.

**2026-12-17, geom-core's own names converted** (branch `ciw/decided-geom-core-names`). Its production names are `decisions!` enums: `RigidCheck` (the seven rigidity margins, which `RigidMotionError::{NotRigid, Undecided}` and editor-core's `FrameFault::NotRigid` now carry, and `not_rigid_reading` matches exhaustively), `LeastTurn::Conditioning`, `UnitDirection::Arm`, `period::PeriodRow` (the F31 rows), and `FrameInput`, which was already the frame doors' closed type and is now also what they decide under. The macro gives each enum an inherent `const fn key`, so a table that still matches on text (editor-core's mate words, topo's `decision_words`) derives the key from the type. geom-core's test-module literals convert at the close-out. `tests/recourse_roster.rs` and its slow-set entry are deleted.

**2026-12-22, geom's names converted** (branch `ciw/decided-geom`). One enum per door family: `CarrierRead`, `FootRead`, `ComposeSeam` (curves), `ConicRead`, `EllipseFrame`, `SpiricFrame`, `ChartPointRead`, `AzimuthCut`, `SpiricSite`, `RadiusMint`, `RingConvention`, `SpindleEnd`. geom's row registry goes with them. A door that decides under a caller's name (`Ray::ahead`, `SpineRegular::regular_as`, `Azimuth::principal_as`) takes `N: Names`, and `RadiusNotPositive` and `NotARing` carry the site as its enum. topo's `decision_words` reads a geom decision by an exhaustive match over `CarrierRead`. `tests/recourse_roster.rs` is deleted.

**2026-12-22, profile's and editor-core's names converted** (branch `ciw/decided-profile`). `profile::Gate`, already the validator's closed type, is declared through `decisions!` and is what every profile door decides under; its table no longer holds a name, and `PathError`'s two size refusals carry the `Gate`. geom-core's turn and forward readings (`TurnRows`, `TurnUndecided`, `NotForward`) are generic over the decision, so a caller gets its own escalation back. editor-core's families are `SelectionRead`, `NameRead`, `TraceRead`, `AssertionRead`, `EvalRead`, `MeasureRead`, `MateRead`, `ReplayRead` and `AtRestRead`; its naming filter asks `NameRead` where it matched a name prefix, and its words table is keyed by the enums' keys. Both rosters are deleted. profile's rows on each gate's ending move to `tests/gate_endings.rs`.
