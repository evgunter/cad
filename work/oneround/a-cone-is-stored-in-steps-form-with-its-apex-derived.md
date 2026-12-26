---
id: a-cone-is-stored-in-steps-form-with-its-apex-derived
kind: unit
title: a cone is stored in STEP's form (an axis point, its radius there, its slope) with its apex derived
status: dispatched
opened: 2026-12-19
priority: P1
cost: H
branch: oneround/cone-held-at-its-circle
---


From the reach-lengths design fork on `[ev]` PR 9580 (both designers agree; `analysis/design-fork/oneround-reach-lengths` @ `a87a18e38ff`).

**The class it lifts (N1).** A cone nearly parallel to its axis stores an apex at about r·L/δ, which passes the run's rounding reach. PR 9580 refuses it, pinning `sweep revolve_axis_gaps::a_kink_in_a_pocket_has_the_outer_loops_reading` (default ε, apex about 4.0e6 m) and topo's `a_seamless_frustum_band_does_not_hold_its_apex` (least ε, apex 10 km) to the refusal; this unit turns them back. At the default ε the class arises only from a revolve profile transformed in float32 or at 6–8 digits (a wall 10–200 nm off parallel). Precision alone tilts no wall.

Since 2026-12-22 PR 9580 asks no cone's apex, so it refuses neither; the exception waits on this unit, which is why it is P1 (a gap that a design page discloses).

**What main refuses for the same cause** (PR 9580's second delta read, `review/PR-9580/delta-1.md` @ `2fe6531365`; measured on main `d110898afe`): a slender cone cut in half by a plane that holds its axis. A tank of radius 100 m narrowing 0.3 mm over 10 m at ε 1e-9, and a column of radius 1 m narrowing 1 mm over 2 m at 1.37e-12, both refuse with the apex's stand-off from the plane undecided: the apex is derived 3,300 km (2 km) away, and its rounding there passes the band. The whole bodies build. The cut's rulings need no apex; they are read at the piece once the cone is stored there.

**What this unit has to win back at import** (PR 9580's import rule, `anchored_by_its_surfaces` in `crates/step-import/src/build.rs`, against main's). PR 9580 holds a slender cone's ruling in the session box where main holds it at the apex. Main's ruling rounds as the cone's own chart does from there, and one held in the box does not, so some seamed frusta that main imports are refused by a residual the size of ε:

- At the least ε, of six families of 200 frusta with apexes 1 to 240 km off, main imports 504 of the 1,200 and PR 9580 313.
- At 1e-9, of a grid of 588, one frustum (its apex 5,000 km off, at two of the three declared coincidences) imports on main alone. Over that grid PR 9580 imports more than main: 465 against 389, and 261 against 183 at the least ε.

A cone stored at the piece has its chart and its rulings round alike there. The generator is `seamed_frustum(r, r − taper, h, false)` in `crates/step-import/tests/a_seamless_frustum_wall_stands_at_the_origin.rs`, in mm, each file imported and counted if it is `Ok`:

- The families, at the default import options: `(r₀, h, taper)` of (20000, 100, 0.3), (5, 10000, 0.05), (100, 1000, 0.01), (1000, 10000, 1), (500, 1000, 0.05) and (10000, 10000, 0.5), with `r = r₀·(1 + i/1000)` for `i` in 0..200.
- The grid: `r` of 1, 5, 25, 100, 500, 1000, 5000, 20000, 100000 and 400000; `h` of 100, 1000, 10000 and 100000; `taper` of 1e-4, 1e-3, 5e-2, 0.3 and 3, where less than `r`; `eps_in` of 1e-9, 1e-7 and 1e-6.

**The state** is `crates/geom-core/README.md`, "Where a carrier is held": `Surface::Cone` stores a point of its axis, its radius there and its slope, and its apex is derived. It stores the slope already (PR 10890). From the design fork (`design/where-a-carrier-is-held/` on `oneround/design-carrier-{726132bd,bbc298c6,581626f1}`), where all three designers agree:

- **The distance** is `(ρ − r − k·h)/√(1 + k²)` and a line's quadratic is formed from `ρ² − (r + k·h)²`, a polynomial in what is stored, so `ConeCharge` and `ConeRootSlack` have nothing left to charge. For a wall that narrows by 0.1 µm over 1 m, uncharged line roots err by 14 mm from the apex and by 1.4e-14 m from the held circle.
- **Storing the apex moves the surface itself** (7e-10 m at that wall), which no re-posed reading recovers.
- **A mint** holds the cone at the end of its generator nearer the apex, so a wall that ends on the axis is held at its apex, at radius zero. An import keeps the file's point, radius and slope, also where the face reaches the apex. A point outside the box moves to the nearest to the world's origin on the half that the faces use, the apex being its end. A file whose face lies on the half opposite its stated circle is held on the face's half.
- **An offset** by `d` moves the held circle along the normal, `c − axis·d·sin α` and `r + d·cos α`, which keeps every (u, v). Where the circle passes the apex the offset is held at its new apex.
- **Two cones as one carrier** compare axes, radii and slopes over the pair's own extent, never apex against apex.
- **The readers that want the apex as a point** (apex rulings, apex vertices, mesh fans) act where the piece reaches it. A closed form that used it as a datum is formed from the held circle.
- **The radius's sign** follows `[ev]` PR 10985 (HONEONE's: a cone is one nappe). On a yes the radius is a length, and a narrowing wall turns its axis. On a no it is this unit's to weigh, and the designers would take a length then too: the sign and the axis's sense say one thing twice. The two units edit the same mints, so their order is agreed with HONEONE first.
- **To pin:** the union of two coaxial frusta of one wall (radius 1 m, narrowing 1 mm over 2 m) refuses at 1e-9, where cylinders build. That the far apexes cause it is likely and not isolated. A whole frustum of radius 1 m narrowing 0.05 mm over 1 m does not revolve at the least ε.

**The size**, as the floor lane scoped it (unchecked): cones are matched at about 850 source sites, and about 1,500 lines in about 200 files name the apex (topo 805, geom-brep 478, mesh 117). L to XL.

**In steps:** first the radius beside the apex, every mint at radius zero and every apex read through one accessor, which changes no behaviour. Then the readers, family by family. Then the mints. Then the box asks a cone like a cylinder, and the *Not yet* leaves both README sections. `geom-brep`'s O1 and "The consumed extent"'s example of an apex are re-worded with it.
