---
id: two-corner-readings-decide-psi-at-the-corner-without-dividing-by-its-gradient
kind: issue
title: Two corner readings decide psi at the corner within the band without dividing by |grad psi| (cornered, sign_on's carrier arm)
status: open
opened: 2026-12-16
priority: P3
cost: E
---


## Finding

Found by review A of PR 9461. PR 9461 reads a corner at a listed vertex as `ψ`'s value over `|∇ψ|`, decided within ε, and its row `a_corner_point_is_read_zero_by_its_distance_off_a_plane_listing_its_vertex` goes red if the division is dropped. Two sibling readings decide `ψ` at a corner within the band without dividing:

- `cornered` (`crates/topo/src/injective.rs:1949`), the second-order arm's corner: `is_zero(v, band)` on `psi.value(p.corner(s, t))`.
- `sign_on`'s carrier arm at a `Zero::Point` (`on` is `None`, `injective.rs:18845`): `is_zero(x, band)`.

**Reachable with a non-unit `n`? No, today (likely, by inspection).** Both read only a face's own carrier. `cornered` is reached through `curving` from `end_parted`, whose `psi` is the separating face's carrier from `second_order_edge`. The carrier arm's `psi` is `implicit_of`'s. `implicit_of` builds the plane from `frame.axis()`, a `UnitVec3` by its type (`geom::Frame::axis`), and the cylinder, sphere and torus have `|∇ψ| = 1`. The cone's `(cos² + sin²)^½` is 1 to a rounding. So the value is already a distance to a rounding at both sites, and nothing is misread.

**Why file it.** A separator built with a non-unit `n` (a `Psi::Linear` from a cross product, as `planes_through` builds) reaching either site would read `|n|·d` against ε. Dividing by `psi.gradient_norm()` at both, as the `Zero::Point` arm does, makes them one reading, and costs nothing on unit carriers.
