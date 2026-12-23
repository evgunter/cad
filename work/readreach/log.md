# READREACH: the log

## 2026-12-20 05:27 UTC: READREACH opens

Opened by splitting BOXFINISH per `work/README.md` Track size: BOXFINISH measured 91 load points against a budget of 30 after the reader door (PR 8457) and the read door (PR 8459) landed. Every row here moved from `work/boxfinish/` by `git mv`, with its id and body unchanged and a dated note at the end of its body; the split is in BOXFINISH's log (2026-12-20). The slate is `work/readreach/plan.md`. Territory is shared with BOXFINISH: run `scripts/work.py territory` on your branch and announce the seam in the PR.

## 2026-12-20: the place node kind (BOXFINISH, `boxfinish/place-node`)

A seam in READREACH's files and SYM's. A place (DL5.2) gets a node kind of its own, `SymOp::Place`, entered through a new declared `Real::from_place`, beside `from_computed` (`real.rs`). At the read door it reads as its point: `sym/read.rs`'s first-order walk takes it like a literal, and the normal-form method encloses it through the session's place numbers, which `sym/signed.rs`'s `enclose_form` reads for the door alone. The identity test (normal form, decision read) keeps it as an indeterminate of its own, as for an opaque node. `sym/point.rs`'s shared walk reads it at its point for the point reading, and gives it no value for `sym/revalue.rs`, which re-values at other inputs. An opaque node now means only a value found by iteration, as E12's sentence already draws the line. The designers' record is `analysis/design-fork/junction-margin-not-a-number`. (boxfinish/place-node lane)

## 2026-12-20: the place node kind after its review (BOXFINISH, `boxfinish/place-node`)

A correction to the line above: "an opaque node now means only a value found by iteration" holds for the eight place steps only, and after the review four of them enter opaque again (`geom::places::at_place`, `Schedule::station`, `spline_trim::refined`, `spline_wall::at_place`: they are handed feet and iterates). About 30 owed `from_computed` sites elsewhere still enter places opaque (SCALAR's rows). The door's normal form now reads a place's number as noted from its node where the form takes it, under an indeterminate keyed by the place's name and number together, so it cannot read another node's number. (boxfinish/place-node lane)
## 2026-12-20: a seam in `sym/read.rs` from BOXFINISH

BOXFINISH's `boxfinish/form-remainder-bound` changes `sym::read`'s `make`: a first-order form's remainder never exceeds `rad(v) + Σ|kᵢ|`, re-centring on `mid(v)` where it would (the form learns from its range as the range learns from the form), stated as `Affine`'s invariant. It closes BOXFINISH's wall-aim row; it files three rows here: the box-resolved normal form, the early forms across a moved bracket, and the wall's turn past `± 0.3`.

## 2026-12-23: one view of a moving value's ends (`readreach/one-view-of-ends`)

Every bracket and validity read of a `Sym` value that moves answers the read door's enclosure (`Sym::door_ends`); `door_bracket` and `DOOR` are deleted. Six rows close: the bracket row, the two-reads row, the merged validity row, the reported range, the chart windows and the invalid-and-straddling question. The arm row keeps a selection's arm alone. The two rows parked on the bracket row are open, each starting with its recount. A lift's bracket is the interim named on the tier-3 row. (one-view-of-ends lane)
