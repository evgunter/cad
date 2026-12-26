---
id: contact-verify-spells-the-orientation-and-second-order-margins-beside-their-homes
kind: issue
title: contact_verify spells the second-order margin and the parallelism lever choice beside certify's and dihedral's homes
status: closed
opened: 2026-10-25
priority: P1
cost: M
branch: honeone/contact-verify-margins
closed: 2026-12-25
pr: 11005
---

Cut from `lever-arm-fold-six-hand-rolled-siblings` by the PRED
re-census (2026-10-25, main `2d5677e1`). These are the parts of that
row that sit in `topo::boolean::contact_verify`'s
`tangent_locus_relation`. `contact_verify` is the declared-contact
verifier, and the census reads it at rest. D10 stage 4 retires declared
pairs and `ContactClass` on mates (INTENT, CONTACTHOLD), and
`tangent_table` still takes `declared: bool`, so this ground is under
the refactor hold and may be rebuilt or deleted. A unit taken now would
likely be undone.

What is spelled twice:
- **`contact_tangent_opposed`** levers `n1·n2` by `extent`, as certify's
  `tangent_gap_orientation` (`gap_orientation`) does. Neither reads
  `classify_material_pairing`, which levers by the folded arm, so the
  original "undisclosed twin" premise no longer holds: the twin is
  certify's orientation decide. Whether an orientation decide levered by
  extent, against one levered by the folded arm, is a deliberate split
  is the open question.
- **`contact_tangent_second_order`** and `contact_tangent_second_order_at`
  meter `Margin::sagitta(|κ_rel| − drift, arm)`. That is a drift-widened
  hand-rolled sibling of `geom_brep::tangent_second_order`.
- **The parallelism lever choice** is "`levered_inv(sin θ, |κ_rel|)`
  when the second order is definitely positive, else the folded value".
  Certify (`named_by_parallelism`) and `contact_tangent_parallel` each
  spell it. The margin itself already has one home,
  `certify::folded_parallelism`.

When the hold fires, re-read `contact_verify` against the tree first:
whether these sites survive stage 4 is the first thing to settle.

## Moved (2026-10-26)

PRED folded into PREDTAIL (Ev, in chat, 2026-10-26): PRED was handed back
`blocked` with this row and one other parked, and PREDTAIL now holds
PRED's parked rows beside its tail. Id, body and blocker unchanged.

**Re-read 2026-10-29 (INTENT, D10 hold):** re-parked on `a-glued-pair-is-re-read-through-the-declared-rung-which-bridges-in-band`. The sites survived stage 4: `contact_tangent_opposed`, `contact_tangent_second_order` and `contact_tangent_parallel` are at `crates/topo/src/boolean/contact_verify.rs:553`, `:634` and `:651`. `tangent_locus_relation` still takes `declared: bool` (`:291`), and that posture bridges in-band second-order residue. Whether the posture survives is that row's question, and it decides the second-order arm this row would fold.

Moved from PREDTAIL to HONEONE on 2026-11-02, by `git mv`, when PREDTAIL merged into HONEONE: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so the two came in under one budget.

## Its re-parking blocker closed (2026-11-03)

The 2026-10-29 re-read re-parked this row, in prose, on
`a-glued-pair-is-re-read-through-the-declared-rung-which-bridges-in-band`.
That row closed on 2026-10-30 (PR 6079), and the D10 hold lifted the
same day (#6103), so nothing named here gates the row. Dispatchable:
re-read the sites against main first.

**2026-11-03 (ONEDOOR wedge fold, PR 6443):** `geom_brep::material_kappa_rel` stays `pub` for `contact_verify.rs` alone. Every other reader takes the end through the whole-edge fold (`geom_brep::edge_wedge_over`), so when this row folds `contact_verify`'s second-order arm onto that home, `material_kappa_rel` should go to `pub(crate)`. That is the visibility fence this row owes.

## What remains (2026-12-24, tracker clean-up)

The orientation is settled: `tangent_pass` reads it through `geom_brep::gradient_alignment` with `folded_lever`, the certifier's own door. Two spellings remain in `tangent_pass` (`crates/topo/src/boolean/contact_verify.rs`): the drift-widened `Margin::sagitta(|kappa_rel| - drift, arm)` beside `geom_brep::tangent_second_order`, and the choice between `levered_inv` and `folded_parallelism` that `certify.rs` also makes. The hold is over: `tangent_table` takes a `Claim`, not `declared: bool`.

## 2026-12-25: done (PR 11005)

The four questions are methods on `geom_brep::TangentJet`. The single full
review found that the certificate and the table still picked the parallelism
lever by two rules, and the PR makes them one: the sampled second order's sign.
A few refusals of the table moved to the certificate's, none to or from a touch.
