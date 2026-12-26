---
id: a-departure-over-a-toruss-touch-window-is-left-open-though-it-dips-nowhere
kind: issue
title: A departure that steps over a touch window on a torus is always left open, since the walk there states no floor on its quartic per metre
status: open
opened: 2026-12-25
priority: P2
cost: M
---

**What asks.** `curve_face::carrier_distance::departure` reads the side past a touch window that stands at
the end it leaves from. A member may read its own first stretch inside that window, so the answer rests on
it, unless the window says that the curve goes past the band's zero to no other side in it
(`half_angle::Left`, its `side`).

**Why a torus never says so.** `half_angle::walk_the_turn` bounds the residual from below on the refused
piece: the least of `F` there, over the floor on `|F|` per metre. Against a sphere or a wall `F` is the
distance. Against a torus it is a quartic, `F = δ·(δ + 2r)·Q`, and `conic_distance::walk` states a ceiling
on `|F|/|δ|` per piece and no floor. So the window rests, and the box is left open.

**Not measured:** a document that stops on it. A bell whose flare's arc leaves a wall does not; a wall's or
a ball's arc that touches a torus at its own end would.

**The cone** has no part in this: `departure` reads no distance from a cone, and answers `Unread`.

**Closes when** a circle that touches a torus at its end, and keeps to one side of it, leaves nothing open
over a box, with `a_departure_rests_on_a_window_its_member_may_turn_in`'s other side held on a torus.
