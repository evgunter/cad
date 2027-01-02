# The pncad guide

`pncad` is a B-rep CAD kernel: you author exact solids, ask them
questions, and export them. It is a library first, and everything below
runs headless, from Rust or from Python.

**It refuses rather than guesses.** When a fillet has no corner to sit
in, when a profile crosses itself, or when two faces are too far apart
to call one plane and too close to call two, it returns a typed error
that says what it would have had to assume. That is the product working,
and `docs/guide/fail-loud.md` shows how to read one.

Every example here is run by the tests, the Rust ones as doctests and
the Python ones by `crates/pncad-py/tests/test_guide.py`.

## 1. Quickstart

### 1.1 What you are installing

In Rust it is one crate, `pncad`. It re-exports every kernel crate as a
module and offers a `prelude`, so you need no second dependency. In
Python it is the same kernel, spoken to through its *document* layer
(§2.8).

Nothing is published yet, because the project has no name to publish
under. `pncad` is a placeholder. Build from source.

### 1.2 Rust: build, and a first model

```console
$ git clone <this repo> && cd cad
$ cargo build
$ cargo test --doc -p pncad      # runs every Rust block in this guide
```

To depend on it from your own crate:

```toml
[dependencies]
pncad = { path = "…/crates/pncad" }
```

A first solid, an 80 × 40 × 8 mm plate, validated and measured:

```
use pncad::prelude::*;

let tol = Tol::try_witness()?;
let mm = |v: f64| (v * MM).meters();
let rect: ClosedLoop<f64> = start(p2(mm(0.0), mm(0.0)))
    .line_to(p2(mm(80.0), mm(0.0)), tol)?
    .line_to(p2(mm(80.0), mm(40.0)), tol)?
    .line_to(p2(mm(0.0), mm(40.0)), tol)?
    .line_to(Start, tol)?;
let profile = validated(SketchPlane::<f64>::xy(), vec![rect.into()], tol)?;
let plate = extrude(&profile, Extrusion::straight(real(mm(8.0)), ExtrudeSide::Along), tol)?.body;
validate_closed(&plate).expect("a closed solid");
// The extrude finishes its result (tier 3, once, at rest), and the
// measurement reads a finished body.
let props = mass_properties(&plate, tol, Settle::Resolution(Length::from_meters(1e-6)).within(Budget::readings(4096.0)))?.met()?;
assert!((props.volume - 2.56e-5).abs() < 1e-18);
# Ok::<(), Box<dyn std::error::Error>>(())
```

**Lengths at the kernel are plain `f64`, in metres.** The unit constants
(`MM`, `CM`, `M`, `IN`, `DEG`, `RAD`) are there to keep your own units
visible: `25.0 * MM` builds a `Length`, and `.meters()` unwraps it.

**`Tol::try_witness()` commits the run's tolerance ε**, the distance
within which two things are one. There is one ε per run, and it never
changes after. The witness `tol` holds no value and costs nothing. A function
takes it when its answer depends on ε, so one that does not, like
`validate_closed`, is telling you that its answer is exact.

Set ε with `CAD_TOLERANCE_EPS`, or with `Tolerance::init` before the
first witness. Where the variable holds a tolerance the kernel refuses,
`try_witness` returns an error that names the least one it admits, and
the run stops: it is never given another. `pncad::tolerance` reports what
a run committed to, and where that came from.

### 1.3 Python: build, and a first model

With `maturin` in a virtualenv:

```console
$ python3 -m venv .venv && . .venv/bin/activate
$ pip install maturin
$ maturin develop -m crates/pncad-py/Cargo.toml --features extension-module
```

Without `pip`, build and stage it as this repo's own runner does:

```console
$ ./crates/pncad-py/run-python-tests.sh          # builds, stages, runs the tests
$ PYTHONPATH=target/python-stage python3 crates/pncad-py/examples/bracket.py
```

The same plate:

```python
from pncad import Doc, Formula, Node, evaluate, mm, Settle, m

doc = Doc()
profile = doc.insert(
    Node.polygon([
        (Formula.length_in(0, mm), Formula.length_in(0, mm)),
        (Formula.length_in(80, mm), Formula.length_in(0, mm)),
        (Formula.length_in(80, mm), Formula.length_in(40, mm)),
        (Formula.length_in(0, mm), Formula.length_in(40, mm)),
    ])
)
plate = doc.insert(Node.extrude(profile, Formula.length_in(8, mm)))
body = evaluate(doc).value(plate).body()
body.validate()
assert abs(body.mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume - 2.56e-5) < 1e-18
```

**Quantities carry their dimension.** `25 * mm` is a `Length`, and `25 *
mm + 90 * deg` raises `QuantityOpMismatch`.

**A dimensioned argument of a node takes a quantity or a `Formula`.**
`Formula.length_in(8, mm)` and `Formula.angle_in(90, deg)` keep the unit
you wrote, so the recipe reads back `8 mm`. A value you computed goes in
as it is, `width / 2`, or as `Formula.literal(width / 2)`, and is stored
in metres or radians.

### 1.4 Where to go next

- Section 2 is the whole journey, in both languages.
- Section 3 is parametric modelling.
- Section 4 lists the companion pages.

If something has refused and you want to read the error, go to
`docs/guide/fail-loud.md`.

## 2. The canonical journey

> **author → validate → measure → tessellate → cross-check → export**

Every demo in `demos/tour` runs this ladder (`run_body`, in
`demos/tour/src/lib.rs`), and your own program should look like it.

- **Validation is part of the journey**, not a debugging mode.
- **The cross-check earns its place.** The exact measure and the mesh
  are computed by independent code, and comparing them is how you find
  that one is wrong.

An assembly runs the same ladder on its product, after solving its
mates. A check then reports where the parts overlap
(`docs/guide/assembly.md`).

### 2.1 The worked example

A bracket: a base plate, a web standing on it, and a pocket cut into it
from below.

| part | x (mm) | y (mm) | z (mm) |
|---|---|---|---|
| base plate | 0 … 80 | 0 … 40 | 0 … 8 |
| upright web | 36 … 44 | 5 … 35 | 8 … 34 |
| pocket (subtracted) | 8 … 28 | 10 … 30 | 0 … 5 |

The web stands flush on the plate, and the pocket opens flush with its
bottom. **Where two faces lie on one plane within the tolerance, the
kernel glues them**, and records that it did. The `unproven-coincidence`
lint then says which of those your construction does not prove. Two
faces whose planes are neither close enough to be one nor far enough
apart to be two refuse.

`crates/pncad-py/examples/bracket.py` is this model with its base
plate's four corners rounded.

### 2.2 Author

**A profile is a set of closed loops, and a loop is written by walking
its outline.** The type of each step knows what the walk has fixed so
far, so a step that makes no sense there does not compile. The whole
algebra is `docs/PATHS-DESIGN.md`.

```
use pncad::prelude::*;

let tol = Tol::try_witness()?;
// The algebra: open at a point, walk the legs, close at the seam.
let mm = |v: f64| (v * MM).meters();
let outline: ConstructedLoop<f64> = start(p2(mm(0.0), mm(0.0)))
    .line_to(p2(mm(80.0), mm(0.0)), tol)?
    .line_to(p2(mm(80.0), mm(40.0)), tol)?
    .line_to(p2(mm(0.0), mm(40.0)), tol)?
    .line_to(Start, tol)?
    .into();
assert_eq!(outline.vertices().len(), 4);
# Ok::<(), Box<dyn std::error::Error>>(())
```

`line_to(Start)` closes the loop. A corner that is tangent by accident,
the classic silent mistake, refuses here, as you write it.

A round is constructed, and never a flag:

```
use pncad::prelude::*;

let tol = Tol::try_witness()?;
let mm = |v: f64| (v * MM).meters();
let rounded: ConstructedLoop<f64> = start(p2(mm(0.0), mm(0.0)))
    .line_to(p2(mm(40.0), mm(0.0)), tol)?  // sharp corner here, arriving east
    .toward(0.0, 1.0, tol)?                // departure ray: north, the line x = 40
    .fillet(mm(6.0), tol)?                 // round where that ray meets the next
    .toward(-1.0, 0.0, tol)?               // arrival ray: west, the line y = 30
    .to(p2(mm(0.0), mm(30.0)), tol)?       // anchored at the authored far vertex
    .line_to(Start, tol)?
    .into();
// Five vertices: two sharp corners, and the arc's two tangent points
// where the fourth corner used to be.
assert_eq!(rounded.vertices().len(), 5);
# Ok::<(), Box<dyn std::error::Error>>(())
```

**The rounded corner is never written.** You give the ray that leaves
for it and the ray that arrives from it, and the arc is fitted where
they would have met, trimming both. Two parallel rays have no corner,
and refuse `NoCornerForFillet`.

Because the arc is constructed, the kernel knows that it is tangent. It
still verifies that, and refuses `TangencyContradicted` if it is not so.

**The same two loops in Python.** Each state is a class with only its
legal continuations as methods. So a step that makes no sense is an
`AttributeError`, and a static error under `ty`.

```python
from pncad import start, Start, mm

outline = (
    start((0 * mm, 0 * mm))
    .line_to((80 * mm, 0 * mm))
    .line_to((80 * mm, 40 * mm))
    .line_to((0 * mm, 40 * mm))
    .line_to(Start)
)
assert outline.vertex_count == 4

rounded = (
    start((0 * mm, 0 * mm))
    .line_to((40 * mm, 0 * mm))       # sharp corner here, arriving east
    .toward(0.0, 1.0)                 # departure ray: north, the line x = 40
    .fillet(6 * mm)                   # round where that ray meets the next
    .toward(-1.0, 0.0)                # arrival ray: west, the line y = 30
    .to((0 * mm, 30 * mm))            # anchored at the authored far vertex
    .line_to(Start)
)
# The same five vertices the Rust block asserts.
assert rounded.vertex_count == 5

# The refusals are the kernel's own, raised where the verb was
# written — nothing is pre-checked on the Python side.
import pncad

try:
    start((0 * mm, 0 * mm)).line_to((40 * mm, 0 * mm)).angle(0 * pncad.deg)
except pncad.PathError as refused:
    assert refused.variant == "junction_turn_within_tolerance"
else:
    raise AssertionError("an accidentally tangent corner must refuse")

# The lattice is the type: a plain point has no incoming tangent to
# inherit, so `.tangent()` is not a method it has.
assert not hasattr(start((0 * mm, 0 * mm)), "tangent")
```

`Node.profile` makes a document node from a closed loop. It keeps the
steps as you wrote them, with the numbers you wrote:

```python
import math

from pncad import Doc, Formula, Node, start, Start, evaluate, mm, Settle, m

rounded = (
    start((0 * mm, 0 * mm))
    .line_to((40 * mm, 0 * mm))
    .toward(0.0, 1.0)
    .fillet(6 * mm)
    .toward(-1.0, 0.0)
    .to((0 * mm, 30 * mm))
    .line_to(Start)
)

doc = Doc()
plate = doc.insert(Node.extrude(doc.insert(Node.profile(rounded)), Formula.length_in(8, mm)))
ev = evaluate(doc)
assert ev.succeeded(plate)

# 40 x 30 mm, one 6 mm corner rounded off, 8 mm thick. The rounded
# corner removes r^2 - pi*r^2/4 of area.
area = 0.040 * 0.030 - (0.006**2 - math.pi * 0.006**2 / 4)
assert abs(ev.value(plate).body().mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume - area * 0.008) < 1e-15
```

**Corners between a line and a circle.** A side of a fillet may be an
arc, written in the same step as the fillet: `arc_fillet(spec, r)` for
the incoming side, `fillet_arc(r, spec)` for the arriving one, and
`arc_fillet_arc(spec, r, spec2)` for both. `Center { c, winding, p }`
gives the circle's centre, the way round, and the point `p` where the
walk joins the circle, or on an arriving side the point it runs to. The
tangent follows from those.

```
use pncad::prelude::*;

let tol = Tol::try_witness()?;
// Enter on the R = 5 circle at its east point, travelling
// counterclockwise; round where that circle meets the line y = 3.
let blended: ConstructedLoop<f64> = Open
    // incoming side rides the CIRCLE; fillet radius in the same act
    .arc_fillet(
        Center { c: p2(0.0, 0.0), winding: ArcSweep::Ccw, p: p2(5.0, 0.0) },
        0.5,
        tol,
    )?
    .at(p2(0.0, 3.0), tol)?          // arrival: the line y = 3 ...
    .toward(-1.0, 0.0, tol)?         // ... heading west
    .line(3.0, tol)?
    .line_to(Start, tol)?
    .into();
// The entry, the trim point on the circle, the arc's far tangent
// point, and the straight side's end.
assert_eq!(blended.vertices().len(), 4);
# Ok::<(), Box<dyn std::error::Error>>(())
```

The circle meets `y = 3` at `(±4, 3)`. The arrival passes `(0, 3)`
heading west, so it came from `(4, 3)`. The corner is chosen by the
points and directions you wrote, and not by which is nearest. In Python:

```python
from pncad import ArcSweep, Center, Open, Start, m

blended = (
    Open.arc_fillet(Center((0 * m, 0 * m), ArcSweep.Ccw, (5 * m, 0 * m)), 0.5 * m)
    .at((0 * m, 3 * m))
    .toward(-1.0, 0.0)
    .line(3 * m)
    .line_to(Start)
)
assert blended.vertex_count == 4
```

Once a direction is bound, `End { p }` gives the arc that leaves along it
through `p`, as `arc_to(End { p })` draws it. **`p` is a point of the arc
and not the corner**: the arc runs on past `p` to the fillet, and a
fillet that would trim back past `p` refuses. Here the arc is a quarter
turn at `(3, 1)`, and it meets the line `y = 1.5` a little farther on,
which is the corner that is rounded:

```
use pncad::prelude::*;

let tol = Tol::try_witness()?;
let swept: ConstructedLoop<f64> = start(p2(0.0, 0.0))
    .line_to(p2(2.0, 0.0), tol)?
    .tangent()
    .arc_fillet(End { p: p2(3.0, 1.0) }, 0.1, tol)?
    .toward(-1.0, 0.0, tol)?
    .to(p2(0.0, 1.5), tol)?
    .line_to(Start, tol)?
    .into();
// The two ends of the first edge, the fillet's two ends, and (0, 1.5).
// (3, 1) is on the arc, and is no vertex.
assert_eq!(swept.vertices().len(), 5);
# Ok::<(), Box<dyn std::error::Error>>(())
```

```python
from pncad import End, start, Start, m

swept = (
    start((0 * m, 0 * m))
    .line_to((2 * m, 0 * m))
    .tangent()
    .arc_fillet(End((3 * m, 1 * m)), 0.1 * m)
    .toward(-1.0, 0.0)
    .to((0 * m, 1.5 * m))
    .line_to(Start)
)
assert swept.vertex_count == 5
```

**A profile is 2-D, and a body has no location.** A profile is drawn on
its own xy plane, and an extrude runs up its own +z, or leans off it by
how far its far end is slid along x and y. *Where* it stands
is a placement: `doc.place(body, doc.world, bundle)` stands it in the
world, and `doc.place(body, doc.space(target), bundle)` stands it in
another body's space, which is how it joins a boolean with that body.
The bundle `Placed.unmated(values)` is a chain of spins about the
space's axes and slides along them, in order.

`Frame.point_at(eye, target, roll)` aims a frame's +z from `eye` at
`target`, and takes its +y from the part of `roll` that is square to the
aim. An aim of no length, or a `roll` along it, raises `FrameError`. A
`Frame` is for comparing with a pose you read back, and `doc.place` does
not take one.

```python
from pncad import Coord, Doc, Formula, Frame, FrameError, MateValue, Node, Placed, evaluate, m, Settle

doc = Doc()
# An upright wall: a 2 x 3 sketch extruded 0.25 up its own z, stood in
# the world on the yz-plane: its x along world +y, its y along world
# +z, so its own z — the extrusion — is world +x. A quarter turn about
# the world's x, then one about its z.
slab = doc.insert(
    Node.extrude(
        doc.insert(
            Node.polygon(
                [
                    (Formula.length_in(0, m), Formula.length_in(0, m)),
                    (Formula.length_in(2, m), Formula.length_in(0, m)),
                    (Formula.length_in(2, m), Formula.length_in(3, m)),
                    (Formula.length_in(0, m), Formula.length_in(3, m)),
                ],
            )
        ),
        Formula.length_in(0.25, m),
    )
)
quarter = Formula.turn_over(4)
wall = doc.place(
    slab,
    doc.world,
    Placed.unmated([MateValue(Coord.spin("x"), quarter), MateValue(Coord.spin("z"), quarter)]),
)
ev = evaluate(doc)
assert abs(ev.value(wall).body().mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume - 1.5) < 1e-12
corners = [ev.vertex_position(wall, v) for v in ev.all_vertices(wall)]
for axis, top in enumerate((0.25, 2.0, 3.0)):
    assert abs(max(c[axis].meters for c in corners) - top) < 1e-12
    assert abs(min(c[axis].meters for c in corners)) < 1e-12

# A reference along the aim spans no frame, and is refused at the door.
try:
    Frame.point_at((0 * m, 0 * m, 0 * m), (1 * m, 0 * m, 0 * m), (1.0, 0.0, 0.0))
except FrameError:
    pass
else:
    raise AssertionError("a roll reference along the aim must be refused")
```

**An extrude can lean.** `Node.extrude(profile, depth, slide=(dx, dy))`
stands the far end `dx` along the profile's x and `dy` along its y. The
depth stays the distance between the two end planes, so the slide changes
neither them nor the volume. A lean by an angle is a formula. A leaning
extrude takes a profile of straight segments: one that holds an arc is
refused at `evaluate`.

```python
import math

from pncad import Doc, DocEdit, FreeVar, Node, Settle, VarName, deg, evaluate, m

doc = Doc()
doc.apply(DocEdit.declare_var(VarName("depth"), FreeVar.length(2 * m)))
doc.apply(DocEdit.declare_var(VarName("lean"), FreeVar.angle(20 * deg)))
foot = doc.insert(Node.polygon([(0 * m, 0 * m), (1 * m, 0 * m), (1 * m, 1 * m), (0 * m, 1 * m)]))
post = doc.insert(
    Node.extrude(
        foot,
        doc.parse_formula("depth"),
        slide=(doc.parse_formula("depth * tan(lean)"), 0 * m),
    )
)
ev = evaluate(doc)
top = max(ev.vertex_position(post, v)[0].meters for v in ev.all_vertices(post))
assert abs(top - (1 + 2 * math.tan(math.radians(20)))) < 1e-12
volume = ev.value(post).body().mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume
assert abs(volume - 2.0) < 1e-12
```

**Stacked sections make a loft.** `Node.loft(first, then, matching, v_degree)`
skins a solid through two or more profiles. Each later one comes with
its station, a chain of `StationMove.slide(axis, by)` and
`StationMove.spin(axis, by)` that says where it stands relative to the
first. `matching` says which points of the profiles join, and a loft
always states it. `LoftMatch.in_order()` joins the vertices one to one,
in the order they were drawn, and refuses profiles whose counts differ.
Here a trapezoid stands between two squares, so the walls are curved. The degree can be a named number
(`DocEdit.bind_v_degree_param`). At degree 1 these sections enclose 8.75
m³ and not 9.

```python
from pncad import Doc, EvaluationError, Formula, LoftMatch, Node, StationMove, evaluate, m, Settle

SQUARE = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
TRAPEZOID = [(-1.375, -1.0), (1.375, -1.0), (1.0, 1.0), (-1.0, 1.0)]

doc = Doc()


def section(pts):
    return doc.insert(Node.polygon([(Formula.length_in(x, m), Formula.length_in(y, m)) for x, y in pts]))


first = section(SQUARE)
then = [
    (section(TRAPEZOID), [StationMove.slide("z", 1 * m)]),
    (section(SQUARE), [StationMove.slide("z", 2 * m)]),
]
prism = doc.insert(Node.loft(first, then, LoftMatch.in_order(), Formula.count(2)))

# The degree-2 skin through sections at (0, 1/2, 1) is the quadratic
# Lagrange interpolant: corner paths S + 4v(1-v)*D, z = 2v exactly,
# each slice a trapezoid of area 4 + 2*d*4v(1-v) with d = 0.375, so
# V = 8 + 8d/3 = 9 m^3 exactly. Mass properties are an ENCLOSURE, so
# the check is that 9 lies inside the certified pad.
props = evaluate(doc).value(prism).body().mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met()
assert abs(props.volume - 9.0) <= props.volume_pad + 1e-9
assert props.volume_pad < 1e-6

# The kernel's rule, not the binding's: 1 <= v_degree <= n - 1. Three
# sections cannot carry degree 3, and nothing here pre-checks that. The
# degree is a value, so the edit door admits it and the evaluation
# refuses the loft, typed.
steep = doc.insert(Node.loft(first, then, LoftMatch.in_order(), Formula.count(3)))
try:
    evaluate(doc).value(steep)
except EvaluationError as refused:
    assert refused.kind == "count_out_of_range"
else:
    raise AssertionError("degree 3 through three sections evaluated")
```

**A rectangle lofts to a circle by a list of struts.** The two have
different numbers of vertices, so `LoftMatch.struts` says which points
join: each strut ends once on every section, at a vertex or part way
along a side by arc length, and one wall runs from each strut to the
next. Every vertex needs a strut, and a circle has two, where its two
arcs meet. An end is written on the piece of the profile that it lies
on, so it moves with the profile.

```python
from pncad import Doc, Formula, LoftMatch, LoftStrutEnd, Node, Piece, Role, StationMove
from pncad import circle, evaluate, m, rectangle

doc = Doc()
base = doc.insert(Node.profile(rectangle((0 * m, 0 * m), 20 * m, 10 * m)))
neck = doc.insert(Node.profile(circle((0 * m, 0 * m), 5 * m)))


def end(profile, k, fraction=None):
    side = Piece(doc.step_ids(profile)[0][0], Role.piece(k))
    return LoftStrutEnd.vertex(side) if fraction is None else LoftStrutEnd.along(side, fraction)


struts = [
    # Each corner to the middle of its quarter turn.
    [end(base, 0), end(neck, 1, 0.25)],
    [end(base, 1), end(neck, 1, 0.75)],
    [end(base, 2), end(neck, 0, 0.25)],
    [end(base, 3), end(neck, 0, 0.75)],
    # The circle's two vertices to the middles of the sides they face.
    [end(base, 1, 0.5), end(neck, 0)],
    [end(base, 3, 0.5), end(neck, 1)],
]
spout = doc.insert(
    Node.loft(
        base,
        [(neck, [StationMove.slide("z", 10 * m)])],
        LoftMatch.struts([(ends, None) for ends in struts]),
        Formula.count(1),
    )
)
assert evaluate(doc).succeeded(spout)
```

**`LoftMatch.wrap()` joins the points that face the same way**, as a
sheet pulled taut over both profiles would touch them. A side meets a
parallel side or a point, and a corner fans over the part of the other
profile that faces as it does. Between two profiles the body is their
convex hull. It does not matter where each profile starts, so nothing
has to be listed. Every profile has to be convex and parallel to the
first. A wall that comes to a corner needs degree 1, as here. At degree 1
two holes that would meet on the way are refused, and at a higher degree
nothing checks that holes keep clear.

```python
import math

from pncad import Doc, Formula, LoftMatch, Node, Settle, StationMove, circle, evaluate, m, rectangle

doc = Doc()
base = doc.insert(Node.profile(rectangle((0 * m, 0 * m), 20 * m, 10 * m)))
neck = doc.insert(Node.profile(circle((3 * m, 0 * m), 4 * m)))
up = [StationMove.slide("z", 6 * m)]
hood = doc.insert(Node.loft(base, [(neck, up)], LoftMatch.wrap(), Formula.count(1)))
props = evaluate(doc).value(hood).body().mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met()
# The hull of an outline of area A and perimeter P and a circle of radius r.
hull = 6 * (200 / 3 + 60 * 4 / 6 + math.pi * 4**2 / 3)
assert abs(props.volume - hull) <= props.volume_pad + 1e-9 * hull
```

**A profile carried along a path is a sweep.** A path is a chain that
ends open: `.end()` gives the chain, and `Node.path` makes it a node.
`Node.sweep(section, motion)` moves a section by one motion, and
`SweepMotion.path(path, heading)` carries a profile along the path
rigidly. The path starts at the profile's origin, along the profile's
+z. `heading` is an angle in the profile's plane, from its x axis. It
says which way the path's left points, the side that a counterclockwise
turn bends toward. A line extrudes the section, an arc revolves it, and
a corner turns it about the corner.

The section's centre rides this path, so the volume is its area times
the path's length:

```python
import math

from pncad import Doc, End, EvaluationError, Node, start, Settle, SweepMotion, deg, evaluate, m

doc = Doc()
h, r = 0.25, 2.0
square = doc.insert(Node.polygon([(x * m, y * m) for x, y in ((-h, -h), (h, -h), (h, h), (-h, h))]))
s = (
    start((0 * m, 0 * m))
    .angle(0 * deg)
    .arc_to(End((r * m, r * m)))          # a quarter turn left
    .tangent()
    .arc_to(End((2 * r * m, 2 * r * m)))  # and a quarter turn right
    .end()
)
duct = doc.insert(Node.sweep(square, SweepMotion.path(doc.insert(Node.path(s)), 0 * deg)))
props = evaluate(doc).value(duct).body().mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met()
assert abs(props.volume - (2 * h) ** 2 * math.pi * r) <= props.volume_pad + 1e-9

# A section centred on a sharp corner reaches across the axis the corner
# turns it about, and the refusal names the corner and the fix.
corner = start((0 * m, 0 * m)).angle(0 * deg).line(2 * m).turn(90 * deg).line(2 * m).end()
bent = doc.insert(Node.sweep(square, SweepMotion.path(doc.insert(Node.path(corner)), 0 * deg)))
try:
    evaluate(doc).value(bent)
except EvaluationError as refused:
    assert (refused.kind, refused.inner_kind) == ("path_sweep", "corner")
    assert (refused.place.variant, refused.place.index) == ("corner_after", 0)
else:
    raise AssertionError("a section across a corner swept")
```

**A section carried along a screw is a spring or a threaded rod.**
`SweepMotion.screw(stance, climb, turns)` turns the section about an axis
as it rises along it, `climb` for each turn. A positive climb is a
right-handed screw, and a negative one is left-handed. In place of `turns`,
`length=` says how long the body is along the axis, and stays so when the
climb changes. The stance is the
axis and how the section stands to it:

- `ScrewStance.beside(axis)` is a closed profile beside the axis, a
  spring's wire. The same side of the wire faces the axis all the way up.
- `ScrewStance.around(axis)` is an open outline, a `Node.path`, that
  climbs once. The screw closes it into a rod.
- `ScrewStance.across(at)` is a closed profile square to the axis, a
  twisted bar.

The axis is a line in the section's own coordinates, written as a
revolve's is. It is also the sweep's second output, `doc.output(rod, 1)`,
which a mate reads to set a nut on a rod, so a read of the body names it:
`doc.output(rod, 0)`. A face, an edge or a vertex of the body is named the
same way: a revolve or a screw takes `(doc.output(rod, 0), name)` wherever
a node with one output takes `(node, name)`.

```python
import math

from pncad import Doc, DocEdit, EntityKind, EvaluationError, GeomPred, MeasurePrimitive
from pncad import NamePat, Node, Pose2Def, ScrewStance, Selector, Settle, SurfaceKind
from pncad import SweepMotion, evaluate, mm, start

doc = Doc()
axis = Pose2Def.moved("y")


def volume(node):
    body = evaluate(doc).value(node).body()
    return body.mass_properties(Settle.resolution(1e-3 * mm).within(4096.0)).met().volume * 1e9


# A spring of square wire, 1 mm on a side and 5 mm from the axis, that
# climbs 2 mm a turn. Its volume is the wire's area times the way that
# the wire's middle goes round.
square = [(4.5, -0.5), (5.5, -0.5), (5.5, 0.5), (4.5, 0.5)]
wire = doc.insert(Node.polygon([(x * mm, y * mm) for x, y in square]))
spring = doc.insert(Node.sweep(wire, SweepMotion.screw(ScrewStance.beside(axis), 2 * mm, 3)))
assert abs(volume(spring) - 3 * math.tau * 5) < 1e-3

# An M6 x 1 threaded rod: one climb of its outline, from crest to root
# and back to a crest 1 mm up.
climb = (
    start((3 * mm, 0 * mm))
    .line_to((3 * mm, 0.125 * mm))
    .line_to((2.459 * mm, 0.4375 * mm))
    .line_to((2.459 * mm, 0.6875 * mm))
    .line_to((3 * mm, 1 * mm))
    .end()
)
thread = doc.insert(Node.path(climb))
rod = doc.insert(Node.sweep(thread, SweepMotion.screw(ScrewStance.around(axis), 1 * mm, length=5 * mm)))
assert math.pi * 2.459**2 * 5 < volume(rod) < math.pi * 3**2 * 5

# Its two ends, named in its body, are as far apart as it is long.
body = doc.output(rod, 0)
faces = Selector.of(NamePat.of_kind(EntityKind.Face))
ends = evaluate(doc).select_where(body, faces, [GeomPred.surface_kind(SurfaceKind.Plane)])
long = doc.insert(Node.measure(MeasurePrimitive.distance(*((body, end) for end in ends))))
assert abs(evaluate(doc).value(long).measure().value - 5e-3) < 1e-9

# Climbing no more than the wire is tall, one turn runs into the next.
doc.apply(DocEdit.set_param(spring, "climb", 1 * mm))
try:
    evaluate(doc).value(spring)
except EvaluationError as refused:
    assert (refused.kind, refused.inner_kind) == ("screw_sweep", "turns_meet")
else:
    raise AssertionError("a spring whose turns touch was built")
```

**In Rust**, `validated` makes loops into a profile and `extrude` makes
a profile into a body:

```
use pncad::prelude::*;

# let tol = Tol::try_witness()?;
# type E = Box<dyn std::error::Error>;
fn slab(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Result<AtRestBody<f64>, E> {
    let tol = Tol::try_witness()?;
    let rect: ClosedLoop<f64> = start(p2(x.0, y.0))
        .line_to(p2(x.1, y.0), tol)?
        .line_to(p2(x.1, y.1), tol)?
        .line_to(p2(x.0, y.1), tol)?
        .line_to(Start, tol)?;
    let plane = SketchPlane::from_frame(RigidMotion::axes_xy(p3(0.0, 0.0, z.0)));
    let profile = validated(plane, vec![rect.into()], tol)?;
    // The boolean takes finished bodies, and the extrude finishes its
    // result at its own end (the at-rest gate, tier 3).
    Ok(extrude(&profile, Extrusion::straight(real(z.1 - z.0), ExtrudeSide::Along), tol)?.body)
}

let mm = |v: f64| (v * MM).meters();
let base = slab((mm(0.0), mm(80.0)), (mm(0.0), mm(40.0)), (mm(0.0), mm(8.0)))?;
let web = slab((mm(36.0), mm(44.0)), (mm(5.0), mm(35.0)), (mm(8.0), mm(34.0)))?;
let pocket = slab((mm(8.0), mm(28.0)), (mm(10.0), mm(30.0)), (mm(0.0), mm(5.0)))?;

let bracket = union(&base, &web, tol)?;
let bracket = bracket.body().expect("a non-empty union");
let lightened = subtract(&bracket.body, &pocket, tol)?;
let lightened = lightened.body().expect("a non-empty difference");
assert_eq!(lightened.kind, BooleanResultKind::Seamed);
# Ok::<(), E>(())
```

`union` and `subtract` take finished bodies (`AtRestBody`). Every
operation finishes its own result, checking its geometry once, so one's
result goes straight into the next. (That is at `f64`. At `Interval` and
`Sym`, the scalars of a certified analysis, an extrude or a revolve is
checked only through tier 2, and `topo::take` finishes it.)

They return a `BooleanResult`, either `Empty` or a body. **An empty
result is a value and not an error**, so say which you expect. `kind`
records how it came about: `Seamed` means that the boundaries crossed
and were joined along the seam.

### 2.3 Validate

Four gates, each stronger than the last. Each returns every failure it
finds, not only the first.

```
use pncad::prelude::*;
# let tol = Tol::try_witness()?;
# type E = Box<dyn std::error::Error>;
# fn slab(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Result<AtRestBody<f64>, E> {
#     let tol = Tol::try_witness()?;
#     let rect: ClosedLoop<f64> = start(p2(x.0, y.0))
#         .line_to(p2(x.1, y.0), tol)?
#         .line_to(p2(x.1, y.1), tol)?
#         .line_to(p2(x.0, y.1), tol)?
#         .line_to(Start, tol)?;
#     let plane = SketchPlane::from_frame(RigidMotion::axes_xy(p3(0.0, 0.0, z.0)));
#     Ok(extrude(&validated(plane, vec![rect.into()], tol)?, Extrusion::straight(real(z.1 - z.0), ExtrudeSide::Along), tol)?.body)
# }
# let mm = |v: f64| (v * MM).meters();
# let base = slab((mm(0.0), mm(80.0)), (mm(0.0), mm(40.0)), (mm(0.0), mm(8.0)))?;
# let web = slab((mm(36.0), mm(44.0)), (mm(5.0), mm(35.0)), (mm(8.0), mm(34.0)))?;
# let pocket = slab((mm(8.0), mm(28.0)), (mm(10.0), mm(30.0)), (mm(0.0), mm(5.0)))?;
# let u = union(&base, &web, tol)?; let u = u.body().expect("union");
# let r = subtract(&u.body, &pocket, tol)?; let result = r.body().expect("difference");
let body = &result.body;

validate(body).expect("tier 1: structural integrity");
validate_closed(body).expect("tier 2: closed, each shell connected");
validate_pseudomanifold(body, result.contacts(), tol)
    .expect("tier 3′: geometry, with this operation's declared contacts");
# Ok::<(), E>(())
```

| Tier | Function | What it checks |
|---|---|---|
| 1 | `validate` | structure: every half-edge has its mate, every loop closes |
| 2 | `validate_closed` | tier 1, and a closed solid: no empty loops, no dangling edges, shells connected |
| 3 | `validate_geometric` | tier 2, and geometry: no face's boundary crosses itself, and the orientation agrees with the volume. It does not look for separate faces that touch or cross |
| 3′ | `validate_pseudomanifold` | tier 3, and a search for places where the body touches or crosses itself. Each has to be a contact that the boolean recorded |

**A body from a boolean takes 3′, with that operation's `contacts`.
Anything else takes 3**, the sides of a split included.

In Python they are methods of `Body`. It carries its own contact
records, so `body.validate_pseudomanifold()` takes no argument. An
assembled body arrives with its mates' records and passes. `product`
gathers the same solids without those records, so validating its body at
3′ reports each place where two parts touch as an unrecorded contact.

```
use pncad::prelude::*;
# let tol = Tol::try_witness()?;
# type E = Box<dyn std::error::Error>;
# fn slab(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Result<AtRestBody<f64>, E> {
#     let tol = Tol::try_witness()?;
#     let rect: ClosedLoop<f64> = start(p2(x.0, y.0))
#         .line_to(p2(x.1, y.0), tol)?
#         .line_to(p2(x.1, y.1), tol)?
#         .line_to(p2(x.0, y.1), tol)?
#         .line_to(Start, tol)?;
#     let plane = SketchPlane::from_frame(RigidMotion::axes_xy(p3(0.0, 0.0, z.0)));
#     Ok(extrude(&validated(plane, vec![rect.into()], tol)?, Extrusion::straight(real(z.1 - z.0), ExtrudeSide::Along), tol)?.body)
# }
# let mm = |v: f64| (v * MM).meters();
# let base = slab((mm(0.0), mm(80.0)), (mm(0.0), mm(40.0)), (mm(0.0), mm(8.0)))?;
// A body with no declared contacts: the two gates agree.
validate_geometric(&base, tol).expect("tier 3 on a plain extrusion");
validate_pseudomanifold(&base, &ContactRecords::default(), tol)
    .expect("3′ on an empty-contact body is tier 3 plus a census");
# Ok::<(), E>(())
```

### 2.4 Measure

`mass_properties` integrates over the exact surfaces, not over a mesh.
It reads a finished body, which is what every operation returns:

```
use pncad::prelude::*;
# let tol = Tol::try_witness()?;
# type E = Box<dyn std::error::Error>;
# fn slab(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Result<AtRestBody<f64>, E> {
#     let tol = Tol::try_witness()?;
#     let rect: ClosedLoop<f64> = start(p2(x.0, y.0))
#         .line_to(p2(x.1, y.0), tol)?
#         .line_to(p2(x.1, y.1), tol)?
#         .line_to(p2(x.0, y.1), tol)?
#         .line_to(Start, tol)?;
#     let plane = SketchPlane::from_frame(RigidMotion::axes_xy(p3(0.0, 0.0, z.0)));
#     Ok(extrude(&validated(plane, vec![rect.into()], tol)?, Extrusion::straight(real(z.1 - z.0), ExtrudeSide::Along), tol)?.body)
# }
# let mm = |v: f64| (v * MM).meters();
# let base = slab((mm(0.0), mm(80.0)), (mm(0.0), mm(40.0)), (mm(0.0), mm(8.0)))?;
# let web = slab((mm(36.0), mm(44.0)), (mm(5.0), mm(35.0)), (mm(8.0), mm(34.0)))?;
# let pocket = slab((mm(8.0), mm(28.0)), (mm(10.0), mm(30.0)), (mm(0.0), mm(5.0)))?;
# let u = union(&base, &web, tol)?; let u = u.body().expect("union");
# let r = subtract(&u.body, &pocket, tol)?; let result = r.body().expect("difference");
let props = mass_properties(&result.body, tol, Settle::Resolution(Length::from_meters(1e-6)).within(Budget::readings(4096.0)))?.met()?;

assert!((props.volume - 2.984e-5).abs() < 1e-15);       // m³
assert!((props.surface_area - 1.0696e-2).abs() < 1e-12); // m²

// Every face here has a closed form, so the pads are exactly zero:
// no face needed a quadrature.
assert_eq!(props.volume_pad, 0.0);
assert_eq!(props.area_pad, 0.0);
# Ok::<(), E>(())
```

**The pad is what the quadrature does not know.** A curved cut needs a
numerical integral. There `volume` is the middle of a certified
enclosure, and `volume_pad` its half-width. Planes and other closed
forms add no pad. So a pad of 0 means that every face had a closed form,
and the true value is within `volume ± volume_pad` up to floating-point
rounding. That rounding is a few ulps, and more for a face whose surface
is stated through a point far away.

**Every measurement says what it asks and what it may spend**:
`settle.within(budget)`. There is no default.

| You want | Pass | Read |
|---|---|---|
| a number | `Settle::Resolution(len)`, how far the boundary may be displaced on average. One finer than ε refuses | `met()`, the enclosure, or a typed `Unmet` |
| whatever can be had | the same | `enclosure`, and `stop`, which says why it stopped |
| a decision | `Settle::Sign`, `AtMost`, `AtLeast` or `Contains` | the verdict. One that cannot be decided refuses `Undetermined` or `Undecided`, with the bracket it reached |

In Python, `Unmet`, `Undetermined` and `Undecided` are
`ValidationError`s whose `measure_refusal` is `"unmet"`,
`"undetermined"` or `"undecided"`.

**A claim on a volume says how much volume matters.** `AtMost` and
`AtLeast` take a tolerance beside their bound, a volume that you state
claim by claim: there is no default, and zero is allowed. ε says how far
the boundary's points may be out. So the claim holds where no body
within ε of this one has its volume past the bound by more than the
tolerance, and fails where every one does. A plate of 100 × 100 × 10 mm
is known to about 0.024 mm³ at ε = 1 nm. Held to at most 100 cm³ within
0.1 cm³ it holds. Held to it exactly it refuses `Undetermined`, which
names that 0.024 mm³ as the least tolerance it would hold with. No
larger budget changes that verdict. The number named may be a little over
the least, by two allowances that add: an eighth of `change`, the
refusal's bound on what a move of the boundary's points changes (or the
bracket's width, where the budget ran out first), and what that bound is
itself over, up to some 15% on a spline face (far more on one whose
neighbouring weights are ten times apart) and next to nothing on the
others. `Contains` states its room as its two ends.

**The budget is in readings**: `Budget::readings(k)` spends `k` times
the work of reading the surface once, that reading included. The
measurement refines where its enclosure is widest, until the question is
settled, no narrower enclosure could settle it, the budget is spent
(`Stop::Wall`), or refining no longer helps (`Stop::Floor`). After `Wall`, raise `k` and ask again.
After `Floor`, ask for a coarser resolution. A surface whose cells are
all alike is refined in whole rounds, so a small `k`, around 4, may
refine nothing. The examples pass 4096, which reaches a micrometre on
these parts.

**Gate and measure in one go, and pay for one integral.** Tier 3 already
integrates the volume, to check orientation.
`validate_geometric_certificate` hands that work back, and
`SignCertificate::measure` continues it. The rounds already run are not
charged again, so even `k = 1` buys refinement there. Python's
`body.mass_properties(…)` always does this, and raises the gate's
`ValidationError` for a body that fails it.

**A document measures its own faces and edges.** `Node.measure` takes a
`MeasurePrimitive`: the `distance`, `angle` or `gap` between two of them,
the `diameter` of a round face or a circular edge, or the `solids` in a
body. `Node.assertion` holds the number to a bound.

### 2.5 Tessellate

The chordal budget is a distance in metres, the furthest that the mesh
may stray from the surface. It is not ε: how finely to draw is a choice
of display, and ε is part of the model.

```
use pncad::prelude::*;
# let tol = Tol::try_witness()?;
# type E = Box<dyn std::error::Error>;
# fn slab(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Result<AtRestBody<f64>, E> {
#     let tol = Tol::try_witness()?;
#     let rect: ClosedLoop<f64> = start(p2(x.0, y.0))
#         .line_to(p2(x.1, y.0), tol)?
#         .line_to(p2(x.1, y.1), tol)?
#         .line_to(p2(x.0, y.1), tol)?
#         .line_to(Start, tol)?;
#     let plane = SketchPlane::from_frame(RigidMotion::axes_xy(p3(0.0, 0.0, z.0)));
#     Ok(extrude(&validated(plane, vec![rect.into()], tol)?, Extrusion::straight(real(z.1 - z.0), ExtrudeSide::Along), tol)?.body)
# }
# let mm = |v: f64| (v * MM).meters();
# let base = slab((mm(0.0), mm(80.0)), (mm(0.0), mm(40.0)), (mm(0.0), mm(8.0)))?;
# let web = slab((mm(36.0), mm(44.0)), (mm(5.0), mm(35.0)), (mm(8.0), mm(34.0)))?;
# let pocket = slab((mm(8.0), mm(28.0)), (mm(10.0), mm(30.0)), (mm(0.0), mm(5.0)))?;
# let u = union(&base, &web, tol)?; let u = u.body().expect("union");
# let r = subtract(&u.body, &pocket, tol)?; let result = r.body().expect("difference");
let mesh = tessellate(&result.body, 0.0005, tol)   // 0.5 mm chord budget
    .expect("the bracket tessellates");

assert!(!mesh.positions.is_empty());
assert!(!mesh.patches.is_empty());   // one patch per face, addressable
# Ok::<(), E>(())
```

The mesh has a patch for each face and a polyline for each edge.
Neighbouring faces share the positions along their boundary, so the mesh
of a closed body is watertight by construction.

### 2.6 Cross-check

Two independent computations of one quantity, compared:

```
use pncad::prelude::*;
use pncad::mesh::validate::{check_mesh, signed_volume, triangle_count};
# let tol = Tol::try_witness()?;
# type E = Box<dyn std::error::Error>;
# fn slab(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Result<AtRestBody<f64>, E> {
#     let tol = Tol::try_witness()?;
#     let rect: ClosedLoop<f64> = start(p2(x.0, y.0))
#         .line_to(p2(x.1, y.0), tol)?
#         .line_to(p2(x.1, y.1), tol)?
#         .line_to(p2(x.0, y.1), tol)?
#         .line_to(Start, tol)?;
#     let plane = SketchPlane::from_frame(RigidMotion::axes_xy(p3(0.0, 0.0, z.0)));
#     Ok(extrude(&validated(plane, vec![rect.into()], tol)?, Extrusion::straight(real(z.1 - z.0), ExtrudeSide::Along), tol)?.body)
# }
# let mm = |v: f64| (v * MM).meters();
# let base = slab((mm(0.0), mm(80.0)), (mm(0.0), mm(40.0)), (mm(0.0), mm(8.0)))?;
# let web = slab((mm(36.0), mm(44.0)), (mm(5.0), mm(35.0)), (mm(8.0), mm(34.0)))?;
# let pocket = slab((mm(8.0), mm(28.0)), (mm(10.0), mm(30.0)), (mm(0.0), mm(5.0)))?;
# let u = union(&base, &web, tol)?; let u = u.body().expect("union");
# let r = subtract(&u.body, &pocket, tol)?; let result = r.body().expect("difference");
# let props = mass_properties(&result.body, tol, Settle::Resolution(Length::from_meters(1e-6)).within(Budget::readings(4096.0)))?.met()?;
# let mesh = tessellate(&result.body, 0.0005, tol).expect("tessellate");
// 1. The mesh is the mesh of a SOLID: it carries triangles, every
//    face's patch carries some, and the triangle set is closed and
//    consistently wound — no boundary edges, no non-manifold
//    junctions. A refusal here is fail-loud, not a hint. Emptiness is
//    part of the contract rather than a consequence of it: every
//    closure condition is universal over edges, so a mesh of nothing
//    would satisfy all of them by having none.
check_mesh(&mesh).expect("a watertight mesh");

// 2. Its signed volume is positive. That is no proof the mesh bounds
//    a region (two sheets can cross while the sum stays positive); the
//    STL writers ask that below, through `read_bounds`.
let v_mesh = signed_volume(&mesh);
assert!(v_mesh > 0.0);

// 3. It agrees with the exact B-rep measure. This body is all
//    planar, so the triangulation is exact and the agreement is at
//    rounding level; a curved body's error shrinks with the budget.
let rel = (v_mesh - props.volume).abs() / props.volume;
assert!(rel < 1e-12, "mesh vs exact: {rel:e}");
assert!(triangle_count(&mesh) > 0);
# Ok::<(), E>(())
```

### 2.7 Export

STEP (AP214) for exchange, and STL for the mesh:

```
use pncad::prelude::*;
use pncad::step_import::StepImport;
# let tol = Tol::try_witness()?;
# type E = Box<dyn std::error::Error>;
# fn slab(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Result<AtRestBody<f64>, E> {
#     let tol = Tol::try_witness()?;
#     let rect: ClosedLoop<f64> = start(p2(x.0, y.0))
#         .line_to(p2(x.1, y.0), tol)?
#         .line_to(p2(x.1, y.1), tol)?
#         .line_to(p2(x.0, y.1), tol)?
#         .line_to(Start, tol)?;
#     let plane = SketchPlane::from_frame(RigidMotion::axes_xy(p3(0.0, 0.0, z.0)));
#     Ok(extrude(&validated(plane, vec![rect.into()], tol)?, Extrusion::straight(real(z.1 - z.0), ExtrudeSide::Along), tol)?.body)
# }
# let mm = |v: f64| (v * MM).meters();
# let base = slab((mm(0.0), mm(80.0)), (mm(0.0), mm(40.0)), (mm(0.0), mm(8.0)))?;
# let web = slab((mm(36.0), mm(44.0)), (mm(5.0), mm(35.0)), (mm(8.0), mm(34.0)))?;
# let pocket = slab((mm(8.0), mm(28.0)), (mm(10.0), mm(30.0)), (mm(0.0), mm(5.0)))?;
# let u = union(&base, &web, tol)?; let u = u.body().expect("union");
# let r = subtract(&u.body, &pocket, tol)?; let result = r.body().expect("difference");
# let props = mass_properties(&result.body, tol, Settle::Resolution(Length::from_meters(1e-6)).within(Budget::readings(4096.0)))?.met()?;
# let mesh = tessellate(&result.body, 0.0005, tol).expect("tessellate");
let step = step_string(&result.body, &StepOptions {
    product_name: "bracket".to_string(),
    ..Default::default()
}, tol)?;
assert!(step.starts_with("ISO-10303-21;"));

// The STL writers take a mesh only where each solid's mesh bounds a
// region on the coordinates the file holds. `read_bounds` reads that,
// and refuses naming δ and what failed: a body thinner than δ can mesh
// with its faces crossing, and a finer δ may separate them.
let bounds = read_bounds(&mesh)?;
// STL's two formats carry different things, so they take different
// options. The binary format's 80 bytes are free text — conventionally
// the producer; the ASCII format's `solid <name>` names the part. Each
// is a validated newtype, so a name that cannot be written is refused
// here rather than when you export.
let mut stl = Vec::new();
write_binary(&bounds, &BinaryOptions {
    header: BinaryHeader::new("bracket, exported by the tour")?,
}, &mut stl)?;
let mut stl_text = Vec::new();
write_ascii(&bounds, &AsciiOptions {
    solid_name: SolidName::new("bracket")?,
}, &mut stl_text)?;
assert!(String::from_utf8(stl_text)?.starts_with("solid bracket\n"));
let declared = u32::from_le_bytes(stl[80..84].try_into().unwrap()) as usize;
assert_eq!(declared, pncad::mesh::validate::triangle_count(&mesh));

// The strongest export check available: read your own file back with
// the kernel's importer and re-measure it.
let StepImport::Solid { body: reimported, .. } =
    import_step(&step, &ImportOptions::default(), tol)?
else {
    panic!("the bracket re-imports as a solid, not a wireframe");
};
// The import hands back the body together with its gate's certificate,
// so the re-measure reads the rounds the gate already ran.
let back = reimported.measure(Settle::Resolution(Length::from_meters(1e-6)).within(Budget::readings(4096.0)))?.met()?;
assert!((back.volume - props.volume).abs() < 1e-15);
# Ok::<(), E>(())
```

**Re-import what you export.** That the bytes were written proves
nothing. That they read back to the same volume does.

`step_string` takes a finished body. It can still refuse
`UnsupportedSurface` or `UnsupportedCurve`, where the file format has no
way to say what was modelled. A solid with cavities is written and read
back as one solid.

### 2.8 The same journey in Python

**Python speaks the document layer.** You insert nodes that say what to
build, evaluate the document, and read values out. The GUI uses the same
layer, so a script is a recipe that can be saved, replayed and undone
(`docs/LIBRARY-DESIGN.md` §L3). The same bracket:

```python
from pncad import Coord, Doc, Formula, MateValue, Node, Placed, evaluate, import_step, mm, Settle, m


def slab(doc, x, y, z, on=None):
    profile = doc.insert(
        Node.polygon(
            [
                (Formula.literal(x[0]), Formula.literal(y[0])),
                (Formula.literal(x[1]), Formula.literal(y[0])),
                (Formula.literal(x[1]), Formula.literal(y[1])),
                (Formula.literal(x[0]), Formula.literal(y[1])),
            ],
        )
    )
    body = doc.insert(Node.extrude(profile, Formula.literal(z[1] - z[0])))
    # A body has no location: one that joins `on` stands in its space,
    # `z[0]` up that space's z.
    if on is None:
        return body
    return doc.place(body, doc.space(on), Placed.unmated([MateValue(Coord.slide("z"), z[0])]))


doc = Doc()
base = slab(doc, (0 * mm, 80 * mm), (0 * mm, 40 * mm), (0 * mm, 8 * mm))
web = slab(doc, (36 * mm, 44 * mm), (5 * mm, 35 * mm), (8 * mm, 34 * mm), base)
bracket = doc.insert(Node.union([base, web]))
pocket = slab(doc, (8 * mm, 28 * mm), (10 * mm, 30 * mm), (0 * mm, 5 * mm), base)
lightened = doc.insert(Node.subtract(bracket, pocket))

# Evaluation is TOTAL: it never raises. Ask which nodes succeeded.
ev = evaluate(doc)
assert ev.succeeded(lightened), "the bracket did not evaluate"

# Validate, then measure — the same ladder, the same pads.
body = ev.value(lightened).body()
body.validate()
props = body.mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met()
assert abs(props.volume - 2.984e-5) < 1e-15
assert props.volume_pad == 0.0

# Export through the document layer, and re-import to prove it. The
# report measures through the IMPORT GATE's own certificate of the body
# it just adopted — continuing its rounds rather than starting again.
step = ev.step_string(lightened, product_name="bracket")
assert step.startswith("ISO-10303-21;")
report = import_step(step)
again = report.measure(Settle.resolution(1e-6 * m).within(4096.0)).met()
assert abs(again.volume - props.volume) < 1e-15
assert report.instances[0].index == 0  # one assembly row per solid
```

Two things differ from the Rust walk:

- **`evaluate` never raises.** Each node has a value or has failed, and
  `succeeded(node)` says which. Reading a failed node raises
  `EvaluationError`. Its `through` names the node that really broke, if
  that was one upstream. Its `capped` is set when the node ran out of
  allowed work while its search was still narrowing: run again with a
  larger `work_factor=`, which multiplies every such limit and never
  changes an answer. The document does not record the factor;
  `needed_work_factor()` is the least one that gives every answer the
  run holds. Below it a node refuses, and `capped` may then be unset, so
  that the refusal names no factor.
- **You write the mesh cross-check yourself**, over the mesh's own
  triangles. The kernel's helpers are not bound, and a sum of your own
  is the better evidence.

```python
from pncad import Doc, Formula, Node, evaluate, m, mm, Settle

doc = Doc()
profile = doc.insert(
    Node.polygon([
        (Formula.length_in(0, m), Formula.length_in(0, m)),
        (Formula.length_in(2, m), Formula.length_in(0, m)),
        (Formula.length_in(2, m), Formula.length_in(3, m)),
        (Formula.length_in(0, m), Formula.length_in(3, m)),
    ])
)
block = doc.insert(Node.extrude(profile, Formula.length_in(1, m)))
body = evaluate(doc).value(block).body()
body.validate()

# 4. Tessellate. The budget is a DISTANCE (delta), not the kernel's
#    epsilon: how coarsely a view of the model may approximate it,
#    not what the model is.
mesh = body.tessellate(0.5 * mm)
assert mesh.patch_count == 6            # one patch per face, addressable
assert mesh.triangle_count == 12

# 5. Cross-check, two independent ways.
#
#    Closure first, on INDICES: adjacent faces share position indices
#    along their common boundary, so every directed triangle edge has
#    exactly one opposite twin. No coordinates and no tolerance.
half_edges = {}
for i, j, k in mesh.triangles:
    for a, b in ((i, j), (j, k), (k, i)):
        half_edges[(a, b)] = half_edges.get((a, b), 0) + 1
assert all(
    n == 1 and half_edges.get(e[::-1]) == 1 for e, n in half_edges.items()
), "watertight and consistently wound"

#    Then volume, by the divergence theorem over the same triangles,
#    with each tetrahedron measured from `o`, the positions' own
#    bounding-box centre. For a closed mesh the anchor cancels out over
#    the reals, so this is the same volume from any anchor; in floating
#    point it is the choice that keeps the products at the body's own
#    scale instead of at its distance from the world origin.
#    The winding is OUTWARD, so this is positive for a closed body.
points = [tuple(q.meters for q in p) for p in mesh.positions]
lo = [min(q[d] for q in points) for d in range(3)]
hi = [max(q[d] for q in points) for d in range(3)]
o = [lo[d] + (hi[d] - lo[d]) * 0.5 for d in range(3)]
measured = 0.0
for i, j, k in mesh.triangles:
    (ax, ay, az), (bx, by, bz), (cx, cy, cz) = (
        tuple(q[d] - o[d] for d in range(3))
        for q in (points[i], points[j], points[k])
    )
    measured += (
        ax * (by * cz - bz * cy)
        - ay * (bx * cz - bz * cx)
        + az * (bx * cy - by * cx)
    )
measured /= 6.0

exact = body.mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume
assert abs(measured - exact) / exact < 1e-12, "mesh vs exact"

# 6. Export the mesh. Both writers ANSWER the bytes rather than take
#    a sink, and their options are keyword arguments.
text = mesh.to_stl_ascii(solid_name="block")
assert text.startswith("solid block\n")
data = mesh.to_stl_binary(header="pncad")
assert int.from_bytes(data[80:84], "little") == mesh.triangle_count
```

This body is planar, so the two agree to rounding. On a curved one they
differ by an amount that shrinks with the budget
(`docs/guide/meshing.md`).

A document saves and loads bit for bit:

```python
from pncad import Doc, Formula, Node, evaluate, load, mm

doc = Doc()
profile = doc.insert(Node.polygon([
    (Formula.length_in(0, mm), Formula.length_in(0, mm)),
    (Formula.length_in(1, mm), Formula.length_in(0, mm)),
    (Formula.length_in(1, mm), Formula.length_in(1, mm)),
]))
doc.insert(Node.extrude(profile, Formula.length_in(1, mm)))

text = doc.save()
loaded = load(text)
assert doc.bit_eq(loaded), "the load is bit-identical, not merely close"
```

The same document always evaluates to the same bits (DESIGN
`[determinism]`).

### A profile with holes, or in several parts

A profile is a list of loops, in any order. A loop inside another is a
hole in it, and a loop inside a hole is an island of its own. Whether
any two loops cross or touch is checked when the profile is evaluated.

```python
import math

from pncad import Doc, EvaluationError, Formula, Node, start, Start, circle, evaluate, m, Settle

# The tour's `plate` stop: a 6 x 3 slab, 0.6 deep, with two holes.
outer = (
    start((-3 * m, -1.5 * m))
    .line_to((3 * m, -1.5 * m))
    .line_to((3 * m, 1.5 * m))
    .line_to((-3 * m, 1.5 * m))
    .line_to(Start)
)
holes = [circle((-1.5 * m, 0 * m), 0.7 * m), circle((1.5 * m, 0 * m), 0.7 * m)]

doc = Doc()
sketch = doc.insert(Node.profile([outer, *holes]))
plate = doc.insert(Node.extrude(sketch, Formula.length_in(0.6, m)))

body = evaluate(doc).value(plate).body()
body.validate()
area = 6.0 * 3.0 - 2.0 * math.pi * 0.7 * 0.7
assert abs(body.mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume - 0.6 * area) < 1e-12

# Loops that stand apart are regions of one profile, so a word is
# sketched once and extruded once. The body holds a solid per region.
other = Doc()
pair = other.insert(
    Node.profile(
        [circle((0 * m, 0 * m), 1 * m), circle((5 * m, 0 * m), 1 * m)],
    )
)
pegs = other.insert(Node.extrude(pair, Formula.length_in(0.5, m)))
body = evaluate(other).value(pegs).body()
body.validate()
volume = body.mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume
assert abs(volume - 2.0 * math.pi * 0.5) < 1e-12

# Circles that cross bound no regions. The kernel says so when the
# profile evaluates; neither the binding nor the edit door, which reads
# no value, pre-empts it.
crossed = Doc()
pair = crossed.insert(
    Node.profile(
        [circle((0 * m, 0 * m), 1 * m), circle((1 * m, 0 * m), 1 * m)],
    )
)
try:
    evaluate(crossed).value(pair)
    raise AssertionError("that profile should not have validated")
except EvaluationError as refusal:
    assert refusal.kind == "profile"
```

### Filleting edges you name

**A fillet takes the names of the edges to round.** There is no way to
say "all of them", because such a selection would silently grow when an
edit upstream adds an edge. Read the names you want off an evaluation,
with `all_edges(node)` (or `all_faces`, `all_vertices`, `all_bodies`),
and store them.

**A name is an opaque text.** You may compare names, sort them, store
them and hand them back. What is inside may change without notice, so
narrow a set with a selector (the next section), and never by parsing.

```python
import math

from pncad import Doc, EditError, Formula, Node, evaluate, m, Settle

L, R = 1.0, 0.12

doc = Doc()
square = doc.insert(
    Node.polygon([
        (Formula.length_in(0, m), Formula.length_in(0, m)),
        (Formula.length_in(L, m), Formula.length_in(0, m)),
        (Formula.length_in(L, m), Formula.length_in(L, m)),
        (Formula.length_in(0, m), Formula.length_in(L, m)),
    ])
)
cube = doc.insert(Node.extrude(square, Formula.length_in(L, m)))

# The twelve names, as of THIS evaluation. Stored into the recipe,
# they are frozen: the repair path for a moved edge is a rebind, not
# a re-query.
edges = evaluate(doc).all_edges(cube)
assert len(edges) == 12
blank = doc.insert(Node.fillet(cube, Formula.length_in(R, m), edges))

# The tour's `diefillet` blank: a shrunk core, six slab faces, twelve
# quarter-cylinders and eight sphere octants.
core = L - 2 * R
want = (
    core**3
    + 6 * R * core**2
    + 12 * (math.pi * R * R / 4) * core
    + (4 / 3) * math.pi * R**3
)
body = evaluate(doc).value(blank).body()
body.validate()
assert abs(body.mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume - want) < 1e-9 * want

# A set of edges holds at least one name, so an empty selection is
# refused where it is written, not by the binding.
try:
    doc.insert(Node.fillet(cube, Formula.length_in(R, m), []))
    raise AssertionError("an empty selection should not blend")
except EditError as refusal:
    assert (refusal.variant, refusal.inner_variant) == ("selection_shape", "name_count")
```

### Narrowing a selection: select, then fillet

- **`Evaluation.select`** picks by role: which operation made the
  entity, as what, and on which side (`Selector`, a union of
  `NamePat`s).
- **`Evaluation.select_where`** then filters by geometry (`GeomPred`):
  the kind of curve, the kinds of the surfaces beside it, its distance
  from a plane, and whether the two faces meet there in a convex edge, a
  concave one or smoothly. Several predicates must all hold.

Both answer names, ready for `Node.fillet`.

Here a cube has a spherical dimple in its top. One fillet takes the
box's edges, by their curve, and the dimple's rim, by the plane and the
sphere that meet there. The dimple's own seam has a sphere on both
sides, so neither filter picks it.

```python
import math

from pncad import (
    Bulge,
    Coord,
    CurveKind,
    Doc,
    End,
    EntityKind,
    Formula,
    GeomPred,
    MateValue,
    NamePat,
    Node,
    start,
    Pose2Def,
    Placed,
    Selector,
    Start,
    SurfaceKind,
    evaluate,
    m,
    rad,
)

R, H = 0.09, 0.05  # the pip ball's radius; how deep it dips in

doc = Doc()
square = doc.insert(
    Node.polygon([
        (Formula.length_in(0, m), Formula.length_in(0, m)),
        (Formula.length_in(1, m), Formula.length_in(0, m)),
        (Formula.length_in(1, m), Formula.length_in(1, m)),
        (Formula.length_in(0, m), Formula.length_in(1, m)),
    ])
)
cube = doc.insert(Node.extrude(square, Formula.length_in(1, m)))

# A ball, revolved as two quarter arcs on one carrier, sunk H into the
# top face: the second arc leaves along the first's tangent (a declared
# tangent joint at the equator) and is derived from that tangent and
# its target.
half = (
    start((0 * m, -R * m))
    .arc_to(Bulge((R * m, 0 * m), math.tan(math.pi / 8)))
    .tangent()
    .arc_to(End((0 * m, R * m)))
    .line_to(Start)
)
# The axis of revolution is a line in the profile's own coordinates, so
# it cannot leave the plane it turns: here the profile's y axis.
# `Pose2Def.moved` also takes slides and a spin, and
# `Pose2Def.along(piece)` is the line along one of the profile's straight
# pieces, which follows the piece when the profile is edited.
axis = Pose2Def.moved("y")
ball = doc.insert(Node.revolve(doc.insert(Node.profile(half)), axis, Formula.angle_in(2 * math.pi, rad)))
# A revolve defines two outputs, its body and its axis, so a read of
# it names which: `doc.output(ball, 0)` is the body. It stands in the
# cube's space turned a quarter about x, so its +y — the pole axis — is
# the cube's +z, centred over the top face and sunk H into it.
pip = doc.place(
    doc.output(ball, 0),
    doc.space(cube),
    Placed.unmated(
        [
            MateValue(Coord.spin("x"), Formula.turn_over(4)),
            MateValue(Coord.slide("x"), 0.5 * m),
            MateValue(Coord.slide("y"), 0.5 * m),
            MateValue(Coord.slide("z"), (1.0 + R - H) * m),
        ]
    ),
)
pipped = doc.insert(Node.subtract(cube, pip))

# The two filters, materialized off ONE evaluation and stored. A
# list of atoms is a conjunction; a union is two calls concatenated.
edges = Selector.of(NamePat.of_kind(EntityKind.Edge))
ev = evaluate(doc)
straight = ev.select_where(pipped, edges, [GeomPred.curve_kind(CurveKind.Line)])
rims = ev.select_where(
    pipped, edges, [GeomPred.adjacent_kinds(SurfaceKind.Plane, SurfaceKind.Sphere)]
)
assert len(straight) == 12  # the box edges the subtraction kept
assert len(rims) == 1       # the pip rim is one circle

# The excluded remainder, BY GEOMETRY: sphere-on-both-sides.
meridians = ev.select_where(
    pipped, edges, [GeomPred.adjacent_kinds(SurfaceKind.Sphere, SurfaceKind.Sphere)]
)
assert len(meridians) == 1 and len(ev.all_edges(pipped)) == 14

# One fillet takes both selections — stored, frozen, never re-queried.
blended = doc.insert(Node.fillet(pipped, Formula.length_in(0.05, m), straight + rims))
body = evaluate(doc).value(blended).body()
body.validate()
```

### Chamfering

`Node.chamfer(target, distance, selection)` takes a selection as a
fillet does. **`distance` is a setback**: on each face the bevel starts
that far from the edge, in a straight line square to the edge, on a round
face too. So at the same number a chamfer removes more than a fillet.

It takes an edge between two planes, a full circle where two surfaces
about one axis meet (planes square to it, cylinders, cones, spheres and
tori), part of such a circle between flat faces through its axis, or a
rounded outline of lines and arcs chamfered together. Any other edge of
a curved face refuses at
`evaluate`.

```python
from pncad import Doc, Formula, Node, evaluate, m, Settle

L, D = 1.0, 0.12

doc = Doc()
square = doc.insert(
    Node.polygon([
        (Formula.length_in(0, m), Formula.length_in(0, m)),
        (Formula.length_in(L, m), Formula.length_in(0, m)),
        (Formula.length_in(L, m), Formula.length_in(L, m)),
        (Formula.length_in(0, m), Formula.length_in(L, m)),
    ])
)
cube = doc.insert(Node.extrude(square, Formula.length_in(L, m)))

# The same twelve names the fillet step stored, carried unread.
edges = evaluate(doc).all_edges(cube)
assert len(edges) == 12
flat = doc.insert(Node.chamfer(cube, Formula.length_in(D, m), edges))
round_ = doc.insert(Node.fillet(cube, Formula.length_in(D, m), edges))

# A cube of side L set back by d is the cube less twelve edge wedges
# and eight corner patches, which integrates to a closed form.
want = L**3 - 6 * L * D**2 + (16 / 3) * D**3
ev = evaluate(doc)
body = ev.value(flat).body()
body.validate()
assert abs(body.mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume - want) < 1e-9 * want

# Setback against radius, at the same number: the flat strip cuts the
# corner the ball rides around. That is a question about the volume, so
# it is asked as one: a deciding predicate settles it, where comparing
# two midpoints would only compare two readings.
rounded = ev.value(round_).body().mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met()
below = body.mass_properties(Settle.at_most(rounded.volume - rounded.volume_pad, 0.0).within(4096.0))
assert below.verdict is True

# The result is a NODE, so its faces are named and a downstream
# selection can reach them: 6 supports, 12 strips, 8 corner patches.
assert len(ev.all_faces(flat)) == 26
```

### Tubes

`Node.tube(major_radius, window, minor_radius)` is a ring about its own
z. `major_radius` runs from the axis to the centre of the tube, and
`minor_radius` is the tube's own radius. `window` is
`TubeWindow.full()`, or `TubeWindow.arc(t0, t1)` for an elbow, with
angles measured from its +x.

`Node.hollow_tube` also takes the wall. `minor_radius` is then the outer
radius. A full ring's bore is a cavity, and an elbow's is open at its
ends. It is a node of its own because a ring and a pipe are different
parts, and you should have to say which you mean.

```python
import math

from pncad import Doc, Formula, Node, TubeWindow, evaluate, m, rad, Settle

R, OUTER, WALL = 2.0, 0.5, 0.125
T0, T1 = 0.0, 1.5

doc = Doc()
# The solid ring. Pappus meters it: V = 2 pi^2 R r^2.
ring = doc.insert(
    Node.tube(Formula.length_in(R, m), TubeWindow.full(), Formula.length_in(OUTER, m))
)
solid = evaluate(doc).value(ring).body()
solid.validate()
assert abs(solid.mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume - 2 * math.pi**2 * R * OUTER**2) < 1e-9

# The same ring with a wall: a torus SHELL, its bore a cavity.
inner = OUTER - WALL
torus = doc.insert(
    Node.hollow_tube(
        Formula.length_in(R, m), TubeWindow.full(), Formula.length_in(OUTER, m), Formula.length_in(WALL, m)
    )
)
walled = evaluate(doc).value(torus).body()
walled.validate()
want = 2 * math.pi**2 * R * (OUTER**2 - inner**2)
assert abs(walled.mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume - want) < 1e-9

# An ARC of the same pipe: an open elbow of annular section, whose
# volume is the annulus swept through the window's angle.
elbow = doc.insert(
    Node.hollow_tube(
        Formula.length_in(R, m),
        TubeWindow.arc(Formula.angle_in(T0, rad), Formula.angle_in(T1, rad)),
        Formula.length_in(OUTER, m),
        Formula.length_in(WALL, m),
    )
)
annulus = math.pi * (OUTER**2 - inner**2)
body = evaluate(doc).value(elbow).body()
body.validate()
assert abs(body.mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume - (T1 - T0) * R * annulus) < 1e-9

# The two doors, differenced over one document: what the wall took out
# is exactly the bore, which is only true if each node reached its own
# kernel door.
open_ring = doc.insert(
    Node.tube(Formula.length_in(R, m), TubeWindow.arc(Formula.angle_in(T0, rad), Formula.angle_in(T1, rad)), Formula.length_in(OUTER, m))
)
ev = evaluate(doc)
bore = (T1 - T0) * R * math.pi * inner**2
assert (
    abs(
        ev.value(open_ring).body().mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume
        - ev.value(elbow).body().mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume
        - bore
    )
    < 1e-9
)
```

### Hollowing a body: shell

`Node.shell(target, thickness, open)` moves every face inward by the
wall thickness and makes the space inside a cavity. `open` is an
`Opening`: the faces to open, and how the walls end beside them. Each of
those faces becomes a rim, so a box opened at its top is a cup. `None`
opens nothing, and the hollow is sealed.

- **You say how the walls end.** With `OpeningMode.Flat` every rim lies in
  the opened face, and it is the one that is built today. `Square` will end
  each wall straight in from its edge, and `Mitred` on a slope, as the
  corner of a picture frame is cut; both refuse for now. No mode is
  assumed for you. `DocEdit.set_shell_open` changes it later.
- **The faces are in order.** Where several named faces lie on one plane,
  they become one rim, named for the first. On a curved surface that
  wraps round its axis, each keeps a rim of its own name.
- **A wall that stands up beside the opening keeps its thickness.** Open an
  L at an inner side, and the space inside goes on under the other leg's
  wall, whose end faces down into it. The rim is then more than one face.
- **A rim's name says where it stands.** `Rim` is the face at the opened
  side's outer boundary, and `HoleRim` the one round its hole. Where a
  boundary has several faces, or the side several holes, each is a
  `RimStrip`. The end of a wall that stands up is a `WallEnd`, and so is the
  end of a pocket's walls. Both are named for the edges round them.
- **The wall must leave some of the opening.** A side narrower than the wall
  behind it is filled, and one that the wall just reaches the edge of is
  touched. Both refuse, and a thinner wall opens them.
- **Name every face of a surface or none.** Naming one of two faces that
  share a surface refuses, rather than opening both.

```python
from pncad import (
    CapEnd,
    Doc,
    EntityKind,
    EvaluationError,
    Formula,
    NamePat,
    Node,
    Opening,
    OpeningMode,
    OpGroup,
    SegPat,
    SegTag,
    Selector,
    evaluate,
    m,
    Settle,
)

L, T = 1.0, 0.125

doc = Doc()
square = doc.insert(
    Node.polygon([
        (Formula.length_in(0, m), Formula.length_in(0, m)),
        (Formula.length_in(L, m), Formula.length_in(0, m)),
        (Formula.length_in(L, m), Formula.length_in(L, m)),
        (Formula.length_in(0, m), Formula.length_in(L, m)),
    ])
)
box = doc.insert(Node.extrude(square, Formula.length_in(L, m)))

# The top, by ROLE: the extrude's end cap. One name, carried to the
# door unread.
faces = NamePat.of_kind(EntityKind.Face)
top = evaluate(doc).select(box, Selector.of(faces.seg(SegPat.tag(SegTag.Cap).side(CapEnd.End))))
assert len(top) == 1
cup = doc.insert(Node.shell(box, Formula.length_in(T, m), Opening(top, OpeningMode.Flat)))

# The cavity is (L-2T) x (L-2T) x (L-T): the opened top loses no wall.
body = evaluate(doc).value(cup).body()
body.validate()
inner = L - 2 * T
want = L**3 - inner * inner * (L - T)
assert abs(body.mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume - want) <= 1e-12 * want

# The cup's own vocabulary: one rim (named for the top it replaced)
# and five cavity twins group as the SHELL's. The five outer faces are
# the box's own, and keep the names that they had there.
ev = evaluate(doc)
assert len(ev.select(cup, Selector.of(faces.seg(SegPat.tag(SegTag.Rim))))) == 1
assert len(ev.select(cup, Selector.of(faces.seg(SegPat.group(OpGroup.Shell))))) == 6
assert set(ev.all_faces(box)) - set(ev.all_faces(cup)) == set(top)

# A wall that is not a wall is the kernel's refusal, not the binding's.
flat = doc.insert(Node.shell(box, Formula.length_in(0, m), Opening(top, OpeningMode.Flat)))
try:
    evaluate(doc).value(flat)
    raise AssertionError("a zero wall should not hollow")
except EvaluationError as refusal:
    assert refusal.kind == "shell"
```

### Tilting walls for a mould: draft

`Node.draft(target, walls, neutral, pull, angle)` tilts each named wall
until it makes `angle` with the direction the part is pulled out of its
mould. A wall turns about the line where it meets the neutral plane, so
the part keeps its size there.

- **The angle is the wall's own**, and not an amount added to the lean
  it had. Zero makes a wall parallel to the pull.
- **A positive angle turns a wall's outside toward the pull.** So a
  part's outer walls lean in and its pockets' walls lean open, and one
  draft of both releases along the pull.
- **The plane and the pull are poses**: here a level face slid to half
  the height, and that plane's normal.
- **Every name survives.** The drafted body's faces, edges and vertices
  are called what the target's are.
- **The walls are planes among planes.** A curved wall, or a curved
  neighbour, refuses and names the face.

```python
import math

from pncad import (
    CapEnd,
    Doc,
    DocEdit,
    EntityKind,
    EvaluationError,
    Formula,
    NamePat,
    Node,
    PoseDef,
    RoleRead,
    SegPat,
    SegTag,
    Selector,
    deg,
    evaluate,
    m,
    Settle,
)

W, D, H = 4.0, 3.0, 2.0

doc = Doc()
outline = doc.insert(
    Node.polygon([
        (Formula.length_in(0, m), Formula.length_in(0, m)),
        (Formula.length_in(W, m), Formula.length_in(0, m)),
        (Formula.length_in(W, m), Formula.length_in(D, m)),
        (Formula.length_in(0, m), Formula.length_in(D, m)),
    ])
)
box = doc.insert(Node.extrude(outline, Formula.length_in(H, m)))

faces = NamePat.of_kind(EntityKind.Face)
ev = evaluate(doc)
walls = ev.select(box, Selector.of(faces.seg(SegPat.tag(SegTag.Lateral))))
(top,) = ev.select(box, Selector.of(faces.seg(SegPat.tag(SegTag.Cap).side(CapEnd.End))))

# The parting plane is halfway up: the top, slid down its own normal.
lid = PoseDef.plane(box, top)
parting = PoseDef.slide(lid, RoleRead(lid, "normal"), -H / 2 * m)
drafted = doc.insert(Node.draft(box, walls, parting, RoleRead(lid, "normal"), 2 * deg))


def section_volume(degrees):
    """The box's section shrinks by twice `tan` of the angle per unit of
    height, and is the box's own at the parting plane."""
    p = -2 * math.tan(math.radians(degrees))
    return W * D * H + p * p * (H / 2) ** 3 * 2 / 3


def volume():
    body = evaluate(doc).value(drafted).body()
    body.validate()
    return body.mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume


assert abs(volume() - section_volume(2)) < 1e-9
assert sorted(evaluate(doc).all_faces(drafted)) == sorted(ev.all_faces(box))

# The angle is the node's `draft_angle` slot.
doc.apply(DocEdit.set_param(drafted, "draft_angle", doc.parse_formula("3 deg")))
assert abs(volume() - section_volume(3)) < 1e-9

# A plane that does not cross a wall leaves it nothing to turn about.
above = PoseDef.slide(lid, RoleRead(lid, "normal"), 1 * m)
missed = doc.insert(Node.draft(box, walls[:1], above, RoleRead(lid, "normal"), 2 * deg))
try:
    evaluate(doc).value(missed)
    raise AssertionError("a wall should not draft about a plane that misses it")
except EvaluationError as refusal:
    assert (refusal.kind, refusal.inner_kind) == ("draft", "pivot_misses_wall")
```

### Claiming that a part leaves its mould

Two claims record what a moulded part has to do, and an evaluation
answers them. Neither stops a build.

- `Node.releases(body, pull)`: some mould in two parts, opening along the
  pull, lets the body go.
- `Node.least_draft(body, faces, pull, angle)`: each face leans from the
  pull by at least `angle` at every point. `faces` is a list of names, or
  `None` for every face the body has. The angle is the one that `draft`
  leaves a wall at, so one variable can be the draft and the claim of it.

`Value.assertion` reads the answer, and `status` is one of three.

- `"Holds"`.
- `"Violated"`, with what shows it. A release has its `undercut`: a line
  along the pull that leaves the part and enters it again, its two faces,
  and at least how wide the `gap` between them is. The gap is that of this
  one line, and the part can overhang by more elsewhere. A least draft has
  a `short` face, the point of it that leans the least, and how far it
  falls `behind`.
- `"NotDecided"`, with `holds` `None` and the reason on `reason`. It is
  not a pass.

A verdict has no truth value, so that a failed claim cannot pass an
`assert`: read `verdict.holds`.

A least draft of no faces asks nothing, and the insert refuses it. One at
90 degrees or more asks nothing either: its node fails, and has no verdict
to read.

```python
from pncad import (
    CapEnd,
    Doc,
    EditError,
    EntityKind,
    Formula,
    NamePat,
    Node,
    PoseDef,
    RoleRead,
    SegPat,
    SegTag,
    Selector,
    deg,
    evaluate,
    m,
)


def extruded(doc, points, height):
    corners = [(Formula.length_in(x, m), Formula.length_in(y, m)) for x, y in points]
    return doc.insert(Node.extrude(doc.insert(Node.polygon(corners)), Formula.length_in(height, m)))


# A block a unit deep, with a V-shaped notch in its left side.
doc = Doc()
part = extruded(
    doc,
    [(0, 0), (4, 0), (4, 3), (0, 3), (0, 2), (1, 1.5), (0, 1)],
    1,
)
faces = NamePat.of_kind(EntityKind.Face)
ev = evaluate(doc)
(top,) = ev.select(part, Selector.of(faces.seg(SegPat.tag(SegTag.Cap).side(CapEnd.End))))
along_depth = RoleRead(PoseDef.plane(part, top), "normal")

# Pulled along its depth it comes out, and pulled across the notch it does not.
sides = ev.select(part, Selector.of(faces.seg(SegPat.tag(SegTag.Lateral))))
across = next(
    face for face in sides if abs(ev.face_frame(part, face).axis[1]) == 1
)
out = doc.insert(Node.releases(part, along_depth))
stuck = doc.insert(Node.releases(part, RoleRead(PoseDef.plane(part, across), "normal")))
ev = evaluate(doc)
assert ev.value(out).assertion().holds
verdict = ev.value(stuck).assertion()
assert verdict.status == "Violated"
assert 0 < verdict.undercut.gap.meters < 1
assert {verdict.undercut.leaves, verdict.undercut.enters} <= set(sides)

# It releases along its depth, and its upright sides have no draft.
bare = doc.insert(Node.least_draft(part, sides, along_depth, 1 * deg))
verdict = evaluate(doc).value(bare).assertion()
assert not verdict.holds
assert verdict.short.face in sides

# A claim of no faces is no pass.
try:
    doc.insert(Node.least_draft(part, [], along_depth, 1 * deg))
    raise AssertionError("a claim of nothing should be refused")
except EditError as refusal:
    assert refusal.variant == "selection_shape"
```

### Naming a role before the body exists

The selections above were read off an evaluation. The first time you
write a recipe there is nothing to evaluate yet, so the roles of a
revolve can be named directly:

| Function | Names |
|---|---|
| `band(node, piece)` | the face that a piece of the profile sweeps |
| `band_rim(node, piece)` | the circle, or arc on a part revolve, swept by the vertex that the piece starts at |
| `meridian_vertex(end, node, piece)` | that vertex itself |
| `carried(node, read, inner)` | what an entity is called after a union or an intersection gathers its body, or a cut takes it from a tool |

Each gives the same text that a selection off an evaluation would. `end`
is `MeridianEnd.Seam` on a full revolve, and `Start` or `End` on a
partial one. In `carried`, `node` is the later operation, `read` is the
body it took (`doc.output(ring, 0)`), and `inner` is the name that the
entity had there. What a cut, a fillet, a chamfer or a shell keeps of the
body that it changes has the name that it had before.

A *piece* is what one step of the profile drew. Every authoring call
hands back its step as `.step`. With `h = call.step`,
`doc.piece(profile, loop, h.leg)` names the piece. Loops count from 0,
in the order the profile was given them. A leg has `.leg`. A fillet has
`.run_in` and `.arc`, and `.run_out` where its arrival is an arc. A
`circle`, `circle_split`, `ellipse` or `rectangle` has `.piece(k)`. The straight
run after a fillet is the `.leg` of the step that draws it.

```python
import math

from pncad import (
    Doc,
    Formula,
    Node,
    Opening,
    OpeningMode,
    start,
    Pose2Def,
    Start,
    band,
    band_rim,
    carried,
    evaluate,
    m,
    rad,
)

RI, RO, H, T = 1.0, 2.0, 1.0, 0.125

doc = Doc()
bottom = start((RI * m, 0 * m)).line_to((RO * m, 0 * m))
outer = bottom.line_to((RO * m, H * m))
top = outer.line_to((RI * m, H * m))
section = top.line_to(Start)
profile = doc.insert(Node.profile(section))
ring = doc.insert(
    Node.revolve(
        profile,
        Pose2Def.moved("y"),
        Formula.angle_in(2 * math.pi, rad),
    )
)

# The top leg sweeps the top annulus, and its rim stands where the leg
# starts — spelled from the handles the legs returned, with nothing
# evaluated yet. The section has one loop, loop 0.
def piece(leg):
    return doc.piece(profile, 0, leg.step.leg)

cup = doc.insert(Node.shell(doc.output(ring, 0), Formula.length_in(T, m), Opening([band(ring, piece(top))], OpeningMode.Flat)))
rolled = doc.insert(
    Node.fillet(doc.output(ring, 0), Formula.length_in(T, m), [band_rim(ring, piece(top)), band_rim(ring, piece(section))])
)

ev = evaluate(doc)
ev.value(cup).body().validate()
ev.value(rolled).body().validate()

# The minted names are the evaluation's own: the three bands that
# survived the hollowing are called what they were.
assert {band(ring, piece(leg)) for leg in (bottom, outer, section)} <= set(ev.all_faces(cup))

# A union gathers bodies, and its names say through which read each came.
one = doc.insert(Node.union([doc.output(ring, 0)]))
ev = evaluate(doc)
assert set(ev.all_faces(one)) == {carried(one, doc.output(ring, 0), face) for face in ev.all_faces(ring)}
```

## 3. Parametric models

The Rust walk of section 2 built one solid, and kept no record of how.
**A document keeps the recipe**: a graph of nodes, which `evaluate`
turns into values. Edits are data (`DocEdit`), so a history can be read,
saved, undone and replayed. Evaluation reuses all that an edit did not
touch.

A profile's geometry is part of the recipe: its coordinates are
`Formula`s, not numbers.

```
use pncad::prelude::*;
use pncad::document::straight;

let tol = Tol::try_witness()?;
// Author a plate with a round hole. Both the outline and the hole
// are programs; every coordinate is an expression.
let len = |v: f64| Formula::literal(v, Dimension::Length).expect("a length");
let outline = LoopProgram::polygon([(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (0.0, 2.0)])
    .expect("finite corners");
let hole = LoopProgram::Circle {
    centre: [len(1.0), len(1.0)],
    radius: len(0.25),
};

let mut doc = Doc::<ProfileProgram>::empty_derived("guide", tol);
let mut insert = |doc: &Doc<ProfileProgram>, node| {
    let applied = apply(doc, &DocEdit::InsertNode { node: Box::new(node), fresh: Vec::new() }, tol).expect("the edit applies");
    (applied.doc, applied.record.minted.expect("a minted id"))
};

// The plate is drawn in the profile's own plane and extruded up its
// own +z: a construction lies in its own coordinates, and where it
// stands in the world is a placement's to say.
let (next, profile) = insert(
    &doc,
    Node::Profile(ProfileProgram {
        // The list holds entries: a drawn loop goes in by `.into()`, and
        // a loop repeated over an index is a `LoopEntry::Each`.
        loops: vec![outline.into(), hole.into()],
        ids: Vec::new(),
        on: None,
    }),
);
doc = next;
let (next, plate) = insert(&doc, Node::Extrude { profile: profile.into(), distance: len(0.5), slide: straight() });
doc = next;

let ev = evaluate::<f64>(&doc, None, &CancelToken::new(), &EvalOptions::default(), tol).expect("nothing stopped the run");
assert_eq!(ev.recomputed, 2); // the profile, the plate
assert_eq!(ev.reused, 0);

// Reach the body the same way the export door does.
let value = ev.usable(plate).expect("the plate evaluated");
let ValuePayload::Body(body) = &value.payload else {
    panic!("an extrude yields a body");
};
// An evaluated value holds the body in its own coordinates; at `f64`
// it is finished already (`Held::finished` hands back the same body),
// which is what the measurement reads.
let body = (*body.holding().finished(tol).expect("an f64 value holds a finished body")).clone();
let props = mass_properties(&body, tol, Settle::Resolution(Length::from_meters(1e-6)).within(Budget::readings(4096.0)))?.met()?;
let expected = 4.0 * 2.0 * 0.5 - core::f64::consts::PI * 0.25 * 0.25 * 0.5;
assert!((props.volume - expected).abs() < 1e-9);
# Ok::<(), Box<dyn std::error::Error>>(())
```

`evaluate` hands back an `Evaluation` when every node has its result, a
refused one included. A run that a cancel or its member budget stopped
is the `Err`: an `Underway`, which says of each node whether it settled.

Now change one number. `SetParam` names the **slot** it changes, never
an index:

```
use pncad::prelude::*;
use pncad::document::straight;
# let tol = Tol::try_witness()?;
# let len = |v: f64| Formula::literal(v, Dimension::Length).expect("a length");
# let outline = LoopProgram::polygon([(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (0.0, 2.0)]).expect("corners");
# let hole = LoopProgram::Circle { centre: [len(1.0), len(1.0)], radius: len(0.25) };
# let mut doc = Doc::<ProfileProgram>::empty_derived("guide", tol);
# let mut insert = |doc: &Doc<ProfileProgram>, node| {
#     let applied = apply(doc, &DocEdit::InsertNode { node: Box::new(node), fresh: Vec::new() }, tol).expect("applies");
#     (applied.doc, applied.record.minted.expect("minted"))
# };
# let (next, profile) = insert(&doc, Node::Profile(ProfileProgram { loops: vec![outline.into(), hole.into()], ids: Vec::new(), on: None }));
# doc = next;
# let (next, plate) = insert(&doc, Node::Extrude { profile: profile.into(), distance: len(0.5), slide: straight() });
# doc = next;
# let ev = evaluate::<f64>(&doc, None, &CancelToken::new(), &EvalOptions::default(), tol).expect("nothing stopped the run");
// Make the plate twice as thick.
let thicker = apply(&doc, &DocEdit::SetParam {
    node: plate,
    slot: SlotId::Distance,
    value: len(1.0).into(),
    fresh: Vec::new(),
}, tol)?.doc;

// Pass the PRIOR evaluation: the profile is untouched, so its value
// is reused by content key and only the extrude re-runs.
let ev2 = evaluate::<f64>(&thicker, Some(&ev), &CancelToken::new(), &EvalOptions::default(), tol).expect("nothing stopped the run");
assert_eq!(ev2.recomputed, 1);
assert_eq!(ev2.reused, 1);
# Ok::<(), Box<dyn std::error::Error>>(())
```

`recomputed` and `reused` say how much of the recipe ran again. It
should be what lies downstream of the edit and no more.

### 3.1 The parametric flagship: `plate_param`

**A named parameter lets one edit move several places at once.** The
example is a plate with two holes whose radii are both
`Formula::named("hole_r")`
(`crates/editor-core/tests/corpus/plate_param.rs`). Its tests
(`crates/editor-core/tests/switch_plate_param.rs`) state what you want
of such a model:

1. The volume moves by exactly `2·π·(r₁² − r₀²)·d`.
2. That is twice what one hole would give, so both followed.
3. `hole_r = 0` refuses `NonpositiveCircleRadius` when the profile is
   replayed, naming the loop and the step.
4. `hole_r = 0.8`, at which the holes overlap, refuses at validation.
   The two failures stay distinct.

With `hole_r = 0` the edit itself still applies. **A document may hold a
value that its geometry refuses**, and the refusal comes when it is
evaluated.

### 3.2 The flagship, written out

`VarName::from_static` takes a name written in source. One that arrives
as text goes through `VarName::new`, which refuses what is not one
identifier.

```
use pncad::prelude::*;
use pncad::document::{Bodies, BodyRead, BooleanValue, Coord, EditError, Operand, Placed, TargetAxis, straight};

let tol = Tol::try_witness()?;
let lit = |v: f64| Formula::literal(v, Dimension::Length).expect("a length");
// ONE expression, shared: BOTH holes' radius reads `hole_r`.
let hole = |cx: f64, cy: f64| LoopProgram::Circle {
    centre: [lit(cx), lit(cy)],
    radius: Formula::named(VarName::from_static("hole_r"), Dimension::Length),
};

let mut doc = Doc::<ProfileProgram>::empty_derived("guide", tol);

// Declare the variable: it is minted an id, and `hole_r` names it. An
// ordinary edit: recorded, replayable, undoable like any other.
doc = apply(&doc, &DocEdit::DeclareVar {
    name: VarName::from_static("hole_r"),
    def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.25)),
}, tol)?.doc;

let mut insert = |doc: &Doc<ProfileProgram>, node| {
    let applied = apply(doc, &DocEdit::InsertNode { node: Box::new(node), fresh: Vec::new() }, tol).expect("the edit applies");
    (applied.doc, applied.record.minted.expect("a minted id"))
};

// The plate: outline plus both parametric holes, one profile.
let outline = LoopProgram::polygon([(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (0.0, 2.0)])
    .expect("finite corners");
let (next, profile) = insert(&doc, Node::Profile(ProfileProgram {
    loops: vec![outline.into(), hole(1.0, 1.0).into(), hole(2.2, 1.0).into()],
    ids: Vec::new(),
    on: None,
}));
doc = next;
let (next, plate) = insert(&doc, Node::Extrude { profile: profile.into(), distance: lit(0.5), slide: straight() });
doc = next;

// A plain tab on its own branch — parametrically inert, there so the
// re-evaluation below has a sibling to REUSE. It is drawn in its own
// coordinates and joins the plate's space by a placement into it,
// 0.125 up that space's z.
let (next, tab_p) = insert(&doc, Node::Profile(ProfileProgram {
    loops: vec![
        LoopProgram::polygon([(3.5, 1.75), (4.5, 1.75), (4.5, 2.5), (3.5, 2.5)])
            .expect("finite corners")
            .into(),
    ],
    ids: Vec::new(),
    on: None,
}));
doc = next;
let (next, tab) = insert(&doc, Node::Extrude { profile: tab_p.into(), distance: lit(0.25), slide: straight() });
doc = next;
// The one bundle constructor: the slide its author writes, and the
// constant zero on every freedom left unnamed.
let placed = Placed::unmated(vec![(Coord::slide(TargetAxis::Z), lit(0.125))]);
let in_plate = Operand::Var(doc.node_space(plate).expect("a construction is in its own space"));
let (next, tab_on_plate) = insert(
    &doc,
    Node::place(BodyRead::plain(Operand::from(tab)), in_plate, placed.bundle()),
);
doc = next;
let (next, solid) = insert(&doc, Node::Union {
    members: Bodies::spelled(vec![plate.into(), tab_on_plate.into()]),
});
doc = next;

let volume = |ev: &Evaluation<f64>, node: RecipeNodeId| {
    let value = ev.usable(node).expect("the solid evaluated");
    let ValuePayload::Boolean(BooleanValue::Body { body, .. }) = &value.payload else {
        panic!("a union yields a body");
    };
    let body = (*body.holding().finished(tol).expect("an f64 value holds a finished body")).clone();
    mass_properties(&body, tol, Settle::Resolution(Length::from_meters(1e-6)).within(Budget::readings(4096.0))).expect("mass properties").met().expect("mass properties").volume
};

// The analytic oracle: plate + tab − their overlap − two cylinders of
// radius r (the same closed form the corpus acceptance rows assert).
let v = |r: f64| {
    4.0 * 2.0 * 0.5 + 1.0 * 0.75 * 0.25
        - 0.5 * 0.25 * 0.25
        - 2.0 * core::f64::consts::PI * r * r * 0.5
};

let ev = evaluate::<f64>(&doc, None, &CancelToken::new(), &EvalOptions::default(), tol).expect("nothing stopped the run");
assert!((volume(&ev, solid) - v(0.25)).abs() < 1e-6);

// One `DefineVar` moves BOTH holes; the tab's own branch never
// re-runs, its placement included: it reads the plate's space, not
// the plate's geometry.
let bigger = apply(&doc, &DocEdit::DefineVar {
    var: VarName::from_static("hole_r").into(),
    def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.4)),
    fresh: Vec::new(),
}, tol)?.doc;
let ev2 = evaluate::<f64>(&bigger, Some(&ev), &CancelToken::new(), &EvalOptions::default(), tol).expect("nothing stopped the run");
assert_eq!(ev2.recomputed, 3); // the profile, the plate, the union
assert_eq!(ev2.reused, 3);     // the tab's profile, extrude and
                               // placement, by content key
assert!((volume(&ev2, solid) - v(0.4)).abs() < 1e-6);

// The holes were authored by NAME and are stored by IDENTITY: the
// edit door resolved `hole_r` to the variable it names. So a rename
// writes the name and nothing else, and nothing recomputes.
let held = bigger.var_named("hole_r").expect("declared");
let renamed = apply(&bigger, &DocEdit::RenameVar {
    var: VarName::from_static("hole_r").into(),
    name: Some(VarName::from_static("hole_radius")),
}, tol)?.doc;
assert_eq!(renamed.var_named("hole_radius"), Some(held));
let ev3 = evaluate::<f64>(&renamed, Some(&ev2), &CancelToken::new(), &EvalOptions::default(), tol).expect("nothing stopped the run");
assert_eq!(ev3.recomputed, 0);
# Ok::<(), Box<dyn std::error::Error>>(())
```

**A slot holds the variable's id, not its name.** The name is looked up
only where text is read or written. `DocEdit::DeleteVar` leaves the
variable's readers unresolved, and evaluation refuses at each. The id is
never used again.

In Python the edit is `DocEdit.define_var(VarName(…),
FreeVar.length(…))`. `circle`, `circle_split`, `ellipse` and `rectangle`
take a `Var` or a `Formula` for a length, an angle or a component of
`ellipse`'s direction (`circle_split`'s count is a plain integer), so
both holes can read `hole_r`:

```python
from pncad import Doc, DocEdit, FreeVar, Node, VarName, circle, m, rectangle

doc = Doc()
doc.apply(DocEdit.declare_var(VarName("hole_r"), FreeVar.length(0.25 * m)))
hole_r = doc.var(VarName("hole_r"))
holes = [circle((1 * m, 1 * m), hole_r), circle((2.2 * m, 1 * m), doc.parse_formula("hole_r"))]
profile = doc.insert(Node.profile([rectangle((2 * m, 1 * m), 4 * m, 2 * m), *holes]))
plate = doc.insert(Node.extrude(profile, 0.5 * m))
```

A loop written in lengths is drawn where it is written, and refuses
there. One that reads a variable is drawn when the document evaluates
it, so its refusals arrive at `evaluate`. *Not yet:* a step of a path
takes numbers only
(`work/pydoor/python-writes-no-formula-into-a-path-step.md`).

### 3.3 Distributions: how much a parameter varies

A real dimension is a number and a spread. `FreeVar::Continuous` may
carry a `Distribution`, as offsets from the parameter's own value:

| form | what it claims |
| --- | --- |
| `Band { lo, hi }` | limits, and **no shape** |
| `Uniform { lo, hi }` | limits, with every value between them equally likely |
| `Normal { sigma }` | a normal about the value, without limits |
| `TruncatedNormal { sigma, lo, hi }` | that normal, cut to `[lo, hi]` and rescaled |

**A parameter without one is held fixed** in the analyzed box and in
`monte_carlo`, so no spread is ever guessed. A count cannot have one.

`pncad::analysis` reads three things from them: the **analyzed box**,
the range each parameter is varied over; the **tail mass**, the
probability left outside it; and the **leaf mass**, the probability
inside any part of it.

```
use pncad::prelude::*;
use pncad::analysis::{AnalysisPolicy, MeasureUnavailable, analyzed_box, box_mass, tail_mass};
use pncad::document::{Distribution, FreeValue};

let tol = Tol::try_witness()?;
let mut doc = Doc::<ProfileProgram>::empty_derived("guide-distributions", tol);

let declare = |doc: &Doc<ProfileProgram>, name: &'static str, value: FreeVar| {
    apply(doc, &DocEdit::DeclareVar { name: VarName::from_static(name), def: VarDecl::Free(value) }, tol)
        .expect("the declaration applies").doc
};

// A measured bore: 4 mm, one micron of spread, normal.
doc = declare(&doc, "bore_r", FreeVar::continuous_with(
    Dimension::Length, 0.004, Distribution::Normal { sigma: 1e-6 }));
// Vendor stock: the catalogue gives limits and states no shape.
doc = declare(&doc, "plate_t", FreeVar::continuous_with(
    Dimension::Length, 0.010, Distribution::Band { lo: -1e-4, hi: 1e-4 }));
// Unannotated: FIXED, on purpose.
doc = declare(&doc, "web_t", FreeVar::continuous(Dimension::Length, 0.003));

// The box, under the ±3σ default policy (0.9973 per parameter).
let policy = AnalysisPolicy::default();
let boxed = analyzed_box(&doc, &policy);

// The normal's box is the symmetric quantile interval, so it is
// roughly ±3σ and it leaves the rest OUTSIDE.
// The box is keyed by each variable's id; its name finds the id.
let id = |name: &str| doc.var_named(name).expect("declared");
let bore = boxed.get(id("bore_r")).expect("an axis");
assert!((bore.offsets.hi / 1e-6 - 3.0).abs() < 0.01);
let tail = tail_mass(&boxed.spoken(id("bore_r")),
                     &bore.distribution.expect("annotated"), &bore.offsets)
    .expect("a normal prices");
assert!((tail - (1.0 - policy.quantile_mass())).abs() < 1e-12);

// The band's box IS its support, so nothing escapes it...
let plate = boxed.get(id("plate_t")).expect("an axis");
assert_eq!(plate.offsets.lo, -1e-4);
// ...and the unannotated parameter is no axis at all: a constant.
assert!(boxed.get(id("web_t")).is_none());
assert_eq!(boxed.varying().count(), 2);

// The band refuses to price anything its shape would decide, and the
// refusal NAMES the parameter rather than quietly assuming uniform.
let refusal = box_mass(&boxed.spoken(id("plate_t")),
                       &plate.distribution.expect("annotated"), (-5e-5, 5e-5));
assert!(matches!(refusal, Err(MeasureUnavailable::BandHasNoMeasure { .. })));
assert!(format!("{}", refusal.unwrap_err()).contains("plate_t"));

// Moving a value KEEPS the annotation — use the value door, never a
// rebuilt `FreeVar`.
let bore_r = id("bore_r");
doc = apply(&doc, &DocEdit::SetVarValue {
    var: bore_r.into(),
    value: FreeValue::Continuous(0.0045),
}, tol)?.doc;
assert!(doc.free(bore_r).expect("declared").distribution().is_some());
# Ok::<(), Box<dyn std::error::Error>>(())
```

- **The box is the analysis's choice.** A normal has no limits, and
  `quantile_mass` says how much of it to look at. The rest is reported
  as tail, and never dropped.
- **A band gives no probability that depends on its shape.** It answers
  1 for a range that covers it and 0 for one that misses it, and refuses
  anything between. Treating it as uniform would claim more than you
  said.
- **To change a value, use `SetVarValue`**, which keeps the
  distribution. `DefineVar` replaces the whole definition, distribution
  included.

In Python the offsets are typed quantities, and the masses are methods
of the box:

```python
from pncad import (AnalysisPolicy, DEFAULT_QUANTILE_MASS, Distribution, Doc,
                   DocEdit, FreeVar, FreeValue, MeasureUnavailable,
                   VarName, analyzed_box, mm)

doc = Doc("guide-distributions")
# A measured bore: 4 mm, one micron of spread, normal.
doc.apply(DocEdit.declare_var(VarName("bore_r"),
    FreeVar.length(4 * mm, Distribution.normal(0.001 * mm))))
# Vendor stock: the catalogue gives limits and states no shape.
doc.apply(DocEdit.declare_var(VarName("plate_t"),
    FreeVar.length(10 * mm, Distribution.band(-0.1 * mm, 0.1 * mm))))
# Unannotated: FIXED, on purpose.
doc.apply(DocEdit.declare_var(VarName("web_t"), FreeVar.length(3 * mm)))

boxed = analyzed_box(doc, AnalysisPolicy())          # or analyzed_box(doc)
bore = boxed.get(VarName("bore_r"))
assert abs(bore.offsets[1].in_unit(mm) / 0.001 - 3.0) < 0.01
assert abs(boxed.tail_mass(VarName("bore_r")) - (1.0 - DEFAULT_QUANTILE_MASS)) < 1e-12
assert boxed.get(VarName("plate_t")).offsets[0] == -0.1 * mm
assert boxed.get(VarName("web_t")) is None        # unannotated: a constant, no axis
assert [n.name for n in boxed.varying] == ["bore_r", "plate_t"]  # declaration order

# The band refuses to price anything its shape would decide, and the
# refusal NAMES the parameter rather than quietly assuming uniform.
try:
    boxed.box_mass(VarName("plate_t"), -0.05 * mm, 0.05 * mm)
    raise AssertionError("a band prices nothing shape-dependent")
except MeasureUnavailable as refused:
    assert refused.param == "plate_t"

# Moving a value KEEPS the annotation; `Doc.params` reads it back.
doc.apply(DocEdit.set_var_value(VarName("bore_r"), FreeValue.length(4.5 * mm)))
assert doc.params.get(VarName("bore_r")).distribution == Distribution.normal(0.001 * mm)
```

A distribution that makes no sense raises `DistributionFault` where it
is written.

**Two analyses are bound in Python:**

- **`monte_carlo(doc, boxed, McConfig(samples=…, seed=…))`** evaluates
  the document at random draws. Its `McReport` gives a row for each
  measurement, the fraction of draws that violated each assertion, and
  the fraction that fell outside the box. These are estimates and gate
  nothing, and each line it renders carries the sample count and the
  seed. A band refuses the run (`McRefusal`, `"band_has_no_measure"`),
  since it has nothing to draw from. `sample_offset(name, distribution,
  u)` is one draw.
- **`certified_range(doc, field, max_replays=…)`** proves over what
  range of one field, as `RangeField.param(VarName("depth"))`, the
  document stays the same build. `RangeSearch` runs it one step at a
  time, and `admit_range` says whether it can be asked. Each side of the
  answer says how far the proof reaches (`proven_to`), how the side
  ends, and what was `not_decided`, which is no bound. `pinned` names
  the parameters held fixed.

*Not yet in Python:* the certified stackup (`docs/ERROR-DESIGN.md`, E4
to E6 and E10;
`work/bind/certified-analysis-half-compiles-into-the-wheel-unbound.md`).

### 3.4 Threads: a size from a table

A thread's size refers to a table that the document holds, so its
numbers stand there once. A formula reads a size's `diameter` and
`pitch`, and M6 becomes M8 by one edit.

```python
from pncad import *

doc = Doc("a bolt")
threads, screw = VarName("threads"), VarName("screw")
# The ISO metric coarse threads, M1.6 to M24. `ThreadTable(source, rows)`
# writes a table of your own.
doc.apply(DocEdit.declare_var(threads, VarDecl.threads(ThreadTable.iso_metric_coarse())))
doc.apply(DocEdit.declare_var(screw, VarDecl.thread_size(threads, "M6")))

# What a slot takes: here, the height of a nut over the bolt's diameter.
height = doc.parse_formula("0.8 * screw.diameter")
assert abs(doc.eval(height).in_unit(mm) - 4.8) < 1e-9

doc.apply(DocEdit.define_var(screw, VarDecl.thread_size(threads, "M8")))
assert abs(doc.eval(height).in_unit(mm) - 6.4) < 1e-9

# A size that the table does not list is written out.
fine = VarDecl.thread_size(threads, diameter=6 * mm, pitch=0.75 * mm)
doc.apply(DocEdit.define_var(screw, fine))
assert abs(doc.eval(doc.parse_formula("screw.pitch")).in_unit(mm) - 0.75) < 1e-9
```

A name that the table does not have refuses where the size is read, and
the refusal lists the nearest threads that it has.

**`Doc.thread` cuts a thread from a size in one call.** It takes the body,
the flat face that the thread starts at, the round edge of that face, the
size, how long the thread is, its clearance on the diameter and whether it is
in a hole. It writes
ordinary nodes over formulas of those, and assertions. Two say that the bar
or the hole has a diameter that the size can be cut in. The others read the
cut body, and fail where the thread asked for is not on it.

```python
from pncad import *

doc = Doc("a stud")
threads, screw = VarName("threads"), VarName("screw")
doc.apply(DocEdit.declare_var(threads, VarDecl.threads(ThreadTable.iso_metric_coarse())))
doc.apply(DocEdit.declare_var(screw, VarDecl.thread_size(threads, "M6")))
radius = doc.parse_formula("screw.diameter / 2")
bar = doc.insert(Node.extrude(doc.insert(Node.profile([circle((0 * mm, 0 * mm), radius)])), 12 * mm))

flat, round_ = SurfaceKind.Plane, SurfaceKind.Cylinder

def top(body):
    """The flat top of `body`, and the round edge of it."""
    built = evaluate(doc)
    ends = built.select_where(body, Selector.of(NamePat.of_kind(EntityKind.Face)), [GeomPred.surface_kind(flat)])
    rims = built.select_where(body, Selector.of(NamePat.of_kind(EntityKind.Edge)), [GeomPred.adjacent_kinds(flat, round_)])
    return ([name for name in names if "End" in name][0] for names in (ends, rims))

stud = doc.thread(bar, *top(bar), screw, length=5 * mm, fit=0.05 * mm, hole=False)

# A nut for it, whose thread is longer than the nut is high. The call above
# named its clearance `screw_fit`.
fit = doc.parse_formula("screw_fit")
drilled = doc.parse_formula("(screw.diameter - screw.pitch + screw_fit) / 2")
square = rectangle((0 * mm, 0 * mm), 13 * mm, 13 * mm)
plate = doc.insert(Node.extrude(doc.insert(Node.profile([square, circle((0 * mm, 0 * mm), drilled)])), 5 * mm))
nut = doc.thread(plate, *top(plate), screw, length=6 * mm, fit=fit, hole=True)
```

Make `screw` an M8 and the bar, the thread and its clearance all follow.
A threaded hole is the same call with `hole=True`. Drill it a diameter less a
pitch wide, and the clearance on top, as here: without the clearance, a hole
for a small thread is narrower than the thread leaves it, and the first
assertion says so. A thread through a part is written longer
than the part, so that no end of it lies in a face.

A shank's thread with no clearance is refused, so write a small one, such as
the 0.05 mm here (*Not yet*:
`work/newverbs/a-cylinder-as-wide-as-a-threads-crest-refuses.md`).

**The depth of a tapped hole is not caught.** If the tap is moved and still
crosses the face that the hole opens in, every assertion holds, whether it
went too shallow or too deep. A shank's length is checked. A tapped hole
also needs a tolerance of 1e-8 m or finer, and the default is 1e-9: at 1e-7
its cut is refused, in every size of the table
(`work/newverbs/a-tapped-hole-refuses-at-a-tolerance-coarser-than-1e-8.md`).

## 4. The rest of the documentation

| Page | What it is for |
|---|---|
| `docs/guide/examples.md` | every demo, by what it shows. Find the one nearest your problem |
| `docs/guide/fail-loud.md` | the refusals, and how to read one |
| `docs/guide/selecting.md` | naming and selecting faces and edges |
| `docs/guide/meshing.md` | meshes, the cross-check in Python, and STL |
| `docs/guide/assembly.md` | parts, instances, mates, and the check for overlaps |
| `docs/guide/north-star-audit.md` | what cannot be written from Python yet |
| `docs/LIBRARY-DESIGN.md` | why the library has this shape |
| `docs/PATHS-DESIGN.md` | the whole of the path algebra |
| `docs/DESIGN.md` | the kernel's design contract |
