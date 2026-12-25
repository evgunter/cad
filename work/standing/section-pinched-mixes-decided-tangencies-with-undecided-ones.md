---
id: section-pinched-mixes-decided-tangencies-with-undecided-ones
kind: issue
title: "Three SectionError variants (Pinched, DegenerateOperand, Unaccounted) each mix several standings, so refusal() aborts on all of them"
status: open
opened: 2026-11-10
priority: P3
cost: H
---


Found splitting `geom_brep::SectionError` by standing (`onecopy/section-error-standing`). `SectionError::refusal` stands `Pinched` (`crates/geom-brep/src/intersect.rs:740`) as an abort, because it mixes classes.

## What

`Pinched { predicate }` is raised for two kinds of reading:

- **Tangencies decided `Zero`, which are in band.** These are the torus arms' pinch, which is decided zero only (`pair_section/torus.rs:472`; its undecided margin already goes to `Escalated`), the cylinders' bisector (`pair_section/cylinders.rs:388`), and the spline section's decided critical values and nodes (`pair_section/spline_implicit.rs:1240`, `:1276`, `:1317`, `:1337`, `:1421`).
- **Tangencies whose undecided margin is dropped.** `whole_reading_refused` (`pair_section.rs:1299`) maps every `SsiError::tangency()` (`ssi.rs:1357`) to `Pinched`. That includes `BoundaryGraze` and `BoundaryTangent` with `BandVerdict::Undecided(cause)`, and `TransversalityBand`. Also `spline_implicit.rs:1041`, which re-reads an `Unaccounted` as a pinch. The torus arms' `Pinch::named` readings (`torus_arms.rs:391`, `:658`, `:717`, `:745`, `:762`, `:969`, `:1081`, `:1162`) take an undecided `sign_as` (`torus_arms.rs:65`, `.ok()`) as a tangency the same way.

A dropped margin may be poisoned, and a ladder must never read past a possible fault, so the variant aborts as a whole.

## What closing it takes

Route each undecided tangency to `SectionError::Escalated(cause)` where it carries its cause: `BandVerdict::Undecided`, and a `Pinch::named` read from an `Err`. Then `Pinched` is decided `Zero` only, and it stands `InBand`. The spline rows that pin `Pinched { predicate }` move to `Escalated` where their tangency was undecided. Measure which ladders reach it first. The ladder today reaches `SectionError` only through the plane-cone apex section, which never raises `Pinched`.

## Limb 3's undecided enclosures (PR 8922)

`read_crossing` (`pair_section/spline_implicit.rs`) maps a limb 3
`TubeStraddles` (a decided sliver) and the undecided-enclosure class
(`SsiError::tube_enclosure_undecided`: `CertificateEscalated` on
`TUBE_STRADDLE` or `TUBE_STRADDLE_END`) to `Pinched { CRITICAL_TUBE }`.
On main that class reached it as a decided-`Zero` `TubeStraddles`, so
the pinch it reads is unchanged; it is now one more undecided tangency
this row routes to `Escalated`. An in-band clearance's escalation
(`ssi_tube_transversality`) already keeps `SectionError::Escalated`.

## Merged from section-degenerate-operand-mixes-a-radius-at-the-band-with-invalid-operands

Found splitting `geom_brep::SectionError` by standing (`onecopy/section-error-standing`). There, the cone's aperture and seam guards decided `Zero` became `SectionError::ConeAtTheBand`, which stands in band. `DegenerateOperand` (`crates/geom-brep/src/intersect.rs:695`) still aborts as mixed.

### What

`DegenerateOperand { what }` still carries the following:

- **Radius guards decided `Zero` (in band) beside radii decided negative (1(a)).** These are the cone-cylinder guard (`intersect.rs:3126`), the cylinders' radius guard (`pair_section/cylinders.rs:306`), and the decided arm of `PoseRefusal::Radius` and `TorusPoseRefusal::Radius` (`pair_section.rs:214`, `pair_section/torus.rs:218`), whose verdict keeps the `Sign` apart.
- **A poisoned net height** (`pair_section/spline_implicit.rs:362`), row 3 or 4.
- **A partner the implicit form does not read, or a composite that does not certify** (`pair_section/spline_implicit/curved.rs:90`, `:167`, `:172`, `:248`).

### What closing it takes

1. Split the decided-`Zero` radius into its own in-band variant, beside `ConeAtTheBand` and named for the situation. The decided `Sign` is already at each guard and in `PoseRefusal::Radius`'s verdict.
2. Give the poisoned height and the unread partner their own classes: a fault, and a lane not built.
3. Then `DegenerateOperand` is the decided-negative operand alone, a 1(a) abort, and `SectionError::refusal` loses its mixed arm for it.

## Merged from section-unaccounted-carries-its-cause-as-text

Re-homed from the closing note on `the-section-tables-refusal-states-no-standing` (2026-11-12, CLEAVETAIL's lily-wall8 lane), when `onecopy/section-error-standing` closed that row.

### What

`SectionError::Unaccounted { cause: String }` (`crates/geom-brep/src/intersect.rs:762`) is what `whole_reading_refused` (`crates/geom-brep/src/pair_section.rs:1299`) makes of every `SsiError` that is neither a tangency nor an escalation (`:1307`). It renders that error to text.

- **Its standing aborts as mixed** (`SectionError::refusal`). An accounting that did not close (a fault) and a branch that did not certify sit beside a budget spent (`SsiError::CellBudget`, a bound on the work), and only the text tells them apart.
- **A consumer matches it by its words.** Lily wall 8 (`demos/tour/src/lily.rs`, `wall_probes`) pins `GermSectionUnbuilt { why: Refused(Unaccounted { cause }) }` and can tell the budget from the other causes only by `cause.contains("cell budget")`.

### What closing it takes

Carry the cause typed (the `SsiError`, or a cause enum read off it), and state its standing per cause. A budget is a bound on the work. A failed accounting or an uncertified branch is the reading's own refusal, by its class. Then the lily pin matches the variant, and `SectionError::refusal`'s mixed arm loses `Unaccounted`.

Priced H on 2026-12-24, when the two rows above were merged in. Closing it empties the mixed arm of `SectionError::refusal`. The decided-`Zero` radius named above went with the section arms' radius guards; the poisoned height and the unread partner remain in `DegenerateOperand`.
