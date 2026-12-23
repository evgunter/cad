---
id: the-three-claims-are-types-in-geom-brep-made-by-two-doors
kind: unit
title: The three claims over an extent are types in geom_brep made by two doors: AllZero, AllNonzero, SomeNonzero, with no site converted
status: closed
opened: 2026-12-11
priority: P1
cost: H
parent: a-definite-sign-over-a-face-is-levered-past-its-displacement-arm
branch: oneround/claim-types
refs: [7948, 8214, 8239]
closed: 2026-12-18
pr: 9004
---


## The unit

The first unit cut from the parent row, on the text Ev approved on PRs
7948, 8214 and 8239 (`crates/geom-core/README.md`, "Float rounding", the
consumed-extent bullet, on `oneround/ev-definite-sign`). It builds the
types and their doors and **converts no site**: no decision moves.

1. A module `geom_brep::claim`: `AllZero`, `AllNonzero`, `SomeNonzero`,
   concrete, fields private, no constructor outside the module. Each
   holds what proves it (the two All claims their reach and the margin
   that decided them; `SomeNonzero` its known point, its side and a bound
   from below on that point's stand-off), and each the carrier it was
   read against and the band it was decided at.
2. `geom_brep::Reach` holds its known points, placed only by its own
   constructors from the geometry they consume; each production caller
   of a point-placing constructor carries its reason at the call
   (`clippy.toml` `disallowed-methods`).
3. The All door: handed a reach, the carrier it is held against and the
   band; its one bound is the cover's own range of the stand-off, and no
   caller hands it a length, a lever, a tilt or a `Margin`. The second
   bound of the approved text (a datum plus a tilt times the cover's far
   distance) waits for a tilt a door mints from two carriers
   (`a-tilt-over-an-extent-is-a-value-a-door-mints-from-two-carriers`).
4. The Some door: one known point's stand-off from the carrier as a
   distance, past the band.
5. `AllNonzero::at(point)` for one of the claim's own known points; an
   All claim stands over a part only through a containment check.

## Tier

**H; a dual review** (the types and doors are what every later
definite-sign unit takes as its input, so a wrong shape here is rebuilt
under all of them). Logged 2026-12-11 before any draw; the reviewers run
under `docs/SECOND-REVIEWER-PROTOCOL.md`.

## Acceptance

Shown, not asserted: per-decision tallies by predicate site identical,
merge base against head, at ε = 1e-9 and 1e-12 on `geom-brep`, `topo`,
`sweep` and `step-import`; the parent row's probes (the hinged slab, the
strip and tool, one curved pair) answered at the doors, with which bound
answered each; soundness rows a bug could break (the All door's bound
encloses every sampled point's true stand-off, the Some door's is below
the true distance), each mutant planted and red; compile-fail rows for a
literal of each claim, a known point made outside the reach's
constructors, and an All claim used over a part without the check.

## After it

The parent row's remaining units, in its scoping (2026-12-04): a point's
signed stand-off per carrier kind; the face-pair door; the split; the
wedge on a line hinge; corners; step-import and the offset doors; the
spline lanes. Each converts a class of sites and counts what moves; a
class of valid bodies that newly refuses goes to Ev before it lands
(Ev's condition on PR 7140).

## Closed

Merged as PR 9004 into `oneround/ev-definite-sign` on 2026-12-18 (merge `95afc48fca`, head `29134ba35b`; its last commit is the second-reviewer row). Two fix passes: the first took the tilt half out of the unit (filed with the face-pair door), made each claim hold what it is against and its band, and gave the known-point gate the census rule's form; the second took the eight items both delta reads raised. It lands on main with PR 7948's text.
