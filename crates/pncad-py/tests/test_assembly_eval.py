"""Evaluating an assembly from Python: the resolver seam and the memo.

`evaluate(doc, resolver=store)` carries the document seam, so an
assembly document that carries instantiate nodes evaluates, its parts
resolved through a `Workspace` on disk. That is what this file proves,
and it proves it over the tour's own bench scene.

WHERE THE SCENE COMES FROM
--------------------------
`bench_scene.py` is the scene, authored from Python: the `post` and
`shelf` parts, the flat-pack `layout` (one post instance patterned
along +y plus the shelf) and the mated `stand` (two posts, a shelf, two
mates). `opened()` writes all four into a temp `Workspace` and then
RESOLVES each one back out of it, so every document under test below
arrived through the persistence door — the load path is exercised on
every call, over documents nothing had to keep on disk between runs.

`test_assembly_author.py` authors the same scene from the same module.
The two files share one definition of the constants and one definition
of each document, so neither can drift from the other.

WHAT THIS FILE PROVES, AND WHAT IT DOES NOT
-------------------------------------------
It proves the seam and the memo: the refusal family a reference can
raise, the sharing `part_evaluations` counts, the memo's `prior=`
counters and the contract that a memo hit never asks the resolver. It
does NOT prove that the bindings can author an assembly — that is
`test_assembly_author.py`'s subject, and every document here is
authored through the same public doors it uses.

WHAT KEEPS THE SCENE HONEST, AND WHAT DOES NOT
----------------------------------------------
`TestTheSceneIsTheToursOwn` is the guard. The tour's bench
(`demos/tour/src/assembly.rs`) is a detached workspace no test here can
call, so the guard READS ITS SOURCE and compares four things against
`bench_scene`:

* the six base constants, by value;
* the three derived seats, by FORMULA — the expression is parsed out of
  the tour and computed, so a changed formula reds even though the five
  bases it is built from did not move;
* the flat-pack's placement literals — the post's rotation axis, its
  angle, its offset, the pattern's count and spacing, the shelf's
  offset — each by formula;
* the near post's spot on the stand and the seats its two mates are
  authored against, in document order.

Four things the guard does NOT see, named rather than summarised:

1. STRUCTURE. It reads named constants and named call sites, not the
   recipe: a third mate, a fourth instance, a different node order in
   either document is invisible to it. `test_the_scene_evaluates_to_
   the_material_the_tour_asserts` and the placement row below pin the
   consequences a body can show; a change that moves neither is not
   caught here.
2. The two differences between this scene and the tour's, which are
   `bench_scene`'s own subject: the tour's prisms are parametric where
   Python's are drawn from literals, and the tour stands its stand on
   a turntable and sets a crate on the shelf where Python pins it to
   the world. The guard would red if it compared recipes, and it
   does not compare recipes. (The flat-pack's placed family used to be
   a third such difference; it is a row's members on both sides now.)
3. Anything in `assembly.rs` outside its constant block, `layout_doc`
   and `stand_doc` — the tour's own assertions above all.
4. A rename or a reformat in the tour, which reds this guard as a false
   alarm rather than as a drift. It reads source text; that is the
   price of reaching into a detached workspace at all.

THE TOLERANCE THE SCENE IS AUTHORED AT
--------------------------------------
The documents are written by this process, so they record the ambient
ε this process runs at and load back at it. One process has one ε, so
there is nothing here to conflict with — which is the difference a
scene authored per run makes over bytes carrying the ε they were
generated under.
"""

import ast
import atexit
import json
import math
import operator
import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import bench_scene
import pncad
from spoken import tag
from bench_scene import (
    FLAT_PACK_GAP,
    FLAT_PACK_SHELF_Y,
    ROOT_OFFSET_Y,
    PATTERN_COUNT,
    PATTERN_SPACING,
    POST_HEIGHT,
    POST_SECTION,
    POST_VOLUME,
    SEAT_A,
    SEAT_B,
    SHELF_DEPTH,
    SHELF_LENGTH,
    SHELF_THICKNESS,
    SHELF_VOLUME,
    STAND_SEATS,
)
from pncad import CapEnd, Coord, Doc, DocEdit, DocRef, Formula, Frame, MateValue, Node, Placed, SegTag, Workspace, content_pin, evaluate, m, mm

from placing import placed, assemble_world_copies
from measuring import pinned

#: The layout's nodes: the post instance, its row and the shelf
#: instance, then each member of the row placed, and the `⊔` of the
#: world's copies the product slot reads.
LAYOUT_NODES = 4 + PATTERN_COUNT

TOUR = Path(__file__).resolve().parents[3] / "demos" / "tour" / "src" / "assembly.rs"

_SCENE = None


def _authored():
    """The scene's directory and its label -> identity map, authored
    ONCE per process.

    Authoring is not free and nothing below mutates this store: the
    rows that move a document copy it first (`CorpusCase.scratch`), so
    one write serves the file.
    """
    global _SCENE
    if _SCENE is None:
        root = Path(tempfile.mkdtemp(prefix="pncad-bench-"))
        atexit.register(shutil.rmtree, root, True)
        directory = root / "bench"
        directory.mkdir()
        docs = bench_scene.write(Workspace(str(directory)))
        _SCENE = (directory, {label: doc.id for label, doc in docs.items()})
    return _SCENE


def written():
    """The directory the scene was written into."""
    return _authored()[0]


def identities():
    """Label -> document identity, for the four documents the scene
    authors. A store names its files by identity, so this is what a
    consumer needs to ask the scan for one of them by name."""
    return dict(_authored()[1])


def opened(directory=None):
    """The store, and the label -> `Doc` map its CURRENT content gives.

    Resolution goes through a reference built from `current_pin`, which
    is the honest spelling for "whatever version this store holds": the
    assemblies' own references carry the pins they were authored
    against, and those are what the evaluation checks.
    """
    store = Workspace(str(directory or written()))
    docs = {
        label: store.resolve(DocRef(ident, store.current_pin(ident)))
        for label, ident in identities().items()
    }
    return store, docs


def volumes(evaluation, node):
    """Every body volume the node's value denotes, in canonical units."""
    return [pinned(body).volume for body in evaluation.value(node).bodies()]


def poisoned(evaluation):
    """How many nodes never ran because an ancestor failed — the
    difference between `reused + recomputed` and the live node count."""
    return sum(1 for r in failures(evaluation).values() if r.reason == "poisoned")


def failures(evaluation):
    """Node → the typed refusal it raises, for every node without a
    value. The refusal is the exception itself: `kind` is the stable
    tag, `reason` says whether the node failed or was poisoned."""
    out = {}
    for node in evaluation.order():
        if not evaluation.succeeded(node):
            try:
                evaluation.value(node)
            except pncad.EvaluationError as refusal:
                out[node] = refusal
    return out


class CorpusCase(unittest.TestCase):
    """The shared spellings: a scratch copy of the store for the tests
    that MOVE it, and the volume comparison the tour itself uses.

    The process's own store is shared evidence; a test that resaved a
    part into it would leave the next test a store whose assemblies pin
    a version nobody wrote.
    """

    #: The tour's own agreement bound on this model (`assembly.rs`
    #: asserts its layout volume to `1e-12`). A body's volume is
    #: summed over its faces, so the last bits of `0.12 * 0.12 * 0.5`
    #: are a function of the summation order and not of the recipe —
    #: bit-exactness is D9's claim about TWO RUNS OF THE SAME
    #: computation, which this is not.
    DELTA = 1e-12

    def assertVolumes(self, found, want):
        """Every volume, in order, to the scene's own agreement bound."""
        self.assertEqual(len(found), len(want), f"{found} vs {want}")
        for index, expected in enumerate(want):
            self.assertAlmostEqual(found[index], expected, delta=self.DELTA)

    def scratch(self):
        """A copy of the store's documents, its `*.pncad` files alone: a
        folder of heads whose store holds no other version yet, so a
        file removed or rewritten by hand leaves its pinned version
        held nowhere."""
        directory = Path(tempfile.mkdtemp()) / "bench"
        directory.mkdir()
        for head in Path(written()).glob("*.pncad"):
            shutil.copy(head, directory / head.name)
        self.addCleanup(shutil.rmtree, directory.parent, ignore_errors=True)
        return directory

    @staticmethod
    def rewrite_by_hand(directory, doc):
        """`doc` written over its file in `directory` past every store
        door, as another tool or a hand copy would: the store never
        sees the write, so the version the file held is kept nowhere."""
        (directory / f"{doc.id}.pncad").write_text(doc.save())


class TestTheSeamIsCrossedOrRefused(CorpusCase):
    """`resolver=` is the whole difference between an assembly that
    evaluates and one that refuses — and the refusal was always the
    honest one, never an empty part."""

    def test_without_a_resolver_every_instance_refuses_typed(self):
        _, docs = opened()
        refusals = failures(evaluate(docs["layout"]))
        self.assertEqual(len(refusals), LAYOUT_NODES, "no node of the layout survives")
        for node, refusal in refusals.items():
            with self.subTest(node=node):
                self.assertEqual(refusal.kind, "part_no_resolver")
                self.assertIn(refusal.reason, ("node_failed", "poisoned"))
                self.assertIn("no part resolver", str(refusal))

    def test_the_layout_evaluates_through_the_store(self):
        """The tour's flat-pack oracle, reproduced: one post instance
        placed PATTERN_COUNT ways, plus the shelf.

        The family is a row — the tour's own spelling — so its value is
        PLURAL: one body per member, each a whole post, nothing
        fused. That is what the count below reads, and it is
        the shape every row further down has to answer over.
        """
        store, docs = opened()
        evaluation = evaluate(docs["layout"], resolver=store)
        self.assertEqual(failures(evaluation), {})
        _master_space, instance, family, shelf, *_placed = docs["layout"].order()
        self.assertVolumes(volumes(evaluation, instance), [POST_VOLUME])
        self.assertVolumes(
            volumes(evaluation, family), [POST_VOLUME] * PATTERN_COUNT
        )
        self.assertVolumes(volumes(evaluation, shelf), [SHELF_VOLUME])

    def test_the_stand_evaluates_through_the_store(self):
        """The mated bench: two posts and a shelf, each placed once. The
        mate nodes carry the solve's declarations rather than a body and
        nothing places them, so the world is three solids."""
        store, docs = opened()
        evaluation = evaluate(docs["stand"], resolver=store)
        self.assertEqual(failures(evaluation), {})
        material = [
            v for node in docs["stand"].placements() for v in volumes(evaluation, node)
        ]
        self.assertVolumes(sorted(material), sorted([POST_VOLUME] * 2 + [SHELF_VOLUME]))

    def test_one_part_document_is_evaluated_once_however_many_instances(self):
        """`part_evaluations` is the seam's sharing evidence: the
        layout instantiates two documents and patterns one of them
        PATTERN_COUNT ways, and crosses the seam exactly twice."""
        store, docs = opened()
        self.assertEqual(evaluate(docs["layout"], resolver=store).part_evaluations, 2)
        self.assertEqual(evaluate(docs["stand"], resolver=store).part_evaluations, 2)
        self.assertEqual(
            evaluate(docs["layout"]).part_evaluations, 0, "nothing crosses"
        )

    def test_a_part_document_alone_needs_no_resolver(self):
        """A resolver is what a REFERENCE needs. A document with none
        evaluates identically with and without one, which is what makes
        `None` the right default rather than a limitation."""
        store, docs = opened()
        with_store = evaluate(docs["post"], resolver=store)
        without = evaluate(docs["post"])
        self.assertEqual(with_store.order(), without.order())
        for node in with_store.order():
            with self.subTest(node=node):
                self.assertEqual(volumes(with_store, node), volumes(without, node))


class TestTheResolutionRefusals(CorpusCase):
    """The seam's refusal family, each reached THROUGH `resolver=`.

    THREE arms are exercised here — `part_no_resolver` (the class
    above), `part_not_held` and `part_unresolved` — and three more
    below: `part_product_failed`, by `TestAPartWhosePieceFails`, whose
    part's piece is an instance that fails on its own;
    `part_product_poisoned`, by it one level down and by
    `TestAPartWhosePieceIsPoisoned`; and `part_product` by
    `TestAPartWithAnEmptyWorld`. The rest of the family is typed and
    tagged but UNREACHED from Python today, each for its own reason, and
    none of them is singled out: `part_epsilon_seam` needs a stored document recording a different
    ε; `part_product_failure_unrecorded` and `part_not_entered` are
    kernel bugs no document reaches; `part_reference_cycle` needs an instantiate node
    pointing back up its own chain — and an honest store cannot hold
    one at all, since a cycle with valid pins wants a content hash
    containing its own hash, and with invalid pins `part_not_held`
    fires first, so hand-crafted bytes do not get there either.
    `part_depth_exceeded` is reached by `TestNestingPastTheBound`, with
    an acyclic chain one document deeper than the bound. Authoring any
    of the others is G18b's half.
    """

    def test_a_pin_the_store_does_not_hold_refuses_rather_than_retargeting(self):
        """The file changes under the SAME store the evaluation then
        resolves against — no second `Workspace` is built, because a
        head is read at resolution and not frozen at construction."""
        directory = self.scratch()
        store, docs = opened(directory)
        # The shelf's file is rewritten thicker by hand under the same
        # label, so it keeps its identity and moves its pin, and no store
        # door kept the version the assemblies hold.
        self.rewrite_by_hand(directory, bench_scene.shelf(thickness=SHELF_THICKNESS * 1.5))

        refusals = failures(evaluate(docs["layout"], resolver=store))
        self.assertEqual(
            [(r.kind, r.reason) for r in refusals.values()],
            [("part_not_held", "node_failed"), ("part_not_held", "poisoned")],
            "only the shelf instance refuses — it is its own placement; the "
            "posts still resolve — and the product's `⊔` reading it is "
            "poisoned through it",
        )
        refusal = next(iter(refusals.values()))
        self.assertIn(pncad.NOT_HELD_RECOURSE, str(refusal))

    def test_a_resaved_part_leaves_every_assembly_resolving_its_pin(self):
        """A save through the store keeps the head it replaces, so the
        same edit made through the store's door refuses nothing: every
        assembly goes on drawing the version it pins."""
        directory = self.scratch()
        store, docs = opened(directory)
        before = evaluate(docs["layout"], resolver=store)
        shelf_node = docs["layout"].order()[3]
        thicker = bench_scene.shelf(thickness=SHELF_THICKNESS * 1.5)
        store.resave(thicker, replaces=store.current_pin(thicker.id), missing="refuse")

        after = evaluate(docs["layout"], resolver=store)
        self.assertEqual(failures(after), {})
        self.assertVolumes(volumes(after, shelf_node), volumes(before, shelf_node))

    def test_a_document_the_store_does_not_hold_refuses_naming_the_reference(self):
        directory = self.scratch()
        os.remove(directory / f"{identities()['post']}.pncad")

        _, docs = opened()
        refusals = failures(
            evaluate(docs["layout"], resolver=Workspace(str(directory)))
        )
        # The post instance fails; the row over it, each member's
        # placement and the product's `⊔` are poisoned.
        downstream = 2 + PATTERN_COUNT
        self.assertEqual(
            [r.kind for r in refusals.values()],
            ["part_unresolved"] * (1 + downstream),
        )
        self.assertEqual(
            sorted(r.reason for r in refusals.values()),
            ["node_failed"] + ["poisoned"] * downstream,
        )

    def test_a_missing_part_resolves_once_its_recourse_is_followed(self):
        """The recourse the refusal states, followed word for word: the
        part's file put in the store's directory, then the store opened
        again. A `Workspace` holds the scan it was opened with, so the
        file alone does not reach it."""
        directory = self.scratch()
        part = directory / f"{identities()['post']}.pncad"
        kept = part.read_bytes()
        part.unlink()
        _, docs = opened()
        store = Workspace(str(directory))

        (refusal,) = [
            r
            for r in failures(evaluate(docs["layout"], resolver=store)).values()
            if r.reason == "node_failed"
        ]
        self.assertIn(
            "Recourse: put the part's file in this store's directory, "
            "then open the store again",
            str(refusal),
        )

        part.write_bytes(kept)
        self.assertTrue(
            failures(evaluate(docs["layout"], resolver=store)),
            "the store opened before the file was put back does not see it",
        )
        store = Workspace(str(directory))
        self.assertEqual(failures(evaluate(docs["layout"], resolver=store)), {})


class TestAPartWhosePieceFails(unittest.TestCase):
    """A part whose own product refuses because its piece failed, one
    document down and two: the bracket's piece is an instance of the
    boss, a placement that fails on its own (`part_product_failed`), and
    the boss's piece is poisoned through its extrude
    (`part_product_poisoned`).

    The instance's message is its own short sentence: it names the
    part's failed node and points at it, and never quotes that node's
    refusal. The refusal crosses TYPED instead, as the exception's
    `__cause__` — an `EvaluationError` for the part's node, raised the
    way that node's own evaluation raises it — so a part inside a part
    is a chain of causes, one per document.

    The assembly's first node is the bracket's piece again, an instance
    of the boss, so it has the same id (both documents mint from the
    zero chain) under another label: a part's node said with the
    host's label would show.
    """

    #: The word budget a refusal the viewer draws is held to
    #: (`test_utils::refusal::BUDGET`).
    BUDGET = 75

    def setUp(self):
        directory = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, directory, ignore_errors=True)
        self.store = Workspace(str(directory))
        # The boss: its one placed body, an extrude, stored while it
        # builds.
        boss = bench_scene.prism("pncad-partroot-boss", 0.02, 0.02, 0.01)
        assemble_world_copies(boss)
        self.store.create(boss, missing="refuse")
        # The bracket: its one placement is an instance of the boss,
        # standing in the bracket's world by the identity bundle.
        building = DocRef(boss.id, pncad.content_pin(boss))
        bracket = pncad.Doc("pncad-partroot-bracket")
        self.bracket_piece = bracket.insert(Node.instantiate_part(building, bracket.world))
        bracket.apply(DocEdit.set_label(self.bracket_piece, "bracket seat"))
        # Then the boss's extrude is edited to no length, and the bracket
        # takes that version.
        (extrude,) = [n for n in boss.order() if boss.node_kind(n) == "extrude"]
        boss.apply(DocEdit.set_param(extrude, "distance", Formula.length_in(0.0, m)))
        self.store.resave(boss, replaces=building.pin, missing="refuse")
        self.boss_ref = DocRef(boss.id, pncad.content_pin(boss))
        for edit in pncad.update_references(bracket, boss.id, self.boss_ref.pin):
            bracket.apply(edit)
        assemble_world_copies(bracket)
        self.store.create(bracket, missing="refuse")
        self.bracket_ref = DocRef(bracket.id, pncad.content_pin(bracket))
        # The assembly's twin is inserted as the bracket's piece was, and
        # takes the flat version the same way.
        self.assembly = pncad.Doc("pncad-partroot-assembly")
        self.twin = self.assembly.insert(Node.instantiate_part(building, self.assembly.world))
        for edit in pncad.update_references(self.assembly, boss.id, self.boss_ref.pin):
            self.assembly.apply(edit)
        self.assembly.apply(DocEdit.set_label(self.twin, "host twin"))
        self.instance = self.assembly.insert(Node.instantiate_part(self.bracket_ref, self.assembly.world))

    def test_the_part_refusal_is_short_and_its_cause_is_typed(self):
        bracket_piece, instance = self.bracket_piece, self.instance
        refusal = failures(evaluate(self.assembly, resolver=self.store))[instance]
        self.assertEqual(refusal.kind, "part_product_failed")
        text = str(refusal)
        self.assertLessEqual(len(text.split()), self.BUDGET, text)
        self.assertEqual(
            bracket_piece, self.twin, "both documents mint from the zero chain"
        )
        seat = f'"bracket seat" ({tag(bracket_piece)})'
        self.assertIn(f"the part's {seat} failed", text)
        self.assertIn(f"repair {seat}", text)
        self.assertNotIn("host twin", text)

        # One level down: the bracket's piece, itself a part whose piece
        # failed — in the bracket's own id space, said with the
        # bracket's label and never the assembly's for the same id.
        bracket_refusal = refusal.__cause__
        self.assertIsInstance(bracket_refusal, pncad.EvaluationError)
        self.assertEqual(bracket_refusal.kind, "part_product_poisoned")
        self.assertEqual(bracket_refusal.node, bracket_piece)
        self.assertTrue(
            str(bracket_refusal).startswith(f"{seat} failed: "), str(bracket_refusal)
        )
        self.assertNotIn("host twin", str(bracket_refusal))
        self.assertNotIn(str(bracket_refusal), text, "the instance never quotes it")

        # Two levels down: the boss's extrude, as its own tree draws it.
        boss_refusal = bracket_refusal.__cause__
        self.assertIsInstance(boss_refusal, pncad.EvaluationError)
        self.assertEqual(boss_refusal.kind, "extrude")
        self.assertIsNone(boss_refusal.__cause__, "the chain ends at the refusing node")
        for level in (refusal, bracket_refusal, boss_refusal):
            with self.subTest(level=str(level)):
                self.assertLessEqual(len(str(level).split()), self.BUDGET)
        self.assertNotIn(str(boss_refusal), str(bracket_refusal))

        # Each level says which document its node is numbered in: the
        # instance is the assembly's own, and each cause is its part's.
        self.assertIsNone(refusal.document)
        self.assertEqual(bracket_refusal.document, self.bracket_ref)
        self.assertEqual(boss_refusal.document, self.boss_ref)

    def test_a_node_poisoned_through_the_part_hands_on_its_cause(self):
        # A copy of the instance's copies: a node that reads it.
        moved = self.assembly.place(self.instance, self.assembly.world)
        refusal = failures(evaluate(self.assembly, resolver=self.store))[moved]
        self.assertEqual(refusal.reason, "poisoned")
        self.assertEqual(refusal.through, self.instance)
        cause = refusal.__cause__
        self.assertIsInstance(cause, pncad.EvaluationError)
        self.assertEqual(
            (cause.node, cause.document), (self.bracket_piece, self.bracket_ref),
            "the poisoned node hands on the chain its root cause carries",
        )
        self.assertEqual(cause.__cause__.document, self.boss_ref)


class TestAPartWithAnEmptyWorld(unittest.TestCase):
    """`part_product`, reached: a part that places nothing. An empty
    world is a valid document — it saves, loads and evaluates — and
    the door that needs its product, an instance of it, refuses with
    the part's own gather refusal as the cause of its words."""

    def test_an_instance_of_a_part_that_places_nothing_refuses(self):
        directory = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, directory, ignore_errors=True)
        store = Workspace(str(directory))
        part = pncad.Doc("pncad-emptyworld-part")
        profile = part.insert(
            Node.polygon(
                [
                    (Formula.length_in(0, m), Formula.length_in(0, m)),
                    (Formula.length_in(0.02, m), Formula.length_in(0, m)),
                    (Formula.length_in(0.02, m), Formula.length_in(0.02, m)),
                ],
            )
        )
        part.insert(Node.extrude(profile, Formula.length_in(0.01, m)))
        self.assertEqual(failures(evaluate(part)), {}, "the part itself evaluates")
        assemble_world_copies(part)
        store.create(part, missing="refuse")
        assembly = pncad.Doc("pncad-emptyworld-assembly")
        instance = assembly.insert(
            Node.instantiate_part(DocRef(part.id, pncad.content_pin(part)), assembly.world)
        )
        refusal = failures(evaluate(assembly, resolver=store))[instance]
        self.assertEqual(refusal.kind, "part_product")
        self.assertIn(
            "the part has no product. Recourse: open the part and add a body to its product",
            str(refusal),
        )


class TestAPartWhosePieceIsPoisoned(unittest.TestCase):
    """`part_product_poisoned`, reached: a part whose extrude refuses and
    whose one placed copy of it never runs.

    The instance names the part's placement and points at the extrude, the
    node the author repairs; the extrude's refusal crosses TYPED as the
    exception's `__cause__`, raised the way the part's own evaluation
    raises it.
    """

    def setUp(self):
        directory = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, directory, ignore_errors=True)
        self.store = Workspace(str(directory))
        part = pncad.Doc("pncad-partpoison-part")
        profile = part.insert(
            Node.polygon(
                [
                    (Formula.length_in(0, m), Formula.length_in(0, m)),
                    (Formula.length_in(0.02, m), Formula.length_in(0, m)),
                    (Formula.length_in(0.02, m), Formula.length_in(0.02, m)),
                    (Formula.length_in(0, m), Formula.length_in(0.02, m)),
                ],
            )
        )
        self.extrude = part.insert(Node.extrude(profile, Formula.length_in(0.01, m)))
        # Placed while it builds, then edited to no length, so the
        # extrude refuses.
        self.placed = placed(part, self.extrude, Frame.translation((0.01 * m, 0 * m, 0 * m)))
        part.apply(DocEdit.set_param(self.extrude, "distance", Formula.length_in(0.0, m)))
        assemble_world_copies(part)
        self.store.create(part, missing="refuse")
        self.part = part
        self.part_ref = DocRef(part.id, pncad.content_pin(part))
        self.assembly = pncad.Doc("pncad-partpoison-assembly")
        self.instance = self.assembly.insert(Node.instantiate_part(self.part_ref, self.assembly.world))

    def test_the_instance_carries_the_failure_that_poisoned_the_piece(self):
        refusal = failures(evaluate(self.assembly, resolver=self.store))[self.instance]
        self.assertEqual(refusal.kind, "part_product_poisoned")
        text = str(refusal)
        self.assertIn(f"poisoned Place {tag(self.placed)}, which its product reads", text)
        self.assertIn(f"repair Extrude {tag(self.extrude)}", text)

        cause = refusal.__cause__
        self.assertIsInstance(cause, pncad.EvaluationError)
        self.assertEqual(cause.kind, "extrude")
        self.assertEqual(
            (cause.node, cause.document),
            (self.extrude, self.part_ref),
            "the cause is the extrude, in the part's id space",
        )
        self.assertIsNone(cause.__cause__, "the chain ends at the refusing node")
        self.assertNotIn(str(cause), text, "the instance never quotes it")

    def test_the_parts_own_gather_names_the_piece_and_its_failed_ancestor(self):
        """`ProductError.node` and `.through` are the standing's."""
        with self.assertRaises(pncad.ProductError) as caught:
            pncad.product(self.part, evaluate(self.part))
        refusal = caught.exception
        self.assertEqual(refusal.variant, "read_poisoned")
        self.assertEqual(
            (refusal.node, refusal.through),
            (self.placed, self.extrude),
            "the poisoned placement, and the failed ancestor that poisoned it",
        )

    def test_two_documents_down_the_cause_chain_ends_at_the_failing_node(self):
        """A bracket whose piece is a placement of an instance of the
        part: the bracket's piece is poisoned through
        that failed instance, and the chain runs instance, instance,
        extrude. The inner instance is placed into a space of its own, so
        it is no piece of the bracket's product."""
        # The bracket is placed while the part builds — the gesture
        # reads the instance's faces — and then pinned to the part as
        # it stands, edited to no length.
        def at_length(length):
            self.part.apply(
                DocEdit.set_param(self.extrude, "distance", Formula.length_in(length, m))
            )
            self.store.resave(self.part, replaces=self.store.current_pin(self.part.id), missing="refuse")
            return pncad.content_pin(self.part)

        building = DocRef(self.part.id, at_length(0.01))
        bracket = pncad.Doc("pncad-partpoison-bracket")
        inner = bracket.insert(Node.instantiate_part(building, bracket.new_space()))
        placed(bracket, inner, Frame.translation((0.01 * m, 0 * m, 0 * m)))
        flat = at_length(0.0)
        for edit in pncad.update_references(bracket, self.part.id, flat):
            bracket.apply(edit)
        assemble_world_copies(bracket)
        self.store.create(bracket, missing="refuse")
        bracket_ref = DocRef(bracket.id, pncad.content_pin(bracket))
        assembly = pncad.Doc("pncad-partpoison-deep-assembly")
        instance = assembly.insert(Node.instantiate_part(bracket_ref, assembly.world))

        refusal = failures(evaluate(assembly, resolver=self.store))[instance]
        self.assertEqual(refusal.kind, "part_product_poisoned")
        middle = refusal.__cause__
        self.assertIsInstance(middle, pncad.EvaluationError)
        self.assertEqual(middle.kind, "part_product_poisoned")
        self.assertEqual((middle.node, middle.document), (inner, bracket_ref))
        last = middle.__cause__
        self.assertIsInstance(last, pncad.EvaluationError)
        self.assertEqual(last.kind, "extrude")
        # The extrude fails in the version the bracket's pin names.
        self.assertEqual((last.node, last.document), (self.extrude, DocRef(self.part.id, flat)))
        self.assertIsNone(last.__cause__, "the chain ends at the refusing node")


#: The deepest nesting that evaluates: `part_depth_exceeded`'s sentence
#: names it.
DEPTH_BOUND = 1024

#: The most causes a raised chain links (`LINKED_LEVELS` in the binding):
#: deeper levels fold into the last one, one line each.
LINKED_CAUSES = 256

#: The child process `TestNestingPastTheBound` runs: a chain of
#: `DEPTH_BOUND + 1` documents over the post, each instantiating the one
#: below, stored in a `Workspace` and evaluated from the top. In mode
#: `thread` it evaluates on a `threading.Thread` and prints what the
#: top instance's refusal chain says, one JSON object; in mode
#: `uncaught` it lets the refusal reach the interpreter's own
#: excepthook. A crash prints nothing and dies on a signal.
_PAST_THE_BOUND = """
import json, shutil, sys, tempfile, threading
from pathlib import Path

import bench_scene
from pncad import DocRef, Doc, EvaluationError, Node, Workspace, content_pin, evaluate

levels, mode = int(sys.argv[1]), sys.argv[2]
directory = Path(tempfile.mkdtemp())
try:
    store = Workspace(str(directory))
    below = bench_scene.post()
    store.create(below, missing="refuse")
    first = None
    for level in range(1, levels + 1):
        doc = Doc(f"pncad-depth-level-{level}")
        instance = doc.insert(Node.instantiate_part(DocRef(below.id, content_pin(below)), doc.world))
        # Each level stands its copy on its floor by the identity
        # bundle.
        bench_scene.on_floor(doc, instance)
        doc.set_product(instance)
        store.create(doc, missing="refuse")
        first = first or doc
        below = doc
    top = Doc("pncad-depth-top")
    instance = top.insert(Node.instantiate_part(DocRef(below.id, content_pin(below)), top.world))
    if mode == "uncaught":
        evaluate(top, resolver=store).value(instance)
    said = {}

    def descend():
        try:
            evaluate(top, resolver=store).value(instance)
        except EvaluationError as refusal:
            chain = [refusal]
            while chain[-1].__cause__ is not None:
                chain.append(chain[-1].__cause__)
            said["top"] = chain[0].kind
            said["causes"] = len(chain) - 1
            said["last"] = chain[-1].kind
            said["last_lines"] = str(chain[-1]).splitlines()
            said["in_the_first_level"] = chain[-1].document.id == first.id

    thread = threading.Thread(target=descend)
    thread.start()
    thread.join()
    print(json.dumps(said))
finally:
    shutil.rmtree(directory, ignore_errors=True)
"""


class TestNestingPastTheBound(unittest.TestCase):
    """A chain one document past the bound refuses typed from a
    `threading.Thread`, rather than killing the interpreter.

    The evaluation runs in a child process because the failure this row
    guards against is a dead process, which would take the suite with it
    if it ran here.
    """

    def past_the_bound(self, mode):
        return subprocess.run(
            [sys.executable, "-c", _PAST_THE_BOUND, str(DEPTH_BOUND), mode],
            cwd=Path(__file__).resolve().parent,
            capture_output=True,
            text=True,
            timeout=600,
            check=False,
        )

    def test_a_chain_one_past_the_bound_refuses_depth_exceeded_on_a_thread(self):
        child = self.past_the_bound("thread")
        self.assertEqual(
            child.returncode,
            0,
            f"the interpreter survives the descent: {child.stderr[-2000:]}",
        )
        said = json.loads(child.stdout)
        self.assertEqual(said["top"], "part_product_failed")
        self.assertEqual(
            said["causes"],
            LINKED_CAUSES,
            "the chain links as many causes as every interpreter can print",
        )
        self.assertEqual(said["last"], "part_depth_exceeded")
        self.assertTrue(
            said["in_the_first_level"],
            "the last cause is raised for the refusing node, in the document "
            "at the bound, the one instantiating the post",
        )
        sentence, *above = said["last_lines"]
        self.assertIn(f"deeper than {DEPTH_BOUND} documents", sentence)
        self.assertIn(
            "Recourse: flatten the assembly so its parts nest fewer documents deep",
            sentence,
        )
        self.assertEqual(
            len(above) + LINKED_CAUSES,
            DEPTH_BOUND,
            "the last cause holds one line for each document it stands for",
        )

    def test_an_uncaught_refusal_one_past_the_bound_prints_every_level(self):
        """The interpreter's own excepthook prints the whole refusal: the
        sentence, and one line per document it was carried up through.
        CPython 3.11's excepthook recurses once per linked cause and
        prints nothing past its recursion limit; this row runs on the
        interpreter the suite runs on."""
        child = self.past_the_bound("uncaught")
        self.assertEqual(child.returncode, 1, child.stderr[-2000:])
        self.assertNotIn("lost sys.stderr", child.stderr)
        self.assertIn(f"deeper than {DEPTH_BOUND} documents", child.stderr)
        self.assertEqual(
            len(re.findall(r"the part's Instance [0-9a-f]{12} failed", child.stderr)),
            DEPTH_BOUND,
            "one line for the instance and one for each document above the bound",
        )
        self.assertRegex(
            child.stderr.rstrip().splitlines()[-1],
            r"^pncad\.EvaluationError: Instance [0-9a-f]{12} failed",
            "the traceback ends at the refusal that was raised",
        )


class TestTheMemoIsObservable(CorpusCase):
    """PYPU's banked finding — "memoized recompute is unobservable from
    Python" — closed at the same signature.

    `reused` and `recomputed` were already bound and could only ever
    read (0, n): with no way to pass a prior, nothing could be reused.
    `prior=` is what makes them a measurement.
    """

    def test_a_prior_reuses_every_node_of_an_unchanged_document(self):
        store, docs = opened()
        first = evaluate(docs["layout"], resolver=store)
        again = evaluate(docs["layout"], resolver=store, prior=first)
        self.assertEqual((first.reused, first.recomputed), (0, LAYOUT_NODES))
        self.assertEqual((again.reused, again.recomputed), (LAYOUT_NODES, 0))

    def test_the_two_counters_account_for_every_node_that_ran_or_was_reused(self):
        """The invariant is `reused + recomputed == len(order) -
        poisoned`, not `== len(order)`.

        A poisoned node never ran, and the kernel's bookkeeping counts
        it in NEITHER column (a node that ran and FAILED is counted, in
        `recomputed`). The all-success documents below make the two
        forms indistinguishable, which is exactly why the refusal path
        is asserted beside them rather than left to inference — the
        first version of this row tested only the successes and let a
        false docstring through review.
        """
        store, docs = opened()
        for label, doc in docs.items():
            with self.subTest(document=label):
                first = evaluate(doc, resolver=store)
                again = evaluate(doc, resolver=store, prior=first)
                for evaluation in (first, again):
                    self.assertEqual(
                        evaluation.reused + evaluation.recomputed,
                        len(evaluation.order()) - poisoned(evaluation),
                    )
                    self.assertEqual(poisoned(first), 0, "nothing refuses here")

    def test_on_a_refusal_path_the_counters_undershoot_by_the_poisonings(self):
        """The no-resolver layout: two instantiate nodes RUN and fail,
        and everything over them — the row and its members'
        placements — is poisoned and never runs. So the sum is
        2 against every node in `order()` — and the difference is
        exactly the poisoning."""
        _, docs = opened()
        refusing = evaluate(docs["layout"])
        self.assertEqual(poisoned(refusing), LAYOUT_NODES - 2)
        self.assertEqual(len(refusing.order()), LAYOUT_NODES)
        self.assertEqual((refusing.reused, refusing.recomputed), (0, 2))
        self.assertEqual(
            refusing.reused + refusing.recomputed,
            len(refusing.order()) - poisoned(refusing),
        )

    def test_a_memo_hit_never_asks_the_seam(self):
        """The counters agree with each other: an instance served from
        the memo does not resolve its reference, so a fully reused run
        crosses the seam zero times — and needs no resolver to do it."""
        store, docs = opened()
        first = evaluate(docs["layout"], resolver=store)
        self.assertEqual(first.part_evaluations, 2)
        again = evaluate(docs["layout"], prior=first)
        self.assertEqual((again.reused, again.recomputed), (LAYOUT_NODES, 0))
        self.assertEqual(again.part_evaluations, 0)

    def test_an_edit_recomputes_only_the_cone_below_it(self):
        """The memo's point, measured on a part document: make the post
        twice as long and the section drawn under it is still reused.

        Putting an expression into an authoring step is a named gap, so
        the length is not a parameter this document holds and the edit
        is the one a Python author actually has — delete the extrude
        and insert a longer one over the same profile. What the memo
        answers to is the same either way: the profile is unchanged, so
        it is served, and only the nodes that changed run.
        """
        _, docs = opened()
        post = docs["post"]
        first = evaluate(post)
        profile, extrude, placed = post.order()
        post.apply(DocEdit.delete_node(placed))
        post.apply(DocEdit.delete_node(extrude))
        post.place(post.insert(Node.extrude(profile, Formula.length_in(2 * POST_HEIGHT, m))), post.world)
        again = evaluate(post, prior=first)
        # ONE reused: the post's section, which is what the deleted
        # extrude consumed, and it did not move; the new extrude and
        # its placement run.
        self.assertEqual(post.order()[:1], [profile])
        self.assertEqual((again.reused, again.recomputed), (1, 2))
        self.assertVolumes(volumes(again, again.order()[-1]), [2 * POST_VOLUME])

    def test_a_prior_of_another_document_reuses_nothing_and_is_legal(self):
        """The memo is PER DOCUMENT (DI3): an evaluation carries the
        id of the document it is of, and a prior from elsewhere is
        REFUSED whole — dropped before the first node is looked up,
        never mined for a hit. `evaluate` stays total: the run reuses
        nothing and recomputes everything, with no refusal and no
        wrong answer."""
        store, docs = opened()
        prior = evaluate(docs["post"])
        stand = evaluate(docs["stand"], resolver=store, prior=prior)
        self.assertEqual(stand.reused, 0)
        self.assertEqual(failures(stand), {})

    def test_a_sibling_assembly_over_the_same_parts_still_reuses_nothing(self):
        """The sharp form of the same fact, and the one that shows why
        "a key is content, not position" was the wrong sentence.

        A sibling of the layout that opens with the layout's own first
        inserts, a space of its own and the post instance placed into it
        over the SAME document at the SAME pin with the same bundle,
        agrees with it on content, and two
        documents built from one recipe CAN mint the same ids. What
        makes the overlap worth nothing is not luck but DI3's refusal:
        the prior is of another document, so it is dropped whole and
        every node of the sibling recomputes.
        """
        store, docs = opened()
        layout = evaluate(docs["layout"], resolver=store)
        post = docs["post"]
        sibling = Doc("pncad-layout-sibling")
        sibling.insert(Node.instantiate_part(DocRef(post.id, content_pin(post)), sibling.new_space()))
        again = evaluate(sibling, resolver=store, prior=layout)
        shared = [n for n in again.order() if n in layout.order()]
        self.assertTrue(shared, "the two share an id, so the memo could have hit")
        self.assertEqual(failures(again), {})
        self.assertEqual(again.reused, 0, "no cross-document reuse, by construction")
        self.assertEqual(again.recomputed, len(again.order()))


class TestTheMemoServesWithoutTheSeamsGates(CorpusCase):
    """**The memo hits before the resolver is consulted.** A reused
    `InstantiatePart` node never asks the store, so the seam's
    AVAILABILITY refusals are raised only for nodes that actually
    re-resolve.

    These rows ASSERT that contract rather than lamenting it, because
    it is now stated at the door (`evaluate`'s `prior=`, in the stub
    and in `py/value.rs`) and the audit page's A4 sentence is qualified
    the same way. What they pin is the shape, so a kernel that ever
    changes it goes red HERE, in a place that names the decision.

    Two framings of the served value, and both are true at once:

    * Against the STORE it is stale — the natural memo workflow (edit
      a part, re-evaluate with the prior) serves the old body.
    * Against the DOCUMENT it is exactly right — the memo serves what
      this document's own `DocRef` pins, certified by content key.
      Nothing is retargeted; what is skipped is the RE-CHECK.

    That is correct BY DESIGN (`crates/editor-core/IDENTITY.md` DI2):
    the memo is a pure function of the document, and for an instantiate
    node the pin IS the content, so the served value is exactly what
    the document pins. Putting store state into memo admission would
    make an evaluation with a prior depend on the filesystem, against
    D9, and cost a seam crossing per reused node. Store freshness is
    the mounting SESSION's, not the memo's — which is why these rows
    pin what they pin, and why weakening them would be a change of
    design and not a change of test. Adopted from the reviewer probe
    branches `lib/g18a-r1b-probes` (two rows, red as written against
    the unstated contract) and `lib/g18a-r2-probes` (`R2P1`).
    """

    def test_the_coincidence_door_reads_the_parts_the_run_read(self):
        """`Evaluation.coincidences` is a question about a finished run:
        two posts stood flush are answered the same after the post's
        file is written over. Red where the door asks the store again:
        it holds no such version, and the rows read as not built."""
        directory = self.scratch()
        store, docs = opened(directory)
        post = DocRef(docs["post"].id, content_pin(docs["post"]))
        doc = Doc()
        for x in (0.0, POST_SECTION):
            by = [MateValue(Coord.slide("x"), Formula.length_in(x, m))] if x else []
            doc.insert(Node.instantiate_part(post, doc.world, Placed.unmated(by)))
        assemble_world_copies(doc)
        joined = doc.order()[-1]
        ev = evaluate(doc, resolver=store)
        self.assertEqual(failures(ev), {})

        def answers():
            return [(r.relation, r.site, r.rung, r.residual) for r in ev.coincidences(joined)]

        before = answers()
        self.assertTrue(
            any(site == "census_at_rest" for _, site, _, _ in before), "the flush walls are a row"
        )
        self.rewrite_by_hand(directory, bench_scene.post(height=2 * POST_HEIGHT))
        self.assertEqual(answers(), before)

    def test_a_prior_serves_a_version_not_held_without_refusing(self):
        directory = self.scratch()
        store, docs = opened(directory)
        before = evaluate(docs["layout"], resolver=store)
        self.assertEqual(failures(before), {})
        shelf_node = docs["layout"].order()[3]
        pinned_body = volumes(before, shelf_node)

        self.rewrite_by_hand(directory, bench_scene.shelf(thickness=SHELF_THICKNESS * 1.5))

        # The same call, the same store, differing only in the prior.
        fresh = evaluate(docs["layout"], resolver=store)
        self.assertEqual(
            [r.kind for r in failures(fresh).values()],
            ["part_not_held"] * 2,
            "an evaluation that ASKS refuses the version not held",
        )

        memoized = evaluate(docs["layout"], resolver=store, prior=before)
        self.assertEqual(
            failures(memoized), {}, "the memo never asks, so nothing refuses"
        )
        self.assertEqual((memoized.reused, memoized.recomputed), (LAYOUT_NODES, 0))
        self.assertEqual(memoized.part_evaluations, 0, "the seam is not crossed")
        self.assertVolumes(
            volumes(memoized, shelf_node),
            pinned_body,
        )

    def test_a_prior_serves_a_missing_document_without_refusing(self):
        """The same contract on the other availability arm — the class
        is `part_not_held` AND `part_unresolved`, so fixing or
        pinning only one would be a half-answer."""
        directory = self.scratch()
        store, docs = opened(directory)
        before = evaluate(docs["layout"], resolver=store)

        os.remove(directory / f"{identities()['post']}.pncad")
        gone = Workspace(str(directory))

        self.assertEqual(
            sorted(
                r.kind
                for r in failures(evaluate(docs["layout"], resolver=gone)).values()
            ),
            ["part_unresolved"] * (3 + PATTERN_COUNT),
            "an evaluation that ASKS refuses the document that is not there",
        )
        memoized = evaluate(docs["layout"], resolver=gone, prior=before)
        self.assertEqual(failures(memoized), {})
        self.assertEqual((memoized.reused, memoized.recomputed), (LAYOUT_NODES, 0))
        self.assertEqual(memoized.part_evaluations, 0)

    def test_a_prior_evaluates_an_assembly_with_no_resolver_at_all(self):
        """The limit case of the same rule, and the one the unit always
        asserted: with every node a memo hit, the seam is not needed."""
        store, docs = opened()
        before = evaluate(docs["layout"], resolver=store)
        after = evaluate(docs["layout"], prior=before)
        self.assertEqual(failures(after), {}, "no part_no_resolver either")
        self.assertEqual((after.reused, after.recomputed), (LAYOUT_NODES, 0))
        self.assertEqual(after.part_evaluations, 0)


class TestTheResolverSnapshot(CorpusCase):
    """WHEN the store is read: at the `evaluate` call, not at
    `Workspace(...)` and not at some earlier freeze.

    `Workspace.resolver()` copies the id -> path scan per call, which
    makes the resolver a snapshot AS OF THE CALL — so a write through
    the same Python object is visible to the next `evaluate`, and no
    caller has to rebuild a store to be seen. Adopted from
    `lib/g18a-r1b-probes`, which asked whether the unit's own
    pin-mismatch row needed the fresh `Workspace` it was building. It
    did not, and it no longer builds one.
    """

    def test_a_resave_through_the_same_object_is_seen_by_a_later_evaluate(self):
        directory = self.scratch()
        store, docs = opened(directory)
        thicker = bench_scene.shelf(thickness=SHELF_THICKNESS * 1.5)
        store.resave(thicker, replaces=store.current_pin(thicker.id), missing="refuse")
        layout = docs["layout"]
        for edit in store.update_to_store(layout, thicker.id):
            layout.apply(edit)
        self.assertEqual(
            failures(evaluate(layout, resolver=store)),
            {},
            "the store a resave went through sees its own write: the "
            "layout moved onto the new version resolves it",
        )

    def test_a_create_before_the_call_is_inside_the_snapshot(self):
        directory = self.scratch()
        os.remove(directory / f"{identities()['post']}.pncad")
        gone = Workspace(str(directory))
        _, whole = opened()

        self.assertEqual(
            sorted(
                r.kind
                for r in failures(evaluate(whole["layout"], resolver=gone)).values()
            ),
            ["part_unresolved"] * (3 + PATTERN_COUNT),
        )
        gone.create(whole["post"], missing="refuse")
        self.assertEqual(
            failures(evaluate(whole["layout"], resolver=gone)),
            {},
            "a create before the call is inside the snapshot",
        )


class TestTheSceneEvaluatesToWhatTheTourAsserts(CorpusCase):
    """The scene's material and its placements, read off the store.

    A VOLUME is invariant under placement, so the rows above could all
    be met by a scene that put the parts anywhere at all. This is the
    cheapest oracle that reads POSITION, through the tessellator the
    binding already exposes.
    """

    def test_the_placed_posts_lie_where_the_scene_places_them(self):
        """It pins three things a volume cannot: the placement's
        ROTATION — the post is on its side, so its long axis is x and
        its square section is y-z — the FLAT_PACK_GAP that stands it
        clear of the bench, and the pattern's extent along +y.

        The placed copies' box, through the tessellator the binding
        already exposes: the pattern master stands in a space of its
        own at its part's own coordinates, so the posts are read where each
        pattern copy's world mate lays it, and the row below is what
        separates the posts inside the box.
        """
        store, docs = opened()
        evaluation = evaluate(docs["layout"], resolver=store)
        # The posts' world copies: each member's placement.
        posts = docs["layout"].placements()[3:]
        positions = [
            p
            for placed in posts
            for body in evaluation.value(placed).bodies()
            for p in body.tessellate(5 * mm).positions
        ]
        axes = [[p[i].meters for p in positions] for i in range(3)]
        self.assertEqual(
            tuple((round(min(a), 9), round(max(a), 9)) for a in axes),
            (
                (round(FLAT_PACK_GAP, 9), round(FLAT_PACK_GAP + POST_HEIGHT, 9)),
                (0.0, round((PATTERN_COUNT - 1) * PATTERN_SPACING + POST_SECTION, 9)),
                (0.0, round(POST_SECTION, 9)),
            ),
            "the posts lie on their side beside the bench, stepped along +y",
        )

    def test_each_placed_post_answers_at_its_own_step(self):
        """Where each post actually IS, one cap frame per placed copy —
        the COUNT and the SPACING, which an outline over the whole
        family cannot separate.

        The cap is the post's top in its own coordinates; lying down
        about +y puts it at the -x end, which is why every one of them
        answers at exactly FLAT_PACK_GAP. Its frame's origin is the
        post's sketch origin carried there, the section's corner, so
        each copy answers at its own step and not at the section's
        middle.
        """
        store, docs = opened()
        evaluation = evaluate(docs["layout"], resolver=store)
        read = sorted(
            tuple(round(c.meters, 9) for c in evaluation.face_frame(placed, cap).origin)
            for placed in docs["layout"].placements()[3:]
            for cap in evaluation.select(
                placed,
                bench_scene.cap_selector(
                    CapEnd.End, [SegTag.Member, SegTag.OfPart]
                ),
            )
        )
        self.assertEqual(
            read,
            [
                (
                    round(FLAT_PACK_GAP, 9),
                    round(index * PATTERN_SPACING, 9),
                    0.0,
                )
                for index in range(PATTERN_COUNT)
            ],
        )

    def test_the_store_holds_exactly_the_four_documents_the_scene_authors(self):
        store, _ = opened()
        self.assertEqual(sorted(store.documents()), sorted(identities().values()))
        self.assertEqual(sorted(identities()), ["layout", "post", "shelf", "stand"])


#: The tour's arithmetic vocabulary: the names its constants and its
#: placement literals are built from, with the values `bench_scene`
#: declares. `PI` is `std::f64::consts::PI`, which the flat-pack's
#: rotation is a quarter of.
TOUR_NAMES = {
    "CRATE_WIDTH": bench_scene.CRATE_WIDTH,
    "CRATE_DEPTH": bench_scene.CRATE_DEPTH,
    "CRATE_HEIGHT": bench_scene.CRATE_HEIGHT,
    "CRATE_SLIDE": bench_scene.CRATE_SLIDE,
    "POST_SECTION": POST_SECTION,
    "POST_HEIGHT": POST_HEIGHT,
    "SHELF_LENGTH": SHELF_LENGTH,
    "SHELF_DEPTH": SHELF_DEPTH,
    "SHELF_THICKNESS": SHELF_THICKNESS,
    "FLAT_PACK_GAP": FLAT_PACK_GAP,
    "PI": math.pi,
}

_ARITHMETIC = {
    ast.Add: operator.add,
    ast.Sub: operator.sub,
    ast.Mult: operator.mul,
    ast.Div: operator.truediv,
}


def tour_value(source):
    """What a Rust arithmetic expression over `TOUR_NAMES` is worth.

    The tour spells its derived seats and its placement offsets as
    FORMULAS over the base dimensions, and the formula is what changes
    when a seat moves — so the guard reads the expression and computes
    it rather than comparing a number that would move on both sides at
    once. Rust's arithmetic on `f64` literals and its array literals
    are also Python's, so the expression is parsed rather than
    translated; anything richer than `+ - * /`, a name, a number, a
    parenthesis and a bracketed list refuses instead of guessing.
    """

    def walk(node):
        if isinstance(node, ast.Constant) and isinstance(node.value, (int, float)):
            return float(node.value)
        if isinstance(node, ast.Name):
            return TOUR_NAMES[node.id]
        if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.USub):
            return -walk(node.operand)
        if isinstance(node, ast.BinOp) and type(node.op) in _ARITHMETIC:
            return _ARITHMETIC[type(node.op)](walk(node.left), walk(node.right))
        if isinstance(node, (ast.List, ast.Tuple)):
            return tuple(walk(element) for element in node.elts)
        raise AssertionError(f"not the tour's arithmetic: {source!r}")

    return walk(ast.parse(source.strip(), mode="eval").body)


class TestTheSceneIsTheToursOwn(unittest.TestCase):
    """`bench_scene` claims to be the tour's bench. This is the guard
    that holds it to that.

    `demos/tour` is a detached workspace — its own `[workspace]` table,
    excluded from the root manifest — so no test here can call its
    authoring functions and compare documents. What it can do is READ
    THE SOURCE, and every number the scene is built from is declared
    there as a constant or written at a named call site. The file
    header says what that reaches and what it does not.
    """

    @classmethod
    def setUpClass(cls):
        cls.source = TOUR.read_text(encoding="utf-8")

    def body_of(self, function):
        """The text of one of the tour's authoring functions."""
        start = self.source.index(f"fn {function}(")
        return self.source[start : self.source.index("\n}\n", start)]

    def declared(self, name, kind):
        """The right-hand side of a `const` the tour declares."""
        found = re.search(rf"^const {name}: {kind} = (.+);$", self.source, re.M)
        self.assertIsNotNone(found, f"{name} is no longer declared in the tour")
        return found.group(1)

    def assertScene(self, found, want, what):
        """A tour reading against the Python scene's own value."""
        self.assertEqual(found, want, f"{what} moved in the tour")

    def test_the_base_dimensions_still_match_the_tour(self):
        for name, value in TOUR_NAMES.items():
            if name == "PI":
                continue
            with self.subTest(constant=name):
                self.assertScene(tour_value(self.declared(name, "f64")), value, name)

    def test_the_derived_seats_still_use_the_tours_formulas(self):
        """The hole a value comparison leaves: `SEAT_A` and `SEAT_B`
        are COMPUTED from the bases, so a guard that read only the
        bases passed a changed formula. The formula is read and
        evaluated here, against the values `bench_scene` derives the
        same way. (The post's seat is its cap FACE, not a formula —
        the stand row below reads that call site.)"""
        for name, value in (
            ("SEAT_A", SEAT_A),
            ("SEAT_B", SEAT_B),
            ("PIVOT", bench_scene.PIVOT),
        ):
            with self.subTest(constant=name):
                self.assertScene(
                    tour_value(self.declared(name, r"\[f64; 3\]")), value, name
                )

    def test_the_swings_still_match_the_tour(self):
        swings = re.findall(r'bench_swing\("\w+", ([\d.]+)\)', self.source)
        self.assertScene(tuple(map(float, swings)), bench_scene.SWINGS, "SWINGS")

    def test_the_flat_packs_placement_literals_still_match_the_tour(self):
        """The layout's placements are literals at their call sites,
        read by nothing until this row: the post's rotation and offset,
        the row's count and pitch, the shelf's offset."""
        layout = self.body_of("layout_doc")
        placed = re.search(
            r"Coord::Spin\(Some\(TargetAxis::(\w)\)\),\s*crate::world::turn\((\d+),\s*(true|false)\),?\s*\)\];"
            r"\s*values\.extend\(crate::world::slides\((\[[^\]]*\])\)\)",
            layout,
        )
        self.assertIsNotNone(placed, "the post is no longer placed by a spin and slides")
        self.assertScene(placed.group(1), "Y", "the post's axis")
        turned = -math.tau if placed.group(3) == "true" else math.tau
        self.assertScene(
            turned / int(placed.group(2)), -math.pi / 2, "the post's rotation"
        )
        self.assertScene(
            tour_value(placed.group(4)),
            (FLAT_PACK_GAP + POST_HEIGHT, 0.0, 0.0),
            "the post's flat-pack offset",
        )

        count = re.search(r'index_decl\(\s*k\.clone\(\),\s*pe\("(\d+)", &scope\)', layout)
        self.assertIsNotNone(count, "layout_doc no longer authors its count inline")
        self.assertScene(int(count.group(1)), PATTERN_COUNT, "PATTERN_COUNT")
        spacing = re.search(r'TargetAxis::Y\),\s*pe\("(\d+) mm", &scope\)', layout)
        self.assertIsNotNone(spacing, "layout_doc no longer authors its spacing in mm")
        self.assertScene(
            int(spacing.group(1)) / 1000.0, PATTERN_SPACING, "PATTERN_SPACING"
        )

        shelf = re.search(r"shelf_i,\s*crate::world::slides\((\[[^\]]*\])\)", layout)
        self.assertIsNotNone(shelf, "the shelf is no longer placed by slides")
        self.assertScene(
            tour_value(shelf.group(1)),
            (FLAT_PACK_GAP, FLAT_PACK_SHELF_Y, 0.0),
            "the shelf's flat-pack offset",
        )

    def test_the_stands_placement_and_seats_still_match_the_tour(self):
        """The near post's inset — the spot its values set it at in the
        stand's space — and the seat each of the two mates is authored
        against IN DOCUMENT ORDER: a swapped pair of seats is a
        different bench that every volume in this file would still
        accept."""
        stand = self.body_of("stand_doc")
        root = re.search(r"let spot = (\[[^\]]*\]);", stand)
        self.assertIsNotNone(root, "the near post no longer stands at a spot")
        self.assertScene(
            tour_value(root.group(1)),
            (0.0, ROOT_OFFSET_Y, 0.0),
            "the near post's spot",
        )
        # The two mates' seats, read in document order: whatever spells
        # the values that put each shelf seat on its post's cap, the
        # tour names the shelf's seat by its constant, each in its own
        # mate's values.
        seats = list(dict.fromkeys(re.findall(r"\b(SEAT_[AB])\b", stand)))
        self.assertEqual(len(seats), 2, "the stand no longer names exactly two seats")
        named = {"SEAT_A": SEAT_A, "SEAT_B": SEAT_B}
        self.assertScene(
            tuple(named[seat] for seat in seats),
            tuple(seat for mate in STAND_SEATS for seat in mate if seat in named.values()),
            "the stand's mate seats",
        )


if __name__ == "__main__":
    unittest.main()
