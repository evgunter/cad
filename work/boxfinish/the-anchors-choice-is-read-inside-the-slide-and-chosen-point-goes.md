---
id: the-anchors-choice-is-read-inside-the-slide-and-chosen-point-goes
kind: unit
title: The anchor's choice is read inside the slide, and Real::chosen_point goes
status: closed
opened: 2026-12-12
priority: P1
cost: M
branch: boxfinish/anchor-place
pr: 9047
refs: [7835]
closed: 2026-12-13
---


Ev's decision on `[ev]` PR 7835 (2026-12-06, "this sounds better! i am happy
to go with this though we will have to see if it ends up causing issues
later"): `Real::chosen_point` comes out, and the choice of where a surface's
stored point slides to is read and used inside the one function that slides
it (`geom_brep::surface_anchored_at` / `anchored_at`). The sentence it is
admitted under is DL5.2's place row in `crates/geom-core/README.md`: "A
place may be read off a value only inside an operation whose result is the
same set at every place it could have been, and it does not leave that
operation."

**Final state** (the brief, `probe/briefs/anchor-place.md` on
`boxfinish/briefs` at `fc112dc1e11`, holds it in full): no `chosen_point`
on the trait or any scalar; the number enters as a place does (an `f64`
argument to a place-taking step, the point coming back on the value
channel); at a scalar that carries a tangent, and at a point scalar, no
place is read; the bracket is read through a door the scalar supplies by
the at-rest policy, with ONE `Bounds` ledger entry that says the slid
origin's coordinates are not a stand-in for the anchor (no type stops code
reading them back; Ev was told so); a pinned `Sym` row for `d × d = 0`;
every number main computes unchanged, and PR 7659's rows green at every ε.

**Letter M; tier: dual review (sequential).** The unit crosses, once, a
line Ev held on PR 7155 (no number read off a value), under a sentence Ev
ratified here, so what a reviewer must believe is more than a read.

The anchor is ONEHOME's work (PR 7659); its log carries a note.

At `Dual<Interval>` no place is read (the dual's policy supplies no door),
so the anchor is read whole there and PR 7659's 1e-12 widths stand at that
scalar, as on main, where `chosen_point` was the identity at a dual.
`points-are-chosen-out-of-a-box-values-enclosure` (the kin of
`chosen_point`) waits on this unit: the same sentence decides each of them.

## Closed (2026-12-13): PR 9047

The slide reads the anchor's place through `AnchorPlace`, a door only an at-rest policy mints, and `Real::chosen_point` is gone.
- Its two production readers, `props::closed_form_of` and `props::rounding_bound`, each carry their own statement-scoped `#[expect]`.
- The lint step's gating clippy runs unforced. It reds an unannotated site in a scope with no expect of its own.
- Its blind spots are filed on CIW's slate (`a-disallowed-methods-expect-covers-its-whole-scope-and-all-features-never-compiles-a-not-feature-arm`).
- The rounding-bound leak is its own row (`the-stated-rounding-bound-reads-the-slid-origin-back-as-a-point`).
- Reviews: a dual review, sequential. The first review raised a MAJOR, so the second ran; three fix passes followed. The record is `docs/second-reviewer-log/rows/PR-9047.md`.
