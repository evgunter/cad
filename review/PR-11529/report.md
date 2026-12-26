# Review of PR 11529 at `a8e34dc784`

Base: PR 11408's head, `5cfc039d1f`, which this is stacked on.

**Verdict: NOT-MERGEABLE-AS-IS.** 2 MAJOR, 4 MINOR, 6 NOTE, 6 style.

The rule is right, and the plain cases do what the body says. But the two P0 rows
that it closes are not closed: a second copy of a part still goes missing with
nothing said, when its record is written in Part 21's other form. And one kind of
valid AP242 file that main imports now refuses.

All paths are `crates/step-import/src/entities/said.rs` unless named.

## Findings

### MAJOR 1 (sure, DEMONSTRATED). A shape written as a complex record is passed over with nothing said

`:50` and `:323`. An item is skipped, unreported, if *any* of its records has a name
that ends in `REPRESENTATION_ITEM`. That is meant for values
(`MEASURE_REPRESENTATION_ITEM`). But every geometric item written as a complex
record carries a plain `REPRESENTATION_ITEM('')` part, so all of them are skipped.
Each of these stood in a shape's representation beside the cube. Each imports as the
cube alone, with `passed_over: []`:

| Item | Written simply | Written as a complex record |
|---|---|---|
| `MAPPED_ITEM`, a second copy 5 mm off | refuses | **imports, nothing said** |
| a surface | refuses | **imports, nothing said** (a rational B-spline) |
| `ADVANCED_FACE` | refuses | **imports, nothing said** |
| `TESSELLATED_GEOMETRIC_SET` of triangles, repositioned | refuses | **imports, nothing said** |

A rational spline surface has no other spelling: the committed files hold 142 records
with that part. An extruded solid written so does refuse, but as "a body that no
representation holds", and one holds it.

The same test answers in `states_a_shape` (`:208`). So a mapped copy of a rational
surface, 5 mm off, is reported as `NoMaterial`, "it bounds no material".

No test holds an item as a complex record: reading the ending as it was meant leaves
all ten tests green.

### MAJOR 2 (sure that it happens; likely that real files have it). A representation is known by how its name ends, and several names do not end so

`:129` and `:372`: a name must end in `REPRESENTATION`, with one exception written
out. AP242 edition 2 has another, `TESSELLATED_SHAPE_REPRESENTATION_WITH_ACCURACY_PARAMETERS`,
which the CAx-IF practice for tessellated geometry gives a section of its own.

- **A valid file that main imports right refuses.** The solid's own tessellation,
  linked to it by `geometric_link`, in such a representation: "a body or a sheet
  that no representation holds". One does. In a plain
  `TESSELLATED_SHAPE_REPRESENTATION` the same body is reported as `Restated`.
- **A shape is passed over unsaid.** Triangles linked to nothing, or a loose plane,
  in that same representation: imports, `passed_over: []`.
- **`DRAUGHTING_MODEL`, `PRESENTATION_VIEW` and `PRESENTATION_AREA`** as simple
  records are not looked at. What they hold is not said, against the
  `NotThePartsShape` row of the body. A tessellated body in one refuses. `work/exch/a-shape-aspects-own-representation-refuses-the-solids.md`
  names `io1-cm-214`'s `DRAUGHTING_MODEL` (`#9170`) as cured by this report. It is a
  simple record, so it would not be on it (that file refuses earlier today).

### MINOR 1 (sure, DEMONSTRATED). Items that are no shape refuse, because the list of them is short

`:47`, `:55`. An item in a shape's representation refuses unless its name is on a
list written by hand. These bound no material, are not on it, and refuse where main
imports the part right: `DIRECTION`, `VECTOR`, `PLANAR_BOX`, `EDGE_LOOP`,
`ORIENTED_EDGE`, `PATH`, `VERTEX_SHELL`, `WIRE_SHELL`, `CURVE_REPLICA`,
`POINT_REPLICA`, `BOUNDARY_CURVE`, `DEGENERATE_PCURVE`, `DEFINED_SYMBOL`,
`GEOMETRICAL_TOLERANCE_CALLOUT`, `DATUM_FEATURE_CALLOUT`, `TESSELLATED_EDGE`,
`TESSELLATED_WIRE`, `TESSELLATED_VERTEX`,
`CONTEXT_DEPENDENT_OVER_RIDING_STYLED_ITEM`.

The likeliest to be met, from my memory of the schemas:

- AP214 and AP242 state machining features by `DIRECTION_SHAPE_REPRESENTATION` (a
  `DIRECTION`) and `PLANAR_SHAPE_REPRESENTATION` (a `PLANE`). Both refuse.
- A `TESSELLATED_SOLID` whose faces are all linked and that has one edge with no link
  refuses. An edge is optional detail, and its link is optional too.

The last keyword of the list above is a colour: the body says that colours are not
listed. In a presentation it is reported as `NotThePartsShape`.

### MINOR 2 (sure, DEMONSTRATED). A drawing's representation can refuse the whole file

`:246`, called at `:326`. In a representation that is not of a shape no item can
refuse, by the rule. But a `MAPPED_ITEM` is measured first, and its errors go up:

- a presentation that maps the part, in a context that states no length unit:
  refuses for the missing unit;
- a map stated as `CAMERA_USAGE`, a subtype of `REPRESENTATION_MAP`: refuses as the
  wrong type.

Main imports both.

### MINOR 3 (sure, DEMONSTRATED). Two reasons given in the report are false

- **`Restated` for a copy that is not in the result.** The part is placed 5 mm off by
  the assembly, and another shape representation maps it where its own has it. The
  result has one cube, at 5 mm. The mapped copy, at 0, is reported as "the shape is
  in the result already". `mapped_changes_nothing` asks whether the map is the
  identity, and never whether the part came back there.
- **`StatesNoPlace` for a part that is missing.** Two products share one
  representation, each used once, and one placement is linked to the first. One cube
  comes back, at 5 mm. The second use is reported as "the part comes back where its
  own representation has it". No cube is there. Without the link, nothing is said
  at all (`:540`): each product counts the one placement as its own.

Both are copies missing from the result, which the unit is there to refuse.

### MINOR 4 (sure, DEMONSTRATED). Uses and placements are miscounted in three ways

Plain counting over levels is right (see claim 3). These are not:

- **Two uses, two placements, both linked to the first occurrence** (`:524`):
  refuses, "states no placement for 1 of them". The file places the part twice, and
  main gives both. With three placements linked so it refuses too. A slip in the
  link refuses, although the text above says that the link is description.
- **A part of no shape, used twice**, whose representation is related to the root's
  with no transform, as the solid's is: refuses. `:517` follows such relations as far as
  they go, so through the root every part has every other's shape.
- **Used once in the root and once in a sub-assembly, both placements into the
  sub-assembly**: imports two in the sub-assembly and none in the root, with nothing
  said, linked or not. What the placement places it into is never compared with the
  occurrence. The file contradicts itself, so this is the least of the three.

### NOTE 1 (sure, DEMONSTRATED). Bodies in no representation that are still unsaid

`:96` lists eleven kinds. `SOLID_REPLICA`, `BOOLEAN_RESULT`, `BLOCK`,
`HALF_SPACE_SOLID`, a loose `OPEN_SHELL`, `FACE_SURFACE` and `TRIANGULATED_FACE`
import with nothing said. The body says "such a body that no representation holds
refuses too".

### NOTE 2 (sure, DEMONSTRATED). Other uses that are unsaid

A second use stated as `PROMISSORY_USAGE_OCCURRENCE` or a bare
`ASSEMBLY_COMPONENT_USAGE` is not counted and not said. So is a part with no shape in
the file at all, used twice: that is how an assembly of external files looks.

### NOTE 3 (sure, DEMONSTRATED). A quantity of one can refuse

`QUANTIFIED_ASSEMBLY_COMPONENT_USAGE` of `PARAMETER_VALUE(1.)`,
`CONTEXT_DEPENDENT_MEASURE(1.)` or `RATIO_MEASURE(1.)`, placed once, refuses. The
body says that a quantity that counts nothing refuses, so this is as stated.

### NOTE 4 (sure, DEMONSTRATED). The counting grows as the square of the parts

A cube beside `n` products whose representations are all related to the root's: 0.42 s
at 2,000 and 1.76 s at 4,000, against 0.02 s and 0.03 s on the base. A chain of
`n` levels: 0.64 s at 4,000 against 0.02 s. At 10,000 the first is some 11 s, by
extrapolation. Nothing bounds it.

### NOTE 5 (sure). The disclosed line on a tessellation with no link stands as its author put it

It is a refusal of files that main imports, and `a-tessellation-linked-to-no-solid-refuses-beside-the-files-solids`
holds the doubt. I found no evidence either way.

### NOTE 6 (sure). The hosted run covers nothing, and the body has no evidence yet

A draft: only the change filter and the merge ref ran. The body's Verification section
says that the checks are still running.

## The claims

1. **Fails**: MAJOR 2 (a linked tessellation with accuracy parameters), MINOR 1, 2
   and 4. What I tried of each kind that systems put beside solids:

   | | Outcome |
   |---|---|
   | tessellation, linked | said; refuses with accuracy parameters |
   | tessellation, no link | refuses, disclosed |
   | construction geometry (`CONSTRUCTIVE_GEOMETRY_REPRESENTATION`), a plane or a shell | said |
   | reference plane in a shape's representation | refuses, disclosed |
   | volume, area | silent, as disclosed; a centroid is said, as a point |
   | mapped copy on the part itself, saved view with it | said |
   | mapped copy elsewhere | refuses; **silent as a complex record** |
   | sheet body | refuses |
   | machining feature's direction or plane | refuses |

   Which of these a given system writes I could not check: the practices came to me as
   search summaries only, and no exporter's source was open to me.
2. **Fails**: MAJOR 1 and 2, MINOR 3, NOTE 1 and 2.
3. **Holds for plain files, fails in the corners of MINOR 3 and 4.** Right: one to
   three uses of a sub-assembly holding one or two of the cube, all placed or one
   short at either level, linked or not. Quantities count right, in either form of
   the record. More placements than uses import, as on the base.

The body's claim on the committed files **holds**: all 147, at their own uncertainty
and at 1e-6, give the same printed result on both builds at the three ε, the report
aside, and the same three files report something.

## What I ran

- `step-import` on the head at ε 1e-9, release: 674 pass, 0 fail, 1 ignored.
- `probes.patch` on head and base: items, uses and cost at 1e-9; the committed files at
  1e-9, 1.37e-12 and 1e-6.
- `mutants.patch`: 15 faults (`MUT=1`, `2`, `4` to `16`; `17` repeats a report line)
  against the new test file. All caught but `1`, which is MAJOR 1 seen from the other
  side.
- `work.py lint`: clean.

Not run by me: the suite at the other two ε, clippy, `pncad`, `pncad-py`, the docs gate.

Spec deviations: the two closed rows are not met (MAJOR 1). The other gaps are silent,
but for the unlinked tessellation and the loose plane.

## Style

Exercised: Q1 to Q8. The first two matter most.

- **Q1 (sure).** The file knows STEP's type tree by spelling: four lists written by
  hand (`:47`, `:55`, `:96`, `:112`) and three tests on how a name ends. Both MAJORs and
  MINOR 1 are one fault, a subtype that the spelling does not show. Class: a
  hierarchy guessed from names.
- **Q1 (sure).** `is_read` (`:137`) restates by hand the three keywords that
  `resolve_shape` matches. One added there and not here is judged twice, and nothing
  goes red. `linked_occurrences` in `entities.rs` and the loop in `occurrences` both walk
  `CONTEXT_DEPENDENT_SHAPE_REPRESENTATION` to its product definition, with different
  patterns.
- **Q3 (sure).** `occurrences` is one function of some 180 lines with nine maps: it
  collects, refuses a higher usage, spreads equated representations, counts and
  reports.
- **Q2 (likely).** `NESTED` is a cap with a paragraph on why four are needed, though
  `restated` already ends a loop by its first line.
- **Q6 (likely).** `PassedOverWhy::Restated` covers three findings with three
  strengths: a record that was read, a link that the file states, and a map that
  measures as the identity. A caller cannot tell which.
- **Q5 (unsure).** `any(named, no_material)` asks whether any record of an instance is
  a curve. For a complex record "any" and "all" differ, and nothing says which is
  meant. MAJOR 1 is that question answered wrong for `no_shape`.
