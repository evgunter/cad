---
id: the-certifying-scalar-arms-of-at-rest-policy-copy-their-finish-and-census-bodies
kind: issue
title: The four certifying scalar arms of AtRestPolicy copy their finish and census bodies verbatim
status: closed
priority: P2
cost: E
opened: 2026-12-13
branch: boxfinish/at-rest-arms-one-home
pr: 9691
closed: 2026-12-20
---


Found by the review of PR 9192 (gather-taker-census, MINOR item 4). That PR folded three of the box-scalar leaf arms (`leaf_assembled_completed`, `take`, `leaf_census`) into `topo::finish::box_leaf`, which the `Interval` and `Sym` arms of `AtRestPolicy` (`crates/topo/src/props.rs`) both call. What is left copied, method by method:

- `leaf_completed`: the same body (`Replay::of(Built::completed(..))`) in the `Interval` and `Sym` arms. It was not folded because the shared home would name the boolean engine's `ContactRecords` from `finish.rs`, which `engine-leaves` counts.

- `finish_completed`: the same body (`AtRestBody::validate(Built::completed(..))`) in the `f64`, `Probe`, `Interval` and `Sym` arms.
- `finish_assembled_completed`: the same body (`AtRestBody::validate_assembled(..)`) in the same four arms.
- `census_at_rest`: the same body (`body.validate_pseudomanifold(..).err().unwrap_or_default()`) in the same four arms.
- `flush_at_rest`: the same body (`census::flush_at_rest(.., Self::region_lane())`) in the same four arms.
- `leaf_as_finished` → `None`: `Interval` and `Sym`.
- The capability lanes (`offset_fit_lane`, `fitted_lane`, `spline_foot`, `nurbs_lane`, `section_lane`, `ssi_lane`, `shell_door`, `quad_lane`, `region_lane`): the same bodies in `Interval` and `Sym`, with different docs. `Sym`'s `clearance_lane` defers to its base where `Interval`'s answers `Some`.

Not folded there, because it reaches the `f64` and `Probe` arms the unit did not touch, and the capability docs differ on purpose (they say why the tier keeps each door).

**Owed.** One home for the four certifying arms' finish and census bodies (a shared function each arm delegates to, or default methods over a certifying-scalar bound), and a word on whether the `Interval` and `Sym` capability lanes should be one spelling with the tier's reason said once.
