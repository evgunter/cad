---
id: the-mitres-feet-distance-freezes-at-sym
kind: issue
title: A box mitre's feet readings freeze at Sym with every variable a symbol, so the turn's margin is not the zero polynomial
status: open
opened: 2026-10-10
priority: P1
cost: H
---

Found by INTENT stage 4 C+D (`carriers-compare-in-canonical-form`),
measuring every box mitre as Ev asked (2026-10-06: "output definitions
plus rung 3").

The coincidence door replays a document at `Sym<f64>` with every
continuous variable a symbol (`editor_core::analysis::var_env_symbolic`),
in a deferring session (`geom_core::sym::deferred`), and discharges a
row's deciding margin afterwards. On a box 2 × 1.5 × 1 with both rims
filleted (r = 0.1), all 8 `BatteryTurn` rows
(`sweep::blend::battery::turn_at`, `fillet3_turn_isosceles`) fail to
discharge:

- the margin is `max(|cos₁ − cos₂|·arm, |y₂ − y₁|)`; its early form is
  `max(0, sqrt(?a + ?b + ?c))`. The angle term is the zero polynomial,
  so the isosceles fact is an identity; the feet distance (each foot a
  `line_meet` of a band's trimline with the third edge's line) freezes
  into three opaque atoms;
- the margin's DAG has 1563–1566 distinct nodes and 19 parameter symbols;
  the session froze 268 nodes;
- discharge costs 0.11–19.9 s per row, 53 s for the eight
  (`SymRetry::none()`), or 0.2–27.8 s and 80 s under the drive's
  `kept_atom` ladder. Release build.

The two feet are one function of the dihedral, so at an isosceles turn
they are one point as an identity. Done when the eight rows discharge
as theorems at the door, or when the reason they cannot is a measured
limit recorded here. The probe is `probe_mitre_at_sym` in
`crates/editor-core/tests/coincidence_door.rs` (ignored; run with
`--ignored --nocapture`, release).

The door pins the eight rows unproven
(`a_filleted_box_records_one_unproven_turn_per_corner`). The disc's joints
are a sibling of a different kind, a cost rather than an identity:
`the-blend-joints-prove-only-past-the-door-s-budget`.

## 2026-10-12 — the verdict reads the feet alone (overrun step 1)

`a-non-isosceles-turn-overruns-past-the-mitre` step 1 replaced
`fillet3_turn_isosceles` with two readings, both lengths
(`turn_verdict`): the gap between the feet along the third edge,
`(y₁ − y₂)·L̂` (`fillet3_turn_feet_gap`), and the overrun chord
(`fillet3_turn_overrun_chord`, a norm), recorded jointly. The angle
term is gone, and with it the half the algebra closed: on the same
box, replayed at Sym, the gap renders as a sum of three frozen atoms
and the chords as `max(sqrt(…), sqrt(…))` over frozen atoms, so the
eight rows stay unproven. The gap takes no square root now, yet its
three atoms (the feet's `line_meet`s) still freeze.

## 2026-12-10 — the real DAG replayed offline in lowest terms

A measurement, not a design. A probe-only exporter
(`geom_core::sym::deferred::export_dag`, test
`probe_export_mitre_and_disc_dags`, at `8ed42548d6` on branch
`sym/mitre-measure`, reverted there after the run) wrote each row's
margin DAG from the door's own session on hosted CI (probe run
48611878482). The DAG is smaller than it was: 532 nodes (rows 0–3) and
535 (rows 4–7), 8 parameter symbols, 14 `Sqrt` nodes, 20 `Inv`, one
`Max`, no aliases. Two roots per row: the feet gap (a dot product) and
`max(sqrt(|chord₁|²), sqrt(|chord₂|²))`. The disc's joints are 2054
nodes each (61 `Sqrt`/`Abs`, 44 `Sin`/`Cos`, `Atan`, `π`).

The replay (python-flint 0.9, `fmpq_mpoly`) evaluates the DAG
bottom-up under four representations. Atoms are keyed by their
argument's lowest-terms form in every mode. `sqrt`/`abs` carry
`s² = X` / `a² = X²` where the mode applies them, and a denominator is
kept root-free by conjugates at each `Inv`. Constants fold (A0),
`sqrt(0) = 0`, and `max(a, a) = a`. "Terms" means numerator +
denominator; the kernel's `within` bounds each half, and its `mul`
refuses a product of more than `max_terms` term *pairs*, so both are
shown. Wall time is python on the shared laptop under load.

| mode | rows | gap = 0 | chords = 0 | max terms (num+den, deg) | nodes > 256 (sum / one half) | largest product, pairs | s/row |
|---|---|---|---|---|---|---|---|
| (a) no cancellation, roots opaque, rule A ≤ 512 | 0–7 | — | — | blows past 100k at node 405/532: 3,541,125 + 395,530 (93,014 at node 402) | 19 before it; first at node 298 | — | aborted |
| (b) held keyed factors + trial division + root relation | 0–7 | yes | yes | 3203 (1691 + 1512, 8/8) | 24 / —; first at node 130 | 35,511 | 27–65 |
| (b1) (b), the new key split by known keys and root arguments | 0–7 | yes | yes | 1543 (1197 + 346, 7/6) | 22 | 20,358 | 19–20 |
| (b2) (b1) plus a square-free split of the remainder | 0–7 | yes | yes | 354 (276 + 78, 5/4) | 16 / 10 | 20,358 | 9.5–17 |
| (c) full GCD + root relation | 0–7 | yes | yes | 354 (276 + 78, 5/4), node 282 (`Sub`) | 16 / 10; first at node 283 | 20,358 (52 products past 256) | 8.5–27 |
| (d) full GCD, roots opaque, rule A once at the end | 0 | yes | **no** | 106,722 (102,849 + 3,873, 18/18), node 412 | — | — | 62–69 walk, then ~20 min for the end rule A |

Rows 0–3 read identically, and so do rows 4–7; their DAGs differ only
by a few `Add`/`Neg` nodes.

- **Lowest terms with the root relation in the product (c) proves
  every row**: both feet-gap and both chords reach the zero form,
  components included. Only 3 algebraic atoms survive keying:
  `sqrt(|q₁ − p|²)`, `sqrt(|q₂ − p|²)` and `sqrt((h + 1)²)`, the `|h|`.
  It does **not** fit the door's 256: one numerator reaches 276 terms
  (10 nodes have a half past 256), and the largest single product is
  20,358 term pairs. The kernel's `mul` pair gate would refuse 52 of
  the walk's products at 256. A door that ran (c) would need about 280
  terms per half and a pair gate near 20k, or a product that is not
  gated on `|a|·|b|`.
- **(d) does not prove the chords.** The gap closes, since it holds
  no root. The chord components keep numerators of 1082 and 1322
  terms (degree 9) after rule A. The reason is nesting: the
  normalisation's `|ê| = sqrt(ê·ê)` is keyed as a fresh atom (slots 8
  and 10 over 7 and 4) whose argument is 1 only modulo the inner
  root's relation. Once it is opaque, it appears to an odd power, and
  no end-of-walk `s² = X` folds it. So the relation has to act
  *inside* the walk, before an outer atom is keyed.
- **(b) against (c)**: they first differ at node 129, an `Inv` of a
  sum carrying both edge roots (the `line_meet` denominator
  `(ê₁ × ê₂)·n`, `ê = d/s`). Rationalising it by conjugates gives the
  norm `L₁·L₂·C²`, where `Lᵢ = |qᵢ − p|²` are the two `sqrt` atoms'
  arguments (degree 2, 9 terms each) and `C` is the 2-D cross term
  (degree 2, 11 terms). (b) keys that norm as one factor (degree 8,
  1512 terms). The numerator is divisible by `L₁·L₂` but not by the
  whole key, so trial division never fires. The missed factor is
  `L₁·L₂`, a 78-term degree-4 shared GCD. The next miss (node 314)
  is `C` against the held `C²`. Splitting a new key by the root
  arguments and the held keys (b1) recovers `L₁·L₂`. A square-free
  split of the rest (b2) recovers `C`, and then (b2) equals (c) at
  every size above. Keyed factors are therefore enough here, provided
  the key minted at an `Inv` is split against the atoms' own arguments
  and made square-free.
- **(a)** reproduces the blow-up: millions of terms by node 405.
- **The disc** (`the-blend-joints-prove-only-past-the-door-s-budget`):
  the two support-axis rows (126/129 nodes) reach zero in ≤ 9 terms
  under every mode. The two joints are a different kind and this
  replay does not decide them. Their margin is `|Δ|·min(…)`, and `|Δ|²`
  closes only through trig rules this replay does not model: B
  (`sin² + cos² = 1`), and `sin`/`cos` of dyadic multiples
  (1/16 … 1) of one angle plus `atan(1)`. Every form in every mode
  stays ≤ 28 terms there, so their cost at the door comes from the
  trig rules' expansion, not from quotient growth.

The replay scripts (`replay.py`, `comps.py`, `bdiag.py`, `fac.py`)
and the exported DAG (`dags.txt`) are in the lane's scratch directory,
`~/.local/share/cad-work/sym-mitre-measure/scratch/`, on the measuring
machine.
