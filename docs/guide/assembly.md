# Assemblies

An **assembly** is a document that uses other documents. A bench is one
shelf and two posts, each drawn once in a document of its own, and held
together by mates.

This page builds that bench: two part documents, a **stand** whose parts
touch, and a flat-pack **layout** whose parts do not. The same scene in
Rust is `demos/tour/src/assembly.rs`, and in Python
`crates/pncad-py/tests/bench_scene.py`. Every block here is executed.

## 1. Which part, which version

- **`Doc.id` says which part.** It survives every edit.
- **A `ContentPin` says which version.** It is a hash of the content,
  and changes with it.
- **A `DocRef` is the pair**, and is what one document holds of another.
  So editing a part never changes an assembly that uses it. Moving to
  the new version is an edit of the assembly (section 6).

**A `Workspace` is a folder of documents.** Each `*.pncad` file is a
document's current state, its *head*. The store beside them keeps every
version that was ever saved or is pinned, so a reference goes on finding
its version.

- `create` adds a document, and `resave` saves a new state of one.
- `save_at` saves to a path, and keeps the document's identity. A second
  file may not claim the same one. To make a copy that is its own part,
  use `save_as_new_document`.
- A save names the head it replaces (`replaces=`), and refuses if
  somebody else has saved meanwhile. Where there is no head yet, write
  `replaces="overwrite"`.
- A save says what to do if the document pins a version that is held
  nowhere (`missing=`). With `"refuse"` nothing is written. With `"keep"`
  the document is saved anyway, and that version stays not held.

```python
import tempfile

from pncad import (
    ContentPin,
    Doc,
    DocRef,
    Formula,
    NOT_HELD_RECOURSE,
    Node,
    Workspace,
    WorkspaceError,
    content_pin,
    m,
)


def prism(seed, width, depth, height):
    """One part: a rectangular block, rooted at its own origin, its
    one placed copy its product."""
    doc = Doc(seed)
    corners = [(0, 0), (width, 0), (width, depth), (0, depth)]
    profile = doc.insert(Node.polygon([(Formula.length_in(x, m), Formula.length_in(y, m)) for x, y in corners]))
    doc.set_product(doc.place(doc.insert(Node.extrude(profile, Formula.length_in(height, m))), doc.world))
    return doc


# A workspace is an ordinary directory of `*.pncad` files that you
# keep; this page uses a throwaway one so it runs anywhere.
store = Workspace(tempfile.mkdtemp())

post = prism("bench-post", 0.12, 0.12, 0.5)
shelf = prism("bench-shelf", 0.9, 0.30, 0.04)
store.create(post, missing="refuse")
store.create(shelf, missing="refuse")
assert len(store) == 2
assert set(store.documents()) == {post.id, shelf.id}

# The reference an assembly will carry: this part, at this version.
shelf_ref = DocRef(shelf.id, content_pin(shelf))
assert store.resolve(shelf_ref).id == shelf.id

# The shelf legitimately changes: same part, new content, new pin. The
# save names the head it replaces — the version this script read.
thicker = prism("bench-shelf", 0.9, 0.30, 0.08)
assert thicker.id == shelf.id, "same seed, same part"
assert content_pin(thicker) != content_pin(shelf)
store.resave(thicker, replaces=content_pin(shelf), missing="refuse")

# The old reference is not retargeted onto it: the store kept the
# version it names, and serves that.
assert content_pin(store.resolve(shelf_ref)) == content_pin(shelf)

# `current_pin` is the door that says what the head IS now: the version
# a reference would move onto.
assert store.current_pin(shelf.id) == content_pin(thicker)
assert isinstance(store.current_pin(shelf.id), ContentPin)

# A version no save ever wrote is not held. It refuses, naming the
# version asked for and the head — and the message ends on the
# recourse, because accepting another version is an edit you make, not
# one made for you.
unsaved = DocRef(shelf.id, content_pin(prism("bench-shelf", 0.9, 0.30, 0.12)))
try:
    store.resolve(unsaved)
    raise AssertionError("expected a typed refusal")
except WorkspaceError as refusal:
    assert refusal.variant == "not_held"
    assert refusal.wanted == unsaved.pin
    assert refusal.found == content_pin(thicker)
    # The recourse is IN the refusal, not in a doc: the library's own
    # sentence, which the message ends on.
    assert NOT_HELD_RECOURSE in str(refusal)

# A save naming a head that has since moved refuses, and writes
# nothing: another writer's save is never overwritten unread.
try:
    store.resave(shelf, replaces=content_pin(shelf), missing="refuse")
    raise AssertionError("expected a typed refusal")
except WorkspaceError as refusal:
    assert refusal.variant == "head_moved"
    assert refusal.found == content_pin(thicker)
assert store.current_pin(shelf.id) == content_pin(thicker)
```

## 2. Writing an assembly

**An instance is a copy of a part, placed.**
`Node.instantiate_part(reference, target, constraints)` places it into a
space: the world (`Doc.world`), a space of its own (`Doc.new_space()`),
or another body's. `Doc.place(body, target)` does the same for a body of
this document.

**Its constraints say where it stands.** They are its *bundle*, mates
and values. With no bundle written, the copy stands as its part was
drawn. `Placed.unmated(values)` moves it by numbers alone.

**The product is what the document delivers.** `Doc.set_product(body)`
names one body in the world, which is what is exported, and what an
instance of this document copies. `Doc.assemble([a, b, …])` puts several
copies side by side as one body, and fuses none of them.

### Mates

**A mate makes two poses agree.** `Mate(on, to)` puts `on`, a pose read
off the copy being placed, onto `to`, a pose read off geometry in the
target space. What it does depends on what the poses are:

| Poses | The mate |
|---|---|
| two planes | rests one face on the other |
| two axes | makes them coaxial |
| two frames | makes them coincide |
| two points | is a ball joint |
| two directions | makes them parallel |
| two pivots | seats a rim on a rim: coaxial, and centre on centre |
| two flags | lays two faces in one plane with an edge of each on one line |

For a plane, an axis, a pivot or a direction you say which way it faces:
`sense=MateSense.Opposed` for two faces resting on each other, and
`MateSense.Same` for two laid flush, or two axes running one way.

**A flag mate has no sense**: as read, its two faces look the same way.
To stack a block on a plate with their front edges on one line, flip one
side:

```text
Mate(PoseDef.flag(block, bottom, low_edge),
     PoseDef.flip(PoseDef.flag(plate, top, front_edge)))
```

Without the flip the block stands inside the plate, and nothing refuses.

**Faces are lined up one after another by cutting.** `PoseDef.cut(pose,
by)` holds `pose` whole and reads `by` only for what `pose` leaves open:

| `pose` | `by` | gives | a mate on it leaves |
|---|---|---|---|
| plane | plane | a flag: the line they cross in | `Coord.slide()` |
| plane | axis | a pivot: the plane's normal, where the axis crosses it | `Coord.spin()` |
| axis | plane | a pivot: the axis, where the plane crosses it | `Coord.spin()` |
| flag | plane | a frame: on the line, where the plane crosses it | nothing |
| flag | axis | a frame: on the line, at its point nearest the axis | nothing |
| axis | direction | a flag: the axis, and which way the part faces about it | `Coord.slide()` |
| pivot | direction | a frame: the pivot, and which way the part faces about it | nothing |

So a block goes into a corner by three pairs of faces, which need share
no edge. The first pair seats exactly, the second only along the line,
and the third only at a point of it:

```text
foot = PoseDef.cut(PoseDef.cut(bottom, side), front)
seat = PoseDef.cut(PoseDef.cut(PoseDef.flip(top), plate_side), plate_front)
Mate(foot, seat)
```

Flip a plane of the plate's inside the cut where its face looks at the
block's, as `top` does here. If a side is later drafted, the block stays
seated with its edge on the line.

**A flat beside an axis says which way the part faces.** Once the axis is
held, no movement changes how far a flat stands from it, so the flat is
read as a direction, and that distance is neither held nor checked. A bolt
in its hole, with the flat of its head facing a ledge of the plate's:

```text
flat = RoleRead(PoseDef.plane(bolt, head_flat), "normal")
ledge = RoleRead(PoseDef.plane(plate, ledge_face), "normal")
seat = Mate(PoseDef.pivot(bolt, rim), PoseDef.pivot(plate, hole_rim), sense=MateSense.Same)
turn = Mate(flat, ledge, sense=MateSense.Opposed)
doc.place(bolt, doc.world, [doc.finer_mate(seat, turn)])
```

`MateSense.Same` there turns the bolt half round. A flat that leans to the
axis is read for the part of its normal across it, and one whose normal
runs along the axis is refused.

`doc.finer_mate(held, by)` writes the one mate from two that you would
otherwise state apart: two plane mates make a flag, a plane and an axis
that crosses it make a pivot, an axis with a direction makes a flag and a
pivot with one a frame, and a plane and an axis read off an edge of its
own face make a flag. It raises `NoFinerMate` where no one mate says
both. The one exception is a face with its edge where the plane mate
stands off: the two edges then stand off by as much, one over the other,
and are not on one line. The refusal's `variant` says why:

- `mates_opposite`: the two face opposite ways. Write the other sense in
  one of them.
- `axis_not_square`: the axis is square to the plane on neither part, so a
  pivot would leave a turn that the plane mate does not. Take the axis with
  the plane's normal, which leaves the slide, or write a frame through the
  axis and a point off it.
- `mates_misfit`: what the two read stands at another angle or distance on
  the block than on the plate, so no copy holds both. The refusal says how
  far apart the second is left, `angle` in radians or `distance` in metres,
  and `one` is the mate that holds the first all the same. To accept it,
  write `refused.one`.
- `one_mate_enough`: one of the two already holds what the other asks.
  Write that one alone; `which` names it.
- The word that a mate refuses under alone, such as `mate_unoriented` for
  one with no sense. `which` says which of the two it is.

The line two planes meet in is their cut's:
`RoleRead(PoseDef.cut(a, b), "line")`.

**A mate says where a copy sits, and nothing about contact.** Whether
two copies touch is decided from the geometry (section 4).

### Values

**What the mates leave free is set by values.** A plane mate leaves two
slides and a spin, so you write `MateValue(Coord.slide("x"), by)`, and
`Coord.spin()` for the turn beside a mate. An axis mate leaves
`Coord.slide()`, along the axis, and `Coord.spin()`.

A pivot mate leaves only `Coord.spin()`. A flag mate leaves only
`Coord.slide()`, along the target's edge. Seen from outside the target's
face, with the face to your left, a positive slide moves the copy the way
you look along the edge, whichever side is flipped. `Coord.slide("x")`
beside a flag mate refuses `mate_no_chart`.

- Slides run along the target space's axes, tilted by the smallest turn
  that brings the copy's face onto the target where the two are not
  already in line. Zero means that the copy's coordinates agree with the
  space's, as far as the mates allow. `orient=Orientation("+x", "-z")`
  on the mate turns the copy first. Left out, the copy is not turned
  over, so resting a top face on a top face refuses `mate_backwards`,
  which names the orientation to write. `Doc.constrain` and
  `Doc.place_mated` choose it for you.
- A positive spin turns the copy counterclockwise about the target's own
  direction, whatever the mate's sense. On a floor, that is as seen from
  above.
- For a gap between two faces, slide the target plane along its normal
  (`PoseDef.slide`).

**Every freedom has to be set**, or the bundle refuses
(`mate_unpinned`). `Placed.of(doc, mates, values)` writes zero for each
that you leave out.

`Doc.set_constraints(placement, [mate, value, …])` replaces a
placement's bundle whole, and returns the address of each constraint.
`Doc.constrain` and `Doc.remove_mate` change one, and give a value to
any freedom that this leaves open. `Doc.bundle(placement)` reads the
bundle back.

### Naming a face of an instance

`Evaluation.select`, asked of the instance, gives the name. An
instance marks each name of its copy as its own, so two instances of one
part share no name. A pattern says the mark as an `OfPart` segment over the
part's own name, and one that leaves it out raises `SelectRefusal`.

```python
import tempfile

from pncad import (
    CapEnd,
    Coord,
    Doc,
    DocRef,
    EntityKind,
    Formula,
    Mate,
    MateValue,
    NamePat,
    Node,
    Placed,
    PoseDef,
    MateSense,
    ProductError,
    SegPat,
    SegTag,
    Selector,
    Workspace,
    content_pin,
    evaluate,
    m,
    product,
    relative_freedom_components,
    Settle,
)

POST_SECTION, POST_HEIGHT = 0.12, 0.5
SHELF_LENGTH, SHELF_DEPTH, SHELF_THICKNESS = 0.9, 0.30, 0.04


def prism(seed, width, depth, height):
    """One part: a rectangular block, placed in its world where it is
    drawn by the "place part" gesture, and that copy its product."""
    doc = Doc(seed)
    corners = [(0, 0), (width, 0), (width, depth), (0, depth)]
    profile = doc.insert(Node.polygon([(Formula.length_in(x, m), Formula.length_in(y, m)) for x, y in corners]))
    doc.set_product(doc.place(doc.insert(Node.extrude(profile, Formula.length_in(height, m))), doc.world))
    return doc


def instance_cap(ev, instance, side):
    """One instance's cap face, read at the instance.

    The part's own cap name under the instance's mark. Nothing reads
    inside a name.
    """
    cap = NamePat.of_kind(EntityKind.Face).seg(SegPat.tag(SegTag.Cap).side(side))
    marked = NamePat.of_kind(EntityKind.Face).seg(SegPat.tag(SegTag.OfPart).of([cap]))
    found = ev.select(instance, Selector.of(marked))
    assert len(found) == 1, f"expected one face, got {found}"
    return found[0]


store = Workspace(tempfile.mkdtemp())
post = prism("bench-post", POST_SECTION, POST_SECTION, POST_HEIGHT)
shelf = prism("bench-shelf", SHELF_LENGTH, SHELF_DEPTH, SHELF_THICKNESS)
store.create(post, missing="refuse")
store.create(shelf, missing="refuse")
post_ref = DocRef(post.id, content_pin(post))
shelf_ref = DocRef(shelf.id, content_pin(shelf))

stand = Doc("bench-stand")
# Three copies placed into the world, each standing where its part's
# world stands by the identity bundle until a bundle written in its
# place moves it.
post_a = stand.insert(Node.instantiate_part(post_ref, stand.world))
shelf_i = stand.insert(Node.instantiate_part(shelf_ref, stand.world))
post_b = stand.insert(Node.instantiate_part(post_ref, stand.world))
assert len(stand.bundle(post_a)) == 6

# The near post is the one copy pinned to the world, at a pose: inset
# in y so the shelf overhangs front and back. Its bundle is values on
# the world's axes, the rest written zero by the one constructor.
inset = (SHELF_DEPTH - POST_SECTION) / 2
pinned = stand.set_constraints(post_a, Placed.unmated([MateValue(Coord.slide("y"), inset * m)]))
assert len(pinned) == 6

# The faces, SELECTED rather than spelled: evaluate against the store,
# then ask each instantiate node for its face.
ev = evaluate(stand, resolver=store)
a_top = instance_cap(ev, post_a, CapEnd.End)
b_top = instance_cap(ev, post_b, CapEnd.End)
shelf_underside = instance_cap(ev, shelf_i, CapEnd.Start)


def rest(placement, on, to, slides):
    """`placement`'s face `on` resting on the face `to` — opposed, so
    the two faces face each other — and the values that
    set where on `to` it rests: two slides, and no spin. The bundle is
    written whole."""
    mate, *_ = stand.set_constraints(placement, [
        Mate(PoseDef.plane(*on), PoseDef.plane(*to), sense=MateSense.Opposed),
        MateValue(Coord.slide("x"), slides[0] * m),
        MateValue(Coord.slide("y"), slides[1] * m),
        MateValue(Coord.spin(), 0),
    ])
    return mate


# Each mate goes in the bundle of the copy it PLACES, and reads that
# copy's face as `on`: the shelf on the near post, then the far post
# under the shelf. Each mate's poses are read off the faces at every
# evaluation, so a post whose height changes moves the shelf with it.
# The values put each post's top centre under its seat on the shelf,
# flush with the shelf's ends. A value charts on the target space —
# here the world — never on the body its copy rests on: the shelf's
# slides are where its origin stands on the world's x and y, and so
# are the far post's: each mated direction is where the identity
# orientation puts the copy's face, so the least turn is the identity.
half = POST_SECTION / 2
mate_a = rest(shelf_i, (shelf_i, shelf_underside), (post_a, a_top), (0.0, inset + half - SHELF_DEPTH / 2))
mate_b = rest(post_b, (post_b, b_top), (shelf_i, shelf_underside),
              (SHELF_LENGTH - 2 * half, SHELF_DEPTH / 2 - half))

# A constraint is addressed by the placement that holds it. The near
# post's bundle is its values alone, no mate; each other bundle is the
# mate that places it and its three values.
assert (mate_a.placement, mate_b.placement) == (shelf_i, post_b)
assert all(isinstance(v, MateValue) for _, v in stand.bundle(post_a))
held = stand.bundle(shelf_i)
assert held[0][0] == mate_a
assert [type(v) for _, v in held[1:]] == [MateValue] * 3

# Every copy is in the world's space, read off the recipe.
world = stand.output(stand.world)
assert all(stand.space(n) == world for n in (post_a, shelf_i, post_b))
ev = evaluate(stand, resolver=store)

# A mate's poses are reads, like any other node's, and its reads are
# what couple the graph: all three instances are one relatively-free
# component.
(component,) = [c for c in relative_freedom_components(stand) if shelf_i in c]
assert {post_a, shelf_i, post_b} <= set(component)

# The product slot says what this document IS: here the `⊔` of the
# three copies, side by side, the census run between them. A mate is
# no body, so it is never in the product. Its volume is the sum of the
# copies' own: where two overlap, the overlap counts in both, and
# `run_checks` (section 4) reports it. To merge them, take their union.
assert stand.placements() == [post_a, shelf_i, post_b]
assert [stand.node_kind(n) for n in stand.placements()] == ["instantiate_part"] * 3
stand.set_product(stand.assemble([post_a, shelf_i, post_b]))
ev = evaluate(stand, resolver=store)
volume = product(stand, ev).mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume
expected = 2 * POST_SECTION**2 * POST_HEIGHT + SHELF_LENGTH * SHELF_DEPTH * SHELF_THICKNESS
assert abs(volume - expected) < 1e-12

# A document whose slot reads nothing has an empty product, however
# much it places, and the gather says so.
flat = Doc("bench-aside")
aside = flat.new_space()
alone = flat.insert(Node.instantiate_part(post_ref, aside))
assert flat.space(alone) == flat.output(aside)
try:
    product(flat, evaluate(flat, resolver=store))
    raise AssertionError("expected a typed refusal")
except ProductError as refusal:
    assert refusal.variant == "empty_product"
# The slot reads a body in the world, so `alone`, in a space of its
# own, is brought there by a placement, and the slot reads that copy.
flat.set_product(flat.place(alone, flat.world))
volume = product(flat, evaluate(flat, resolver=store)).mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume
assert abs(volume - POST_SECTION**2 * POST_HEIGHT) < 1e-12
```

**A mate follows its face.** Its poses are read off the geometry at each
evaluation, so it still holds after the part is edited. A value can read
a parameter of the document, which then drives where the copy sits.

**A mistake in a bundle is refused when you write it**, as an
`EditError` whose `variant` is `mate_refused` and whose `fault` says
more:

| `fault.variant` | What is wrong |
|---|---|
| `mate_not_on_the_copy` | `on` does not read the copy being placed |
| `mate_kinds_differ` | the two poses are of different kinds |
| `mate_unpinned` | a freedom is left unset |
| `mate_overconstrained` | something is fixed twice: two plane mates both fix a normal, or a value sets what a mate already does. `fault.finer_kind` names the one mate that says both, where there is one |
| `mate_no_chart` | a slide is written beside a point mate and a direction mate, which leave the copy nowhere to slide |
| `mate_unoriented` | a plane, axis, pivot or direction mate has no `sense`, or a point, flag or frame mate has one |
| `mate_reversed` | a side is read through a mirror. Write the other `sense` instead |

`space_mismatch` refuses a mate whose `to` reads a body in another space
than the target. What depends on the parts' geometry, as a face that is
gone (`mate_side_unevaluated`), is refused when the placement is
evaluated.

## 3. Evaluating

An assembly holds references, so `evaluate` needs to be told where to
look: `evaluate(doc, resolver=store)`, where `store` is a `Workspace`.
Without one, every instance refuses. As everywhere, `evaluate` itself
does not raise.

`product(doc, evaluation)` is the assembled body.

```python
import tempfile

from pncad import (
    Coord,
    Doc,
    DocRef,
    EvaluationError,
    Formula,
    MateValue,
    Node,
    Placed,
    Workspace,
    content_pin,
    evaluate,
    m,
    product,
    Settle,
)

POST_SECTION, POST_HEIGHT = 0.12, 0.5
SHELF_LENGTH, SHELF_DEPTH, SHELF_THICKNESS = 0.9, 0.30, 0.04


def prism(seed, width, depth, height):
    """One part: a rectangular block, rooted at its own origin, its
    one placed copy its product."""
    doc = Doc(seed)
    corners = [(0, 0), (width, 0), (width, depth), (0, depth)]
    profile = doc.insert(Node.polygon([(Formula.length_in(x, m), Formula.length_in(y, m)) for x, y in corners]))
    doc.set_product(doc.place(doc.insert(Node.extrude(profile, Formula.length_in(height, m))), doc.world))
    return doc


store = Workspace(tempfile.mkdtemp())
post = prism("bench-post", POST_SECTION, POST_SECTION, POST_HEIGHT)
shelf = prism("bench-shelf", SHELF_LENGTH, SHELF_DEPTH, SHELF_THICKNESS)
store.create(post, missing="refuse")
store.create(shelf, missing="refuse")

# The flat-pack layout: a post and the shelf beside it, nothing
# touching. No mates between them: each instance is pinned to the
# world by its values — the post at the identity, the shelf slid
# beside it — and the product is the `⊔` of the two.
layout = Doc("bench-layout")
post_i = layout.insert(Node.instantiate_part(DocRef(post.id, content_pin(post)), layout.world))
shelf_i = layout.insert(Node.instantiate_part(DocRef(shelf.id, content_pin(shelf)), layout.world))
layout.set_constraints(shelf_i, Placed.unmated([MateValue(Coord.slide("y"), 0.5 * m)]))
layout.set_product(layout.assemble([post_i, shelf_i]))

# With no resolver there is nowhere to look, and the node says so.
# Evaluation is TOTAL — it did not raise; reading the value does.
blind = evaluate(layout)
assert not blind.succeeded(post_i)
assert blind.part_evaluations == 0, "nothing crossed the seam"
try:
    blind.value(post_i)
    raise AssertionError("expected a typed refusal")
except EvaluationError as refusal:
    assert refusal.kind == "part_no_resolver"

# With one, the parts arrive and the product is the material.
ev = evaluate(layout, resolver=store)
assert ev.succeeded(post_i) and ev.succeeded(shelf_i)
assert ev.part_evaluations == 2, "two referenced documents crossed the seam"

volume = product(layout, ev).mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume
expected = POST_SECTION**2 * POST_HEIGHT + SHELF_LENGTH * SHELF_DEPTH * SHELF_THICKNESS
assert abs(volume - expected) < 1e-12
```

`part_evaluations` counts the documents read, not the instances: two
posts are one.

### Evaluating again

`evaluate(…, prior=)` takes an earlier evaluation of the same document,
and reuses each node that has not changed. `reused` and `recomputed`
count them.

**A reused instance does not ask the store.** It is still the version
that the document pins, since a version never changes. What you do not
learn is whether *this* store holds it. To ask that, evaluate with no
prior.

```python
import os
import tempfile

from pncad import (
    Doc,
    DocRef,
    EvaluationError,
    Formula,
    Node,
    Workspace,
    content_pin,
    evaluate,
    m,
    Settle,
)


def prism(seed, width, depth, height):
    """One part: a rectangular block, rooted at its own origin, its
    one placed copy its product."""
    doc = Doc(seed)
    corners = [(0, 0), (width, 0), (width, depth), (0, depth)]
    profile = doc.insert(Node.polygon([(Formula.length_in(x, m), Formula.length_in(y, m)) for x, y in corners]))
    doc.set_product(doc.place(doc.insert(Node.extrude(profile, Formula.length_in(height, m))), doc.world))
    return doc


store = Workspace(tempfile.mkdtemp())
shelf = prism("bench-shelf", 0.9, 0.30, 0.04)
store.create(shelf, missing="refuse")

layout = Doc("bench-layout")
shelf_i = layout.insert(Node.instantiate_part(DocRef(shelf.id, content_pin(shelf)), layout.world))

# One node runs: the instance. The world every document holds is
# scheduled nowhere.
before = evaluate(layout, resolver=store)
assert (before.reused, before.recomputed) == (0, 1)
pinned_volume = before.value(shelf_i).body().mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume

# Another folder holds a thicker shelf, its file copied in by hand,
# past every store door: that folder's store never held the version
# the layout pins.
elsewhere = tempfile.mkdtemp()
with open(os.path.join(elsewhere, "shelf.pncad"), "w") as file:
    file.write(prism("bench-shelf", 0.9, 0.30, 0.08).save())
copied = Workspace(elsewhere)

# An evaluation that ASKS refuses the version not held. This is the
# question "does my document resolve against this store?", and the
# answer is no.
fresh = evaluate(layout, resolver=copied)
try:
    fresh.value(shelf_i)
    raise AssertionError("expected a typed refusal")
except EvaluationError as refusal:
    assert refusal.kind == "part_not_held"

# The SAME call with a prior does not refuse, because it never asks:
# the node is a memo hit, and what it serves is the body the
# document's own DocRef pins.
memoized = evaluate(layout, resolver=copied, prior=before)
assert (memoized.reused, memoized.recomputed) == (1, 0)
assert memoized.part_evaluations == 0, "the seam was not crossed"
assert memoized.value(shelf_i).body().mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume == pinned_volume

# The limit case of the same rule: with every node a memo hit, the
# resolver is not needed at all.
assert evaluate(layout, prior=before).succeeded(shelf_i)
```

## 4. Where the parts stand, and whether they collide

**`solve_document(doc, resolver=store)`** gives each placement's pose.
`SolvedPoses.pose` is in the space it was placed into, and
`SolvedPoses.placement(doc, node)` in the world, for a copy placed
there. A placement that cannot be solved does not stop the others: read
`SolvedPoses.fault` for each.

**Bodies are compared only within one space.** `Doc.space(node)` says
which one a body is in: its own where it was built, the target's once it
is placed. So a part drawn at the origin does not collide with the
assembly it is used in.

**`run_checks(doc, evaluation)`** reports on what is assembled:

- `CheckId.AtRest` compares the copies that a `Doc.assemble` puts
  together. It reports each overlap as an interference, and each pair it
  could not examine. Copies that are not assembled are not compared.
- `unproven-coincidence` reports each touch that nothing in the document
  proves, mated or not.

These report, and refuse nothing. To refuse overlaps, call
`enforce_checks(report, ChecksConfig(at_rest=Severity.Error))`. It
refuses an overlap that no assertion allows. It does not refuse a pair
that could not be examined, so read the report for those.
`unproven-coincidence` can only warn.

```python
import tempfile

from pncad import (
    CapEnd,
    Coord,
    Doc,
    DocRef,
    EntityKind,
    Formula,
    Mate,
    MateValue,
    NamePat,
    Node,
    Placed,
    PoseDef,
    MateSense,
    SegPat,
    SegTag,
    Selector,
    CheckId,
    Workspace,
    content_pin,
    evaluate,
    m,
    product,
    run_checks,
    solve_document,
    Settle,
)

POST_SECTION, POST_HEIGHT = 0.12, 0.5
SHELF_LENGTH, SHELF_DEPTH, SHELF_THICKNESS = 0.9, 0.30, 0.04
INSET = (SHELF_DEPTH - POST_SECTION) / 2
HALF = POST_SECTION / 2


def prism(seed, width, depth, height):
    """One part: a rectangular block, placed in its world where it is
    drawn by the "place part" gesture."""
    doc = Doc(seed)
    corners = [(0, 0), (width, 0), (width, depth), (0, depth)]
    profile = doc.insert(Node.polygon([(Formula.length_in(x, m), Formula.length_in(y, m)) for x, y in corners]))
    doc.set_product(doc.place(doc.insert(Node.extrude(profile, Formula.length_in(height, m))), doc.world))
    return doc


def instance_cap(ev, instance, side):
    cap = NamePat.of_kind(EntityKind.Face).seg(SegPat.tag(SegTag.Cap).side(side))
    marked = NamePat.of_kind(EntityKind.Face).seg(SegPat.tag(SegTag.OfPart).of([cap]))
    (found,) = ev.select(instance, Selector.of(marked))
    return found


def rest(doc, placement, on, to, slides):
    """`placement`'s face `on` resting on the face `to`, opposed so the
    two face each other, and two slide values and no spin setting where
    on `to` it rests, written whole as its bundle. `on` and `to` are
    (node, face name) pairs."""
    mate, *_ = doc.set_constraints(placement, [
        Mate(PoseDef.plane(*on), PoseDef.plane(*to), sense=MateSense.Opposed),
        MateValue(Coord.slide("x"), slides[0] * m),
        MateValue(Coord.slide("y"), slides[1] * m),
        MateValue(Coord.spin(), 0),
    ])
    return mate


store = Workspace(tempfile.mkdtemp())
post = prism("bench-post", POST_SECTION, POST_SECTION, POST_HEIGHT)
shelf = prism("bench-shelf", SHELF_LENGTH, SHELF_DEPTH, SHELF_THICKNESS)
store.create(post, missing="refuse")
store.create(shelf, missing="refuse")
post_ref = DocRef(post.id, content_pin(post))
shelf_ref = DocRef(shelf.id, content_pin(shelf))


def bench():
    """The stand: two posts, a shelf seated on them by two mates."""
    doc = Doc("bench-stand")
    a = doc.insert(Node.instantiate_part(post_ref, doc.world))
    doc.set_constraints(a, Placed.unmated([MateValue(Coord.slide("y"), INSET * m)]))
    s = doc.insert(Node.instantiate_part(shelf_ref, doc.world))
    b = doc.insert(Node.instantiate_part(post_ref, doc.world))
    ev = evaluate(doc, resolver=store)
    underside = (s, instance_cap(ev, s, CapEnd.Start))
    # Each mate goes in the bundle of the part it places; its values
    # put each post's top centre under the shelf's seat, flush with the
    # shelf's ends.
    m_a = rest(doc, s, underside, (a, instance_cap(ev, a, CapEnd.End)),
               (0.0, INSET + HALF - SHELF_DEPTH / 2))
    m_b = rest(doc, b, (b, instance_cap(ev, b, CapEnd.End)), underside,
               (SHELF_LENGTH - 2 * HALF, SHELF_DEPTH / 2 - HALF))
    # What the stand delivers: the three copies side by side.
    doc.set_product(doc.assemble([a, s, b]))
    return doc, (a, s, b), (m_a, m_b)


stand, (post_a, shelf_i, post_b), mates = bench()

solved = solve_document(stand, resolver=store)
assert all(solved.fault(n) is None for n in (post_a, shelf_i, post_b))
# Every bundle pins its copy, and all three are placed into the world.
ev = evaluate(stand, resolver=store)
world = stand.output(stand.world)
assert [stand.space(n) for n in (post_a, shelf_i, post_b)] == [world] * 3


def near(got, want):
    return all(abs(g.meters - w) < 1e-12 for g, w in zip(got, want, strict=True))


# The near post stands at its pin's pose...
assert near(solved.placement(stand, post_a).origin, (0.0, INSET, 0.0))
# ...and each other pose is solved from the mates and values in its
# bundle, never stored. A copy placed into the world is posed in the
# world's coordinates, so its pose is its world placement: the shelf sits on top of the posts, flush with
# the bench's front.
assert near(solved.pose(shelf_i).origin, (0.0, 0.0, POST_HEIGHT))
assert near(solved.placement(stand, shelf_i).origin, (0.0, 0.0, POST_HEIGHT))
assert near(solved.placement(stand, post_b).origin, (SHELF_LENGTH - POST_SECTION, INSET, 0.0))
# The ROTATION, which a translation check cannot see: both mates rest
# a cap on a cap at zero spin, so the far post is not turned. A solve
# that rotated it and still landed its seating point would put the
# part in sideways.
columns = solved.placement(stand, post_b).columns
identity = ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0))
assert all(abs(g - w) < 1e-12 for c, i in zip(columns, identity) for g, w in zip(c, i))

# The at-rest check: the flush-seated stand reports nothing. Its two
# seats are touches between copies, recorded at the door and proven by
# their mates; nothing overlaps, and the census looked at every pair.
report = run_checks(stand, ev)
assert [f for f in report.findings if f.check == CheckId.AtRest] == []
expected = (2 * POST_SECTION**2 * POST_HEIGHT
            + SHELF_LENGTH * SHELF_DEPTH * SHELF_THICKNESS)
assert abs(product(stand, ev).mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume - expected) < 1e-12
```

## 5. Refusals you will meet

```python
import tempfile

from pncad import (
    CapEnd,
    ChecksError,
    Coord,
    Doc,
    DocRef,
    EditError,
    EntityKind,
    EvaluationError,
    Formula,
    Mate,
    MateValue,
    NamePat,
    Node,
    OVERCONSTRAINED_RECOURSE,
    Placed,
    PoseDef,
    MateSense,
    ProductError,
    SegPat,
    SegTag,
    Selector,
    UNPINNED_RECOURSE,
    Workspace,
    content_pin,
    evaluate,
    m,
    product,
    run_checks,
    solve_document,
)

POST_SECTION, POST_HEIGHT = 0.12, 0.5
SHELF_LENGTH, SHELF_DEPTH, SHELF_THICKNESS = 0.9, 0.30, 0.04
HALF = POST_SECTION / 2


def prism(seed, width, depth, height):
    """One part: a rectangular block, placed in its world where it is
    drawn by the "place part" gesture."""
    doc = Doc(seed)
    corners = [(0, 0), (width, 0), (width, depth), (0, depth)]
    profile = doc.insert(Node.polygon([(Formula.length_in(x, m), Formula.length_in(y, m)) for x, y in corners]))
    doc.set_product(doc.place(doc.insert(Node.extrude(profile, Formula.length_in(height, m))), doc.world))
    return doc


def instance_cap(ev, instance, side):
    cap = NamePat.of_kind(EntityKind.Face).seg(SegPat.tag(SegTag.Cap).side(side))
    marked = NamePat.of_kind(EntityKind.Face).seg(SegPat.tag(SegTag.OfPart).of([cap]))
    (found,) = ev.select(instance, Selector.of(marked))
    return found


store = Workspace(tempfile.mkdtemp())
post = prism("bench-post", POST_SECTION, POST_SECTION, POST_HEIGHT)
shelf = prism("bench-shelf", SHELF_LENGTH, SHELF_DEPTH, SHELF_THICKNESS)
store.create(post, missing="refuse")
store.create(shelf, missing="refuse")
post_ref = DocRef(post.id, content_pin(post))
shelf_ref = DocRef(shelf.id, content_pin(shelf))


def two_instances():
    """A post standing in the world by the identity bundle — a bundle
    written in its place is what places it — and the shelf, pinned to
    the world at the identity."""
    doc = Doc("bench-refusals")
    a = doc.insert(Node.instantiate_part(post_ref, doc.world))
    s = doc.insert(Node.instantiate_part(shelf_ref, doc.world))
    doc.set_product(doc.assemble([a, s]))
    return doc, a, s


def post_under_shelf(doc, post_i, shelf_i, values=True):
    """The post's top resting on the shelf's underside, the post's
    side first, and — unless `values` is false — the values that set it
    flush under the shelf's near end, written whole as the post's
    bundle."""
    ev = evaluate(doc, resolver=store)
    bundle = [Mate(
        PoseDef.plane(post_i, instance_cap(ev, post_i, CapEnd.End)),
        PoseDef.plane(shelf_i, instance_cap(ev, shelf_i, CapEnd.Start)),
        sense=MateSense.Opposed,
    )]
    if values:
        bundle += [MateValue(Coord.slide("x"), 0 * m),
                   MateValue(Coord.slide("y"), (SHELF_DEPTH / 2 - HALF) * m),
                   MateValue(Coord.spin(), 0)]
    mate, *_ = doc.set_constraints(post_i, bundle)
    return mate


# 1. UNPINNED. One planar rest fixes the seating plane and nothing
#    else: the post may still slide and spin in it, and no value says
#    where. The solve picks no pose, and every bundle pins its copy, so
#    the door refuses the bundle, naming the placement and the three
#    freedoms it leaves, and ending on the recourse; the post keeps the
#    bundle it had.
doc, post_i, shelf_i = two_instances()
held = doc.bundle(post_i)
try:
    post_under_shelf(doc, post_i, shelf_i, values=False)
    raise AssertionError("expected a typed refusal")
except EditError as refusal:
    fault = refusal.fault
assert fault.variant == "mate_unpinned"
assert (fault.placement, fault.free) == (post_i, 3)
assert UNPINNED_RECOURSE in str(fault)
assert doc.bundle(post_i) == held

# 2. OVERCONSTRAINED. A post rests on a base's top by its underside,
#    and a second plane mate, a side on one of the base's sides, fixes
#    a normal the first already fixes. The door reads the two mates'
#    kinds, measures nothing, and refuses the bundle, naming both and
#    ending on the recourse; the document is as it was. One mate and
#    its values pin the post instead.
doc = Doc("bench-overconstrained")
post_i = doc.insert(Node.instantiate_part(post_ref, doc.world))
base = doc.insert(Node.instantiate_part(post_ref, doc.world))
ev = evaluate(doc, resolver=store)


def facing(node, normal):
    """`node`'s face whose outward normal is `normal`, as its plane."""
    def outward(name):
        pose = ev.face_frame(node, name)
        sign = 1.0 if pose.sense else -1.0
        return tuple(round(sign * c, 9) + 0.0 for c in pose.axis)
    (name,) = [n for n in ev.all_faces(node) if outward(n) == normal]
    return PoseDef.plane(node, name)


floor = Mate(facing(post_i, (0.0, 0.0, -1.0)), facing(base, (0.0, 0.0, 1.0)), sense=MateSense.Opposed)
try:
    doc.set_constraints(post_i, [
        floor,
        Mate(facing(post_i, (-1.0, 0.0, 0.0)), facing(base, (1.0, 0.0, 0.0)), sense=MateSense.Opposed),
    ])
    raise AssertionError("expected a typed refusal")
except EditError as refusal:
    fault = refusal.fault
assert fault.variant == "mate_overconstrained"
assert fault.placement == post_i
assert len(fault.constraints) == 2 and fault.free == 1
assert OVERCONSTRAINED_RECOURSE in str(fault)
# The repair the recourse names: the floor mate alone, its three
# freedoms written zero by the one constructor — the post stands on the
# base, pinned.
doc.set_constraints(post_i, Placed.of(doc, [floor], []))
assert solve_document(doc, resolver=store).fault(post_i) is None

# 3. A PLANE READ OFF AN EDGE. A plane is read off a face, and Python
#    holds names as opaque text, so a plane read off an edge's name is
#    built, and the edit door refuses it: a selection's kind is the
#    name's own, held where the selection is written, and the sentence
#    names the side and what the name denotes.
doc, post_i, shelf_i = two_instances()
ev = evaluate(doc, resolver=store)
edge = sorted(ev.all_edges(post_i))[0]
try:
    doc.set_constraints(post_i, [Mate(
        PoseDef.plane(post_i, edge),
        PoseDef.plane(shelf_i, instance_cap(ev, shelf_i, CapEnd.Start)),
        sense=MateSense.Opposed,
    )])
except EditError as err:
    assert err.variant == "selection_name_kind"
    assert "edge, not a face" in str(err)
else:
    raise AssertionError("an edge-read plane is refused at the door")

# 4. NOTHING TO GATHER. Evaluated with no resolver, the instances
#    produced no copies, so the `⊔` the product slot reads is poisoned
#    through them and the GATHER refuses — under its own tag, because
#    which invariant broke is what you branch on. `node` is the `⊔`, and
#    `through` the first instance that failed, in document order: the
#    post, the node you repair. The checks cannot run over it either:
#    the post produced no value.
doc, post_i, _ = two_instances()
try:
    run_checks(doc, evaluate(doc))
    raise AssertionError("expected a typed refusal")
except ChecksError as refusal:
    assert refusal.variant == "placement_without_value"
    assert refusal.node == post_i
try:
    product(doc, evaluate(doc))
    raise AssertionError("expected a typed refusal")
except ProductError as refusal:
    assert refusal.variant == "read_poisoned"
    assert refusal.through == post_i
```

**The at-rest check's findings** are told apart by their evidence's
`variant`:

| `variant` | What it says |
|---|---|
| `interference` | two copies overlap. An assertion can say that this is meant |
| `carried_interference` | two copies overlap inside a document that this one uses |
| `at_rest` | a pair could not be examined, and why |

## 6. Moving a part out, or in

- **`split(doc, cut, part_id, resolver=)`** moves a set of nodes into a
  new document, and leaves one instance of it in their place. The set
  has to be whole: a cut through something that it reads, or that reads
  it, refuses (`severed_edge`).
- **`inline(doc, instance, resolver)`** is the reverse. It copies the
  part's recipe into a new space of this document, and places it where
  the instance stood. The version pinned has to be in the store, or it
  refuses `part_not_held`.
- **`flatten(doc, placement)`** then removes the placement that `inline`
  leaves, where it moves nothing.

Nothing moves in space. Each returns the new documents and the edits
that make them, and changes nothing itself. Saving is up to you.

```python
import tempfile

from pncad import (
    Coord,
    Doc,
    DocRef,
    Formula,
    InlineError,
    MateValue,
    Node,
    Placed,
    SplitError,
    Workspace,
    content_pin,
    evaluate,
    flatten,
    inline,
    m,
    product,
    random_document_id,
    split,
    Settle,
)


def prism(seed, width, depth, height):
    """One part: a rectangular block, rooted at its own origin, its
    one placed copy its product."""
    doc = Doc(seed)
    corners = [(0, 0), (width, 0), (width, depth), (0, depth)]
    profile = doc.insert(Node.polygon([(Formula.length_in(x, m), Formula.length_in(y, m)) for x, y in corners]))
    doc.set_product(doc.place(doc.insert(Node.extrude(profile, Formula.length_in(height, m))), doc.world))
    return doc


store = Workspace(tempfile.mkdtemp())
post = prism("bench-post", 0.12, 0.12, 0.5)
shelf = prism("bench-shelf", 0.9, 0.30, 0.04)
store.create(post, missing="refuse")
store.create(shelf, missing="refuse")

layout = Doc("bench-layout")
post_i = layout.insert(Node.instantiate_part(DocRef(post.id, content_pin(post)), layout.world))
shelf_i = layout.insert(Node.instantiate_part(DocRef(shelf.id, content_pin(shelf)), layout.world))
layout.set_constraints(shelf_i, Placed.unmated([MateValue(Coord.slide("y"), 0.5 * m)]))
layout.set_product(layout.assemble([post_i, shelf_i]))


def volume(doc):
    return product(doc, evaluate(doc, resolver=store)).mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume


before = volume(layout)

# Split the shelf instance out into a part of its own. A part delivers
# its product, and the shelf instance is a placement pinned to the
# world, so it is a whole cut: the part's product is that placement's
# copy, and the remainder's `⊔` reads the new instance in its place.
# Identity is never defaulted: the new document's id is supplied by
# the caller, and a fresh one is what lets both documents live in one
# store.
outcome = split(layout, [shelf_i], random_document_id(), resolver=store)
assert volume(layout) == before, "pure: the original is untouched"
# The remainder holds one instance of the new part, pinned to the
# world where the part's product stands — where the shelf already did —
# beside the post.
assert len(outcome.remainder.placements()) == 2
assert outcome.remainder.reference(outcome.instance) is not None
assert len(outcome.node_map) == 1
# No mate spanned the cut, so nothing crossed the new seam. An
# instance you authored by hand crosses nothing either — a non-empty
# interface record is mintable only by a split that OBSERVED
# declarations crossing.
assert outcome.remainder.interface(outcome.instance).crossings == []

# Persisting is the store's job, and then the remainder measures the
# same material through one more document boundary.
store.create(outcome.part, missing="refuse")
assert volume(outcome.remainder) == before

# ...and inlining it back returns the material exactly: the part's
# recipe in a space of its own, placed where the instance stood. Its
# bundle is the identity, so flatten folds that placement away.
spliced = inline(outcome.remainder, outcome.instance, store)
assert volume(spliced.doc) == before
assert len(spliced.edits) > 0
assert spliced.doc.space(spliced.placement) == spliced.doc.output(spliced.doc.world)
flat = flatten(spliced.doc, spliced.placement)
assert volume(flat.doc) == before

# The refusals name what they refused.
try:
    split(layout, [], random_document_id())
    raise AssertionError("expected a typed refusal")
except SplitError as refusal:
    assert refusal.variant == "empty_cut"
try:
    split(layout, [post_i], layout.id)
    raise AssertionError("expected a typed refusal")
except SplitError as refusal:
    assert refusal.variant == "part_id_collides"
    assert refusal.id == layout.id

# Inline crosses the seam AT THIS CALL: an instance of a shelf
# version no save wrote refuses under the seam's own tag, rather than
# splicing whatever the store holds.
unsaved = DocRef(shelf.id, content_pin(prism("bench-shelf", 0.9, 0.30, 0.08)))
early = Doc("bench-early")
early_i = early.insert(Node.instantiate_part(unsaved, early.world))
try:
    inline(early, early_i, store)
    raise AssertionError("expected a typed refusal")
except InlineError as refusal:
    assert refusal.variant == "part_not_held"
```

### Moving to a new version

| Call | Reads the store | What it gives you |
|---|---|---|
| `update_references(doc, id, new_pin)` | no | edits that move every reference to `id` onto `new_pin` |
| `Workspace.update_to_store(doc, id)` | once, when called | the same, onto the part's current head |
| `mixed_pins(doc)` | no | the parts that this document uses at more than one version |

**`update_to_store` takes a snapshot.** The edits hold the pin as it was
when you called. If the part is saved again before you apply them, you
get the earlier version.

Using two versions of a part at once is allowed, since that is what a
gradual change looks like. `mixed_pins` only tells you.

```python
import tempfile

from pncad import (
    Doc,
    DocRef,
    Formula,
    Node,
    UpdateError,
    Workspace,
    content_pin,
    m,
    mixed_pins,
    update_references,
)


def prism(seed, width, depth, height):
    """One part: a rectangular block, rooted at its own origin, its
    one placed copy its product."""
    doc = Doc(seed)
    corners = [(0, 0), (width, 0), (width, depth), (0, depth)]
    profile = doc.insert(Node.polygon([(Formula.length_in(x, m), Formula.length_in(y, m)) for x, y in corners]))
    doc.set_product(doc.place(doc.insert(Node.extrude(profile, Formula.length_in(height, m))), doc.world))
    return doc


store = Workspace(tempfile.mkdtemp())
shelf = prism("bench-shelf", 0.9, 0.30, 0.04)
store.create(shelf, missing="refuse")
old_pin = content_pin(shelf)

doc = Doc("bench-layout")
first = doc.insert(Node.instantiate_part(DocRef(shelf.id, old_pin), doc.world))

# The shelf is thickened on disk; a second instance is added at the
# NEW version while the first still names the old one. That is a
# staged migration, and it is a legal state: the store holds both.
thicker = prism("bench-shelf", 0.9, 0.30, 0.08)
store.resave(thicker, replaces=old_pin, missing="refuse")
new_pin = content_pin(thicker)
second = doc.insert(Node.instantiate_part(DocRef(shelf.id, new_pin), doc.world))

(report,) = mixed_pins(doc)
assert report.id == shelf.id
# Its pins ascend, each with the sites holding it.
assert {sites.pin for sites in report.pins} == {old_pin, new_pin}
assert {n for sites in report.pins for n in sites.nodes} == {first, second}
doc.save()          # it still saves, and it still evaluates

# "Update everywhere" stays usable FROM the staged state: the site
# that already moved contributes no edit. Apply the whole list or
# none of it — that all-or-nothing is what atomic means here.
edits = update_references(doc, shelf.id, new_pin)
assert len(edits) == 1
for edit in edits:
    doc.apply(edit)
assert mixed_pins(doc) == []

# The two empty arms are separate refusals because the recourses
# differ: one says "you are already there", the other "nothing here
# references that document at all".
try:
    update_references(doc, shelf.id, new_pin)
    raise AssertionError("expected a typed refusal")
except UpdateError as refusal:
    assert refusal.variant == "already_pinned"
    assert refusal.pin == new_pin
try:
    update_references(doc, Doc("elsewhere").id, new_pin)
    raise AssertionError("expected a typed refusal")
except UpdateError as refusal:
    assert refusal.variant == "no_such_reference"
    assert refusal.pin is None
```

## Limits

**A mate does not check that its faces meet.** It aligns their planes,
and its values may set them side by side. Section 4 says how to see what
touches.
