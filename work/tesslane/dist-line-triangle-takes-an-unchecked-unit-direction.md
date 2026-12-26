---
id: dist-line-triangle-takes-an-unchecked-unit-direction
kind: issue
title: mesh/cert.rs dist_line_triangle takes a unit direction it does not check — the surface's stored axis, so no caller holds the witness yet
status: closed
opened: 2026-09-15
closed: 2026-12-24
priority: P3
cost: E
---

## Where this came from

The class sweep of `unit-vector-witness-in-geom-core` (SCALAR; the
ruling is SCALAR's `unit-vector-invariants-carried-as-prose` (ruled on PR 2457; `docs/doc-ledger/scalar-leaves-the-tracker.md`)
§RATIFIED). The class: a function whose doc or parameter name asserts
a unit-vector precondition it does not check. `geom_core::UnitVec3<T>`
now exists to carry that fact across a function boundary — minted by
the normalizing constructor (`UnitVec3::new(v, site, band)`: decide the
length under the band, divide), by exact negation, by `sin_cos`, and by
`geom-core`'s `frame.rs` ladders. A function in the class takes the
witness the day its caller holds one; until then the precondition
stays prose, and this row is where that is recorded rather than in a
merged PR body.

The geometry CARRIER fields (`Line.dir`, `Plane.normal`, the conic
axes) stay bare under `geom/src/lib.rs`'s at-rest rule by the ruling;
a parameter that is read straight out of such a field is in the class
but its caller holds no witness, so the take waits on either a
decision at the read (a `UnitVec3::new` under a name the reader owns)
or the carrier rule changing, which is not this row's call.

## The site

`crates/mesh/src/cert.rs`, `dist_line_triangle` (`:99`): "project the
triangle onto the plane through `o` orthogonal to the unit direction
`d`". Its one caller (`:115`) passes the surface's stored `axis`, so
this is the carrier case. The sweep's grep did not match this site —
its signature spans several lines and the `Vec3<` is not on the `fn`
line — so it is here from the ruling's survey; that blind spot is
stated in the PR.

## Re-homed at S-MESH's exit (2026-09-16)

Moved from `work/mesh/` to TESS (opened at this exit as S-MESH's successor for the tessellation kernel) when S-MESH closed (`docs/S-MESH-EXIT-WALK.md`); the item's content, id and history are unchanged.

## Evidence (2026-11-16, TESSLANE's cylinder-certificate unit)

`dist_line_triangle` no longer states a unit direction. It scales `d` by
a power of two to a largest coordinate in `[1, 2)` before it reads the
shadow through `geom::Line::offset`, which divides by `|dir|²`: handed
`d` as stored, that quotient overflows at a length near `10¹⁵⁴` and
answers a finite wrong distance (2.449 for 0.5385 at `10¹⁵⁵`), and loses
digits to underflow near `10⁻¹⁶⁰`. Its doc says any nonzero finite `d`, a
zero or non-finite `d` answers NaN (the certificate then refuses), and
`cert::tests::the_two_distances_are_the_distance_on_triangles_built_to_be_degenerate`
runs it at directions from a tenth to ten times unit length, each again
at `2⁻⁹⁰⁰` to `2⁹⁰⁰` times that, to the bit. `geom::Line::offset` itself
is as it was. Whether that closes this row is its owner's call.

## Closed (2026-12-24, tracker clean-up): moot

`dist_line_triangle` no longer exists. `cert_cylinder` reads the axis through `axis_beside`, and a zero axis answers NaN, which refuses.

- 2026-12-26 — moved from CHORD to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
