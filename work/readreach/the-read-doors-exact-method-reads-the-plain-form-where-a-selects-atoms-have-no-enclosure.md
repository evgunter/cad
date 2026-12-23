---
id: the-read-doors-exact-method-reads-the-plain-form-where-a-selects-atoms-have-no-enclosure
kind: issue
title: The read door's exact method reads the plain form, where a select's atoms have no enclosure, and the decision read's depth is a wall rather than a work budget
status: open
opened: 2026-12-20
priority: P2
cost: M
---

Filed by BOXFINISH's form-remainder-bound lane (branch
`boxfinish/form-remainder-bound`), from the two designers' record on
`analysis/design-fork/gap-a-read-encloses`.

**What.** The read door's second method (`sym::read`'s
`form_enclosure`, "The normal form's enclosure" in the module doc)
encloses the margin's *plain* form (`plain_form`): every atom opaque,
rule A0 only. A `select` (and so a `min`, a `max`, an `abs`) is an atom
there, and its enclosure is read through `signed`'s deep enclosure,
which stops at `signed::ENCLOSE_DEPTH = 8` levels. Over a box the
decision read already knows which arm a `select` takes where its
decision is settled (`sym::signed`, the early rules); the plain form
does not use it. So a margin whose clamp is settled over the box, but
whose arms nest deeper than eight levels, is read as an opaque atom
with no enclosure.

**Measured by the designers** (main `69edb32daf`, ε 1e-9, the extrude
door's slab): reading the box-resolved normal form instead (each
`select` whose decision settles over the box replaced by its arm), with
the depth a work budget rather than a wall, the edge gap
(`side_at_infinity_edge`) that stops a wall's ray reads its constant at
`± 0.25`, `± 0.45` and `± 0.6`, at +27 % on 105 side reads alone.

**Acceptance.** With the first-order form's remainder bound in place
(PR of `boxfinish/form-remainder-bound`), a wall's ray on the door's
slab passes the edge gap at `± 0.45`
(`sweep` `remeasure_after_the_doors::remeasure_door_slab_each_aim_per_face`,
`#[ignore]`d).

**Condition.** A box-resolved form is a function of the brackets, so
it may be memoized only where a moved bracket forgets it: a field of
`OverBrackets` in `sym.rs`, which `Session::bracket` forgets as a whole
(`the-early-forms-are-not-forgotten-when-a-bracket-moves`).
