---
id: the-microradian-drum-unions-sector-bound-reads-no-departure-at-1e-12
kind: issue
title: The drum union a microradian short of square refuses CurvedSectorSideUnsupported at ε 1e-12 (charge 1.05e-13 Zero, the bound reaching the charged reading), where the default band builds it SOUND; red since PR 8579
status: open
opened: 2026-12-09
priority: P2
cost: M
refs: [a-held-pierces-charge-zero-refuses-with-no-second-order-reading, a-near-right-angle-cylinder-pair-stops-at-a-first-order-sector-side]
---


Filed by GREEN (`green/drum-pair`), which pinned the rows red at 1e-12
and closed its main-red row
(`main-red-the-microradian-drum-union-refuses-its-sector-side-at-1e-12`)
on this one.

## What

At ε 1e-12, `topo::union` of `crates/sweep/tests/a_near_right_angle_drum_pair.rs`'s
drums at the turn `π/2 − 1e-6` (`cyl(0.5, 1.0)` against itself, B turned
about `x` and moved by `(0.3, 0.2, 0.1)`) refuses

    CurvedSectorSideUnsupported { verdict: Zero(Classified { margin: 1.05e-13, band: { zero: 1e-12, escalate: 1e-11 } }) }

in both member orders: margin 1.0499999997761203e-13 for `A ∪ B` and
1.0499999999779608e-13 for `B ∪ A` (review probe 48283270613).

The same union builds SOUND at the closed form in both member orders at
the default ε, and built SOUND at 1e-12 before PR 8579. A tighter band
refusing a pose the looser band builds is not the band's honest
"unresolved": tightening the tolerance, the refusal's own recourse, is
what makes it refuse.

It is not monotone in the turn either. At ε 1e-12 the filed turn
`1.5707963`, closer to square than the microradian turn, builds OK
SOUND in both orders (pads 3.4e-12 / 3.3e-12, 878 s, probe
48283270613), while the microradian turn refuses.

## Bisected (hosted probes, `probe.yml` at ε 1e-12, `a_turn_a_microradian…`)

- `226185f200` (PR 8169) green: run 48265291837.
- `34ebbacc2e`, the merge of PR 8579 (`splice/germ-plane-since-7920`,
  "a bound's side at a shared vertex is where its curve goes past it"),
  red on this refusal: run 48268632323.
- `4ba4f2308f` (PR 8617), the merge just before 8579's, green: 48268604503.

PR 8579 made `boolean::sectors::side_read` the one vertex-pair side
reading: a bound with a curve behind it reads by its departure
(`departure_side`), and a bound with no departure falls to
`charged_read`, which refuses a verdict the charge ties rather than
reading it one order down (`charge_tie`). Before it, PR 7174 tied the
charge's Zero (`TiedBy::Charge`) and read the tie by its jet, which
decided this pose at every ε. So at 1e-12 the bound reaches the charged
reading (`charged_read`): either its departure reads no side there (or
`On`), or the bound has no curve behind it. Which of the two is not
determined.

Two docs still describe the pre-8579 mechanism, a charge Zero "read one
order down by its jet": `boolean::sectors::datum_code`'s doc
(`sectors.rs`, around line 639) and `BooleanError::CurvedSectorSideUnsupported`'s
doc (`boolean/mod.rs`, around line 3455). Sweeping those is this row's.

## Reproduce

    gh workflow run probe.yml --ref main -f package=sweep \
      -f filter='test(a_near_right_angle_drum_pair::)' -f eps=1e-12 -f slow=true

After the pinning PR merges these pass on the pin: drop the pin
to see the refusal. Or locally
`CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep --ignore-default-filter -E 'test(a_near_right_angle_drum_pair::)'`.

## Pinned

- `a_near_right_angle_drum_pair::a_turn_a_microradian_short_of_square_builds_at_its_sliced_volume`,
  pinned red at 1e-12 on this refusal (its 1e-6 pin is SPIRICARM's pad row).
- `a_near_right_angle_drum_pair::the_unions_ask_refuses_where_the_stuck_wall_meets_the_row`
  (PR 8703), pinned red at 1e-12 on the same refusal, now citing this row.

The pins hold `A ∪ B`'s stop alone; `B ∪ A`'s differing margin is not
held.

## Done when

The bound's side at this pose is read at 1e-12 (both orders build SOUND
at the closed form, the pins above go red and are lifted), or the
refusal at 1e-12 is shown right while the default band builds, and the
pins are re-written to say why.

- 2026-12-20 — **The union builds at 1e-12 again since PR 9591
  (`oneround/conic-distance-walk`, merge `ab8d774cae`).** Found by
  BOXFINISH's nightly-1220 lane (`boxfinish/nightly-1220`, triaging
  nightly run 50585610945). Both rows GREEN pinned red here now pass
  their stops at ε 1e-12, so they are red:
  - `a_turn_a_microradian_short_of_square_builds_at_its_sliced_volume`
    ("pinned to stop on [\"A ∪ B: ERR CurvedSectorSideUnsupported\",
    \"MarginDiag(Value(1.04999999\"] at ε = 1e-12, and it passed");
  - `the_unions_ask_refuses_where_the_stuck_wall_meets_the_row`
    ("pinned to stop on [\"A ∪ B: builds, got
    CurvedSectorSideUnsupported\"] … and it passed").

  Hosted `probe.yml`, ε 1e-12, slow set, the file: the stops hold at
  `819bd42a26` (run 50630571684) and `e1534e48d7` (run 50632443621;
  only a `[skip ci]` render commit lies between it and the merge's
  first parent). They pass at the merge (run 50632449887), at
  `361a528204`, `8e1442706f` and `a2e32723fa`, and on main
  `984fda1259` (run 50615692150). The first row takes 992 s at 1e-12
  on a hosted runner. Not read past that: whether the build is SOUND
  at its sliced volume, and so whether this row closes with the pins
  lifted, is the owner's reading. The pins' text is in
  `crates/sweep/tests/a_near_right_angle_drum_pair.rs`.

  Reproduce:
  `CAD_TOLERANCE_EPS=1e-12 cargo nextest run --profile ci -p sweep --ignore-default-filter -E 'binary_id(sweep::all) & test(a_near_right_angle_drum_pair::)'`
