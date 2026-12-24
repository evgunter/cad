# Design fork: where on itself a carrier is held, and who chooses that point

You are one of the designers. Read `docs/prompts/designer.md` in full first; it binds you. This is the problem, not a list of answers: the options are yours. Nothing below is a finding until you have checked it.

**Read the tree at `63552a2142`** (main). The ratified text is `crates/geom-core/README.md`, "Float rounding", and in it "Stored lengths" and "Re-posing, never charging", with "A stored frame" and "A stored direction".

## The setting

A *carrier* is the unbounded surface or curve that a face or an edge lies on. Most carriers are stored about a point: a sphere about its centre, a plane about an origin, a line about an origin, a cylinder about a point of its axis, a cone about its apex, a conic about a point that its form names.

For a sphere or a torus that point is the geometry's own. For a plane, a line and a cylinder it is a free choice: any point of the plane, the line or the axis names the same set. Yet the chart hangs on it. A face's (u, v), a line's parameter, and every curve stored in a chart are measured from it.

**A reading rounds by the size of the numbers it subtracts, so a point stored far from the piece costs digits.** The kernel's answer (Ev, PR 9580) is an admission rule: a carrier is refused where what it stores reaches past a bound that depends on ε, about 2,500 km at ε = 1e-9 m and the box itself (±1 km) at the least ε that a run may have, 1.37e-12 m. A plane given by an origin a few km away is refused there, though the face lies in the box. Topo's tier-3 slab rows pin that refusal.

**A cone is the one exception, and the README says so.** It is stored as its apex and half-angle. A wall that is nearly parallel to its axis has its apex very far off (1e7 m for a wall 0.1 µm off parallel over 1 m), so nobody asks the apex, and a reading from a far one "is outside what this section promises". Its worst effects are on two rows below: a slender cone that is cut through its axis refuses, some seamed frusta fail to import, and a line against a cone keeps a rounding charge, which Ev ruled out for `f64` in PR 8299.

**Two things that Ev has approved seem to pull apart here.**

- In PR 9580 Ev was told of a planned unit that would store each plane, line and axis at a point chosen by one rule from the carrier alone. It is filed, and the cone's unit is filed behind it.
- In PR 9965, a day later, Ev approved: "A rigid motion keeps arc length, so moving a line changes no parameter on it" ("A stored direction").

A point chosen from the carrier alone moves along the line when the line moves. So the plan as filed would change a parameter at every move, and with it whatever is stored in the chart. The orchestrator noticed this on 2026-12-24, and nobody has weighed it.

## What needs deciding

1. Where on a plane, a line, a cylinder and a cone the stored point is, who chooses it and when, and what a rigid motion, a copy, an export and an import each do to it. What that makes of a chart's coordinates and of everything stored in them.
2. What a cone stores, and what becomes of the readers that want its apex.
3. What "Stored lengths" and "Re-posing, never charging" should then say, the exception for the apex included, and whether "A stored direction" has to change.

It may be that these are not one question, that one of them needs no answer, or that the need is smaller than the rows say. Say so if you find it.

## Where to look

- The rows, each an earlier plan and so one more hypothesis: `work/oneround/a-planes-lines-and-cylinder-axes-are-anchored-at-their-point-nearest-the-box-centre.md`, `work/oneround/a-cone-is-stored-in-steps-form-with-its-apex-derived.md`, `work/oneround/a-line-against-a-cone-forms-its-quadratic-from-the-apex.md`.
- `crates/geom/src/cover/stored.rs` (what is asked), `crates/geom-brep/src/session_box.rs` and `crates/topo/src/session_box.rs` (who asks).
- `crates/topo/src/transform.rs`: what a motion does to a carrier and to what is stored in its chart.
- `crates/step-import/src/build.rs`, `anchored_by_its_surfaces`: a line is already stored where its surfaces fix it, so that an import is a fixed point.
- `crates/geom-brep/README.md`, `[geom-brep.face-anchored.datum]`: a reading that slides a datum when it reads.
- Who relies on two equal carriers holding equal bits: `declared_chart` in `topo::chart_region`, `clearance::one_sphere_value`, `splitting::finish`, `census`. For each: does it need that, and does it hold today after a move?
- How a cone is minted (the revolve, the import, the offsets) and who reads `apex`.
- `docs/DESIGN.md`: `[simple.conditioned]`, `[one-way]`, `[unrepresentable]`, `[import]`, D9.

## What to return

The report that `designer.md` §5 asks for, at most 150 lines, on a branch of your own named `oneround/design-carrier-<8 hex digits from /dev/urandom>`, as `design/where-a-carrier-is-held/round-1.md`. Push it, and send me the branch, the commit and your recommendation in at most 15 lines. Measure where a claim turns on a number; probes stay on your branch. Change no code outside probes, open no PR, comment nowhere on GitHub. End your turn when you have sent it: a round of reconciliation may follow.

Two other designers work from this same statement. Do not look for their reports, and read no branch under `analysis/`, though the rows cite one. Name no model anywhere, and put no Co-Authored-By trailer in your commits.
