---
id: the-flatteners-drawable-centre-check-has-no-witness
kind: issue
title: viewer: sketch::flatten's refusals of an arc (a centre or a far side that is not drawable) have no row that can fail
status: open
opened: 2026-09-30
priority: P3
cost: M
---

Found by PATHS 5a (`retire-the-stored-bulge`, PR 3527). The preview's
arc flattener (`viewer::sketch::flatten`) asks that an arc's stored
centre is a drawable number before it samples the arc
(`.filter(|_| drawable([arc.centre.x, arc.centre.y]))`, and the
`PreviewError::Unflattenable` refusal behind it). Its one witness was
`path_authoring::a_far_millimetre_arc_draws_and_its_validation_refuses`,
whose far millimetre arc used to reach that refusal. Since 5a stores the
lowering's centre (the chord midpoint moved along its normal), that
centre is finite, the arc draws, and the row now pins the next
segment's validation refusal instead. No row reaches the centre check,
so deleting it would stay green.

**What would close it.** A row that hands the flattener an arc whose
stored centre is not drawable (overflowed or poisoned) with drawable
vertices — a table through the fixture door, since no construction now
mints one — and asserts the `Unflattenable` refusal names that vertex.

Moved from VDOC to CHROME on 2026-11-20, by `git mv`, when VDOC merged into CHROME: VDOC held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one CHROME carries.

## Merged from `viewer-flattens-arc-arms-have-no-path-witness-after-the-door-read-back` (2026-12-24, tracker clean-up)

The arc's minted-coordinate check (a far side past the range) has no witness either. Since PR 5449 the path door reads every arc back against its end, so `path_authoring.rs`'s `an_arc_whose_centre_overflows_refuses_at_the_preview` and `an_arcs_far_side_past_the_range_refuses_though_its_frame_is_finite` pin the door's refusal, and not `PreviewError::Unflattenable`.

One in-crate test of `flatten` on a hand-built `ProfileLoop` covers both arms. The other way out is a line in `flatten`'s docs that the door makes them defensive.
