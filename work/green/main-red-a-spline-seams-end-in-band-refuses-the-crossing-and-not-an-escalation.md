---
id: main-red-a-spline-seams-end-in-band-refuses-the-crossing-and-not-an-escalation
kind: issue
title: Main red (slow set): a_spline_seams_end_in_band_of_the_face_it_lies_in_refuses_typed reads SplineCrossingUnsettled (Tangency) where it expects Escalated
status: open
opened: 2026-12-25
priority: P2
cost: E
---

Seen on the merge base by the review of PR 10837, and by its lane on main
`06016897ca`, with none of that PR's code (ε unset, dev profile):

`cargo nextest run -p sweep --test all --profile ci --ignore-default-filter -E 'test(=a_block_an_epsilon_off_an_oblique_cut::a_spline_seams_end_in_band_of_the_face_it_lies_in_refuses_typed)'`

`crates/sweep/tests/a_block_an_epsilon_off_an_oblique_cut.rs:179`: "the
union escalates: Err(SplineCrossingUnsettled { operand: A, edge:
EdgeKey(7v1), face: FaceKey(4v1), face_of: B, why: Tangency })".

The row unites a loft whose corner seam is a spline lying in the plane
`x + y = 2` with a block leaning on that seam, so that the seam's upper end
is in the band of the block's face. It came with `41f466b9ee`
(2026-12-24), and expects `BooleanError::Escalated`. The union still
refuses by name, so nothing wrong is built. What moved is which refusal
answers first: the seam's crossing with the leaning face, on tangency.

Not traced: the merge that turned it, and whether the row was green on main
when it landed. Nor is it settled which answer is right. If the crossing's
refusal is, the row accepts it, but then it has to show in another way that
the end is never held on the face, which is what it is there for (the panic
in `Held::check`).

Nothing on the PR gate runs it unless a diff edits its file: it is in the
slow set. `work/onecopy/the-boolean-holds-another-cells-point-on-a-carrier-by-construction.md`
cites it as evidence for `vertex_on_face`.
