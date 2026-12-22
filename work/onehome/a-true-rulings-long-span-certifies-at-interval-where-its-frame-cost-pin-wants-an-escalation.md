---
id: a-true-rulings-long-span-certifies-at-interval-where-its-frame-cost-pin-wants-an-escalation
kind: issue
title: Since PR 7631 a true ruling's long span certifies at Interval at ε 1e-12, where ruling_reading_rows' frame-cost pin wants pcurve_envelope to escalate
status: closed
opened: 2026-12-02
priority: P2
cost: E
closed: 2026-12-04
pr: 8259
---

Moved here from GREEN's main-red row
(`main-red-a-true-rulings-escalation-window-is-missed-again-at-1e-12`,
closed by PR 8085). VGEOM's PR 7944 found it on 2026-12-01.

## Measured

At `CAD_TOLERANCE_EPS=1e-12`,
`geom-brep` `pcurve_cache::ruling_reading_rows::a_true_ruling_keeps_the_closed_form_on_both_nappes`
panics in `certifies` (`crates/geom-brep/src/pcurve_cache/ruling_reading_rows.rs`):

> σ 1, φ 1, over (0.5, 40.0): pinned to escalate pcurve_envelope in (1.05e-12, 1.2e-12) at Interval at ε 1e-12: Ok(())

The long span's `Interval` certificate now certifies. The row's
frame-cost pin, re-pinned to that window by GREEN's PR 7558 on 11-23,
expects it to escalate.

## Cause: bisected

Bisected on hosted CI (GREEN U27's probe run 47050055676, `git bisect
--first-parent` from `aafd028109`, green at the 11-30 nightly, to
`05056a4a5b`, red at the 12-01 nightly). The first bad merge is
`56610d06aa`, **PR 7631 (`onehome/mints-g3`)**. Its parent `d140bf195a`
passes.

The move is toward correct. The pin's doc says the escalation came from
two frame widenings together, the polar enclosure of a stored frame
(#7131) and the bracket frames (fork 274). Either one alone certifies.
7631 changes how carrier frames are minted, so one of those widenings
has narrowed on this ruling.

## Held

Since PR 8085 the whole row is `test_utils::pinned_red::row` at 1e-12 on
that panic. The default and 1e-6 rows run as written.

## Owed

Read what 7631 narrowed. Then retire or narrow the `pin` in
`a_true_ruling_keeps_the_closed_form_on_both_nappes` (σ, φ and span may
not all have moved: only the first combination was read), update the
cause in its doc, and lift the whole-row pin.

P2: red only at 1e-12, and the move is toward correct.

## Closed (ONEHOME, 2026-12-04)

The pin and the 1e-12 `pinned_red` hold are gone. On main `b7db460e6c`,
every σ ∈ {1, −1}, φ ∈ {1, −2.5} and span ∈ {(0.5, 2), (0.5, 40)}
certifies at both scalars at ε 1e-12, 1e-9 and 1e-6. It certifies at
1e-12 too with `Real::square_frame` answering `None`, so the narrowing
is PR 7631's alone, as GREEN bisected; PR 7609's centered form is not
needed. `certifies` loses its pin parameter, which nothing else passed.
