---
id: a-validity-check-an-arm-choice-and-an-off-log-check-stop-at-the-values-non-answer
kind: issue
title: A validity check, a selection's arm and an off-log check over a box each stop at the value's own non-answer, where the expression would settle them
status: closed
opened: 2026-12-06
priority: P1
cost: M
closed: 2026-12-23
---


ERROR-DESIGN E12's Decision (Ev, PR 7852, 2026-12-06): a margin's
sign, a value's validity, the choice of a selection's arm and the
range a measure reports are each read on the intersection of the
value's enclosure and a certified enclosure of the value's expression.
The sign is the read door's own row (this row's blocker). Named by the three designers of the wide-support fork when Ev asked how far PR 7852 reaches (2026-12-06; `probe/briefs/fork-wide-support/A-reach.md`, `B-reach.md`, `C-reach.md` on `boxfinish/briefs`), each from the tree. The site-by-site hit list is the reach census's (`probe/reach-census.md` on `boxfinish/reach-census`), appended here when it reports.

**The reads that stop at the value's non-answer today, beside the sign.**
- **Validity**: `domain_violation` and the `MarginDiag(Invalid)` early
  exit. Measured on the tour's first drive (M26 part 1): 0.80 % of
  4.37 million reads are invalid at the value; 35,048 invalid asks
  checked against members, none outside the first-order enclosure.
- **Arm choice**: `select_le_zero`, `min`, `max`, `sym/signed.rs`'s
  `enclose_form_deep`, `Period::run_from`.
  `a-select-arm-read-over-the-whole-box-leaves-its-domain-in-half-exp-and-a-ruled-regions-aim`
  holds two instances. M26 part 1 leaves 3,188 `period_near_mark` and
  3,048 `curve_pair_span_end_side` asks that the first-order reading
  does not settle: say what each is.
- **Off-log checks**: `k_stats::check_unlogged`; the reader door
  (`an-undecided-unlogged-check-sets-a-ray-aside-and-leaves-nothing-on-the-leafs-log`)
  decides where their attempts are recorded, and this row what they
  read.

The unit takes each kind through the read door once it exists, with
the count of asks each kind makes per leaf and what each costs (M28
measures the kinds not yet prototyped).

Signed: (BOXFINISH orchestrator)

## Sites (2026-12-06), from the reach census (`probe/reach-census.md` on `boxfinish/reach-census` at `365a6b5bc8`; read at the sites unless marked swept)

- **Validity outside the decision door** (swept, a class): about 30
  finiteness and domain gates (`is_bounded`, `is_poison`, NaN reads,
  a root's premise spelled as poison), `expr::refuse_non_finite`,
  `cover::chord_slack`, `certified_chart_arm`, `exact_certified`,
  `chart_partner_form`, the `CertifiedPoint` lifts: a value valid as
  an expression over the box is refused. Invalid-margin consumers in
  `sweep` (`settle.rs`, `validate.rs`) ride the read door itself.
- **Arms**: the mechanism is
  `a-selections-value-over-a-box-is-the-hull-of-its-arms` (a design
  question); this row takes the sites once it is decided.
- Sign reads on a bracket outside the door are
  `bracket-reads-decide-outside-the-decision-door-with-the-expression-in-hand`.

- 2026-12-20 — moved from BOXFINISH to READREACH by the track split (BOXFINISH log, 2026-12-20).

## Closed (2026-12-23): two of three done, the third kept once

- **Validity**: `is_poison` and `is_bounded` at `Sym` ask whether the
  value has ends, and the door gives a moving value ends where its own
  number does not certify and its expression is shown defined at every
  member (`Domain::Checked`). `readreach/one-view-of-ends`.
- **Off-log checks**: `k_stats::check_unlogged` decides through
  `Decide::sign_within`, so its sign was already the door's; its
  validity guards ride the two reads above.
- **A selection's arm**, with this row's two kinds of period ask, is
  `a-values-validity-and-a-selections-arm-are-not-read-through-the-door`.
