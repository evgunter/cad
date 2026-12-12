---
id: a-chain-of-three-joints-straddles-dihedral-arm
kind: issue
title: a chain of three or more joints straddles dihedral_arm on a mapped edge's re-certification with an eps-independent [0, 7.34e-3] — the first refusal over the whole study, and not what bounds the certifiable box
status: closed
opened: 2026-09-22
priority: P1
cost: M
refs: [SYM-14, 5204, 6820]
closed: 2026-12-10
branch: sym/arm-straddle
---



## What

**Specifically requested by Ev, 2026-09-22** — found by SYM-14, the
chain demo Ev asked for, measuring the certified lane on it
(`demos/tour/src/chaintol.rs`, the cell's own CI row).

One leaf over the whole declared box, `Sym<Interval>`, on the chain of
`demos/tour/src/chain.rs` at σ = 0.01 rad per joint. At THREE and at
FOUR links:

```
node 12 — the transform op refused: transform: mapped edge EdgeKey(2v1)
failed re-certification: certification: the transversality margin at
sample 1 escalated: predicate 'dihedral_arm' indeterminate: enclosure
[0e0, 7.338367397126071e-3] cannot be classified against the band
(zero = 1e-9, escalate = 1e-8)
```

**What this is, and what it is NOT.** It is the FIRST refusal over the
WHOLE study at three and four links — which is a fact about evaluation
order, not about which predicate the certifiable box runs into.
Just above the wall the first refusal is a different predicate,
`dihedral_wedge` on `EdgeKey(1v1)` at sample 4, at two, three and four
links alike. **That** is what bounds `chain::CERTIFIABLE_FRACTION`.
The wall's margin is the same quantity at every ε; what it reads as
just past the wall depends on ε. At `1.02×` and `1.10×` of the DEFAULT
ε's fractions it is POISONED (at the default ε and at `1e-6` alike,
since those boxes are past the poison point, which does not move with
ε). At `1.02×` of `1e-6`'s and `1e-5`'s OWN fractions it STRADDLES
`K·ε`. Measured in `a-chain-of-two-or-more-joints-poisons-its-transversality-margin`,
"What Phase 1 found (SYM-15)"; the poison alone is
`geom_brep`'s `a_cylinder_gradient_reaching_zero_leaves_no_tangent_plane`.
This row said the opposite for one review cycle; it was a causal story
nobody had executed.

**The enclosure does not move with ε; only the band does.** At
ε = 1e-6 the same leaf reports the same bracket to every digit —
`[0e0, 7.338367397126071e-3]` — against `zero = 1e-6, escalate = 1e-5`
instead of `1e-9 / 1e-8`. That is this row's own finding and it stands:
the bracket's WIDTH at a given box is a property of the arithmetic and
not of the run's tolerance. (The certifiable box DOES move with ε,
from `0.1110` to `0.1083` — which is the wedge's doing, not this
bracket's, and is why the two rows are two rows.)

The enclosure's LOWER end is exactly `0e0`, which is the shape of a
dependency-widened margin around a structurally-zero quantity rather
than of a real sign flip: a bar's cap-to-side dihedral is a right
angle at every joint angle, and the transversality arm at that rim
does not actually approach zero as the joints move.
The plate's own ceiling is the same class, and its cell's header
carries the worked version of this argument: there the margin was
affine, its true range was positive everywhere, and the real flip
first entered the box well beyond the width the enclosure stopped at.
(That row itself is gone with its program; `demos/tour/src/tolerance.rs`
is where the argument survives.)

## What answers it

The true range of `dihedral_arm` at that rim over the whole study,
measured — if it is positive everywhere, this is dependency widening
and the fix is the tier's (a tighter form for the arm, or a registered
identity for the right-angle rim the extrude's own builder guarantees).
If it genuinely reaches zero, the straddle is honest and the row closes
saying so.

Note what answering it would and would not buy: retiring this straddle
would remove the first refusal the whole study reports at three and
four links, and `chain::CERTIFIABLE_FRACTION` would not move, because
the wedge is already refusing below it. The two rows have to be
answered in that order to see any width.

## Home

SYM — the tier's reach on a construction Ev asked for.

## Note (2026-10-18, stage 3 C)

With each link placed where it stands by the named interim's world pin
(`DocEdit::PinWhereItStands`, PR #5267) rather than main's world-pin
mate holding a literal placement, evaluation order moved and the first
refusal over the whole study is the wedge (`dihedral_wedge`,
`EdgeKey(1v1)`, sample 4) at two, three and four links alike; the cell
gates that. The straddle itself is not shown gone, only no longer
first, so this item stands.

## Note (2026-11-25): the chain no longer reaches it

Since ONEHOME stage 2 (PR 6820) a moved link carries its certificates
(`topo::FinishedBody::moved`), so no joint's transform re-certifies an
edge, and the chain's certified cell certifies the whole study at one
to four links on both lanes (measured on main `c88674548`,
`demo-tour certified`; the numbers are in
`tang/the-faces-reach-lever-moves-the-chain-demos-first-refusal`'s
Closed note). The straddle is therefore no longer shown by the
construction that found it, and is not shown gone either: the question
under "What answers it", the predicate's true range at that rim, is
unanswered, so the row stands.

## What it was (2026-12-10): dependency widening, not a straddle

**The straddle was an overestimate.** In 2026-09 the arm the gate read
was the rim's chord, `edge_extent` = `|end − start|` on a line edge
(`geom_brep::certify` at `0c74289632`). The edge, `EdgeKey(2v1)`, is the
last bar's far-end rim: the bottom cap meets the end face along the
3 mm edge across the bar. A rigid motion keeps every distance among a
body's own points, so that chord is the bar's height, 3 mm, at every
joint angle. Its true range over the study is one point, and it is
positive. `[0, 7.34e-3]` was the two endpoints enclosed apart under one
widened map (the `−` loses that they move together), the shape the
row's own "What" guessed.

**Reconstructed and measured**
(`crates/topo/tests/a_rim_moved_down_a_chain_keeps_its_arm.rs`). The
chain's bar (`topo::test_support::brick`, 12 × 3 × 2 mm) is moved by
`R(θ₁) ∘ T ∘ R(θ₂) ∘ … ∘ R(θₙ)`, each `θ` over `±3σ`, `σ = 0.01` rad, and
the gate is called directly on the moved rim
(`geom_brep::classify_dihedral` with the body's own
`topo::edge_wedge_reach`). The probe run is `probe.yml` run 48497369532,
default ε:

| lane | links | chord (the 2026-09 arm) | reach (today's arm) | class at 3 interior points |
|---|---|---|---|---|
| `f64`, 13ⁿ grid over the box | 3 | `[2.9999999999999996e-3, 3.0000000000000014e-3]` | `[1.2093386622447817e-2, …832e-2]` | — |
| `f64`, 13ⁿ grid over the box | 4 | `[2.9999999999999988e-3, 3.000000000000002e-3]` | `[1.2093386622447818e-2, …837e-2]` | — |
| `Interval`, whole box | 3 | `[0, 7.367734657993549e-3]` | `[1.1508572505540444e-2, 1.3350364125917929e-2]` | Transverse ×3 |
| `Sym<Interval>`, whole box | 3 | identical to `Interval`, bit for bit | identical | Transverse ×3 |
| `Interval`, whole box | 4 | `[0, 1.0285049710262182e-2]` | `[1.125448348487081e-2, 1.4663387667400772e-2]` | Transverse ×3 |
| `Sym<Interval>`, whole box | 4 | identical to `Interval`, bit for bit | identical | Transverse ×3 |

The 3-link chord bracket, `[0, 7.368e-3]`, is the filing's
`[0, 7.338e-3]` to within the difference between the two ways of
composing the placement. The true chord is `3e-3` and the true reach
`√(12² + 1.5²)` mm `= 1.20934e-2`, to rounding, at every grid point.

**Why the tier could not have tightened it, and does not need to.**
`Sym<T>`'s value channel is `T`'s verbatim, and the tier discharges
only identically-zero forms. The arm gate asks for a definite
POSITIVE, which it reads off the enclosure, so `Sym<Interval>` and
`Interval` give the same bracket here to the bit. The predicate's
arm stopped being the chord in PR #5204 (2026-10-16, `U-lever`): it is
now the faces' reach from the rim's middle (`topo::wedge_reach`). Here
that reach runs along the bar, four times the chord, and over the
same box it encloses `[1.15e-2, 1.34e-2]` at three links, decided
positive with room to spare. Since PR #6820 the chain no longer
re-certifies a moved edge at all (`topo::FinishedBody::moved`). So the
straddle is gone at its predicate and its construction alike, and no
change to the tier or the predicate is owed.

## Closed

2026-12-10, `sym/arm-straddle`. The margin never reaches zero: the
arm's true range over the whole study is a single positive value (the
bar's height under the 2026-09 predicate, the bar's diagonal from the
rim under today's). The `[0, 7.34e-3]` straddle was interval
dependency widening of two separately enclosed endpoints. It is not
reachable today: the arm is the faces' reach (PR #5204) and a moved
link carries its certificates (PR #6820). The gating row is
`topo`'s `a_rim_moved_down_a_chain_keeps_its_arm`. It reconstructs the
case at three and four links, holds that the reconstruction is as wide
as the filing's (the chord reaches zero), and holds that today's gate
decides the arm at `Interval` and `Sym<Interval>` over the whole box.
At `f64` over the box's corners it holds that the arm is the one true
value.
