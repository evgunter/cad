# The fail-loud tour

Most CAD kernels are built to produce *something*. When the input is
ambiguous they snap, heal, or fall back to a tolerance, and you find
out later — from a part that does not fit, or a mesh with a hole in
it, or a volume that is quietly 0.4% wrong.

This kernel refuses instead. When it would have to assume something
you did not say, it stops and returns a typed value naming the
assumption it declined to make. That is the single most important
thing to understand about using it, so this page is a tour of the
refusals themselves: what they look like at each layer, and how to
read one.

Three properties hold everywhere:

- **Refusals are typed data, never strings.** Every error is an enum
  (Rust) or an exception with attributes (Python). You match on it,
  you read its payload, you branch. Nothing here asks you to parse a
  message.
- **A refusal names the specific thing.** Not "invalid geometry" — the
  loop, the step, the node, the pair of entities, the margin, the
  band.
- **Nothing is softened at a boundary.** The façade adds no `unwrap`
  and no default; the Python bindings translate the same typed
  payloads rather than flattening them to `ValueError`.

Every block below is executed.

## 1. Authoring: the refusal that happens before geometry exists

The PATHS algebra refuses at the moment you *say* the thing, which is
the cheapest possible place — before a profile exists, let alone a
body.

The first class is the **junction check**. Every corner is classified
where it is authored, and a corner that turns out to be *accidentally*
tangent — the classic source of invisible bad geometry — is refused
rather than emitted:

```
use pncad::prelude::*;
use pncad::profile::PathError;

let tol = Tol::witness();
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
```

The refusal tells the **turn** and the **lever** it was read over:
the sine of the angle between the two directions, and the shorter
leg's length. The kernel decides their product, so a zero turn on a
long leg and a real angle on a leg shorter than the tolerance refuse
alike, and the two factors are what tell you which you have. Zero
here, because the two directions are exactly equal. The payload holds
them as quantities to be told, not numbers to branch on.

The second class is structural: a fillet needs a corner, meaning two
rays that actually meet. Turn north, then arrive north, and there is
no corner to round:

```
use pncad::prelude::*;
use pncad::profile::PathError;
use pncad::profile::path::PathNoCornerReason;

let tol = Tol::witness();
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
```

A fillet is resolved by the step that fixes its arrival, so its
refusal comes back from that call, filed against the fillet's own step
(`PathError::Deferred`): `step()` is the step whose radius you edit,
`refusal()` is what the fit refused, and the sentence names the step
that raised it.

The reason tells the turn's sine and the length it was levered by,
because the refusal is a product: a turn of zero at tolerance is either
no angle at all, as here, or a real angle stated over a lever too short
to resolve it. The kernel does not guess which; the numbers say.

Note what did *not* happen: no arc of radius 0.25 was placed
somewhere plausible, and no zero-length segment was emitted. The
payload carries the radius back, so a caller fitting a blend can
retry with a different one and report exactly what it tried.

A tangency you *declared* but did not build is the mirror case,
`TangencyContradicted`. Declarations are verified, never trusted.

## 2. Profile validation: the loop as a whole

Junction checks are local. Some defects are global, and they are
caught by `Profile::validate` — the door `validated` runs for you:

```
use pncad::prelude::*;
use pncad::profile::ProfileError;

let tol = Tol::witness();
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

Read the two steps: the chain **authors** — the algebra's junction
checks are local, and all four corners are sharp — and then
`validated` refuses it typed. A local check cannot see a global
self-intersection; that is what the profile-level validator is for.
The contract is pinned in the kernel's own suite
(`crates/profile/tests/rejections.rs`), where it moved from the demo
tour: a broken-on-purpose scene is not a use case (Ev's ruling on
#413).

## 3. Contact: what the kernel decides, and what it refuses

Two boxes stacked so they share a face plane:

```
use pncad::prelude::*;
use pncad::topo::BooleanError;
let tol = Tol::witness();
# type E = Box<dyn std::error::Error>;
# fn slab(z: (f64, f64)) -> Result<AtRestBody<f64>, E> {
#     let tol = Tol::witness();
#     let rect: ClosedLoop<f64> = Open
#         .at(p2(0.0, 0.0)).line_to(p2(1.0, 0.0), tol)?
#         .line_to(p2(1.0, 1.0), tol)?.line_to(p2(0.0, 1.0), tol)?.line_to(Start, tol)?;
#     let plane = SketchPlane::from_frame(RigidMotion::axes_xy(p3(0.0, 0.0, z.0)));
#     Ok(extrude(&validated(plane, vec![rect.into()], tol)?, Extrusion::Distance { depth: real(z.1 - z.0), side: ExtrudeSide::Along }, tol)?.body)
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

The kernel compares the two planes by their **margin**: the
displacement between them over the faces it consumes, against the
tolerance. A margin inside the zero band decides them one plane, and
the boolean glues them — whether or not you said they touch. A margin
past the band decides them two, and the boxes stand apart. A margin in
between, the **ambiguity band**, decides neither: two planes too far
apart to call one and too near to call two are a sliver, and the
kernel refuses rather than guess. The refusal names the margin and the
band it fell in, and its recourse is to move the geometry clearly to
one side or the other.

What the kernel glued is not forgotten. Every coincidence an operation
decides from values is **recorded** on its result, and the document's
`unproven-coincidence` check reports each one the document's own
construction does not prove — two boxes whose sizes happen to agree,
rather than one size read twice. The solid is the same under every
setting of that check (D10): the check reports, it never changes what
was built.

Nothing bridges a margin in the ambiguity band: a boolean that meets
one refuses, and its recourse is the geometry, or the tolerance where
the margin gives one.

## 4. The edit door: refusals before anything is evaluated

Document edits are checked when applied. An operand reads a value of
the kind its slot admits, so an extrude of a body — where the slot
reads a profile — is refused, and the document is left untouched:

```
use pncad::prelude::*;
use pncad::document::EditError;

let tol = Tol::witness();
let len = |v: f64| Formula::literal(v, Dimension::Length).expect("a length");
let square = LoopProgram::polygon([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])
    .expect("finite corners");

let doc = Doc::<ProfileProgram>::empty_derived("guide", tol);
// The profile is a dependency of the extrude: the square in the
// profile's own plane, and the extrude up its own +z.
let applied = apply(&doc, &DocEdit::InsertNode {
    node: Box::new(Node::Profile(ProfileProgram { loops: vec![square], ids: Vec::new(), on: None })),
    fresh: Vec::new(),
}, tol)?;
let (doc, profile) = (applied.doc, applied.record.minted.expect("minted"));
let applied = apply(&doc, &DocEdit::InsertNode {
    node: Box::new(Node::Extrude { profile: profile.into(), distance: len(1.0) }),
    fresh: Vec::new(),
}, tol)?;
let (doc, body) = (applied.doc, applied.record.minted.expect("minted"));

let refused = apply(&doc, &DocEdit::InsertNode {
    node: Box::new(Node::Extrude { profile: body.into(), distance: len(1.0) }),
    fresh: Vec::new(),
}, tol);
assert!(matches!(refused, Err(EditError::SlotVarKind { .. })));
assert_eq!(doc.len(), 2, "the refused edit changed nothing");
# Ok::<(), Box<dyn std::error::Error>>(())
```

An edit is a value that either applies or does not. There is no
half-applied state to clean up.

## 5. Evaluation: total, and therefore inspectable

Evaluation is the one layer that does **not** refuse by raising,
and the reason is structural: a document is a DAG, and one broken
node should not hide the state of every other node. So `evaluate` is
*total* — it always returns, and each node carries its own outcome.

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

Flush, the same two slabs glue, and the union's value says what was
decided to glue them: one coincidence row per pair of faces its
margins decided one surface, and one per pair of corners decided one
point, each naming its two cells by the names their own operands gave
them.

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

A node downstream of a failure is not itself broken — it is
**poisoned**, and it says so, naming the node that actually failed:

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

That `through` field is the difference between "something upstream
failed" and a debugging session. In a 500-node document it points
straight at the culprit.

A failed node says **which door refused and what that door's refusal
was**, in two words rather than one. `kind` is the op — `revolve`,
`tube`, `extrude` — and `inner_kind` is the kernel refusal's own arm
beneath it. They are two different enums' discriminants, which is why
they are two attributes: the first is fixed by the node's kind before
any payload is read, and the second exists only once the first has
said which refusal it holds.

```python
import math

from pncad import Doc, EvaluationError, Formula, Node, Open, Start, evaluate, m, rad


def revolved(x0, angle):
    doc = Doc()
    square = (
        Open.at((x0 * m, 0 * m))
        .line_to(((x0 + 1) * m, 0 * m))
        .line_to(((x0 + 1) * m, 1 * m))
        .line_to((x0 * m, 1 * m))
        .line_to(Start)
    )
    axis = (
        (Formula.length_in(0, m), Formula.length_in(0, m)),
        Formula.turn_over(4),
    )
    node = doc.insert(Node.revolve(doc.insert(Node.profile(square)), *axis, Formula.literal(angle)))
    try:
        evaluate(doc).value(node)
        raise AssertionError("expected a typed refusal")
    except EvaluationError as err:
        return err.kind, err.inner_kind


# One op, two faults, two repairs — and the op word never moves.
assert revolved(1.0, 0 * rad) == ("revolve", "degenerate_angle")
assert revolved(-0.5, 2 * math.pi * rad) == ("revolve", "vertex_crosses_axis")
```

`inner_kind` is `None` where the refusal has no arms of its own. The
edit door carries the same pair, spelled
`variant` and `inner_variant`.

## 6. Validation: a vector, not the first complaint

The tier ladder returns `Result<(), Vec<ValidationError>>`. The vector
is deliberate: a body with a real problem usually has several
symptoms, and reporting only the first one costs you a round trip per
symptom.

```
use pncad::prelude::*;
let tol = Tol::witness();
# type E = Box<dyn std::error::Error>;
# let rect: ClosedLoop<f64> = Open
#     .at(p2(0.0, 0.0)).line_to(p2(1.0, 0.0), tol)?
#     .line_to(p2(1.0, 1.0), tol)?.line_to(p2(0.0, 1.0), tol)?.line_to(Start, tol)?;
# let body = extrude(&validated(SketchPlane::<f64>::xy(), vec![rect.into()], tol)?, Extrusion::Distance { depth: real(1.0), side: ExtrudeSide::Along }, tol)?.body;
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

In Python the same ladder raises `ValidationError` carrying `door`
(which gate refused) and `failure_count`. For a worked refusal, see
the `plate_param` corpus row where a hole radius grows until the two
holes overlap: it refuses at *validate*, a different door from the
replay refusal the same document produces at radius zero. Two failure
modes, two doors, kept distinguishable.

## 7. The boundary layers: quantities, literals, export

The Python boundary refuses before a bad value ever reaches the
kernel. Dimensions are checked by construction:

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

Export refuses in the same style. `ExportError` names the node and,
when the value was the wrong shape, the kind it actually found — so
"you asked me to export a profile" is a matchable fact rather than a
message. The export door takes a finished body: every value already
holds one (each operation finishes its own result; at the box scalars a
sweep's result is finished where it is read), so a body the
at-rest gate refuses never reaches the writer — the operation that made
it refused instead. On the Rust side `step_export::step_string` takes a
`topo::AtRestBody`, which only the scalar's finish constructs.
Past the gate, STEP export has two refusals you should *expect*
rather than fix — `UnsupportedSurface`, `UnsupportedCurve` — meaning
the AP214 writer has no representation for a surface or a curve the
modeller can legitimately build. A third, `ShellUnclassified`, is not
a frontier: it is the shell-role door failing to measure a cavity's
volume at the reporting target, and it carries that door's refusal
whole. The right posture to copy: enumerate the refusals you accept,
and let every other one be loud.

## 8. The mesh door: budgets and files

Tessellation refuses on the SAME principle, one layer further out. δ
is refused rather than clamped — a zero, negative or non-finite
budget is not a request the kernel can round into a sensible one —
and the STL writers refuse a name or header they cannot write AT THE
CALL rather than emitting a file that no reader can parse. They refuse
a mesh the same way: one whose solids do not each bound a region on the
coordinates the file holds (a body thinner than δ, meshed with its
faces crossing) raises `StlError` naming δ and where it failed, rather
than writing a file whose inside a reader cannot tell.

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

One honest wrinkle, since this page is about reading refusals:
`TessellateError`'s human message is a `Debug` rendering rather than
the door's own prose, because `mesh::TessellateError` implements no
`Display`. The `variant` tag is unaffected and is what a caller
branches on — which is the general rule this page teaches, holding up
in the one place the prose is weakest.

## Reading a refusal, in general

1. **Match the variant.** It names the class of thing that went
   wrong.
2. **Then match the inner one.** Where a refusal wraps another —
   an evaluation failure wrapping an op's refusal, an edit wrapping a
   direction door's — the second word says which arm of the wrapped
   refusal fired, and that is usually the one with the repair in it.
3. **Read the payload.** It names the specific entity, node, loop,
   step, or pair.
4. **If there is a margin and a band, the answer is not "loosen the
   tolerance".** An `Escalated` refusal means the decision was
   genuinely in-band — a sliver — and the model is ill-conditioned at
   this ε. The recourse is to fix the geometry or state the intent,
   not to widen the band until the kernel stops noticing.
5. **If it is a sliver between two faces, decide what you meant.** If
   they should touch, move them flush — or declare the contact, which
   bridges the band. If they should not, move them clearly apart:
   you just found a bug in your model that a tolerant kernel would
   have shipped.
