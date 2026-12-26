---
id: a-copy-stands-where-it-stood-is-read-at-the-boxs-half-side
kind: issue
title: Whether a copy stands where it stood is read at the session box's half side, so one that moves a far corner past ε is called unmoved
status: open
opened: 2026-12-25
priority: P3
cost: E
---

Found by LEVER's `lever/plane-misses` (PR 11091), sweeping the readers of the session box for a claim over the whole box that ends a step. By reading; no document was run.

**What it does.** `coincide::edit`'s `stands` (`crates/editor-core/src/coincide/edit.rs`) says whether a copy that a proposed mate places is where it stood: its origin moved by no more than ε, and each column of its turn by no more than ε over `SESSION_BOX_EXTENT`. `false` drops the edit from what the lint offers.

**What the arm covers.** The extent is the box's half side `E`. A point of the box moves by `Σ xᵢ·Δcᵢ + Δt`, and each `|xᵢ|` may be `E` at once, so at a corner the three columns' allowances add: up to 3ε, and 4ε with the origin's. That is inside `K·ε` at the default K = 10, so no copy is called unmoved past the band, but it may be past ε, which is what the check says it reads.

`mate::seat::same_number` (`crates/editor-core/src/mate/seat.rs`) levers an angle at the same half side, for its readers in `edit.rs` and `crates/viewer/src/one_mate.rs` (whose `unturned` reads three columns by it, as above). There an angle within ε over `E` turns a corner by up to `√3·ε`.

**Owed.** Either read the motion at the box's far distance (`geom_core::tolerance::session_box_reach_from`), or say at both that the claim is to a few ε and why that is enough for an offer and for a number kept as written.

## Read 2026-12-26 (nothing run)

`stands` is as described: each column's change is levered at
`SESSION_BOX_EXTENT`, against `band.zero()`. Its one caller is
`Edits::gesture`, whose `None` drops the offer.

The second half has moved. `seat::same_number` has one caller in
`editor-core/src` and `viewer/src` now, in `editor-core/src/edit.rs`, where a
re-read value is kept as written. `crates/viewer/src/one_mate.rs` reads
neither it nor `SESSION_BOX_EXTENT`, and has no `unturned`. So two places are
left: `stands` and that caller.

`stands` has no point to give `session_box_reach_from` but the world's origin
(distance 0), which gives `sqrt(3) * E`. With the three columns still read one
by one that alone does not bound a corner by the band: the columns' allowances
have to be summed too.
