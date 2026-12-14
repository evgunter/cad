# The pncad guide

`pncad` is a B-rep CAD kernel: you author exact solids, ask them
questions, and export them. It is a library first — everything below
runs headless, from Rust or from Python, with no GUI in the loop.

What makes this kernel different from a modelling toolkit you may
have used before is that **it refuses**. When two faces coincide and
you have not said they coincide, when a fillet has no corner to sit
in, when a profile crosses itself — the kernel does not guess, repair,
or quietly produce something plausible. It returns a typed error
naming what it would have had to assume. That behaviour is the
product, not a rough edge; the fail-loud tour documents it as such.

Everything in this guide is executed. Rust blocks are doctests
(`cargo test --doc -p pncad`), Python blocks are run by
`crates/pncad-py/tests/test_guide.py`, which reads this very file.

## 1. Quickstart

### 1.1 What you are installing

One Rust crate, `pncad`, is the whole authoring surface: it
re-exports every kernel crate as a module and offers a curated
`prelude`. You never need a second dependency, including for the
payload types inside error enums.

The Python package is the same kernel behind PyO3 bindings. It speaks
the *document* layer — nodes, edits, evaluation — rather than
wrapping the Rust authoring calls one for one. Section 2.8 shows why
that is a deliberate design choice and not a shortfall.

Nothing is published to crates.io or PyPI yet, because the project
has no name to publish under: **`pncad` is a placeholder** (design
question Q9). The crate, the Python module and the prose all say
`pncad` today and will be renamed together when the real name is
chosen; the placeholder is deliberately greppable. Build from source.

### 1.2 Rust: build, and a first model in a dozen lines

```console
$ git clone <this repo> && cd cad
$ cargo build
$ cargo test --doc -p pncad      # runs every Rust block in this guide
```

To depend on it from your own crate, point at the façade and nothing
else:

```toml
[dependencies]
pncad = { path = "…/crates/pncad" }
```

A first solid — an 80 × 40 × 8 mm plate, validated, measured:

```
use pncad::prelude::*;

let tol = Tol::witness();
let mm = |v: f64| (v * MM).meters();
let rect: ClosedLoop<f64> = Open
    .at(p2(mm(0.0), mm(0.0)))
    .line_to(p2(mm(80.0), mm(0.0)), tol)?
    .line_to(p2(mm(80.0), mm(40.0)), tol)?
    .line_to(p2(mm(0.0), mm(40.0)), tol)?
    .line_to(Start, tol)?;
let profile = validated(SketchPlane::<f64>::xy(), vec![rect.into()], tol)?;
let plate = extrude(&profile, Extrusion::Distance { depth: real(mm(8.0)), side: ExtrudeSide::Along }, tol)?.body;
validate_closed(&plate).expect("a closed solid");
// The extrude finishes its result (tier 3, once, at rest), and the
// measurement reads a finished body.
let props = mass_properties(&plate, tol, Settle::Resolution(Length::from_meters(1e-6)).within(Budget::readings(4096.0)))?.met()?;
assert!((props.volume - 2.56e-5).abs() < 1e-18);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Lengths are plain `f64` in **canonical metres** at the kernel seam.
The `quantity` layer (`MM`, `CM`, `M`, `IN`, `DEG`, `RAD`) is there
when you want the units visible, as above; `25.0 * MM` builds a
`Length` and `.meters()` unwraps it. The kernel never sees a unit —
it sees metres.

The first line is the one that needs explaining. `Tol::witness()`
commits this process's tolerance ε — one value per run, never changed
after, the thing that decides what "coincident" means — and hands back
a witness that it is committed. Every call that *decides* something
takes it, which is why it appears so often below.

`Tol` is zero-sized and has exactly one inhabitant, so passing it
costs nothing at runtime and cannot introduce a second ε: it carries
the right to read the run's tolerance, never a copy of the value. Read
it as punctuation rather than an argument — its job is to make a
signature say whether the answer depends on ε. The operations that
*don't* take one, like `validate_closed` above, are telling you
something: they are exact, and no tolerance can change their answer.

Configure ε per run with `CAD_TOLERANCE_EPS`, or state it in code
with `Tolerance::init` before the first witness. `pncad::tolerance`
reports what a run committed to and where the value came from.

### 1.3 Python: build (maturin), and a first model in ten lines

The bindings are a PyO3 extension module. With `maturin` available in
a virtualenv:

```console
$ python3 -m venv .venv && . .venv/bin/activate
$ pip install maturin
$ maturin develop -m crates/pncad-py/Cargo.toml --features extension-module
```

If the box has no `pip`, build the cdylib and stage it by hand. The
repo's own runner does exactly this, and it is also the quickest way
to run the Python suites:

```console
$ ./crates/pncad-py/run-python-tests.sh          # builds, stages, runs the tests
$ PYTHONPATH=target/python-stage python3 crates/pncad-py/examples/bracket.py
```

The same plate, in Python:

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

Here `25 * mm` builds a typed `Length`. Dimensions are checked: `25 *
mm + 90 * deg` is a `QuantityOpMismatch`, not a number.

A dimensioned slot takes a `Formula`, and `Formula.length_in(8, mm)` is how
an authored number reaches one: the value and the unit it was written
in, so the recipe reads back `8 mm` rather than the canonical
`0.008 m`. It is exactly
`Formula.length_in(8, mm)` — the two doors
underneath, which are what you reach for when the `WrittenLength` is
already in hand. `Formula.angle_in(90, deg)` is the angle mirror, and
`Formula.literal(width / 2)` is the door for a value you COMPUTED, which
stores the canonical row because there is no notation to keep.

### 1.4 Where to go next

- Section 2 is the canonical journey, end to end, in both languages.
- Section 3 is parametric modelling — the document layer proper.
- Section 4 indexes the companion pages — the worked-example corpus,
  the refusal vocabulary, selecting entities, meshing, assemblies —
  and is the only list of them, so that it cannot drift from a second
  copy up here.

If you are here because something already refused and you want to read
the error rather than the journey, skip to `docs/guide/fail-loud.md`.

## 2. The canonical journey

Every demo in `demos/tour` runs the same ladder, and it is the ladder
this section teaches — it is the shape of *using* this kernel:

> **author → validate → measure → tessellate → cross-check → export**

The tour's `run_body` (`demos/tour/src/lib.rs`) is that ladder
written once and applied to every scene. Nothing about it is
demo-specific; your own program should look like it.

Two properties of the ladder are worth naming before we walk it.
First, **the validation tiers are the journey, not a debug mode** —
you run them, in order, on the way to your answer. Second, **the
cross-check is not optional decoration**: the exact B-rep measure and
the tessellated mesh are computed by independent code paths, and
comparing them is how you find out that one of them is wrong.

An **assembly** runs this same ladder — on its *product*, the body
its product slot reads (`Doc.set_product`) — with two rungs of its own
in front:
solving the mates for where each instance sits, and the at-rest gate
that certifies the parts really meet as the mates declare.
`docs/guide/assembly.md` is those two rungs, and the workspace store
the parts come from.

### 2.1 The worked example

The bracket: a base plate, an upright web standing on it, and a
lightening pocket entering from below and stopping inside the
material. Three boxes, a union and a subtract.

| part | x (mm) | y (mm) | z (mm) |
|---|---|---|---|
| base plate | 0 … 80 | 0 … 40 | 0 … 8 |
| upright web | 36 … 44 | 5 … 35 | 8 … 34 |
| pocket (subtracted) | 8 … 28 | 10 … 30 | 0 … 5 |

The web stands flush on the plate's top, and the pocket's floor is
flush with the plate's bottom. Where two faces meet on one plane the
kernel decides it from their margins — "these two planes are one
plane" within the tolerance — and glues them; it
records each such decision so the document can say which ones its
construction proves (the `unproven-coincidence` lint). Two faces whose
planes lie apart inside the tolerance's ambiguity band — too far to
call one plane, too near to call two — are a sliver, and refuse: the
fail-loud tour returns to this.

`crates/pncad-py/examples/bracket.py` builds this model with one
addition the table cannot hold: since the PATHS lattice crossed to
Python, its base plate carries a 6 mm round at each of its four
corners, authored as fillets rather than as a rounded outline. The
extents, the web and the pocket are these ones, so the two languages
below are building one solid, and the plate's own closed form is the
only number that differs.

### 2.2 Author

Profiles are closed loops on a sketch plane, and there is one way to
say one: the PATHS algebra, where you walk the outline and the type
system tracks what the tip has bound. (Raw `ProfileLoop` vertex tables
are kernel vocabulary and not part of this surface — Ev's ruling on
#413. The lattice is not merely the nicer spelling; it is the one that
classifies each junction as you author it, so a corner that is
accidentally tangent or reversed refuses here rather than at
`validate`.)

```
use pncad::prelude::*;

let tol = Tol::witness();
// The algebra: open at a point, walk the legs, close at the seam.
let mm = |v: f64| (v * MM).meters();
let outline: ConstructedLoop<f64> = Open
    .at(p2(mm(0.0), mm(0.0)))
    .line_to(p2(mm(80.0), mm(0.0)), tol)?
    .line_to(p2(mm(80.0), mm(40.0)), tol)?
    .line_to(p2(mm(0.0), mm(40.0)), tol)?
    .line_to(Start, tol)?
    .into();
assert_eq!(outline.vertices().len(), 4);
# Ok::<(), pncad::profile::PathError<f64>>(())
```

`line_to(Start)` closes the loop, and closing is where both of the
seam's junction checks run with the incoming and outgoing directions
finally known. The payoff is that a corner which is accidentally
tangent — the classic silent-bad-geometry case — refuses *at
authoring time*, before validation ever sees the profile.

The algebra also builds what a polygon cannot. An intended round is
constructive, never a flag you set:

```
use pncad::prelude::*;

let tol = Tol::witness();
let mm = |v: f64| (v * MM).meters();
let rounded: ConstructedLoop<f64> = Open
    .at(p2(mm(0.0), mm(0.0)))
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
# Ok::<(), pncad::profile::PathError<f64>>(())
```

That block repays a careful read, because it encodes the algebra's
central idea. **The rounded corner is never authored.** You give the
two rays that would have met there — the departure ray before the
fillet, the arrival ray after it — and the arc is fitted to their
*virtual* intersection, trimming both. There is no moment at which
the sharp point (40, 30) exists and is then removed, so "author a
corner, then fillet it away" is not a thing you can say. Two parallel
rays have no corner to round, and that refuses as
`NoCornerForFillet { reason: TurnWithinTolerance { .. } }`, carrying
the turn's sine and the length it was levered by.

Nowhere in this repo does a demo hand-write a tangency flag. Tangency
arrives by construction, and the kernel *verifies* every declaration
rather than trusting it — a contradicted one is
`TangencyContradicted`, not a warning.

**The same two loops, in Python.** One semantics, two host languages:
the lattice binds state for state, so the chain reads verb for verb,
and the states are distinct classes exposing only their legal
continuations — a double director or a leading `.fillet` is an
`AttributeError`, and under `ty` a static error, because the method
is not there to call.

```python
from pncad import Open, Start, mm

outline = (
    Open.at((0 * mm, 0 * mm))
    .line_to((80 * mm, 0 * mm))
    .line_to((80 * mm, 40 * mm))
    .line_to((0 * mm, 40 * mm))
    .line_to(Start)
)
assert outline.vertex_count == 4

rounded = (
    Open.at((0 * mm, 0 * mm))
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
    Open.at((0 * mm, 0 * mm)).line_to((40 * mm, 0 * mm)).angle(0 * pncad.deg)
except pncad.PathError as refused:
    assert refused.variant == "junction_turn_within_tolerance"
else:
    raise AssertionError("an accidentally tangent corner must refuse")

# The lattice is the type: a plain point has no incoming tangent to
# inherit, so `.tangent()` is not a method it has.
assert not hasattr(Open.at((0 * mm, 0 * mm)), "tangent")
```

A closed loop becomes a document node with `Node.profile`, which is
built from the loop's RECORDED program — the same verbs, the same
authored numbers — so what Python wrote and what the document replays
are one program:

```python
import math

from pncad import Doc, Formula, Node, Open, Start, evaluate, mm, Settle, m

rounded = (
    Open.at((0 * mm, 0 * mm))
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

**Corners between a line and a CIRCLE.** A fillet's two sides do not
have to be straight, and a side that rides a carrier is authored in
the SAME act as the fillet: `arc_fillet(spec, r)` gives the corner an
arc INCOMING side, `fillet_arc(r, spec)` gives it an arc ARRIVAL, and
`arc_fillet_arc(spec, r, spec2)` does both. The spec is the binding
mode: `Center { c, winding, p }` names the centre, the travel sense
and the anchor, so the tangent there is derived rather than authored.
A straight side stays straight, bound by the ordinary `.at(p)` and
`.toward(dx, dy)`. Either way the corner is never written down; it is
the ray-meets-circle intersection, and the gates discard the root the
author's two anchors do not bracket.

```
use pncad::prelude::*;

let tol = Tol::witness();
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
# Ok::<(), pncad::profile::PathError<f64>>(())
```

The circle meets `y = 3` at `(±4, 3)`, and only one of those is the
corner the author meant: the arrival is anchored at `(0, 3)` heading
west, so it came from `(4, 3)` and never from `(−4, 3)`. That is a
gate, not a nearest-point guess — and the same chain says the same
thing in Python:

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

**A profile is 2-D, and a body has no location.** A profile is drawn
on its own xy plane and an extrude runs up its own +z, so a
construction lies in its own coordinates and reads no frame. Where it
stands is a placement's: `doc.place(body, doc.world, bundle)` stands it in
the world by its bundle — `Placed.unmated(values)`, a chain of spins
about the world's axes and the slides along them, each a `MateValue`
written as its author means it (a quarter turn is
`Formula.turn_over(4)`) — and `doc.place(body, doc.space(target),
bundle)` stands it in `target`'s space — which is how a body joins a
boolean with another construction.

Rigidity is **the door's, not yours**, in Python exactly as in Rust.
`Frame.point_at(eye, target, roll)` aims the frame's +z from `eye` at
`target` and keeps only the part of `roll` perpendicular to that aim
as its +y, so a reference leaning 45 degrees into the aim comes back
perpendicular. An aim of zero length, or a reference parallel to it,
raises `FrameError` rather than building a degenerate frame.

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

**Stacked sections make a loft.** `Node.loft(first, then, v_degree)`
skins a solid through two or more section profiles in skin order:
`first`, then each later profile with its STATION — a chain of
`StationMove.slide(axis, by)` and `StationMove.spin(axis, by)` in the
first section's own axes, applied in order, which says where that
section stands relative to the first. The three sections below are the
corpus's `loft_prism`: squares at z = 0 and z = 2 with a trapezoid
between them, whose non-parallel pair means the middle section is
*not* an affine image of the ends, so the four walls are genuinely
curved rather than ruled. The degree is a STRUCTURAL slot, and
`DocEdit.bind_v_degree_param(node, name)` makes it a named number
that one `set_var_value` moves — at degree 1 the same three sections
enclose 8.75 m³ rather than 9.

```python
from pncad import Doc, EvaluationError, Formula, Node, StationMove, evaluate, m, Settle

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
prism = doc.insert(Node.loft(first, then, Formula.count(2)))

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
steep = doc.insert(Node.loft(first, then, Formula.count(3)))
try:
    evaluate(doc).value(steep)
except EvaluationError as refused:
    assert refused.kind == "count_out_of_range"
else:
    raise AssertionError("degree 3 through three sections evaluated")
```

**A profile carried along a path is a sweep.** A path is a PATHS
chain that ends OPEN: `.end()` on a leg end gives the chain, and
`Node.path` makes it a node, drawn on its own xy and read only against
itself. `Node.sweep(profile, path, heading)` carries the profile along
it rigidly. The path's start stands on the profile: its start at the
profile's origin, its start tangent along the profile's +z, and its
left — the side a counterclockwise turn bends toward — along
`heading`, an angle in the profile's plane from its x axis. Each line
leg extrudes the section, each arc revolves it, and a corner turns it
about the corner. The S below is the tour's `s_duct`: a square through
two opposed quarter arcs, whose centroid rides the path, so its volume
is the section's area times the path's length.

```python
import math

from pncad import Doc, EvaluationError, Node, Open, Settle, deg, evaluate, m

doc = Doc()
h, r = 0.25, 2.0
square = doc.insert(Node.polygon([(x * m, y * m) for x, y in ((-h, -h), (h, -h), (h, h), (-h, h))]))
s = (
    Open.at((0 * m, 0 * m))
    .angle(0 * deg)
    .tangent_arc_to((r * m, r * m))          # a quarter turn left
    .tangent()
    .tangent_arc_to((2 * r * m, 2 * r * m))  # and a quarter turn right
    .end()
)
duct = doc.insert(Node.sweep(square, doc.insert(Node.path(s)), 0 * deg))
props = evaluate(doc).value(duct).body().mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met()
assert abs(props.volume - (2 * h) ** 2 * math.pi * r) <= props.volume_pad + 1e-9

# A section centred on a sharp corner reaches across the axis the corner
# turns it about, and the refusal names the corner and the fix.
corner = Open.at((0 * m, 0 * m)).angle(0 * deg).line(2 * m).turn(90 * deg).line(2 * m).end()
bent = doc.insert(Node.sweep(square, doc.insert(Node.path(corner)), 0 * deg))
try:
    evaluate(doc).value(bent)
except EvaluationError as refused:
    assert (refused.kind, refused.inner_kind) == ("path_sweep", "corner")
    assert (refused.place.variant, refused.place.index) == ("corner_after", 0)
else:
    raise AssertionError("a section across a corner swept")
```

A profile becomes usable by turning it into a body. `validated` is
the one two-call wrapper the façade adds (`ConstructedProfile::new`
then its `validate`, over the loops the algebra constructed); `extrude`
takes it from there. A loop can also be read as a bare table
(`ProfileLoop`, through `Profile::new`), which gives up what its verbs
made: the directions they drew each segment along are decided again
from its points, and its constructed joints are decided from values.

```
use pncad::prelude::*;

# let tol = Tol::witness();
# type E = Box<dyn std::error::Error>;
fn slab(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Result<AtRestBody<f64>, E> {
    let tol = Tol::witness();
    let rect: ClosedLoop<f64> = Open
        .at(p2(x.0, y.0))
        .line_to(p2(x.1, y.0), tol)?
        .line_to(p2(x.1, y.1), tol)?
        .line_to(p2(x.0, y.1), tol)?
        .line_to(Start, tol)?;
    let plane = SketchPlane::from_frame(RigidMotion::axes_xy(p3(0.0, 0.0, z.0)));
    let profile = validated(plane, vec![rect.into()], tol)?;
    // The boolean takes finished bodies, and the extrude finishes its
    // result at its own end (the at-rest gate, tier 3).
    Ok(extrude(&profile, Extrusion::Distance { depth: real(z.1 - z.0), side: ExtrudeSide::Along }, tol)?.body)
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

`union` and `subtract` take finished bodies (`AtRestBody`): every door
finishes its own result once (the at-rest gate, tier 3), so a sweep's
body and a boolean's result go straight into the next operation. (At
the box scalars, `Interval` and `Sym`, a sweep's result is tier 2 alone,
`AtRestPolicy::leaf`, and `topo::take` finishes it for the next
operation.) They return a `BooleanResult`, which is `Empty` or
a `BooleanBody`. That is the first fail-loud habit to build: an empty
result is a *value*, not an error and not a crash, and you say what
you expect. The `kind` field records how the result came to be —
`Seamed` here, meaning the boundaries genuinely intersected and the
seam was joined and zipped.

### 2.3 Validate — the tier ladder IS the journey

Three gates, each strictly stronger than the last, each returning
`Result<(), Vec<ValidationError>>` — a *vector*, because a broken
body usually has more than one thing wrong with it and reporting the
first one wastes your time.

```
use pncad::prelude::*;
# let tol = Tol::witness();
# type E = Box<dyn std::error::Error>;
# fn slab(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Result<AtRestBody<f64>, E> {
#     let tol = Tol::witness();
#     let rect: ClosedLoop<f64> = Open
#         .at(p2(x.0, y.0))
#         .line_to(p2(x.1, y.0), tol)?
#         .line_to(p2(x.1, y.1), tol)?
#         .line_to(p2(x.0, y.1), tol)?
#         .line_to(Start, tol)?;
#     let plane = SketchPlane::from_frame(RigidMotion::axes_xy(p3(0.0, 0.0, z.0)));
#     Ok(extrude(&validated(plane, vec![rect.into()], tol)?, Extrusion::Distance { depth: real(z.1 - z.0), side: ExtrudeSide::Along }, tol)?.body)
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

- **Tier 1, `validate`** — structural. Every half-edge has its mate,
  every loop closes, the arena is internally consistent.
- **Tier 2, `validate_closed`** — a closed solid: no empty loops, no
  valence-1 struts, shells connected. It runs tier 1 first.
- **Tier 3, `validate_geometric`** — geometry: faces don't
  self-intersect, orientation agrees with the computed volume, and so
  on. It runs tier 2 first.
- **Tier 3′, `validate_pseudomanifold(body, contacts)`** — tier 3 for
  a body that legitimately touches itself, checked against the
  contact records the boolean pipeline carried into the result.

The 3-versus-3′ choice is mechanical, and the tour makes it the same
way you should: **if the value came from a boolean, gate it at 3′
with that operation's own `contacts`; otherwise gate it at 3.** A
body from `split` carries no contacts, so it takes plain tier 3.

All four rungs are bound in Python as methods on `Body`, and the
fourth takes **no** contacts argument there: a Python `Body` carries
the contact records its own producer minted for it, so
`body.validate_pseudomanifold()` certifies against those and the
choice above is already made. An `assemble`d at-rest body arrives
with its mates' records and the records its gather made of every
other touch between copies, and passes over its seats; `product`,
which gathers the same solids and carries no records, reports every
seat as an unrecorded contact.

```
use pncad::prelude::*;
# let tol = Tol::witness();
# type E = Box<dyn std::error::Error>;
# fn slab(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Result<AtRestBody<f64>, E> {
#     let tol = Tol::witness();
#     let rect: ClosedLoop<f64> = Open
#         .at(p2(x.0, y.0))
#         .line_to(p2(x.1, y.0), tol)?
#         .line_to(p2(x.1, y.1), tol)?
#         .line_to(p2(x.0, y.1), tol)?
#         .line_to(Start, tol)?;
#     let plane = SketchPlane::from_frame(RigidMotion::axes_xy(p3(0.0, 0.0, z.0)));
#     Ok(extrude(&validated(plane, vec![rect.into()], tol)?, Extrusion::Distance { depth: real(z.1 - z.0), side: ExtrudeSide::Along }, tol)?.body)
# }
# let mm = |v: f64| (v * MM).meters();
# let base = slab((mm(0.0), mm(80.0)), (mm(0.0), mm(40.0)), (mm(0.0), mm(8.0)))?;
// A body with no declared contacts: the two gates agree.
validate_geometric(&base, tol).expect("tier 3 on a plain extrusion");
validate_pseudomanifold(&base, &ContactRecords::default(), tol)
    .expect("3′ on an empty-contact body is tier 3 plus a census");
# Ok::<(), E>(())
```

### 2.4 Measure — mass properties and their pads

`mass_properties` integrates over the exact B-rep — the divergence
theorem on the real surfaces, not on a mesh. It reads a finished body
(`&AtRestBody`): every door's result is one already — a Boolean's
(`BooleanBody::body`), a split's sides, and a sweep's body, as `slab`
returns it:

```
use pncad::prelude::*;
# let tol = Tol::witness();
# type E = Box<dyn std::error::Error>;
# fn slab(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Result<AtRestBody<f64>, E> {
#     let tol = Tol::witness();
#     let rect: ClosedLoop<f64> = Open
#         .at(p2(x.0, y.0))
#         .line_to(p2(x.1, y.0), tol)?
#         .line_to(p2(x.1, y.1), tol)?
#         .line_to(p2(x.0, y.1), tol)?
#         .line_to(Start, tol)?;
#     let plane = SketchPlane::from_frame(RigidMotion::axes_xy(p3(0.0, 0.0, z.0)));
#     Ok(extrude(&validated(plane, vec![rect.into()], tol)?, Extrusion::Distance { depth: real(z.1 - z.0), side: ExtrudeSide::Along }, tol)?.body)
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

The **pads** are the part people miss. Where a face needs a
quadrature, `volume` and `surface_area` are the midpoints of
*certified enclosures*, and `volume_pad`/`area_pad` are their
half-widths: a curved *cut* face contributes a certified quadrature
bracket and widens the pad. Planar and other closed-form faces
contribute their closed form, evaluated in floating point, and no pad.
So a pad of `0.0` means every face had a closed form, not that the
value is exact, and the true value lies within `volume ± volume_pad`
up to the floating-point rounding of the closed forms and their sum,
which the pad does not state. That rounding is a few ulps for a body
whose surfaces are stated about the body. It is more for a face whose
surface is stated through a point far from it, a plane through a
point kilometres away for instance. A nonzero pad is the kernel
telling you how much its quadrature does not know, and a program that
cares about a tolerance should read it rather than assume it.

**A measurement states what it asks, and what it may spend.** There is
no default: every call passes a question, a `Settle` and the `Budget` it
may spend answering it (`settle.within(Budget::readings(k))`; in Python,
`settle.within(k)`). The budget is `k` times the work of reading the
measured surface once, the reading included, so `k` is at least one; the
measurement refines where its enclosure is widest until the question
resolves, refinement stops paying, or the budget runs out. A program
that wants the number passes a resolution, `Settle::Resolution(len)`,
the mean boundary displacement the enclosure may span over the measured
surface as a whole — never finer than ε, which is the most the model
defines a measure to. A program that decides something passes the
question itself: `Settle::Sign`, `Settle::AtMost` or `Settle::AtLeast`
against a bound, or `Settle::Contains`. The answer is a
`MassMeasurement`: the enclosure, and why it stopped (`Stop::Met` where
the surface met the resolution, `Stop::Settled(verdict)` where a
question decided, `Stop::Wall` where the budget ran out, and
`Stop::Floor` or `Stop::Band` where it stopped short otherwise). A
resolution the quadrature cannot reach is not a refusal: the enclosure
is the bracket it reached, and the stop says so. So a program that reads
the volume as a number reads it through `met()`, which answers the
enclosure where the resolution was met and a typed `Unmet` (in Python,
`ValidationError` with `measure_refusal == "unmet"`) where it was not; a
program that wants the bracket reads `enclosure` and its `stop`. A
question still undecided where it can refine no further is the refusal:
`Undecided`, carrying the bracket it reached (in Python,
`measure_refusal == "undecided"` with `volume` and `stop`).

**Choosing `k`.** Each step of the walk refines the units whose next
round buys the most width for its work, about doubling what the
question has spent, and it takes all the units of one yield or none of
them. A surface whose cells are alike (a cylinder's, a regular patch's)
has one yield across all of them, so its next round costs a whole
round of the surface at once, several readings' worth: at `k` around 4
such a surface refines nothing past its reading, and a budget refines
it in whole rounds or not at all. The examples here pass `4096`, which
reaches a micrometre on the parts they build; a resolution or a
decision the budget cannot reach answers `Stop::Wall` with the bracket
it reached, so a program that sees one can raise `k` and ask again. A
continuation (`AtRestBody::measure`, `SignCertificate::measure`, every
Python door) is a new question on a surface the gate already read: its
budget is spent past the rounds already run, so there `k = 1` already
buys a reading's worth of refinement.

**Gating and then measuring pays for one quadrature, not two — if you
ask for it that way.** `mass_properties` reads a finished body, and
tier 3's orientation check *is* a certified quadrature over the same
body at the same band, so finishing a body and then calling
`mass_properties` runs the expensive part twice.
`validate_geometric_certificate` hands back the certificate the gate
decided on, and `SignCertificate::measure` continues that same
quadrature under your predicate, reusing every round already paid for.
Python's `body.mass_properties(question)` is that one call (so is
`body.validate_geometric_measured(question)`): a body tier 3 refuses
raises the gate's `ValidationError` there instead of being measured.

### 2.5 Tessellate

Tessellation is a separate, explicit step with its own budget. The
chordal parameter is a **distance in metres** — the maximum the mesh
may deviate from the true surface — and it is deliberately *not* the
kernel's ε. Meshing precision is a display decision; ε is a modelling
decision.

```
use pncad::prelude::*;
# let tol = Tol::witness();
# type E = Box<dyn std::error::Error>;
# fn slab(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Result<AtRestBody<f64>, E> {
#     let tol = Tol::witness();
#     let rect: ClosedLoop<f64> = Open
#         .at(p2(x.0, y.0))
#         .line_to(p2(x.1, y.0), tol)?
#         .line_to(p2(x.1, y.1), tol)?
#         .line_to(p2(x.0, y.1), tol)?
#         .line_to(Start, tol)?;
#     let plane = SketchPlane::from_frame(RigidMotion::axes_xy(p3(0.0, 0.0, z.0)));
#     Ok(extrude(&validated(plane, vec![rect.into()], tol)?, Extrusion::Distance { depth: real(z.1 - z.0), side: ExtrudeSide::Along }, tol)?.body)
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

The mesh keeps a patch per face and a polyline per edge, and adjacent
faces share position indices along their common boundary — so the
triangle set of a closed body is watertight by construction, not by
a repair pass.

### 2.6 Cross-check

Two independent computations of the same quantity, compared. This is
the step that earns trust in both of them:

```
use pncad::prelude::*;
use pncad::mesh::validate::{check_mesh, signed_volume, triangle_count};
# let tol = Tol::witness();
# type E = Box<dyn std::error::Error>;
# fn slab(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Result<AtRestBody<f64>, E> {
#     let tol = Tol::witness();
#     let rect: ClosedLoop<f64> = Open
#         .at(p2(x.0, y.0))
#         .line_to(p2(x.1, y.0), tol)?
#         .line_to(p2(x.1, y.1), tol)?
#         .line_to(p2(x.0, y.1), tol)?
#         .line_to(Start, tol)?;
#     let plane = SketchPlane::from_frame(RigidMotion::axes_xy(p3(0.0, 0.0, z.0)));
#     Ok(extrude(&validated(plane, vec![rect.into()], tol)?, Extrusion::Distance { depth: real(z.1 - z.0), side: ExtrudeSide::Along }, tol)?.body)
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

STEP (AP214) for exchange, STL for the mesh:

```
use pncad::prelude::*;
use pncad::step_import::StepImport;
# let tol = Tol::witness();
# type E = Box<dyn std::error::Error>;
# fn slab(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Result<AtRestBody<f64>, E> {
#     let tol = Tol::witness();
#     let rect: ClosedLoop<f64> = Open
#         .at(p2(x.0, y.0))
#         .line_to(p2(x.1, y.0), tol)?
#         .line_to(p2(x.1, y.1), tol)?
#         .line_to(p2(x.0, y.1), tol)?
#         .line_to(Start, tol)?;
#     let plane = SketchPlane::from_frame(RigidMotion::axes_xy(p3(0.0, 0.0, z.0)));
#     Ok(extrude(&validated(plane, vec![rect.into()], tol)?, Extrusion::Distance { depth: real(z.1 - z.0), side: ExtrudeSide::Along }, tol)?.body)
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

That round-trip is the habit to copy. An export that writes bytes
proves nothing; an export that re-imports to the same volume proves
the geometry survived.

`step_string` takes a finished body (`AtRestBody`), so a body the
at-rest gate refuses never reaches the writer. Past the gate, STEP
export is one of the few places the kernel refuses for a reason you
should *expect* rather than fix: `UnsupportedSurface` and
`UnsupportedCurve` mean the AP214 writer has no representation for a
surface or a curve the modeller can build. A solid with cavities is
not one of them: it leaves as one `BREP_WITH_VOIDS` and re-imports as
one solid with the same cavities.
The tour's bodies reach neither refusal, and it panics on any refusal
at all.

### 2.8 The same journey in Python

Python does not mirror the Rust calls above. It speaks the **document
layer**: you insert nodes describing what to build, evaluate the
document, and read typed values out. This is deliberate (LIBRARY-DESIGN
§L3) — the document layer is the single API surface shared by the
GUI, macro recording, and the bindings, so a Python script is a
recipe that persists, replays, and undoes, rather than a pile of
opaque kernel calls.

The same bracket, the same numbers:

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

Two differences from the Rust walk are real and worth stating plainly
rather than hiding:

- **`evaluate` is total.** It never raises. Every node either has a
  value or has failed, and you ask with `succeeded(node)`. Reading
  the value of a failed node is what raises — an `EvaluationError`
  carrying `reason`, `node`, and, for a node poisoned by an upstream
  failure, the `through` node that actually broke. Failure does not
  propagate as an exception up your call stack; it sits in the result
  DAG where you can inspect all of it at once.
- **Tessellation is a `Body` method.** The free `tessellate` above is
  `body.tessellate(chordal)` here, beside `mass_properties` and the
  validators, and δ crosses as a `Length` because it is a distance.
  The mesh cross-check that follows is not a second reading of the
  kernel: `mesh::validate`'s helpers are not bound, so the Python
  ladder's step 5 is a sum the CALLER writes over the mesh's own
  triangles — which is what makes agreeing with the exact measure
  evidence rather than a tautology. `docs/guide/meshing.md` is the
  page for it.

Steps 2.5 and 2.6 finish the same way. The mesh crosses with its
shared position buffer and its per-face patches intact, so both of
the ladder's claims are checkable from Python — closure on INDICES,
volume on the triangles:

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

This body is all planar, so its triangulation is exact and the two
measures agree at rounding level. On a curved body they differ by the
budget, and the difference shrinks with it — `docs/guide/meshing.md`
runs that convergence.

Python's document also saves and loads bit-identically:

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

Bit-identity is a real guarantee, not a hope: the kernel uses pure
libm and a fixed evaluation order (design decision D9), so the same
document replays to the same bits.

### A profile with holes

A profile is a list of loops: the outer boundary first, then the
holes. This is the same `ProfileProgram.loops` the Rust side fills,
so the two languages say one thing — Rust hands `validated` a
`Vec<ConstructedLoop>`, Python hands `Node.profile` a list.

Nothing about the loop SET is checked at the boundary. Which loop is
outer, whether the holes nest, whether two loops cross — that is
validation's work, and it reaches Python as a typed refusal
at `insert`, not as a guess.

```python
import math

from pncad import Doc, EvaluationError, Formula, Node, Open, Start, circle, evaluate, m, Settle

# The tour's `plate` stop: a 6 x 3 slab, 0.6 deep, with two holes.
outer = (
    Open.at((-3 * m, -1.5 * m))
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

# Two disjoint circles are not an outline and its hole. The kernel
# says so when the profile evaluates; neither the binding nor the edit
# door, which reads no value, pre-empts it.
other = Doc()
pair = other.insert(
    Node.profile(
        [circle((0 * m, 0 * m), 1 * m), circle((5 * m, 0 * m), 1 * m)],
    )
)
try:
    evaluate(other).value(pair)
    raise AssertionError("that profile should not have validated")
except EvaluationError as refusal:
    assert refusal.kind == "profile"
```

### Filleting edges you name

A fillet blends a SELECTION of a body's edges, and the selection is
stable names — not indices, not "all of them". There is no
every-edge spelling on purpose: a selection is a COMMITMENT, and a
live "all" would silently grow the day an upstream edit adds an edge.

So you materialize the names you want off an evaluation, and store
what you got. `Evaluation.all_edges(node)` is the whole-body
materializer (with `all_faces`, `all_vertices` and `all_bodies`
beside it), and the strings it answers with are carried to
`Node.fillet` unread. Rust says the same thing with
`editor_core::all_edges` and `Node::fillet`.

**A name is an opaque identifier.** It is the name's own serde
encoding — the same value a saved document carries, modulo the
whitespace `save` pretty-prints with — but its internal structure is
NOT API: it may change without notice, so the supported operations
are equality, ordering, storage, and handing it back. Narrowing a
materialized set is a SELECTOR's job: `Evaluation.select` and
`Evaluation.select_where`, the same doors Rust narrows with — the
next section runs them.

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

`all_edges` answers a whole kind, and on a boolean output that is
more than one blend wants. The narrowing language is the same one
Rust's selector section speaks, crossed verb for verb:
`Evaluation.select` materializes by role-path SHAPE (`Selector`, a
union of `NamePat`s — which op minted the entity, which role, which
side), and `Evaluation.select_where` filters the survivors by
GEOMETRY (`GeomPred` atoms: carrier kind, adjacent-surface kinds,
plane-relative distance, in conjunction). Both answer in the same
opaque alphabet the materializers speak, ready for `Node.fillet`
unread — narrowing happens through the doors, never by parsing a
name.

The scene below is the composed die's shape in miniature: a cube
with one spherical pip cut into its top face, then ONE fillet whose
selection is said twice geometrically — the box edges by carrier
kind, the pip rim by the plane/sphere pair across it. What is NOT
selected is the point: the cavity's meridian seam is sphere on BOTH
sides (no dihedral wedge — a fillet would leave it as it is), and it
matches neither filter, so the exclusion falls out of
the geometry.

```python
import math

from pncad import (
    Bulge,
    Coord,
    CurveKind,
    Doc,
    EntityKind,
    Formula,
    GeomPred,
    MateValue,
    NamePat,
    Node,
    Open,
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
    Open.at((0 * m, -R * m))
    .arc_to(Bulge((R * m, 0 * m), math.tan(math.pi / 8)))
    .tangent()
    .tangent_arc_to((0 * m, R * m))
    .line_to(Start)
)
# The axis of revolution is written in the profile's own two
# coordinates — a point and a heading the revolve itself holds: its +y
# through (0, 0), a quarter turn from its x. An axis written in the
# profile's plane cannot leave the plane it turns.
axis = (
    (Formula.length_in(0, m), Formula.length_in(0, m)),
    Formula.turn_over(4),
)
ball = doc.insert(Node.revolve(doc.insert(Node.profile(half)), *axis, Formula.angle_in(2 * math.pi, rad)))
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

### Chamfering the same edges: fillet's twin

A chamfer takes the selection a fillet takes — edge names as opaque
text, materialized off an evaluation and FROZEN into the recipe — so
everything the fillet step said about naming holds here word for word.
`Node.chamfer(target, distance, selection)` is the door, and Rust
spells it `Node::chamfer`.

Two things differ, and they are the whole difference. **`distance` is
a SETBACK, not a radius**: it is measured along each support away from
the edge, so a chamfer of the same number as a fillet cuts the corner
the rolling ball would ride around and takes more material.  And **both
supports must be planes** — an edge between curved faces refuses typed
at `evaluate` rather than being blended some other way, in the
chamfer's own word (`chamfer`), not the fillet's: one ladder, but the
tag says which verb asked.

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
below = body.mass_properties(Settle.at_most(rounded.volume - rounded.volume_pad).within(4096.0))
assert below.verdict is True

# The result is a NODE, so its faces are named and a downstream
# selection can reach them: 6 supports, 12 strips, 8 corner patches.
assert len(ev.all_faces(flat)) == 26
```

### Tubes: a ring from its intent, and the same ring with a wall

A tube is authored from what you MEAN by it, not from a section
profile you sweep yourself. `Node.tube(major_radius, window,
minor_radius)` takes three things, in the ring's own coordinates — its
centre the origin, its section turning about its own z, the window's
angles measured from its own +x (a placement stands it elsewhere):
`major_radius` is the centre-line radius, `minor_radius` the section's;
and `window` is `TubeWindow.full()` for the whole ring or
`TubeWindow.arc(t0, t1)` for an elbow of it. Every number is STORED
rather than reconstructed, so what you wrote is what comes back out.

There is no wall argument. **A tube with a wall is `Node.hollow_tube`,
a different node kind**, and its `wall` is REQUIRED — not an optional
argument on one door, because a solid ring and a pipe are different
artifacts and a caller should have to say which one they mean. There
`minor_radius` is the OUTER radius and the bore is
`minor_radius - wall`; a full window closes that bore into a CAVITY,
an arc leaves an open elbow of annular section.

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

### Hollowing a body: shell, with the faces you open named

A shell offsets every face of a body inward by a wall thickness and
inserts the offset boundary as a cavity; the faces you name in `open`
are re-authored as annular RIMS instead, so a box opened at its top
is a cup. `Node.shell(target, thickness, open)` is the door, and
`open` is face names as text exactly as `Node.fillet` takes edge
names — carried, never read, frozen at authoring time.

One thing the blend selection does not have: **`open` is ordered.** A
chart's rim is its FIRST designated face (a plane chart's other faces
merge onto it and the rim's name is that face's), so name first the
face you want to carry the rim's identity. A curved face opens too: a
dome's cap, which wraps round its axis, keeps both of the faces a full
revolve wears it on as the branches of one band, each named for its
own designation. An empty list is the
SEALED hollow — a closed thin solid with a cavity and no rim — which
is legal and not a refusal. And a face is designated together with
every face on its chart: where two faces share one surface, naming one
of them refuses (`shell`, the kernel's partial-chart gate) rather than
silently opening both. (A full revolve's planar cap is ONE face — it
sweeps a planar wall whole.)

```python
from pncad import (
    CapEnd,
    Doc,
    EntityKind,
    EvaluationError,
    Formula,
    NamePat,
    Node,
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
cup = doc.insert(Node.shell(box, Formula.length_in(T, m), top))

# The cavity is (L-2T) x (L-2T) x (L-T): the opened top loses no wall.
body = evaluate(doc).value(cup).body()
body.validate()
inner = L - 2 * T
want = L**3 - inner * inner * (L - T)
assert abs(body.mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume - want) <= 1e-12 * want

# The cup's own vocabulary: one rim (named for the top it replaced)
# and five cavity twins group as the SHELL's; the five outer faces are
# carried through and speak as `From`, a shared group, because
# the tag names the shape and the minting node says which op.
ev = evaluate(doc)
assert len(ev.select(cup, Selector.of(faces.seg(SegPat.tag(SegTag.Rim))))) == 1
assert len(ev.select(cup, Selector.of(faces.seg(SegPat.group(OpGroup.Shell))))) == 6
assert len(ev.select(cup, Selector.of(faces.seg(SegPat.tag(SegTag.From))))) == 5

# A wall that is not a wall is the kernel's refusal, not the binding's.
flat = doc.insert(Node.shell(box, Formula.length_in(0, m), top))
try:
    evaluate(doc).value(flat)
    raise AssertionError("a zero wall should not hollow")
except EvaluationError as refusal:
    assert refusal.kind == "shell"
```

### Naming a role before the body exists

Both doors above took names an evaluation had already answered. That
is the ordinary case, and it has a hole: the first time you author a
recipe there is nothing to select against, and a name you cannot name
is a name you would have to hand-write — the serialized form, field by
field, with no compiler and no door checking any of it.

So a revolve's roles have MINTING doors, the same four `pncad::select`
gives Rust: `band(node, piece)` is the face swept from a meridian
piece (on a full revolve, the whole turn's one face), `band_rim(node, piece)`
is the latitude rim standing at the vertex the piece starts at (on a
full revolve, the whole circle),
`meridian_vertex(end, node, piece)` is that vertex itself, and
`carried(node, read, inner)` is the name a survivor of `node` wears
one op later, carried in through the read `read`. Each answers the
SAME opaque text a materializer answers for that entity, so a
selection authored this way and one selected off an evaluation are the
same bytes.

A piece is the part of the profile one authored step drew: the step,
by the id the document minted for it when the profile was inserted, and
its role in that step. Every authoring call hands back its step's
handle as `.step`, and `doc.piece(profile, loop, h.leg)` spells the
piece that step drew in the loop you state — 0 the outer one, then the
holes in the order the profile describes them — so a hole's band is
spelled exactly like the outer one. A handle's role accessors are its
verb's roles: `.leg` on a leg, `.run_in` and `.arc` on a fillet (and
`.run_out`, the authored arrival arc, on `fillet_arc` and
`arc_fillet_arc`), `.piece(k)` on a `circle`, `circle_split` or
`rectangle`. The straight segment after a fillet is the `.leg` of the
step that draws it. A
piece stays the name of what its step draws whatever later moves the
segment, which is why the doors take it rather than a position. And the text is still
never read or assembled — you name a ROLE, and the door does the rest.

```python
import math

from pncad import (
    Doc,
    EntityKind,
    Formula,
    NamePat,
    Node,
    Open,
    SegPat,
    SegTag,
    Selector,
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
bottom = Open.at((RI * m, 0 * m)).line_to((RO * m, 0 * m))
outer = bottom.line_to((RO * m, H * m))
top = outer.line_to((RI * m, H * m))
section = top.line_to(Start)
profile = doc.insert(Node.profile(section))
ring = doc.insert(
    Node.revolve(
        profile,
        (Formula.length_in(0, m), Formula.length_in(0, m)),
        Formula.turn_over(4),
        Formula.angle_in(2 * math.pi, rad),
    )
)

# The top leg sweeps the top annulus, and its rim stands where the leg
# starts — spelled from the handles the legs returned, with nothing
# evaluated yet. The section has one loop, loop 0.
def piece(leg):
    return doc.piece(profile, 0, leg.step.leg)

cup = doc.insert(Node.shell(doc.output(ring, 0), Formula.length_in(T, m), [band(ring, piece(top))]))
rolled = doc.insert(
    Node.fillet(doc.output(ring, 0), Formula.length_in(T, m), [band_rim(ring, piece(top)), band_rim(ring, piece(section))])
)

ev = evaluate(doc)
ev.value(cup).body().validate()
ev.value(rolled).body().validate()

# The minted names are the evaluation's own: the three bands that
# survived the hollowing wear exactly `carried` of what they were.
faces = NamePat.of_kind(EntityKind.Face)
survivors = ev.select(cup, Selector.of(faces.seg(SegPat.tag(SegTag.From))))
assert sorted(survivors) == sorted(carried(cup, doc.output(ring, 0), band(ring, piece(leg))) for leg in (bottom, outer, section))
```

## 3. Parametric models

Section 2's Rust walk built a solid by calling operations. That is a
fine way to get one solid, but the value is gone the moment the
function returns: nothing recorded what you did, so nothing can
re-do it with a different number.

The **document layer** records it. A document is a DAG of nodes — a
recipe — and `evaluate` turns the recipe into values. Edits are data
(`DocEdit`), so the history is inspectable, persistable, undoable, and
replayable, and evaluation reuses everything an edit did not touch.
This is the same surface the Python bindings and the GUI speak;
there is deliberately only one.

Since the profiles-as-programs switch, **a profile's geometry is a
program too**: the loops are `LoopProgram` values whose coordinates
are `Formula`s, not baked floats. That is what makes a sketch
parametric rather than opaque.

```
use pncad::prelude::*;
use pncad::document::NodeResult;

let tol = Tol::witness();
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
        loops: vec![outline, hole],
        ids: Vec::new(),
        on: None,
    }),
);
doc = next;
let (next, plate) = insert(&doc, Node::Extrude { profile: profile.into(), distance: len(0.5) });
doc = next;

let ev = evaluate::<f64>(&doc, None, &CancelToken::new(), &EvalOptions::default(), tol);
assert_eq!(ev.recomputed, 2); // the profile, the plate
assert_eq!(ev.reused, 0);

// Reach the body the same way the export door does.
let NodeResult::Ok(value) = ev.result(plate).expect("the node is live") else {
    panic!("the plate evaluated");
};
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

Now the parametric part: change one number and rebuild, reusing
everything the change did not reach. `SetParam` replaces the
expression in a named **slot** — never an index, so an edit cannot
silently target the wrong argument when the node changes:

```
use pncad::prelude::*;
# let tol = Tol::witness();
# let len = |v: f64| Formula::literal(v, Dimension::Length).expect("a length");
# let outline = LoopProgram::polygon([(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (0.0, 2.0)]).expect("corners");
# let hole = LoopProgram::Circle { centre: [len(1.0), len(1.0)], radius: len(0.25) };
# let mut doc = Doc::<ProfileProgram>::empty_derived("guide", tol);
# let mut insert = |doc: &Doc<ProfileProgram>, node| {
#     let applied = apply(doc, &DocEdit::InsertNode { node: Box::new(node), fresh: Vec::new() }, tol).expect("applies");
#     (applied.doc, applied.record.minted.expect("minted"))
# };
# let (next, profile) = insert(&doc, Node::Profile(ProfileProgram { loops: vec![outline, hole], ids: Vec::new(), on: None }));
# doc = next;
# let (next, plate) = insert(&doc, Node::Extrude { profile: profile.into(), distance: len(0.5) });
# doc = next;
# let ev = evaluate::<f64>(&doc, None, &CancelToken::new(), &EvalOptions::default(), tol);
// Make the plate twice as thick.
let thicker = apply(&doc, &DocEdit::SetParam {
    node: plate,
    slot: SlotId::Distance,
    value: len(1.0).into(),
    fresh: Vec::new(),
}, tol)?.doc;

// Pass the PRIOR evaluation: the profile is untouched, so its value
// is reused by content key and only the extrude re-runs.
let ev2 = evaluate::<f64>(&thicker, Some(&ev), &CancelToken::new(), &EvalOptions::default(), tol);
assert_eq!(ev2.recomputed, 1);
assert_eq!(ev2.reused, 1);
# Ok::<(), Box<dyn std::error::Error>>(())
```

`recomputed` and `reused` are not statistics for a progress bar —
they are the acceptance counters for incremental recompute, and the
corpus asserts on them. If an edit recomputes more than its
downstream cone, that is a bug with a number attached.

### 3.1 The parametric flagship: `plate_param`

The example above drives geometry by *editing a slot*. The stronger
form is a **named document parameter** that several places reference,
so one edit moves all of them coherently. That is
`crates/editor-core/tests/corpus/plate_param.rs`, and it is the
corpus document to read after this guide: a plate with **two** holes
whose radii are both `Formula::named("hole_r")` — one parameter, two
loops, one edit.

Its acceptance rows (`crates/editor-core/tests/switch_plate_param.rs`)
are worth knowing because they are the four things you want to be
true of a parametric system, stated as tests:

1. Editing `hole_r` produces genuinely new geometry, and the volume
   moves by exactly `2·π·(r₁²−r₀²)·d` — the *derivative* is the claim,
   not merely "the number changed".
2. One parameter drives both holes: the delta is twice a single
   hole's.
3. `hole_r = 0` refuses at replay with `NonpositiveCircleRadius`, and
   the typed error names the loop and the step that failed.
4. `hole_r = 0.8` (holes overlapping each other) refuses at
   *validate* — a different door from the replay one, which is the
   point: two distinct failure modes stay distinguishable.

Note the deliberate asymmetry in row 3: the `DefineVar` edit itself
still applies cleanly. A program that refuses under the current
binding is legal *at rest*; the refusal belongs to replay, not to the
edit.

### 3.2 The flagship, façade-only

Named document parameters were LIB-U10's headline finding: the façade
did not re-export `VarName` or `FreeVar`, so declaring a variable
and `Formula::named` were doors a `pncad`-only consumer could see and not
open, and a `compile_fail` doctest sat here pinning the hole.
R1-PARAMS cured it — both names are curated through `pncad::document`
(and the prelude), so what follows is `plate_param` itself, authored
through the façade alone and executed as this page's doctest. This is
the standing goal's register at work: the gap was named in the
north-star audit rather than worked around, and closing it flips this
section from a pin to a demonstration.

One parameter, referenced by two loops, moved by one edit.
`VarName::from_static` takes a name written in source; a name that
arrives as text at runtime goes through `VarName::new`, which
refuses one an expression could not read back (blank, padded, not
one identifier) with a `VarNameFault`:

```
use pncad::prelude::*;
use pncad::document::{Bodies, BodyRead, BooleanValue, Coord, EditError, NodeResult, Operand, Placed, TargetAxis};

let tol = Tol::witness();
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
    loops: vec![outline, hole(1.0, 1.0), hole(2.2, 1.0)],
    ids: Vec::new(),
    on: None,
}));
doc = next;
let (next, plate) = insert(&doc, Node::Extrude { profile: profile.into(), distance: lit(0.5) });
doc = next;

// A plain tab on its own branch — parametrically inert, there so the
// re-evaluation below has a sibling to REUSE. It is drawn in its own
// coordinates and joins the plate's space by a placement into it,
// 0.125 up that space's z.
let (next, tab_p) = insert(&doc, Node::Profile(ProfileProgram {
    loops: vec![
        LoopProgram::polygon([(3.5, 1.75), (4.5, 1.75), (4.5, 2.5), (3.5, 2.5)])
            .expect("finite corners"),
    ],
    ids: Vec::new(),
    on: None,
}));
doc = next;
let (next, tab) = insert(&doc, Node::Extrude { profile: tab_p.into(), distance: lit(0.25) });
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
    let NodeResult::Ok(value) = ev.result(node).expect("the node is live") else {
        panic!("the solid evaluated");
    };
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

let ev = evaluate::<f64>(&doc, None, &CancelToken::new(), &EvalOptions::default(), tol);
assert!((volume(&ev, solid) - v(0.25)).abs() < 1e-6);

// One `DefineVar` moves BOTH holes; the tab's own branch never
// re-runs, its placement included: it reads the plate's space, not
// the plate's geometry.
let bigger = apply(&doc, &DocEdit::DefineVar {
    var: VarName::from_static("hole_r").into(),
    def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.4)),
    fresh: Vec::new(),
}, tol)?.doc;
let ev2 = evaluate::<f64>(&bigger, Some(&ev), &CancelToken::new(), &EvalOptions::default(), tol);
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
let ev3 = evaluate::<f64>(&renamed, Some(&ev2), &CancelToken::new(), &EvalOptions::default(), tol);
assert_eq!(ev3.recomputed, 0);
# Ok::<(), Box<dyn std::error::Error>>(())
```

A slot reads a variable by its minted id, never by its name; the name
lives beside the variable and is resolved only where text is read
(`parse_formula`, an expression authored with `Formula::named`) or written
(`Doc::unparse`). `DocEdit::DeleteVar` removes a named variable and
leaves its readers in place, unresolved: evaluation refuses at each
one, typed, and the id is never minted again.

Note what row 3 of §3.1 already told you: `DefineVar` applies
cleanly even for a value the geometry will refuse — a program that
refuses under the current binding is legal *at rest*, and the refusal
belongs to replay.

From Python the same edit is `DocEdit.define_var(VarName(…),
FreeVar.length(…))`, demonstrated against this exact document in
`crates/pncad-py/tests/test_north_star.py`. Authoring the *profile*
above from Python now awaits exactly ONE door. Circles came with the
audit's G1 and the three-loop profile with G9; what is left is a
profile step whose argument is an EXPRESSION rather than a literal —
the holes above are `LoopProgram::Circle { radius: Formula::named(…) }`,
and `pncad.circle(centre, radius)` takes a `Length`, so the radius
crosses as a number and the parameter link is lost.

### 3.3 Distributions: saying how much a parameter varies

A parameter's value is one number. What a real part has is a number
*and* a spread, and `FreeVar::Continuous` carries an optional
`Distribution` to say so — offsets from the parameter's own nominal, in
the parameter's own dimension. Four forms, and the differences between
them are claims, not conveniences:

| form | what it claims |
| --- | --- |
| `Band { lo, hi }` | limits, and **no shape** — "I know the extremes, not the distribution" |
| `Uniform { lo, hi }` | limits, and every value between them equally likely |
| `Normal { sigma }` | zero-mean normal, unbounded support |
| `TruncatedNormal { sigma, lo, hi }` | that normal, restricted to `[lo, hi]` and renormalized |

Annotating is opt-in and it means something: a continuous parameter
with **no** distribution is FIXED — a constant of every analysis lane,
read at its nominal, and no axis of the box — so the analysis varies
exactly what you declared variable, and never guesses a spread you did
not state.
`Count` parameters cannot be annotated at all; there is no spelling for
it, because a structural count is fixed under any error analysis.

Reading an annotation is `pncad::analysis`'s job and nobody else's: the
kernel and the geometry lanes never see a probability. Three
consumables come out of it — the **analyzed box** (the offset interval
the analysis varies each parameter over), the **tail mass** (what the
box left out), and the **leaf mass** (what the distribution puts inside
any sub-interval).

```
use pncad::prelude::*;
use pncad::analysis::{AnalysisPolicy, MeasureUnavailable, analyzed_box, box_mass, tail_mass};
use pncad::document::{Distribution, FreeValue};

let tol = Tol::witness();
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

Three things in that listing are the whole design, and each is a
decision you can rely on:

- **The box is the analysis's knob, not the distribution's property.**
  A normal has unbounded support; `quantile_mass` decides how much of
  it to analyze. Moving the knob moves mass between the analyzed and
  the tail columns — it never moves truth, and the tail is *reported*,
  never dropped.
- **A band prices nothing whose answer depends on its shape.** It will
  answer the two set-theoretic cases (an interval covering its whole
  support holds mass 1; a disjoint one holds 0), because every measure
  consistent with the band agrees on those. Anything finer refuses,
  typed, naming the parameter. Promoting a band to a uniform would be a
  strictly stronger claim than the author made.
- **Value edits carry the annotation.** `DefineVar` replaces the
  whole definition: handing it a `FreeVar` you rebuilt from a
  dimension and a number replaces the definition and silently deletes
  the distribution. `SetVarValue` writes the number and carries
  the definition forward, which is why the panel, the drag gesture and
  the Python binding (`DocEdit.set_var_value`) all speak it.

The same three consumables are the Python surface, with one difference
that is a decision rather than a translation: the offsets are TYPED
quantities in the parameter's own dimension, and the mass columns hang
off the box rather than being free functions, so the name, the
distribution and the interval always come from one axis.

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

`Distribution`'s constructors run the same `check` the edit and load
doors run, so a broken invariant refuses where it is written, as
`DistributionFault`.

The fourth door is the **advisory** one, and it is here because the
certified half is not: `monte_carlo(doc, boxed, McConfig(samples=…,
seed=…))` replays the document at `f64` over draws from its own
distributions and answers an `McReport` — a `McMeasure` row per
measure node, a `McAssertion` row per assertion with its empirical
`violation_fraction`, and the fraction of draws that fell outside the
box, which is the empirical twin of the tail column above. Every
number in it is an estimate and none of it gates; the sample count and
the seed ride on the report and on every line `McReport.render`
writes, so a number copied out of one carries its label. `McConfig`'s
`parallel` switch is there to be checked rather than tuned — the two
schedules produce bit-identical reports. A band refuses the whole run
(`McRefusal`, `variant == "band_has_no_measure"`), and
`sample_offset(name, distribution, u)` is the single draw underneath,
answering an offset in the distribution's own dimension.

What does NOT cross is the certified half — the E6 driver, the E4/E5
stackup, the E10 reports — which answers at the certified scalar, and
the binding evaluates at `f64`. The advisory lane is pure `f64` replay,
so a caller with no certified scalar still gets the labeled estimate.

One certified door does cross, because its answer is plain numbers:
`RangeSearch(doc, RangeField.param(VarName("depth")))` proves over
which interval around a field's current value the document is the same
build, one replay per `step()`, with `answer()` readable after any of
them; `certified_range(doc, field, max_replays=…)` runs it to a budget
and `admit_range` says, with no geometry run, whether it can be asked.
Each side of the answer keeps three things apart — how far the proof
reaches (`proven_to`), how the side ends (`reached_seed_end`, or the
point proven `different`), and ground the search did not decide
(`not_decided`), which is not a bound. `CertifiedRange.pinned` names
the parameters held at their nominals, the condition the answer holds
under; a request that cannot be searched is a `RangeRefusal`.

## 4. The rest of the documentation

- **`docs/guide/examples.md`** — the corpus as the example set: every
  tour scene and every corpus document, mapped to what it
  demonstrates and which pitfall it pins. Browse this to find the
  worked example nearest your problem.
- **`docs/guide/fail-loud.md`** — the refusal vocabulary, layer by
  layer, with executed examples of reading each one. If you are new
  here and something refused, start there.
- **`docs/guide/selecting.md`** — naming and selecting entities: the
  materializers, the structural pattern language, the geometric
  filters, the doors from a name back to geometry, and the
  detect/declare protocol for flush contact.
- **`docs/guide/meshing.md`** — the tessellate and cross-check rungs
  from the bindings' side: what a mesh carries across the boundary,
  how a caller re-derives closure and volume from it, and STL.
- **`docs/guide/assembly.md`** — assemblies: the workspace store and
  the identity/pin/reference split, instances and mates, `evaluate`'s
  resolver and its memo, the solve and the at-rest gate, split/inline
  and the pin-update door.
- **`docs/guide/north-star-audit.md`** — which demos are authorable
  through the Python bindings today, and the named gap for each that
  is not.
- **`docs/LIBRARY-DESIGN.md`** — why the library is shaped this way.
- **`docs/PATHS-DESIGN.md`** — the authoring algebra in full.
- **`docs/DESIGN.md`** — the kernel's ratified design contract.
