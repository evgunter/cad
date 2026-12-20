# READREACH: the log

## 2026-12-20 05:27 UTC: READREACH opens

Opened by splitting BOXFINISH per `work/README.md` Track size: BOXFINISH measured 91 load points against a budget of 30 after the reader door (PR 8457) and the read door (PR 8459) landed. Every row here moved from `work/boxfinish/` by `git mv`, with its id and body unchanged and a dated note at the end of its body; the split is in BOXFINISH's log (2026-12-20). The slate is `work/readreach/plan.md`. Territory is shared with BOXFINISH: run `scripts/work.py territory` on your branch and announce the seam in the PR.

## 2026-12-20: the place node kind (BOXFINISH, `boxfinish/place-node`)

A seam in READREACH's files and SYM's. A place (DL5.2) gets a node kind of its own, `SymOp::Place`, entered through a new declared `Real::from_place`, beside `from_computed` (`real.rs`). At the read door it reads as its point: `sym/read.rs`'s first-order walk takes it like a literal, and the normal-form method encloses it through the session's place numbers, which `sym/signed.rs`'s `enclose_form` reads for the door alone. The identity test (normal form, decision read) keeps it as an indeterminate of its own, as for an opaque node. `sym/point.rs`'s shared walk reads it at its point for the point reading, and gives it no value for `sym/revalue.rs`, which re-values at other inputs. An opaque node now means only a value found by iteration, as E12's sentence already draws the line. The designers' record is `analysis/design-fork/junction-margin-not-a-number`. (boxfinish/place-node lane)
