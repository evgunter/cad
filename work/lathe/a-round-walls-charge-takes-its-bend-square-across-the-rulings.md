---
id: a-round-walls-charge-takes-its-bend-square-across-the-rulings
kind: issue
title: A round wall's charge takes its bend square across the rulings, and its descent then answers the other side of a ray that stood past the band
status: open
opened: 2027-01-02
priority: P2
cost: M
---

Found while an elliptic wall's charge came to read its bend along the ray
(`ChargeLever::along`, `crates/topo/src/bound_side.rs`).

A bound's side of a curved face is charged for the face's bend: a ray at a slope `s`
stands off a wall of radius `R` by `s²R/(4·sin²)` where that peaks, with `sin` its
angle to the axis. A round wall's charge leaves `sin` out, so it is too strict for a
ray near the rulings. A round wall's lever is read and no bound, so a charge within ε
is a tie, and the descent (`Tie::descend`) reads the ray and the wall a radius out,
where the wall has bent back past the ray. It answers that side, though the ray stood
past the band on the other one first, which is the side that `read`'s doc asks for.

With `sin` put in, a search over random rays finds such a case within some tens of
draws at each ε. At 1e-9: radius 3.64, a slope of 1.82e-6 into
the material, `sin` 9.92e-3, reach 1.83. The ray stands 3.1e-8 below the wall before
the wall bends down past it, which is past the band of 1e-8. It reads `Above`, and
`Below` with `sin` in.

No body is known to come out wrong by it: the edges' sides are read by their
departures first, and what is left are mostly the directions that split a face. Which
callers keep the descent's answer was not traced. An elliptic wall refuses where its
charge does not clear, so there the change could only turn refusals into answers. Here
it changes sides, which is why it was not made with the other.

## Done when

A round wall's ray reads the side that it stands on past the band, by the bend along
it, with topo's and sweep's rows over round walls run at all three ε; or the row says
why the descent's side is the one wanted.
