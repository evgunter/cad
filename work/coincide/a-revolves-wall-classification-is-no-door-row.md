---
id: a-revolves-wall-classification-is-no-door-row
kind: issue
title: A revolve reads a meridian leg as a cylinder (or a plane, or a sphere) from its ends' values, and no door row records it
status: closed
opened: 2026-10-29
closed: 2026-12-23
priority: P1
cost: H
branch: coincide/a-proof-answers-for-its-zeros
---

Found by INTENT stage 6 PR B's review (probe `r2_probe_split_bore`, adopted as `coincidence_door::a_wall_whose_two_ends_are_two_variables_is_not_one_radius`).

`sweep/src/revolve/axis.rs` `classify_segment` (~458–466) reads a straight meridian leg's radial delta `dr = vb.r − va.r` with `ClearanceDecision::LineRadial`. On `Sign::Zero` it builds `WallKind::Cylinder { radius: va.r }`: the wall's radius is its first end's alone. The rim circles keep each end's own radius (`revolve/surfaces.rs`, `revolve/full.rs`: `radius: verts[i].r`). `LineAxial` (a plane annulus) and `ArcCenter` (a sphere rather than a torus) are the same shape. Each is a coincidence decided from values that no `NamedCoincidence` row records, so the door never asks whether it holds across the family.

The consequence: a bore wall reading `bore` at one end and `bore2` (a second variable of equal value) at the other is a cylinder of radius `bore` while the values agree, and a cone once `bore2` moves. The kernel's carrier-pair verdict (`topo::boolean::carrier_pair_decided`) reads that cylinder at `Sym` and proves the bore against a shaft of radius `bore`. It proves it only when the first end reads `bore` (`shaft_and_bearing::split_bore(true)`), and not with the ends swapped. The door's own two-cylinder reading (`coincide/replay.rs` `one_cylinder`) asks every rim of each wall to be its radius, so it does not prove either order. The kernel verdict's proof is still accepted beside it.

**Done when** the door calls a row structural only where every Zero its
proof rests on is an identity or is a coincidence the lint reads:
`split_bore`'s bore rows are unproven in both orders and the pin above
flips; the two bore rows of `a_bushing_stacked_on_its_own_axis_glues_its_walls`
flip with it; and a wall whose two ends read one variable still proves.

## Evidence (2026-12-21, `the-door-names-its-residual`)

The hole reaches the door's recourse too. On two revolves whose walls
are each typed by two literal meridian coordinates of equal value
(`revolves_on_one_axis`, the wall rows of `shaft_and_bearing` and the
stacked bushing), the wall pair's deciding margin is the difference of
the two cylinders' radii, each its wall's one end alone, so it reads as
a difference of two symbols, one per ring. Offered as "make the slot
reading one read the other", that edit would prove the row only through
this hole: move either ring's other end and the wall is a cone. So
`coincide::replay::prove_row` offers the one-variable edit only where
no cylinder component is left, and these wall rows keep
`OneConstruction` with the radius component's words ("read one Length
for both radii, at both ends of each wall"). Once the classification
is a door row, or the `Sym` carrier carries both ends, the margin
would hold all four coordinates and the withholding could be revisited.

## Decided (Ev, PR 9886, 2026-12-23; weighed by three designers)

The rule is `docs/DESIGN.md` `[coincidence.structural]`: a proof may rest
on a Zero only where that Zero is an identity in the variables or a
coincidence the lint reads. A wall that meets nothing gets no finding.
Ev was open to one ("if you think that would be better"); it was left
out because a revolve whose two ends read one variable is a cylinder the
document establishes, and one typed by two numbers claims no coincidence
until something meets it.


- **Neither fix this row first asked for works.** A door row for the
  classification leaves the bore's row proving, since nothing links the
  two. Carrying both ends in the radius was built by two designers: it
  turns `split_bore(true)` unproven, but a wall against a copy of itself
  slid along the axis still proves, because both sides hold the same
  radius expression and it cancels.
- **The bushing is a second false proof, pinned as correct.** Its bore
  (`corpus/axis_projection.rs`) is typed by two literals, two variables.
  Move one and each bore is a cone, and the copy slid 1 m up the axis is
  a different cone. (Read off the source; the moved document was not
  built.)
- **The means, a lean and not a ruling:** a mark in the symbolic value,
  naming the Zero, that the form's data carries and derived values
  inherit. Collect marks from the expression graph and from both cells'
  carriers, never from the reduced polynomial. A row that decides two
  faces one carrier takes both carriers' marks; any other row takes those
  its own margin reaches. The same wall read twice through the same maps
  is one construction whatever its kind, and owes none.
- **What retires:** `one_cylinder`'s rim check, and `prove_row`'s
  withholding of the one-variable edit where a cylinder is left.
- **The plane has the hole already.** On `revolves_on_one_axis` the door
  offers one variable for two annuli's heights; that edit makes the row
  prove while each annulus's other end stays free.
- **Sites of the class**, by reading: `LineRadial` (cylinder), `LineAxial`
  (plane), `ArcCenter` (sphere), the horn torus kept on `ArcReach`, and
  the section circles kept on `pc_rim_alignment` and `pn_axis_normal`
  (`geom-brep/src/intersect.rs`). A collinear run classed by its first
  segment (`revolve/runs.rs`) is worth one check. The build sweeps for more.
- The half turn's caps are a recorded Zero no lint reads
  (`a-sweeps-result-cell-row-is-not-named-or-proven-by-the-document`), so
  until that row lands a proof may not lean on it.

## Closed

A number a construction takes from a closed form carries the Zeros that
form was taken on (`geom_core::sym::resting`, beside the node and only in
the door's deferring session), and the door calls a row structural only
where each of them is an identity: `coincide::replay`'s one conjunction,
over what the row's margins reach and, for two faces read as one carrier,
over both carriers. A Zero the construction records is not marked, since
the lint reads it. The geom-core README's EX3 states the rule.

`split_bore`'s bore is unproven in both orders, and so are the stacked
bushing's two rows called its bores above (one is the bore against its
slid copy, the other the body's outer wall against its own); a bore whose ends read one variable proves, its slid
copy included. `one_cylinder`'s rim check and the withholding of the
one-variable edit are gone: the edit is offered where the row's whole gap,
its marks included, is one pair's difference.

What the build's sweep left is on its own rows:
`a-lofts-pinned-corner-is-read-from-values-and-recorded-nowhere`,
`a-revolve-vertex-read-as-on-the-axis-is-recorded-nowhere`,
`work/shell/the-offset-doors-held-edge-does-not-name-the-zeros-it-was-kept-on.md`
and `work/lathe/a-run-classed-by-its-short-leg-refuses-as-a-certification-defect.md`.
