# Refusals, and how to read one

Many CAD kernels are built to produce *something*. Where the input is
ambiguous they snap or heal, and you find out later, from a part that
does not fit. This kernel stops instead, and returns a typed value that
names the assumption it would have had to make.

- **A refusal is data.** It is an enum in Rust, and an exception with
  attributes in Python. You match on it and read its payload, and never
  parse its message.
- **It names the thing at fault**: the loop, the step, the node, the
  pair of entities, the margin and the band.
- **It is the same at every layer.** The façade adds no `unwrap` and no
  default, and Python carries the same payloads.

This page goes through the layers in order. Every block is executed.

## 1. Authoring

The path algebra refuses as you write, before there is a profile.

**A corner that is tangent by accident** is refused, since it is the
usual source of bad geometry that nobody sees:

```
use pncad::prelude::*;
use pncad::profile::PathError;

let tol = Tol::try_witness()?;
// Arrive heading east, then declare a departure that is also east.
// That is not a corner; it is a tangency nobody asked for.
let refused = Open
    .at(p2(0.0, 0.0))
    .line_to(p2(1.0, 0.0), tol)
    .expect("the leg is fine")
    .toward(1.0, 0.0, tol);

let Err(refusal @ PathError::JunctionTurnWithinTolerance { .. }) = refused else {
    panic!("a tangent departure is refused");
};
assert!(refusal.to_string().contains("sin φ = 0 (cos φ = 1) over the shorter leg's arm of 1 m"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

The refusal tells the **turn**, the sine of the angle between the two
directions, and the **lever**, the shorter leg's length. The kernel
decides their product. So a zero turn on a long leg refuses, and so does
a real angle on a leg that is too short, and the two numbers say which
you have.

**A fillet needs a corner**, two rays that meet. Turn north and then
arrive north, and there is none:

```
use pncad::prelude::*;
use pncad::profile::PathError;
use pncad::profile::path::PathNoCornerReason;

let tol = Tol::try_witness()?;
let refused = Open
    .at(p2(0.0, 0.0))
    .line_to(p2(1.0, 0.0), tol)
    .expect("the leg is fine")
    .toward(0.0, 1.0, tol)          // departure ray: north. A real corner.
    .expect("north")
    .fillet(0.25, tol)
    .expect("the radius is positive")
    .toward(0.0, 1.0, tol)          // arrival ray: north as well...
    .expect("north again")
    .to(p2(1.0, 2.0), tol);         // ...so the two carriers never meet

let Err(refused) = refused else {
    panic!("two rays that never meet have no corner");
};
// The fillet is step 3; the `.to` at step 5 fixed its arrival.
assert_eq!(refused.step(), Some(3));
let refusal @ PathError::NoCornerForFillet {
    reason: PathNoCornerReason::TurnWithinTolerance { .. },
    ..
} = refused.refusal()
else {
    panic!("two rays that never meet have no corner");
};
assert!(refusal.to_string().contains("sin φ = 0 (cos φ = 1)"));
assert!(refused.to_string().starts_with("step 3's fillet, not resolved at step 5: "));
# Ok::<(), Box<dyn std::error::Error>>(())
```

A fillet is fitted by the step that fixes its arrival, so the refusal
comes back from that call, filed against the fillet's own step
(`PathError::Deferred`). `step()` is the step whose radius you would
edit, and `refusal()` is what the fit refused. The payload carries the
radius, so a caller can try another.

A tangency that the construction claims and the numbers contradict
refuses as `TangencyContradicted`.

## 2. The profile as a whole

Those checks see one corner. `Profile::validate`, which `validated` runs
for you, sees the whole loop:

```
use pncad::prelude::*;
use pncad::profile::ProfileError;

let tol = Tol::try_witness()?;
// A bowtie: the two diagonals cross. Every corner is locally fine —
// which is exactly why the lattice AUTHORS it without complaint.
let bowtie: ClosedLoop<f64> = Open
    .at(p2(0.0, 0.0))
    .line_to(p2(1.0, 1.0), tol)?
    .line_to(p2(1.0, 0.0), tol)?
    .line_to(p2(0.0, 1.0), tol)?
    .line_to(Start, tol)?;
let refused = validated(SketchPlane::<f64>::xy(), vec![bowtie.into()], tol);

assert!(matches!(refused, Err(ProfileError::NonSimple { .. })));
# Ok::<(), Box<dyn std::error::Error>>(())
```

All four corners are sharp, so each step was accepted. That the loop
crosses itself is a fact about the whole of it.

## 3. Contact

Two boxes stacked so that they share a plane:

```
use pncad::prelude::*;
use pncad::topo::BooleanError;
let tol = Tol::try_witness()?;
# type E = Box<dyn std::error::Error>;
# fn slab(z: (f64, f64)) -> Result<AtRestBody<f64>, E> {
#     let tol = Tol::try_witness()?;
#     let rect: ClosedLoop<f64> = Open
#         .at(p2(0.0, 0.0)).line_to(p2(1.0, 0.0), tol)?
#         .line_to(p2(1.0, 1.0), tol)?.line_to(p2(0.0, 1.0), tol)?.line_to(Start, tol)?;
#     let plane = SketchPlane::from_frame(RigidMotion::axes_xy(p3(0.0, 0.0, z.0)));
#     Ok(extrude(&validated(plane, vec![rect.into()], tol)?, Extrusion::straight(real(z.1 - z.0), ExtrudeSide::Along), tol)?.body)
# }
let lower = slab((0.0, 1.0))?;   // z from 0 to 1
let upper = slab((1.0, 2.0))?;   // z from 1 to 2 — they meet exactly at z = 1

// One 1 × 1 × 2 block: the two planes at z = 1 are one plane by
// their margin, and so are the four pairs of walls.
let glued = union(&lower, &upper, tol)?;
assert!(glued.body().is_some());

// A sliver: the upper box 2 nm above the lower one, inside the
// tolerance's ambiguity band.
let sliver = slab((1.0 + 2e-9, 2.0))?;
let refused = union(&lower, &sliver, tol);
assert!(matches!(refused, Err(BooleanError::Escalated { .. })));
# Ok::<(), E>(())
```

The kernel compares the two planes by their **margin**, how far apart
they are over the faces concerned, against the tolerance.

- **Closer than the tolerance**, they are one plane, and the boolean
  glues them.
- **Clearly further apart**, they are two, and the boxes stand apart.
- **In the narrow band between**, they are too far apart to call one and
  too near to call two. The kernel refuses, and names the margin and the
  band. The way out is to move the geometry clearly to one side.

What was glued is recorded on the result. The `unproven-coincidence`
check reports each one that your construction does not prove, as two
boxes whose sizes only happen to agree. It reports, and never changes
what was built.

## 4. Editing a document

An edit is checked when it is applied. It applies whole or not at all.
Here an extrude is given a body where it reads a profile:

```
use pncad::prelude::*;
use pncad::document::{EditError, straight};

let tol = Tol::try_witness()?;
let len = |v: f64| Formula::literal(v, Dimension::Length).expect("a length");
let square = LoopProgram::polygon([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])
    .expect("finite corners");

let doc = Doc::<ProfileProgram>::empty_derived("guide", tol);
// The profile is a dependency of the extrude: the square in the
// profile's own plane, and the extrude up its own +z.
let applied = apply(&doc, &DocEdit::InsertNode {
    node: Box::new(Node::Profile(ProfileProgram { loops: vec![square.into()], ids: Vec::new(), on: None })),
    fresh: Vec::new(),
}, tol)?;
let (doc, profile) = (applied.doc, applied.record.minted.expect("minted"));
let applied = apply(&doc, &DocEdit::InsertNode {
    node: Box::new(Node::Extrude { profile: profile.into(), distance: len(1.0), slide: straight() }),
    fresh: Vec::new(),
}, tol)?;
let (doc, body) = (applied.doc, applied.record.minted.expect("minted"));

let refused = apply(&doc, &DocEdit::InsertNode {
    node: Box::new(Node::Extrude { profile: body.into(), distance: len(1.0), slide: straight() }),
    fresh: Vec::new(),
}, tol);
assert!(matches!(refused, Err(EditError::SlotVarKind { .. })));
assert_eq!(doc.len(), 2, "the refused edit changed nothing");
# Ok::<(), Box<dyn std::error::Error>>(())
```

## 5. Evaluating

**`evaluate` always returns**, because one broken node should not hide
the others. Each node carries its own outcome, and reading a failed one
is what raises.

```python
from pncad import Coord, Doc, EvaluationError, Formula, MateValue, Node, Placed, evaluate, mm


def slab(doc, z0, z1, on=None):
    profile = doc.insert(
        Node.polygon(
            [
                (Formula.length_in(0, mm), Formula.length_in(0, mm)),
                (Formula.length_in(10, mm), Formula.length_in(0, mm)),
                (Formula.length_in(10, mm), Formula.length_in(10, mm)),
                (Formula.length_in(0, mm), Formula.length_in(10, mm)),
            ],
        )
    )
    body = doc.insert(Node.extrude(profile, Formula.literal(z1 - z0)))
    # A slab that joins `on` stands in its space, `z0` up its z.
    if on is None:
        return body
    return doc.place(body, doc.space(on), Placed.unmated([MateValue(Coord.slide("z"), z0)]))


# Section 3's sliver, now inside a document: the upper slab stands
# 2 nm above the lower one.
doc = Doc()
lower = slab(doc, 0 * mm, 10 * mm)
upper = slab(doc, 10.000002 * mm, 20 * mm, lower)
fused = doc.insert(Node.union([lower, upper]))

ev = evaluate(doc)                     # does NOT raise
assert ev.succeeded(lower)             # the operands are fine...
assert not ev.succeeded(fused)         # ...the union is not

# Reading a failed node's value is what raises, and the payload says why.
try:
    ev.value(fused)
    raise AssertionError("expected a typed refusal")
except EvaluationError as err:
    assert err.reason == "node_failed"
    assert err.node == fused
```

Flush, the same two slabs glue, and the union lists what it decided was
one: the pairs of faces and the pairs of corners, each named as its own
operand names it.

```python
from pncad import Coord, Doc, Formula, MateValue, Node, Placed, evaluate, mm, Settle, m


def slab(doc, z0, z1, on=None):
    profile = doc.insert(
        Node.polygon(
            [
                (Formula.length_in(0, mm), Formula.length_in(0, mm)),
                (Formula.length_in(10, mm), Formula.length_in(0, mm)),
                (Formula.length_in(10, mm), Formula.length_in(10, mm)),
                (Formula.length_in(0, mm), Formula.length_in(10, mm)),
            ],
        )
    )
    body = doc.insert(Node.extrude(profile, Formula.literal(z1 - z0)))
    # A slab that joins `on` stands in its space, `z0` up its z.
    if on is None:
        return body
    return doc.place(body, doc.space(on), Placed.unmated([MateValue(Coord.slide("z"), z0)]))


doc = Doc()
lower = slab(doc, 0 * mm, 10 * mm)
upper = slab(doc, 10 * mm, 20 * mm, lower)   # they meet exactly at z = 10 mm
glued = doc.insert(Node.union([lower, upper]))

ev = evaluate(doc)
body = ev.value(glued).body()
body.validate()
# 10 × 10 × 20 mm³ — one block, watertight.
assert abs(body.mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume - 2e-6) < 1e-15

# The rest at z = 10 mm, the four walls carried on across it, and the
# four corners where the slabs meet.
relations = sorted(row.relation for row in ev.coincidences(glued))
assert relations == ["on_carrier"] * 4 + ["same_opposite"] + ["same_oriented"] * 4
# Two slabs of separately typed heights: nothing proves the planes
# or the corners one, so each row is unproven and says what separates
# its cells.
assert all(row.rung is None for row in ev.coincidences(glued))
```

A node downstream of a failure is **poisoned**, and `through` names the
node that really failed, however far upstream:

```python
from pncad import Coord, Doc, EvaluationError, Formula, MateValue, Node, Placed, evaluate, mm

doc = Doc()


def slab(z0, z1, on=None):
    profile = doc.insert(
        Node.polygon(
            [
                (Formula.length_in(0, mm), Formula.length_in(0, mm)),
                (Formula.length_in(10, mm), Formula.length_in(0, mm)),
                (Formula.length_in(10, mm), Formula.length_in(10, mm)),
                (Formula.length_in(0, mm), Formula.length_in(10, mm)),
            ],
        )
    )
    body = doc.insert(Node.extrude(profile, Formula.literal(z1 - z0)))
    # A slab that joins `on` stands in its space, `z0` up its z.
    if on is None:
        return body
    return doc.place(body, doc.space(on), Placed.unmated([MateValue(Coord.slide("z"), z0)]))


lower = slab(0 * mm, 10 * mm)
upper = slab(10.000002 * mm, 20 * mm, lower)  # a sliver above `lower`
broken = doc.insert(Node.union([lower, upper]))
third = slab(-20 * mm, -10 * mm, lower)
downstream = doc.insert(Node.union([broken, third]))

ev = evaluate(doc)
try:
    ev.value(downstream)
    raise AssertionError("expected a typed refusal")
except EvaluationError as err:
    assert err.reason == "poisoned"
    assert err.through == broken, "the poisoned node names the one that broke"
```

A failed node says what refused in two words. `kind` is the operation,
and `inner_kind` is which of that operation's refusals it was. The
second is usually the one that tells you the repair.

```python
import math

from pncad import Doc, EvaluationError, Formula, Node, Open, Pose2Def, Start, evaluate, m, rad


def revolved(x0, angle):
    doc = Doc()
    square = (
        Open.at((x0 * m, 0 * m))
        .line_to(((x0 + 1) * m, 0 * m))
        .line_to(((x0 + 1) * m, 1 * m))
        .line_to((x0 * m, 1 * m))
        .line_to(Start)
    )
    axis = Pose2Def.moved("y")
    node = doc.insert(Node.revolve(doc.insert(Node.profile(square)), axis, Formula.literal(angle)))
    try:
        evaluate(doc).value(node)
        raise AssertionError("expected a typed refusal")
    except EvaluationError as err:
        return err.kind, err.inner_kind


# One op, two faults, two repairs — and the op word never moves.
assert revolved(1.0, 0 * rad) == ("revolve", "degenerate_angle")
assert revolved(-0.5, 2 * math.pi * rad) == ("revolve", "vertex_crosses_axis")
```

`inner_kind` is `None` where the refusal has no kinds of its own. An
`EditError` carries the same pair as `variant` and `inner_variant`.

## 6. Validating

A validation gate returns every failure it finds, since a body with one
real problem usually shows several symptoms:

```
use pncad::prelude::*;
let tol = Tol::try_witness()?;
# type E = Box<dyn std::error::Error>;
# let rect: ClosedLoop<f64> = Open
#     .at(p2(0.0, 0.0)).line_to(p2(1.0, 0.0), tol)?
#     .line_to(p2(1.0, 1.0), tol)?.line_to(p2(0.0, 1.0), tol)?.line_to(Start, tol)?;
# let body = extrude(&validated(SketchPlane::<f64>::xy(), vec![rect.into()], tol)?, Extrusion::straight(real(1.0), ExtrudeSide::Along), tol)?.body;
match validate_geometric(&body, tol) {
    Ok(()) => { /* the body is sound at tier 3 */ }
    Err(failures) => {
        // Every failure, not just the first: report them all at once.
        for failure in &failures {
            eprintln!("tier 3 refusal: {failure:?}");
        }
        panic!("{} validation failures", failures.len());
    }
}
# Ok::<(), E>(())
```

In Python the gate raises `ValidationError`, with `door`, which gate it
was, and `failure_count`.

## 7. Quantities and export

Python checks dimensions before a value reaches the kernel:

```python
from pncad import Formula, LiteralError, Node, PncadError, QuantityOpMismatch, deg, mm

try:
    25 * mm + 90 * deg
    raise AssertionError("expected a typed refusal")
except QuantityOpMismatch as err:
    assert (err.op, err.left, err.right) == ("+", "length", "angle")

# A bare number is not a length either — the dimension is named.
try:
    25 * mm + 3
    raise AssertionError("expected a typed refusal")
except QuantityOpMismatch as err:
    assert err.right == "scalar"

# Non-finite values are refused where they enter, not where they explode.
try:
    Node.extrude(None, Formula.length_in(float("nan"), mm))
    raise AssertionError("expected a typed refusal")
except (LiteralError, TypeError) as err:
    if isinstance(err, LiteralError):
        assert err.kind == "non_finite"

# Every one of these is a PncadError, so a caller can catch the family.
assert issubclass(QuantityOpMismatch, PncadError)
```

**Export** takes a finished body, and every operation finishes its own
result, so a body that the gate would refuse never gets that far. Two
refusals of the STEP writer are to be expected and not repaired:
`UnsupportedSurface` and `UnsupportedCurve` say that the writer cannot
state something that the kernel can build. In your own code, list the
refusals that you accept, and let every other one be loud.

## 8. Meshing, and its files

A budget that is zero, negative or not finite refuses. So does an STL
name that would produce a file nobody can read, and a mesh whose solids
do not each bound a region (`docs/guide/meshing.md`):

```python
from pncad import Doc, Formula, Node, PncadError, StlError, TessellateError, evaluate, m, mm

doc = Doc()
sketch = doc.insert(
    Node.polygon([
        (Formula.length_in(0, m), Formula.length_in(0, m)),
        (Formula.length_in(1, m), Formula.length_in(0, m)),
        (Formula.length_in(1, m), Formula.length_in(1, m)),
        (Formula.length_in(0, m), Formula.length_in(1, m)),
    ])
)
cube = doc.insert(Node.extrude(sketch, Formula.length_in(1, m)))
body = evaluate(doc).value(cube).body()

# Refused, never clamped. `value` is the budget that was rejected.
try:
    body.tessellate(-1 * mm)
    raise AssertionError("expected a typed refusal")
except TessellateError as refusal:
    assert refusal.variant == "invalid_chordal_tolerance"
    assert refusal.value == -0.001
    # The payload attributes are always PRESENT, `None` where this arm
    # has nothing to put there — so a caller reads without a trap.
    assert refusal.bound is None and refusal.note is None

# Sanitizing a name would produce a file that parses to the wrong
# thing, which is worse than not writing one.
mesh = body.tessellate(1 * mm)
try:
    mesh.to_stl_ascii(solid_name="two\nlines")
    raise AssertionError("expected a typed refusal")
except StlError as refusal:
    assert refusal.variant == "solid_name_unrepresentable"

assert issubclass(TessellateError, PncadError)
assert issubclass(StlError, PncadError)
```

## Reading a refusal

1. **Match the variant.** It says which kind of thing went wrong.
2. **Then the inner one**, where a refusal wraps another. It is usually
   the one with the repair in it.
3. **Read the payload.** It names the entity, the node or the step.
4. **Where there is a margin and a band, look at the geometry first.**
   The decision was too close to call at this ε. Move the geometry, or
   build the two from one construction. Widening the band only hides it.
5. **Where it is a sliver between two faces, decide what you meant.** If
   they should touch, move them flush. If not, move them clearly apart:
   you have found a mistake in the model.
