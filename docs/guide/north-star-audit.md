# What can be built from Python

The demo tour is the measure of the Python bindings (Ev, 2026-08-09, in
`demos/tour/src/lib.rs`):

> Standing goal: every demo authorable through the Python bindings;
> what a demo cannot do through the curated document surface is a
> named gap, not a private exception.

**Result: 55 of the 60 tour stops are authorable through Python today**
— 47 outright, and 8 more only with a caveat the row states. 5 are
blocked, each by a missing door.

What Python offers is listed in `crates/pncad-py/pncad.pyi`.

## The audit

There is one row for each stop of the tour, in the tour's order.

- **YES**: the same body can be built from Python.
- **YES\***: the body can be built, but something that the scene shows
  is written out by hand, or no Python test builds it yet.
- **NO**: some body in it cannot be built. The *gap* column names what
  is missing.

| # | scene | Python? | gap | note |
|---|---|---|---|---|
| 1 | `bracket` | **YES** | — | — |
| 2 | `spacer` | **YES** | — | the test chamfers the same twelve-edge block at other sizes (`TestDiechamfer`) |
| 3 | `plate` | **YES** | — | — |
| 4 | `vase` | **YES** | — | — |
| 5 | `sheave` | **YES** | — | — |
| 6 | `chute` | **YES** | — | — |
| 7 | `rocker` | **YES** | — | — |
| 8 | `diefillet` | **YES** | — | — |
| 9 | `diepips` | **YES** | — | — |
| 10 | `diecomposed` | **YES** | — | — |
| 11 | `diechamferblank` | **YES** | — | — |
| 12 | `diechamfer` | **YES** | — | — |
| 13 | `lily` (13 bodies) | YES\* | — | no Python test yet |
| 14 | `budfillet` | **YES** | — | — |
| 15 | `klein` | **YES** | — | — |
| 16 | `tiltedcut` | **YES** | — | — |
| 17 | `bossplate` | **YES** | — | — |
| 18 | `snowman` | **YES** | — | — |
| 19 | `lofts` | YES\* | — | no Python test builds the third loft, `twisted_loft`. The scene also reads back its lofts' parameters (`loft_parameters`), which Python cannot |
| 20 | `s_duct` | **YES** | — | — |
| 21 | `twisted_duct` | NO | G2 | the spine is a twisted cubic |
| 22 | `twisted_duct_shadow_z` | NO | G2 | the same body |
| 23 | `twisted_duct_shadow_y` | NO | G2 | the same body |
| 24 | `tube_along_arc` | **YES** | — | — |
| 25 | `hollowring` | **YES** | — | through a profile with a hole, revolved |
| 26 | `hollowelbow` | **YES** | — | — |
| 27 | `hollowtorus` | **YES** | — | through `Node.hollow_tube`, with the radii stored as written |
| 28 | `teapot` | **YES** | — | — |
| 29 | `die` | **YES** | — | — |
| 30 | `table` | **YES** | — | — |
| 31 | `silhouette` | **YES** | — | — |
| 32 | `silhouette3` | **YES** | — | — |
| 33 | `silhouette3_shadow_z` | **YES** | — | the body of row 32, from another side |
| 34 | `silhouette3_shadow_x` | **YES** | — | the body of row 32, from another side |
| 35 | `silhouette3_shadow_y` | **YES** | — | the body of row 32, from another side |
| 36 | `az` | **YES** | — | — |
| 37 | `crosslap` (glued) | **YES** | — | — |
| 38 | `crosslap_exploded` | **YES** | — | — |
| 39 | `twopeg` | **YES** | — | — |
| 40 | `projectbox` | **YES** | — | — |
| 41 | `heatsink5` | **YES** | — | — |
| 42 | `heatsink7` | **YES** | — | — |
| 43 | `heatsink9` | **YES** | — | — |
| 44 | `bench` | **YES** | — | the flat-pack beside it is built in `tests/test_assembly_author.py` |
| 45 | `torusvessel` | **YES** | — | — |
| 46 | `torusvesselcup` | YES\* | — | no Python test yet. It is the vessel of row 45, opened at its mouth by `Node.shell` |
| 47 | `fivewall` | YES\* | — | no Python test yet. The scene also reads each wall's surface back |
| 48 | `twisted_tube` | YES\* | — | no Python test yet. The stations would be written as numbers, and not read off the curve they follow |
| 49 | `impeller6` | **YES** | — | the test turns the ring about the axis of the hub's wall. The scene names its space's own `z`, which Python's ring does not take (`work/pydoor/pythons-ring-takes-no-target-axis.md`) |
| 50 | `impeller8` | **YES** | — | as row 49 |
| 51 | `impeller12` | **YES** | — | as row 49 |
| 52 | `clevis` | YES\* | — | the scene draws the ear down to the foot's top. A Python `Chain` cannot close on a smooth seam, so the test writes the foot's height out for the ear (`work/pydoor/python-writes-no-formula-into-a-path-step.md`, option 2). The pin's play is claimed, and no Python door decides it (`work/bind/certified-analysis-half-compiles-into-the-wheel-unbound.md`) |
| 53 | `bench60` | **YES** | — | the bench of row 44 at 60° |
| 54 | `bench90` | **YES** | — | the bench of row 44 at 90° |
| 55 | `bearingplate` | NO | G20 | the plate is authored, its sizes typed in. The bracket is imported and measured whole: none of its faces can be read, and nothing can drill it |
| 56 | `soapdish` | YES\* | — | the pegs are one `Doc.grid`. The test writes the slots out one by one, since Python cannot repeat a loop inside a profile (`work/pydoor/python-writes-each-k-around-a-loop-or-a-run.md`) |
| 57 | `duct_adapter` | **YES** | — | — |
| 58 | `torusvesselquarter` | **YES** | — | — |
| 59 | `springs` | NO | G2 | the spring swept along a screw is authored. The one beside it follows a helix |
| 60 | `stool` | YES\* | — | the test writes the circles over the legs out one by one, since Python cannot repeat a loop inside a profile (`work/pydoor/python-writes-each-k-around-a-loop-or-a-run.md`), and turns the ring about the axis of the seat's rim, as row 49 |

The rest is how the page is held true. A YES row is built by
`crates/pncad-py/tests/test_north_star.py` and checked against the
scene's own numbers, or against a closed form where the scene has none.
A new kind of node or edit fails that file too, until the rows it
unblocks are changed. A door that only grows, such as a path that learns
a new leg, fails nothing, so its rows are changed by hand.

## What the YES rows look like

`chute` is one profile and one operation:

```python
import math

from pncad import Doc, Formula, Node, Pose2Def, deg, evaluate, m, Settle

poly = [
    (1.0, 0.0), (1.75, 0.0), (1.75, 0.625), (1.5625, 0.625),
    (1.5625, 0.1875), (1.1875, 0.1875), (1.1875, 0.625), (1.0, 0.625),
]

doc = Doc()
profile = doc.insert(Node.polygon([(Formula.length_in(x, m), Formula.length_in(y, m)) for x, y in poly]))
# The axis in the sketch's own coordinates: the frame's v is world
# +y, so the world y axis IS its own +y through (0, 0).
axis = Pose2Def.moved("y")
chute = doc.insert(Node.revolve(profile, axis, Formula.angle_in(270, deg)))

body = evaluate(doc).value(chute).body()
body.validate()
assert abs(body.mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume - (1287 / 2048) * math.pi) < 1e-12
```

`silhouette`'s first letter is a sketch extruded, and then stood where
it belongs:

```python
from pncad import Coord, Doc, Formula, MateValue, Node, Placed, evaluate, m, Settle

# The scene's "T": a sketch extruded 2 up its own z, stood on the world
# yz-plane through the origin — its x along +y, its y along +z — so its
# extrusion runs along world +x: a quarter turn about the world's x,
# then one about its z.
T = [
    (1.25, 0.0), (1.75, 0.0), (1.75, 2.5), (3.0, 2.5),
    (3.0, 3.0), (0.0, 3.0), (0.0, 2.5), (1.25, 2.5),
]

doc = Doc()
sketch = doc.insert(
    Node.polygon([(Formula.length_in(a, m), Formula.length_in(b, m)) for a, b in T])
)
letter = doc.insert(Node.extrude(sketch, Formula.length_in(2.0, m)))
quarter = Formula.turn_over(4)
prism = doc.place(
    letter,
    doc.world,
    Placed.unmated([MateValue(Coord.spin("x"), quarter), MateValue(Coord.spin("z"), quarter)]),
)

# Area = stem 0.5*2.5 + bar 3*0.5 = 2.75; times the 2 extrusion, 5.5
# exactly.
body = evaluate(doc).value(prism).body()
body.validate()
assert abs(body.mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume - 5.5) < 1e-12
```

## The gap list

| # | gap | stops | what is missing |
|---|---|---|---|
| G2 | **A sweep along a path that leaves its plane** | 4 | a document's path is a flat chain of lines and arcs. It cannot hold a helix or a spline (`work/pydoor/the-klein-loop-sweep-has-no-document-spelling.md`) |
| G17 | **Merging coplanar faces** | 0 | `Body::merge_coplanar_faces` is no node of a document. No scene needs it now that `Node.shell` opens a mouth |
| G20 | **An imported body to model on** | 1 | a document cannot hold a STEP part, and an imported `Body` has no door to its faces and no boolean (`work/export/a-document-cannot-hold-an-imported-body.md`) |

This list sees only what a scene needs. A door that no scene uses is
listed by the binding census
(`crates/pncad-py/tests/test_binding_census.py`), which cites the ids
here where they apply.

## Closed gaps

The ids are kept because the census cites them.

| # | gap | closed by |
|---|---|---|
| G1 | arcs and circles in profiles | the path algebra. A path step still takes no formula (`work/pydoor/python-writes-no-formula-into-a-path-step.md`) |
| G3 | sketches on other planes | `Doc.place` |
| G4 | fillets | `Node.fillet` |
| G5 | faces that touch | the boolean glues them |
| G6 | splits | `Node.split` |
| G7 | placing a body | `Doc.place` |
| G8 | a repeated family fused into another body | `Node.union`, given `family.less()` beside the body |
| G9 | profiles with holes | `Node.profile`, given a list |
| G10 | named parameters | `DocEdit.declare_var`, `define_var` |
| G11 | meshes and STL | `Body.tessellate`, `Mesh` |
| G12 | fillets between a line and an arc | the fused fillet steps of a path |
| G13 | selectors | `Evaluation.select`, `select_where` |
| G14 | names after a split | the split names every piece |
| G15 | the document store | `Workspace`, `DocRef`, `ContentPin` |
| G16 | chamfers | `Node.chamfer` |
| G18 | assemblies | `Node.instantiate_part`, `Mate` |
| G19 | curved faces that touch | the boolean glues them |

## When a test of this page fails

The Python tests check what the rows say:

```console
$ ./crates/pncad-py/run-python-tests.sh
```

- **`test_the_named_gaps_are_still_gaps`** or
  **`test_the_bound_vocabulary_is_exactly_this`**: a door was built.
  Change the rows that it unblocks.
- **A YES row**: the scene changed, or the bindings broke.

The Rust tests check that there is a row for each stop, and that the
counts are the table's:

```console
$ cargo test -p pncad --test all north_star
```

- **`the_north_star_audit_has_a_row_for_every_tour_stop`** names the
  stops with no row, and the rows with no stop.
- **`the_north_star_audits_tallies_are_derived_from_its_rows`**: count
  again.
