# Meshes, the cross-check in Python, and STL

This page covers three steps of the guide's journey: tessellate,
cross-check, and export to STL.

## The budget is not the tolerance

| | δ, the chordal budget | ε, the tolerance |
|---|---|---|
| decides | how far a **picture** of the model may stray from it | what the **model** is |
| is set | at each `body.tessellate(δ)` | once for the run |
| changes the body | never | it is part of what the body means |

δ is a `Length`. One that is zero, negative or not finite refuses.

```python
from pncad import Doc, Formula, Node, TessellateError, evaluate, m, mm

doc = Doc()
sketch = doc.insert(
    Node.polygon([
        (Formula.length_in(0, m), Formula.length_in(0, m)),
        (Formula.length_in(2, m), Formula.length_in(0, m)),
        (Formula.length_in(2, m), Formula.length_in(1, m)),
        (Formula.length_in(0, m), Formula.length_in(1, m)),
    ])
)
slab = doc.insert(Node.extrude(sketch, Formula.length_in(1, m)))
body = evaluate(doc).value(slab).body()

mesh = body.tessellate(0.5 * mm)
assert mesh.triangle_count == 12          # a box, however fine the budget

# Refused, never clamped — and the refusal names the arm and the value.
try:
    body.tessellate(0 * mm)
    raise AssertionError("expected a typed refusal")
except TessellateError as refusal:
    assert refusal.variant == "invalid_chordal_tolerance"
    assert refusal.value == 0.0
```

Each triangle is checked against the surface before you get the mesh.
One that cannot be shown to be within δ refuses as
`certificate_exceeded`, with its `bound` and what was `requested`.

## What a `Mesh` holds

- **`mesh.positions`** is one array of points, which everything else
  indexes. Neighbouring faces share the *indices* along their boundary.
  So whether a mesh is watertight is a question about integers, with no
  tolerance in it.
- **`mesh.patch(i)`** is one face's triangles, and `mesh.triangles` is
  all the patches in order. An STL file has them in the same order.
- **`mesh.boundaries`** has a polyline for each edge of the model, for
  drawing its edges. One that closes ends on the index it began with.

A patch and a polyline are addressed by number. `NodePick`'s
`patch_names` and `boundary_names` give the name of each, in the same
order.

## The cross-check

Python does not bind the kernel's own mesh-measuring helpers. The check
is worth more when you sum the triangles yourself:

```python
import math

from pncad import Doc, Formula, Node, Pose2Def, deg, evaluate, m, mm, Settle


def signed_volume(mesh):
    """The divergence theorem over the mesh's own triangles.

    Each tetrahedron is measured from `o`, the positions' bounding-box
    centre. For a closed mesh the anchor cancels out over the reals, so
    this is the same volume from any anchor; in floating point it is
    the choice that keeps the products at the body's own scale instead
    of at its distance from the world origin.
    """
    p = [tuple(q.meters for q in point) for point in mesh.positions]
    if not p:
        return 0.0
    lo = [min(q[d] for q in p) for d in range(3)]
    hi = [max(q[d] for q in p) for d in range(3)]
    o = [lo[d] + (hi[d] - lo[d]) * 0.5 for d in range(3)]
    total = 0.0
    for i, j, k in mesh.triangles:
        (ax, ay, az), (bx, by, bz), (cx, cy, cz) = (
            tuple(q[d] - o[d] for d in range(3)) for q in (p[i], p[j], p[k])
        )
        total += (
            ax * (by * cz - bz * cy)
            - ay * (bx * cz - bz * cx)
            + az * (bx * cy - by * cx)
        )
    return total / 6.0


def is_closed(mesh):
    """There are triangles, and every directed edge of one has exactly
    one opposite twin.

    The first half matters: a mesh with no triangles has no edge to be
    unmatched, and it is the mesh of no solid.
    """
    seen = {}
    for i, j, k in mesh.triangles:
        for a, b in ((i, j), (j, k), (k, i)):
            seen[(a, b)] = seen.get((a, b), 0) + 1
    return bool(seen) and all(
        n == 1 and seen.get(e[::-1]) == 1 for e, n in seen.items()
    )


# A washer: a rectangle revolved a full turn about the y axis, so
# every lateral face is a cylinder and the mesh is an approximation.
doc = Doc()
outline = doc.insert(
    Node.polygon(
        [
            (Formula.length_in(0.5, m), Formula.length_in(0, m)),
            (Formula.length_in(1.5, m), Formula.length_in(0, m)),
            (Formula.length_in(1.5, m), Formula.length_in(2, m)),
            (Formula.length_in(0.5, m), Formula.length_in(2, m)),
        ],
    )
)
# The axis in the sketch's own coordinates: the frame's v is world
# +y, so the world y axis IS its own +y through (0, 0).
axis = Pose2Def.moved("y")
washer = doc.insert(Node.revolve(outline, axis, Formula.angle_in(360, deg)))

body = evaluate(doc).value(washer).body()
body.validate()
exact = body.mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume
assert abs(exact - math.pi * (1.5**2 - 0.5**2) * 2.0) < 1e-9

# The error is first order in the budget: the mesh is inscribed, so
# it under-measures, and quartering delta buys roughly a quarter of
# the error back. "Roughly a quarter" is the shape of the curve, not
# what the assertion checks: that is a CONVERGENCE floor — each
# quartering must buy at least a factor of two — left deliberately
# looser than the rate, because asserting a rate would pin the
# tessellator's internals rather than the geometry.
errors = []
for budget in (20 * mm, 5 * mm, 1 * mm):
    mesh = body.tessellate(budget)
    assert is_closed(mesh), "watertight at every budget"
    errors.append(abs(signed_volume(mesh) - exact) / exact)

assert errors[0] > 2 * errors[1] > 4 * errors[2]
assert errors[-1] < 1e-3
```

**A positive volume does not prove that the mesh bounds a region.** A
body thinner than δ can mesh with its faces crossing, and still sum to a
positive number. The STL writers check for that themselves.

Triangles run counterclockwise seen from outside. Read orientation from
that alone, and apply no other sign.

## STL

`to_stl_ascii` and `to_stl_binary` return the text or the bytes, for you
to write to a file. A name or header that cannot be written refuses at
the call.

```python
from pncad import Doc, Formula, Node, StlError, evaluate, m, mm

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
mesh = evaluate(doc).value(cube).body().tessellate(1 * mm)

text = mesh.to_stl_ascii(solid_name="cube")
assert text.startswith("solid cube\n") and "endsolid cube" in text
assert text.count("facet normal") == mesh.triangle_count

data = mesh.to_stl_binary(header="pncad, from the guide")
assert len(data) == 84 + 50 * mesh.triangle_count
assert int.from_bytes(data[80:84], "little") == mesh.triangle_count

# A newline would make `endsolid <name>` unmatchable, so the name is
# refused rather than sanitized into a file no parser can read.
try:
    mesh.to_stl_ascii(solid_name="two\nlines")
    raise AssertionError("expected a typed refusal")
except StlError as refusal:
    assert refusal.variant == "solid_name_unrepresentable"

# A binary header that reads as the `solid` keyword makes the file
# sniff as ASCII STL in readers that decide by it — refused, and the
# recognised class is wider than a byte-exact prefix.
try:
    mesh.to_stl_binary(header=" Solid v2")
    raise AssertionError("expected a typed refusal")
except StlError as refusal:
    assert refusal.variant == "binary_header_sniffs_ascii"
```

**A mesh whose solids do not each bound a region refuses**, as
`StlError` with `variant` `unbalanced_edge`, `winding` or
`triangle_side`. It says where: `edge` for `unbalanced_edge`, the point
`at` for the other two, and the `patches` around it. And `chordal` is
the budget it was meshed at. A finer budget may cure it.

## Reading a `TessellateError`

`variant` says which refusal it was. The numbers are attributes, always
present, and `None` where the refusal has none:

| `variant` | What it carries |
|---|---|
| `invalid_chordal_tolerance` | `value`, the budget refused |
| `resolution_overflow` | `value`, the count that passed the cap. δ was probably a mistake |
| `certificate_exceeded` | `bound`, the worst triangle's deviation, and `requested` |
| `unsupported_nurbs_face`, `unsupported_surface`, `unsupported_curve` | a face or edge that the mesher cannot do yet. `note` says why |

There are others, so keep a branch for a `variant` that you do not know.
