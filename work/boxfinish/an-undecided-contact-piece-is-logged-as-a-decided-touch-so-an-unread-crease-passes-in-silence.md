---
id: an-undecided-contact-piece-is-logged-as-a-decided-touch-so-an-unread-crease-passes-in-silence
kind: issue
title: A contact piece left undecided is logged as a definite contact_touch, so an unread crease passes check 4 with nothing on the log
status: closed
opened: 2026-12-23
priority: P1
cost: M
branch: boxfinish/an-unread-contact-is-logged
closed: 2026-12-25
pr: 10275
---

Found by the boxed loft's lane (`a-boxed-lofts-finish-reads-no-crease-beside-its-spline-walls-and-leaves-check-4-undecided`).

**What.** `contact::record` (`crates/geom-brep/src/contact.rs`) records a piece the cover left undecided by
taking its touch again. Where the touch is decided (`Positive`, no touch) and what stayed unread is the
crossing, the log holds that definite `contact_touch` and the crossing's own escalation is lost: it was
taken under `decide_cover`'s detached frame. The reader hands the cause back, and `topo`'s
`wedge_reading` leaves the edge `Unmarked` with no finding, so the body finishes.

**Measured**, on a straight `2 × 1 × 1` m loft at a box of no width, before the crossing's arm was read
from brackets: 12 contacts undecided in each box lane, the escalation log empty, the body finished.
An undecided reading is neither logged nor escalated, against ERROR-DESIGN E6. A loft's `state_junction` also falls back to
one wall on such a contact, and that attempt's undecided reading should be on the log.

**Fix.** Record the escalation that left the piece undecided. Decided by the BOXFINISH orchestrator
to be its own PR, stacked on the boxed loft's, because a document that passes in silence today can
lose its certificate.

**Owed with it.** The corpus and the tour run before and after, and every edge that turns from silent to
escalated listed, at `f64` too. A document that loses its certificate stops the PR.

**Its neighbour**, EMBEDSMOOTH's `an-unread-edge-is-left-unmarked-not-refused-at-rest`, refuses the edge at
rest, typed, which Ev has answered. That one changes the finding check 4 raises; this one changes
what the log holds, and raises no finding.

**Closed** by PR 10275 (2026-12-24): a contact left undecided puts its own escalation on the log.
