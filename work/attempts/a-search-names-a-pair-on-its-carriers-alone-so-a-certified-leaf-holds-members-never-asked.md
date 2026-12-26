---
id: a-search-names-a-pair-on-its-carriers-alone-so-a-certified-leaf-holds-members-never-asked
kind: issue
title: Three searches of the Boolean name a face pair for its carriers alone, so a leaf can certify over members whose boxes miss and that were never asked
status: open
opened: 2026-12-24
priority: P2
---

Behind PR 10725, which cured the glue door's one-carrier pairs. That door
asked a pair only where its boxes met, and never whether the two faces meet,
so a pair could stand at the witness and over a leaf, and be unasked at a
member. Three searches keep that shape. **All three are read off the code;
none was driven.**

- **The glue door's distinct pairs** (`boolean::glue::distinct`). A plane and
  a cylinder, or two cylinders, tangent along a line are glued `Tangent`
  where the two faces do not reach a common stretch of it
  (`verify_distinct`: the table then reads `line.span`), and a coaxial pair
  along its circle, which is read off the carriers
  (`boolean::coaxial_circle`).
  One that `unglued` then drops, for a circle that an edge crosses, is
  still named as standing, though it glues nothing (`decided_glue`'s
  `tangent`): `distinct` had answered before the guard was asked.
- **The section door** (`boolean::glue::section_door`, `bool_section_pairs`).
  It names a pair for a coincidence of its carriers: coaxial, one radius,
  axes that meet.
- **The point touch** (`boolean::point_touch::touch_of`). A sphere that
  touches the other carrier leaves its decided gap on the record where
  `placed` then finds the point in neither face.

**What it costs.** The two carriers stay two records in each case, and the
rows of a pair that never meets are dropped (`glue::touched`), so no built
body is known to change. What such a leaf claims is then only that each
member's record is the witness's, which a member with parted boxes breaks. A
body that does change would raise this to P1: ask first whether a `Tangent`
glue of two faces that never meet reaches any reader.

**A likely cure**: the question that the one-carrier pairs now ask
(`census::one_carrier::stand`), asked of the locus: do both faces hold a
point of it?

**Beside these, not of the shape but near it**: the section certificate
(`boolean::ops::walk_pairs`) stands on a pair that it does not certify apart.
Most such pairs refuse the operation, so no witness exists, but a sphere's
pair cuts the sphere in along the plane's circle (`sphere_extent_scan`).
Whether a sphere is ever cut for a face it does not meet, and whether the
boxes then decide it, was not looked at.

**Done** when each of the three is driven over a leaf whose boxes part inside
it, and holds, or is cured.
