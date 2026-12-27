"""The document surface, and the D9 bit-precision seed.

§L3: Python speaks Doc/DocEdit/evaluate — never an arena key. Every
test here goes through a document; none reaches into the kernel.
"""

import json
import math
import struct
import unittest

import pncad
from pncad import (
    Cmp,
    Distribution,
    Doc,
    DocEdit,
    FreeVar,
    FreeValue,
    EditError,
    EntityKind,
    EvaluationError,
    Formula,
    Frame,
    GeomPred,
    NamePat,
    LoftMatch,
    Node,
    start,
    Pose2Def,
    StationMove,
    VarName,
    Piece,
    Role,
    Selector,
    Start,
    StepHandleError,
    StepId,
    circle_split,
    evaluate,
    Settle,
    import_step,
    load,
    m,
    rad,
)
from placing import against, axes_at, placed
from spoken import tag
from measuring import BUDGET, PINNED, met, pinned


def strands(doc):
    """The last edit's maintenance without the anonymous variables it
    retired: a rewrite retires the variables its old values were
    written in (VR7), which a row about names does not ask about."""
    return [row for row in doc.last_maintenance if row.variant != "anonymous_var_removed"]


def unit_box(doc, width, depth, height, on=None):
    """Insert a rectangular prism rooted at its own origin, placed
    against `on` where it is combined with it."""
    return slab(doc, (0 * m, width), (0 * m, depth), (0 * m, height), on)


def slab(doc, x, y, z, on=None):
    """Insert the axis-aligned box [x0,x1] x [y0,y1] x [z0,z1]: in its
    own coordinates where it stands alone (`z0` zero), placed against
    `on` where it is combined with it."""
    x0, x1 = x
    y0, y1 = y
    z0, z1 = z
    profile = doc.insert(
        Node.polygon(
            [
                (Formula.literal(x0), Formula.literal(y0)),
                (Formula.literal(x1), Formula.literal(y0)),
                (Formula.literal(x1), Formula.literal(y1)),
                (Formula.literal(x0), Formula.literal(y1)),
            ],
        )
    )
    body = doc.insert(Node.extrude(profile, Formula.literal(z1 - z0)))
    if on is None:
        assert z0.meters == 0.0, "a box standing alone sits on its own xy"
        return body
    return against(doc, on, body, Frame.translation((0 * m, 0 * m, z0)))


class TestDocumentEditing(unittest.TestCase):
    def test_an_empty_document_has_no_nodes(self):
        doc = Doc()
        self.assertEqual(len(doc), 0)
        self.assertEqual(doc.node_count, 0)

    def test_insert_mints_ids_and_grows_the_document(self):
        doc = Doc()
        box = unit_box(doc, 2 * m, 3 * m, 1 * m)
        # TWO: the profile, and the extrude.
        self.assertEqual(doc.node_count, 2)
        self.assertIn(box, doc.order())

    def test_edits_go_through_the_docedit_vocabulary(self):
        doc = Doc()
        minted = doc.apply(
            DocEdit.insert_node(
                Node.polygon(
                    [
                        (Formula.length_in(0, m), Formula.length_in(0, m)),
                        (Formula.length_in(1, m), Formula.length_in(0, m)),
                        (Formula.length_in(1, m), Formula.length_in(1, m)),
                    ]
                )
            )
        )
        self.assertIsNotNone(minted)
        self.assertEqual(doc.node_count, 1)

    def test_a_refused_edit_leaves_the_document_untouched(self):
        doc = Doc()
        box = unit_box(doc, 1 * m, 1 * m, 1 * m)
        before = doc.node_count
        with self.assertRaises(pncad.EditError) as caught:
            # An extrude reads a profile, not a body.
            doc.insert(Node.extrude(box, Formula.length_in(1, m)))
        # The refusal carries a stable tag, not prose (§L4).
        self.assertEqual(caught.exception.variant, "slot_var_kind")
        self.assertEqual(doc.node_count, before)
        self.assertTrue(evaluate(doc).succeeded(box))

    def test_unknown_node_is_a_typed_evaluation_error(self):
        doc = Doc()
        box = unit_box(doc, 1 * m, 1 * m, 1 * m)
        # A second, LARGER document mints ids the first never used.
        other = Doc()
        unit_box(other, 1 * m, 1 * m, 1 * m)
        unit_box(other, 1 * m, 1 * m, 1 * m)
        stray = [n for n in other.order() if n not in doc.order()]
        self.assertTrue(stray, "the larger document minted unused ids")

        ev = evaluate(doc)
        self.assertTrue(ev.succeeded(box))
        with self.assertRaises(EvaluationError) as caught:
            ev.value(stray[-1])
        self.assertEqual(caught.exception.reason, "unknown_node")
        self.assertEqual(caught.exception.node, stray[-1])


class TestNodeKindReadDoor(unittest.TestCase):
    """`Doc.node_kind` — the read half of the `Node.*` constructors.

    The vocabulary itself is pinned Rust-side
    (`the_node_kind_vocabulary_matches_its_committed_roster`, which
    reads `src/node_kind.rs` and `pncad.pyi`). What is executed here is
    the MAPPING that pin cannot make: which node answers which word,
    driven through real documents.
    """

    def test_each_authored_node_answers_its_own_word(self):
        doc = Doc()
        profile = doc.insert(
            Node.polygon(
                [
                    (Formula.length_in(0, m), Formula.length_in(0, m)),
                    (Formula.length_in(1, m), Formula.length_in(0, m)),
                    (Formula.length_in(1, m), Formula.length_in(1, m)),
                ]
            )
        )
        solid = doc.insert(Node.extrude(profile, Formula.length_in(1, m)))
        self.assertEqual(doc.node_kind(profile), "profile")
        self.assertEqual(doc.node_kind(solid), "extrude")

    def test_each_boolean_node_answers_its_own_word(self):
        doc = Doc()
        a = unit_box(doc, 2 * m, 2 * m, 2 * m)
        b = slab(doc, (1 * m, 3 * m), (1 * m, 3 * m), (1 * m, 3 * m), on=a)
        # Three nodes, three words — which is what lets a caller say
        # "this recipe spends no subtract" without reading the saved
        # text.
        cut = doc.insert(Node.subtract(a, b))
        fused = doc.insert(Node.union([a, b]))
        common = doc.insert(Node.intersect([a, b]))
        self.assertEqual(doc.node_kind(cut), "subtract")
        self.assertEqual(doc.node_kind(fused), "union")
        self.assertEqual(doc.node_kind(common), "intersect")

    def test_it_is_the_nodes_kind_and_not_its_values(self):
        doc = Doc()
        solid = unit_box(doc, 2 * m, 2 * m, 2 * m)
        moved = placed(doc, solid, Frame.translation((1 * m, 0 * m, 0 * m)))
        ev = evaluate(doc)
        # Two different recipes, one value kind: `Value.kind` is the
        # PAYLOAD's shape and cannot tell an extrude from a rigid
        # placement of it. The node's kind can, and answers with no
        # evaluation in hand at all.
        self.assertEqual(ev.value(solid).kind, "body")
        self.assertEqual(ev.value(moved).kind, "body")
        self.assertEqual(doc.node_kind(solid), "extrude")
        self.assertEqual(doc.node_kind(moved), "place")

    def test_an_unknown_node_refuses_through_the_edit_vocabulary(self):
        doc = Doc()
        unit_box(doc, 1 * m, 1 * m, 1 * m)
        # A second, LARGER document mints ids the first never used.
        other = Doc()
        unit_box(other, 1 * m, 1 * m, 1 * m)
        unit_box(other, 1 * m, 1 * m, 1 * m)
        stray = [n for n in other.order() if n not in doc.order()]
        self.assertTrue(stray, "the larger document minted unused ids")

        # `unknown_node`, the word the document layer already speaks
        # for this state — a refusal rather than a word or `None`,
        # because "no such node" must not read as a kind.
        with self.assertRaises(EditError) as caught:
            doc.node_kind(stray[-1])
        self.assertEqual(caught.exception.variant, "unknown_node")
        # The recourse is this read's own: no edit was made, so the
        # edit door's "aim the edit" would be a recourse for nobody.
        message = str(caught.exception)
        self.assertIn("Recourse: ask for the kind of a node this document holds", message)
        self.assertNotIn("aim the edit", message)


class TestEvaluation(unittest.TestCase):
    def test_evaluate_returns_typed_per_node_values(self):
        doc = Doc()
        box = unit_box(doc, 2 * m, 3 * m, 1 * m)
        ev = evaluate(doc)
        # TWO nodes: the profile, then the extrude that reads it.
        profile_node, extrude_node = doc.order()
        self.assertEqual(ev.value(profile_node).kind, "profile")
        value = ev.value(extrude_node)
        self.assertEqual(value.kind, "body")
        self.assertEqual(pinned(value.body()).volume, 6.0)
        self.assertEqual(box, extrude_node)

    def test_a_body_validates(self):
        doc = Doc()
        box = unit_box(doc, 2 * m, 3 * m, 1 * m)
        body = evaluate(doc).value(box).body()
        body.validate()  # raises ValidationError if it fails
        body.validate_closed()

    def test_wrong_kind_is_a_typed_refusal(self):
        doc = Doc()
        unit_box(doc, 1 * m, 1 * m, 1 * m)
        profile_node = doc.order()[0]
        with self.assertRaises(EvaluationError) as caught:
            evaluate(doc).value(profile_node).body()
        self.assertEqual(caught.exception.reason, "wrong_kind")

    def test_an_extrude_goes_along_its_own_z_by_a_signed_depth(self):
        # An extrude lies in its own coordinates, between its profile's
        # xy and the depth along its own z: a + depth above the plane, a
        # - depth below it, and a zero depth refuses.
        doc = Doc()
        profile = doc.insert(
            Node.polygon(
                [
                    (Formula.literal(0 * m), Formula.literal(0 * m)),
                    (Formula.literal(1 * m), Formula.literal(0 * m)),
                    (Formula.literal(1 * m), Formula.literal(1 * m)),
                    (Formula.literal(0 * m), Formula.literal(1 * m)),
                ],
            )
        )
        block = doc.insert(Node.extrude(profile, Formula.literal(2 * m)))
        body = evaluate(doc).value(block).body()
        self.assertEqual({p[2].meters for p in body.tessellate(1 * m).positions}, {0.0, 2.0})

        doc.apply(DocEdit.set_param(block, "distance", Formula.literal(-2 * m)))
        body = evaluate(doc).value(block).body()
        self.assertEqual({p[2].meters for p in body.tessellate(1 * m).positions}, {-2.0, 0.0})

        doc.apply(DocEdit.set_param(block, "distance", Formula.literal(0 * m)))
        with self.assertRaises(EvaluationError) as caught:
            evaluate(doc).value(block)
        self.assertEqual(caught.exception.kind, "extrude")
        self.assertEqual(caught.exception.inner_kind, "degenerate_extrusion")

    def test_boolean_union_through_the_document(self):
        # The post is strictly interior in x and y and pokes out of the
        # base's top, so the solids genuinely INTERPENETRATE and no two
        # faces are coincident: this is the union with nothing to glue.
        doc = Doc()
        base = slab(doc, (0 * m, 3 * m), (0 * m, 2 * m), (0 * m, 1 * m))  # 6.0
        post = slab(doc, (0.5 * m, 1.5 * m), (0.5 * m, 1.5 * m), (0.5 * m, 2 * m), on=base)
        fused = doc.insert(Node.union([base, post]))

        ev = evaluate(doc)
        self.assertTrue(ev.succeeded(fused), "the union evaluated")
        self.assertEqual(ev.value(fused).kind, "boolean")
        body = ev.value(fused).body()
        body.validate_closed()
        # 6.0 base + 1.5 post - 0.5 shared = 7.0
        self.assertEqual(pinned(body).volume, 7.0)

    def test_a_coincident_boolean_glues_and_records(self):
        # Two boxes sharing the x=0, y=0 and z=0 planes: the margins
        # decide each pair one plane, so the subtract glues them (D10)
        # and records each decision, and each of the inner box's seven
        # corners on the outer's boundary.
        doc = Doc()
        outer = unit_box(doc, 2 * m, 2 * m, 2 * m)
        inner = unit_box(doc, 1 * m, 1 * m, 1 * m, on=outer)
        cut = doc.insert(Node.subtract(outer, inner))
        ev = evaluate(doc)
        self.assertTrue(ev.succeeded(cut))
        body = ev.value(cut).body()
        body.validate()
        self.assertEqual(pinned(body).volume, 7.0)
        relations = [row.relation for row in ev.coincidences(cut)]
        self.assertEqual(
            sorted(relations),
            ["on_carrier"] * 7 + ["same_oriented"] * 3,
            "one row per shared plane and per corner on the outer's boundary",
        )

    def a_sliver(self, doc):
        """Two boxes whose bottoms stand 2 nm apart, inside the
        tolerance's ambiguity band: a subtract that refuses."""
        outer = slab(doc, (0 * m, 2 * m), (0 * m, 2 * m), (0 * m, 2 * m))
        inner = slab(doc, (0 * m, 1 * m), (0 * m, 1 * m), (2e-9 * m, 1 * m), on=outer)
        return doc.insert(Node.subtract(outer, inner)), outer

    def test_a_sliver_carries_its_typed_refusal(self):
        # Fail-loud, visible from Python: a sliver is NOT silently
        # fused or parted — the refusal arrives WITH its typed cause.
        doc = Doc()
        cut, _ = self.a_sliver(doc)
        ev = evaluate(doc)
        self.assertFalse(ev.succeeded(cut))
        with self.assertRaises(EvaluationError) as caught:
            ev.value(cut)
        self.assertEqual(caught.exception.reason, "node_failed")
        self.assertEqual(caught.exception.node, cut)
        self.assertEqual(caught.exception.kind, "boolean")
        self.assertEqual(caught.exception.inner_kind, "escalated")
        self.assertIsNone(caught.exception.through)
        # F6: the MESSAGE is prose stating the problem and its
        # recourse, not Debug guts.
        message = str(caught.exception)
        self.assertIn("ambiguity band", message)
        for guts in ("Escalated", "{", "NodeError"):
            self.assertNotIn(guts, message)

    def test_a_poisoned_node_names_its_failed_ancestor(self):
        doc = Doc()
        cut, outer = self.a_sliver(doc)
        downstream = doc.insert(Node.union([cut, outer]))
        doc.apply(DocEdit.set_label(cut, "pocket"))
        ev = evaluate(doc)
        with self.assertRaises(EvaluationError) as caught:
            ev.value(downstream)
        self.assertEqual(caught.exception.reason, "poisoned")
        self.assertEqual(caught.exception.node, downstream)
        self.assertEqual(caught.exception.through, cut)
        # The root cause's tag rides along: the ancestor's refusal.
        self.assertEqual(caught.exception.kind, "boolean")
        # The standing speaks each node as the evaluated document holds
        # it: label and tag (kind and tag with no label).
        self.assertIn(
            f'Union {tag(downstream)} is poisoned by the failure at "pocket" '
            f"({tag(cut)})",
            str(caught.exception),
        )


class TestTheUnionGluesItsContacts(unittest.TestCase):
    """A union glues every resting contact its margins decide (D10):
    no argument names the contact, and the coincidence is recorded."""

    def stacked(self):
        doc = Doc()
        lower = slab(doc, (0 * m, 1 * m), (0 * m, 1 * m), (0 * m, 1 * m))
        upper = slab(
            doc, (0.25 * m, 0.75 * m), (0.25 * m, 0.75 * m), (1 * m, 1.5 * m), on=lower
        )
        return doc, lower, upper

    def test_a_union_glues_its_resting_contact(self):
        """One resting contact, at the exact volume
        1 + 0.5^2 * 0.5 = 1.125 (dyadic)."""
        doc, lower, upper = self.stacked()
        fused = doc.insert(Node.union([lower, upper]))
        ev = evaluate(doc)
        body = ev.value(fused).body()
        body.validate()
        self.assertEqual(pinned(body).volume, 1.125)
        relations = [row.relation for row in ev.coincidences(fused)]
        self.assertEqual(relations, ["same_opposite"] + ["on_carrier"] * 4)

    def test_an_assembly_lists_its_census_row(self):
        """The same two slabs assembled, not fused: the `⊔`'s census
        records the resting contact between its members, and the row
        it decided is among the node's coincidences, the lower's top
        against the upper's bottom, each named by its member's read."""
        doc, lower, upper = self.stacked()
        joined = doc.insert(Node.assemble([lower, upper]))
        ev = evaluate(doc)
        rows = ev.coincidences(joined)
        self.assertEqual(
            [(row.relation, row.site) for row in rows],
            [("same_opposite", "census_at_rest")],
        )
        reads = {read for read, _ in rows[0].cells}
        self.assertEqual(len(reads), 2, "one cell of each member")

    def test_a_stepped_pyramid_glues(self):
        """Three slabs stacked as a stepped pyramid meet in two resting
        contacts, and the union glues both, recording each and the four
        corners of the upper slab of each on the lower's top."""
        doc = Doc()
        low = slab(doc, (0 * m, 3 * m), (0 * m, 3 * m), (0 * m, 1 * m))
        mid = slab(doc, (0.5 * m, 2.5 * m), (0.5 * m, 2.5 * m), (1 * m, 2 * m), on=low)
        top = slab(doc, (1 * m, 2 * m), (1 * m, 2 * m), (2 * m, 3 * m), on=low)
        fused = doc.insert(Node.union([low, mid, top]))
        ev = evaluate(doc)
        body = ev.value(fused).body()
        body.validate()
        self.assertEqual(pinned(body).volume, 9 + 4 + 1)
        relations = [row.relation for row in ev.coincidences(fused)]
        self.assertEqual(
            sorted(relations), ["on_carrier"] * 8 + ["same_opposite"] * 2
        )


class TestLiteralRefusals(unittest.TestCase):
    """LIB-DOORS F5 + fix pass: the kernel's own refusal, with the
    offending value restored to the exception payload."""

    def test_a_non_finite_literal_carries_kind_value_and_prose(self):
        doc = Doc()
        box = unit_box(doc, 1 * m, 1 * m, 1 * m)
        profile_node = doc.order()[0]
        with self.assertRaises(pncad.LiteralError) as caught:
            doc.insert(Node.extrude(profile_node, Formula.length_in(float("nan"), m)))
        self.assertEqual(caught.exception.kind, "non_finite")
        self.assertNotEqual(
            caught.exception.value, caught.exception.value
        )  # NaN != NaN: the offending value itself rides the exception
        message = str(caught.exception)
        self.assertIn("finite", message)
        self.assertNotIn("NonFiniteLiteral", message)  # prose, not variant name
        self.assertTrue(evaluate(doc).succeeded(box), "the document is untouched")


class TestD9BitReplaySeed(unittest.TestCase):
    """The first form of the cross-platform bit-replay pin (D9).

    D9's pure-libm determinism means a wheel replays BIT-IDENTICALLY
    across platforms. This test pins ONE volume at full f64 precision.

    Scope, stated honestly: this run is SINGLE-PLATFORM. It proves the
    value is reproducible here and gives the future cross-platform
    matrix an exact number to compare against; it does not by itself
    demonstrate cross-platform identity.
    """

    # 2 m x 3 m x 0.5 m. Pinned by its exact IEEE-754 bits, not by a
    # tolerance — the whole point of the D9 claim.
    EXPECTED_VOLUME_HEX = "0x1.8000000000000p+1"  # exactly 3.0

    def test_volume_is_bit_exact(self):
        doc = Doc()
        box = unit_box(doc, 2 * m, 3 * m, 0.5 * m)
        volume = pinned(evaluate(doc).value(box).body()).volume
        self.assertEqual(
            volume.hex(),
            self.EXPECTED_VOLUME_HEX,
            f"volume drifted: {volume.hex()} (bits "
            f"{struct.pack('>d', volume).hex()})",
        )

    def test_replay_of_the_same_recipe_is_bit_identical(self):
        def build():
            # `bit_eq` compares identity too, so the two builds are
            # the SAME part on purpose — the labelled constructor is
            # what says that. `Doc()` mints a fresh id and would (and
            # should) compare unequal.
            doc = Doc(seed="replay-of-the-same-recipe")
            box = unit_box(doc, 2 * m, 3 * m, 0.5 * m)
            return doc, pinned(evaluate(doc).value(box).body())

        first_doc, first = build()
        second_doc, second = build()
        self.assertTrue(first_doc.bit_eq(second_doc), "documents are bit-equal")
        self.assertEqual(
            struct.pack(">d", first.volume),
            struct.pack(">d", second.volume),
        )
        self.assertEqual(
            struct.pack(">d", first.surface_area),
            struct.pack(">d", second.surface_area),
        )


class TestDocumentIdentity(unittest.TestCase):
    """A document id answers WHICH PART, and the workspace store's
    uniqueness invariant is keyed on it — so an id that is the same
    for every Python-authored document makes them all one part, and
    makes two of them unstorable side by side."""

    def test_two_authored_documents_are_two_parts(self):
        first, second = Doc(), Doc()
        self.assertNotEqual(
            first.id, second.id, "two documents authored here are one part"
        )

    def test_an_id_is_the_canonical_thirty_two_hex_digits(self):
        doc_id = Doc().id
        self.assertEqual(len(doc_id), 32)
        self.assertEqual(doc_id, doc_id.lower())
        int(doc_id, 16)  # parses, or this raises

    def test_the_id_is_what_the_save_header_carries(self):
        # The workspace scan reads exactly this line to build its
        # id -> path map, so two saved documents landing in one
        # directory are distinguishable by the store.
        first, second = Doc(), Doc()
        headers = [
            next(
                line
                for line in doc.save().splitlines()
                if line.startswith("id: ")
            )
            for doc in (first, second)
        ]
        self.assertEqual(headers[0], f"id: {first.id}")
        self.assertEqual(headers[1], f"id: {second.id}")
        self.assertNotEqual(headers[0], headers[1])

    def test_identity_survives_every_edit(self):
        doc = Doc()
        before = doc.id
        unit_box(doc, 1 * m, 1 * m, 1 * m)
        self.assertEqual(doc.id, before, "an edit does not change which part")

    def test_a_labelled_document_is_the_same_part_every_time(self):
        self.assertEqual(Doc(seed="plate-param").id, Doc(seed="plate-param").id)
        self.assertEqual(Doc("plate-param").id, Doc(seed="plate-param").id)
        self.assertNotEqual(Doc(seed="plate-param").id, Doc(seed="bracket").id)

    def test_a_loaded_document_keeps_the_id_it_was_saved_under(self):
        doc = Doc()
        unit_box(doc, 1 * m, 1 * m, 1 * m)
        self.assertEqual(load(doc.save()).id, doc.id)


class TestPersistence(unittest.TestCase):
    """LIB-DOORS F1: the persistence doors, through the curated facade."""

    def test_save_load_evaluate_round_trip_is_bit_exact(self):
        doc = Doc()
        box = unit_box(doc, 2 * m, 3 * m, 0.5 * m)
        before = pinned(evaluate(doc).value(box).body()).volume

        text = doc.save()
        self.assertTrue(
            text.startswith(f"id: {doc.id}\n"),
            "the file's header names the document",
        )

        loaded = load(text)
        self.assertTrue(loaded.bit_eq(doc), "load answers the SAME document")
        after = pinned(evaluate(loaded).value(box).body()).volume
        # D9: the same recipe replays to the same bits.
        self.assertEqual(struct.pack(">d", before), struct.pack(">d", after))

    def test_a_garbage_file_is_a_typed_refusal(self):
        with self.assertRaises(pncad.PersistError) as caught:
            load("not a document")
        refusal = caught.exception
        self.assertEqual(refusal.variant, "header_id")
        # The arm's payload: what the id line looked like. Every other
        # attribute is present and `None`, so a caller reads the
        # payload without first branching on `variant`.
        self.assertEqual(refusal.found, "not a document")
        self.assert_carries_only(refusal, ("found",))

    def test_a_body_this_build_cannot_read_is_a_typed_refusal(self):
        """The format carries no schema version: a document a build
        cannot read refuses on the deserializer's own rejection, naming
        the vocabulary it could not place, with the regenerate recourse."""
        body = '{"snapshot": {"no_such_field": 1}}'
        with self.assertRaises(pncad.PersistError) as caught:
            load(f"id: {'0' * 32}\n{body}")
        refusal = caught.exception
        self.assertEqual(refusal.variant, "unreadable")
        self.assertIn("no_such_field", str(refusal))
        self.assertIn("regenerate", str(refusal))
        # The deserializer's position and its own words, as payload
        # rather than as prose to parse: `detail` is the reporter's
        # words on this arm, on `parse` and on `serialize` alike.
        self.assertEqual(refusal.line, 1)
        self.assertGreater(refusal.column, 0)
        self.assertIn("no_such_field", refusal.detail)
        self.assertIsNone(refusal.found)

    PERSIST_ATTRIBUTES = (
        "inner_variant", "site", "node", "name", "unit", "declared",
        "detail", "found", "header", "snapshot", "line", "column",
        "process", "document",
    )

    def assert_carries_only(self, refusal, carried):
        unknown = set(carried) - set(self.PERSIST_ATTRIBUTES)
        self.assertFalse(unknown, f"not a PersistError attribute: {sorted(unknown)}")
        for absent in set(self.PERSIST_ATTRIBUTES) - set(carried):
            self.assertIsNone(getattr(refusal, absent), absent)

    def test_a_body_the_json_reader_rejects_is_a_typed_refusal(self):
        """Bytes that are not JSON at all: the reader's position and its
        own words, on the attributes the unreadable arm uses for them."""
        with self.assertRaises(pncad.PersistError) as caught:
            load(f"id: {'0' * 32}\n\n\n{{")
        refusal = caught.exception
        self.assertEqual(refusal.variant, "parse")
        # The body starts after the header line: two blank lines put the
        # truncated object on its third, so `line` and `column` differ.
        self.assertEqual(refusal.line, 3)
        self.assertGreater(refusal.column, 0)
        self.assertIsInstance(refusal.detail, str)
        self.assertGreater(len(refusal.detail), 0)
        self.assert_carries_only(refusal, ("line", "column", "detail"))

    def test_a_document_recorded_at_another_epsilon_names_both(self):
        """One process holds one ε (D4): a file recorded at another
        refuses, and says which ε is the process's and which the file's."""
        doc = Doc()
        unit_box(doc, 1 * m, 1 * m, 1 * m)
        ambient = doc.epsilon
        # Commits the process ε, or confirms it is this document's.
        load(doc.save())
        doc.apply(DocEdit.set_tolerance(ambient * 2))
        with self.assertRaises(pncad.PersistError) as caught:
            load(doc.save())
        refusal = caught.exception
        self.assertEqual(refusal.variant, "tolerance_conflict")
        self.assertEqual(refusal.process, ambient)
        self.assertEqual(refusal.document, ambient * 2)
        self.assert_carries_only(refusal, ("process", "document"))

    def test_a_saved_expression_the_dimension_checker_refuses_crosses_whole(self):
        """The load door's half of the never-strings contract.

        `load` rebuilds every saved expression through the AUTHORING
        constructors, so a hand-edited file reaches the document layer's
        dimension checker with no new binding at all. What it raises is
        the refusal itself — `variant` says a dimension check failed,
        `inner_variant` says WHICH, from the same vocabulary
        `ParseError.kind` uses — rather than a sentence a caller would
        have to parse.
        """
        # A stored expression holds no float: its leaves read variables
        # by id (whose ids the rebuild reads after the dimensions) or
        # are exact constants.
        length = {"Var": {"var": "1:0000000000000001", "dim": "Length"}}
        angle = {"Var": {"var": "1:0000000000000001", "dim": "Angle"}}
        cases = {
            "mismatch": {"Add": [length, angle]},
            "mul_needs_scalar": {"Mul": [length, length]},
            "div_needs_scalar_divisor": {"Div": [length, length]},
            "trig_needs_angle": {"Sin": length},
            "ratio_not_reduced": {"Ratio": {"num": 2, "den": 4}},
        }
        for inner, wire in cases.items():
            with self.subTest(refusal=inner):
                with self.assertRaises(pncad.PersistError) as caught:
                    load(self._save_with_distance(wire))
                refusal = caught.exception
                self.assertEqual(refusal.variant, "dimension")
                self.assertEqual(refusal.inner_variant, inner)
                # Position rides along; the reporter's own words do not
                # — there is nothing on this arm that needs a sentence
                # to be branchable.
                self.assertEqual(refusal.line, 1)
                self.assertGreater(refusal.column, 0)
                self.assertIsNone(refusal.detail)

    def test_a_dimension_refusal_does_not_tell_the_caller_to_regenerate(self):
        """`regenerate the file` is the recourse for a document this
        build has lost the vocabulary for. An expression that is
        dimensionally wrong is not one — regenerating it produces the
        same refusal — and the message says what IS wrong instead."""
        bad = self._save_with_distance(
            {
                "Add": [
                    {"Var": {"var": "1:0000000000000001", "dim": "Length"}},
                    {"Var": {"var": "1:0000000000000001", "dim": "Angle"}},
                ]
            }
        )
        with self.assertRaises(pncad.PersistError) as caught:
            load(bad)
        message = str(caught.exception)
        self.assertNotIn("regenerate", message)
        self.assertIn("cannot apply `add` to length and angle", message)

    def _save_with_distance(self, wire):
        """A unit box's save text with the extrude's distance expression
        replaced by `wire`.

        A slot holds a variable's id, so a saved expression lives in a
        definition: the distance is written as a formula, which the edit
        door lowers to an anonymous defined variable, and that
        variable's definition is what is swapped.

        Structural rather than a string substitution: an expression's
        spelling carries whatever fields the wire form has today, so a
        needle written out in full would stop matching without failing,
        and an assertion nothing reaches asserts nothing. This one fails
        the test if the definition it aims at is gone.
        """
        doc = Doc()
        box = unit_box(doc, 1 * m, 1 * m, 1 * m)
        doc.apply(DocEdit.set_param(box, "distance", doc.parse_formula("0.5 m + 0.5 m")))
        var = doc.slot(box, "distance")
        header, body_text = doc.save().split("\n", 1)
        body = json.loads(body_text)
        held = body["snapshot"]["vars"][var.hex]
        self.assertIn("Defined", held["def"], "the distance is a defined variable to tamper")
        held["def"]["Defined"] = wire
        return header + "\n" + json.dumps(body)

    def test_an_operation_defines_its_output_variable(self):
        """An inserted operation defines one variable per port of its
        signature, saved in the variable table as an output of its node:
        an extrude defines two, its body at port 0 and the space it is
        born in at port 1, and no port 2."""
        doc = Doc()
        box = unit_box(doc, 1 * m, 1 * m, 1 * m)
        body = doc.output(box)
        self.assertIsNotNone(body)
        self.assertEqual(doc.output(box, 0), body)
        self.assertEqual(body.kind, "body")
        self.assertEqual(doc.output(box, 1).kind, "space")
        self.assertEqual(doc.space(box), doc.output(box, 1))
        self.assertEqual(doc.slot(box, "distance").kind, "length")
        with self.assertRaises(ValueError) as caught:
            doc.output(box, 2)
        self.assertIn("no port 2", str(caught.exception))
        _, body_text = doc.save().split("\n", 1)
        snapshot = json.loads(body_text)["snapshot"]
        held = snapshot["vars"][body.hex]
        self.assertEqual(held["kind"], "Body")
        self.assertEqual(held["def"]["Output"]["port"], 0)
        self.assertIn("Extrude", snapshot["nodes"][held["def"]["Output"]["node"]])

    def test_a_header_that_disagrees_with_the_snapshot_names_both_ids(self):
        """A tampered or hand-assembled file: the save door writes the
        snapshot's id, so the two agree by construction."""
        doc = Doc()
        unit_box(doc, 1 * m, 1 * m, 1 * m)
        _, body = doc.save().split("\n", 1)
        other = "0" * 32
        with self.assertRaises(pncad.PersistError) as caught:
            load(f"id: {other}\n{body}")
        refusal = caught.exception
        self.assertEqual(refusal.variant, "id_mismatch")
        self.assertEqual(refusal.header, other)
        self.assertEqual(refusal.snapshot, doc.id)
        self.assertIsNone(refusal.inner_variant)

    def test_a_snapshot_invariant_names_the_invariant_it_broke(self):
        """The wrapped refusal's own word rides beside the stage's:
        `variant` says the snapshot failed, `inner_variant` says which
        invariant."""
        doc = Doc()
        unit_box(doc, 1 * m, 1 * m, 1 * m)
        text = doc.save()
        # Log a node the document holds as a step's instead, so the log
        # still counts up from one and holds no node entry for it.
        header, body = text.split("\n", 1)
        wire = json.loads(body)
        log = wire["snapshot"]["mint"]["log"]
        held = [entry for entry in log if "node" in entry][-1]
        held["step"] = held.pop("node")
        with self.assertRaises(pncad.PersistError) as caught:
            load(f"{header}\n{json.dumps(wire)}")
        refusal = caught.exception
        self.assertEqual(refusal.variant, "snapshot")
        self.assertEqual(refusal.inner_variant, "node_not_minted")
        # The snapshot refusal's own node ids are the snapshot door's
        # surface, not this one's: the word crosses, the payload does
        # not.
        self.assertIsNone(refusal.node)


class TestStepExport(unittest.TestCase):
    """LIB-DOORS F2: the document-layer export door and its oracle."""

    def test_export_reimports_with_the_same_volume(self):
        doc = Doc()
        box = unit_box(doc, 2 * m, 3 * m, 0.5 * m)
        ev = evaluate(doc)
        step = ev.step_string(box, product_name="doors-box")
        self.assertIn("ISO-10303-21", step)
        # The oracle is the kernel's own importer: the text PARSES and
        # adopts as a first-class solid whose volume agrees. A closed
        # form is checked by containment, measured through the import
        # gate's OWN certificate, so nothing here measures twice.
        report = import_step(step)
        measured = report.measure(Settle.contains(3.0 - 1e-6, 3.0 + 1e-6).within(BUDGET))
        self.assertEqual((measured.stop, measured.verdict), ("settled", True))

    def test_the_reports_measurement_is_not_a_second_computation(self):
        """The gate already ran the certified quadrature to decide this
        body's orientation invariant, and `measure` continues that
        certificate rather than starting again.

        BIT equality, not `assertAlmostEqual`: the claim is that the
        two are the same computation over the same body at the same
        band, and a tolerance here would pass just as happily if they
        were two different ones that happened to agree.
        """
        doc = Doc()
        box = unit_box(doc, 2 * m, 3 * m, 0.5 * m)
        report = import_step(evaluate(doc).step_string(box))
        again = pinned(report.body)
        through = met(report.measure(PINNED))
        for field in ("volume", "surface_area", "volume_pad", "area_pad"):
            self.assertEqual(
                getattr(through, field).hex(),
                getattr(again, field).hex(),
                f"{field} differs between the gate's enclosure and a re-measure",
            )

    def test_the_report_carries_every_field_of_the_import(self):
        """Each field of the importer's success value is an attribute,
        and each record row spells out its own payload.

        The exported box states no assembly and needs no re-minting, so
        its promotions are empty and its ledger holds only the lines the
        build anchors at their own point nearest the origin where the
        file printed another point of the same line (`carrier_built`,
        moved by nothing); the assembly record is kept whether or not the
        file states one, which is what makes `instances` an answer rather
        than a leftover.
        """
        doc = Doc()
        box = unit_box(doc, 2 * m, 3 * m, 0.5 * m)
        report = import_step(evaluate(doc).step_string(box))
        self.assertIsInstance(report.body, pncad.Body)
        self.assertIsInstance(report.measure(PINNED), pncad.MassMeasurement)
        self.assertGreater(report.eps_in, 0.0)
        for row in report.normalizations:
            self.assertEqual(row.kind, "carrier_built", row)
            self.assertEqual(row.moved_by, 0.0, row)
        self.assertEqual(report.promotions, [])
        self.assertEqual(len(report.instances), 1, "one row per solid")

        instance = report.instances[0]
        self.assertEqual(instance.index, 0)
        self.assertGreater(instance.solid, 0)
        self.assertGreater(instance.component, 0)
        # The file places nothing, so the occurrence half of the record
        # is `None` rather than absent — a read never raises.
        for absent in ("occurrence", "relationship", "transform", "placement"):
            self.assertIsNone(getattr(instance, absent))
        self.assertEqual(instance.within, [], "and nothing holds it")
        self.assertIn("relationship=None, within=[])", repr(instance))
        self.assertEqual(instance.eps_in, report.eps_in, "one part, one ε_in")
        self.assertEqual(report.passed_over, [], "the kernel's own export is all read")
        self.assertEqual(report.findings, [], "one solid has no other to meet")

    def test_what_lies_between_a_files_solids_is_on_the_report(self):
        """Two boxes that overlap come back as the two that they were, and
        the report says that they overlap."""
        doc = Doc()
        low = unit_box(doc, 1 * m, 1 * m, 1 * m)
        half = (0.5 * m, 2 * m)
        high = slab(doc, half, half, half, on=low)
        both = doc.insert(Node.assemble([low, high]))
        report = import_step(evaluate(doc).step_string(both))
        self.assertEqual(len(report.instances), 2)
        self.assertEqual([row.index for row in report.instances], [0, 1])
        self.assertNotEqual(report.findings, [])
        for finding in report.findings:
            self.assertIsInstance(finding, pncad.ValidationFinding)
            self.assertEqual(finding.solids, (0, 1))
            self.assertIn("solids=(0, 1))", repr(finding))

    def test_what_the_import_did_not_read_is_on_the_report(self):
        """A plane of construction geometry beside the box changes
        nothing in the body, and the report names it."""
        doc = Doc()
        box = unit_box(doc, 1 * m, 1 * m, 1 * m)
        step = evaluate(doc).step_string(box)
        end = step.rindex("ENDSEC;")
        beside = (
            "#900001 = CONSTRUCTIVE_GEOMETRY_REPRESENTATION('',(#900002),#900003);\n"
            "#900002 = PLANE('',#900004);\n"
            "#900003 = GEOMETRIC_REPRESENTATION_CONTEXT('','',3);\n"
            "#900004 = AXIS2_PLACEMENT_3D('',#900005,$,$);\n"
            "#900005 = CARTESIAN_POINT('',(0.,0.,5.));\n"
        )
        (row,) = import_step(step[:end] + beside + step[end:]).passed_over
        self.assertEqual(
            (row.id, row.keyword, row.representation, row.why),
            (900002, "PLANE", 900001, "not_the_parts_shape"),
        )

    def test_the_report_is_frozen(self):
        """A report is a VALUE: it is restated by importing again,
        never by editing one in place."""
        doc = Doc()
        box = unit_box(doc, 1 * m, 1 * m, 1 * m)
        report = import_step(evaluate(doc).step_string(box))
        with self.assertRaises(AttributeError):
            report.eps_in = 1.0
        with self.assertRaises(AttributeError):
            report.instances[0].index = 7

    def test_export_of_a_profile_is_a_typed_refusal(self):
        doc = Doc()
        unit_box(doc, 1 * m, 1 * m, 1 * m)
        profile_node = doc.order()[0]
        ev = evaluate(doc)
        with self.assertRaises(pncad.ExportError) as caught:
            ev.step_string(profile_node)
        self.assertEqual(caught.exception.variant, "not_a_body")
        self.assertEqual(caught.exception.kind, "profile")

    def test_the_export_refusal_speaks_the_node_as_the_document_holds_it(self):
        """A node reaches prose as its label and tag (its kind and tag with no label), never as a
        Rust wrapper.

        The one part of an export refusal a caller can act on is which
        node it is about. `RecipeNodeId`'s `Debug` spelling puts a Rust
        type name in front of its number — a token with no meaning on
        this side of the boundary.
        """
        doc = Doc()
        unit_box(doc, 1 * m, 1 * m, 1 * m)
        sketch = doc.order()[0]
        doc.apply(DocEdit.set_label(sketch, "base sketch"))
        ev = evaluate(doc)
        with self.assertRaises(pncad.ExportError) as caught:
            ev.step_string(sketch)
        message = str(caught.exception)
        self.assertNotIn("RecipeNodeId", message)
        self.assertIn(f'export: "base sketch" ({tag(sketch)}) evaluates', message)

    def test_every_step_option_reaches_the_written_file(self):
        """The whole `StepOptions` record is the door's keywords.

        Each keyword is read back out of the Part 21 text it writes,
        so this says the argument REACHED the writer — the census in
        `pncad-py`'s Rust tests says the keyword exists, which is a
        weaker claim and the one that stops the surface going silent
        again.
        """
        doc = Doc()
        box = unit_box(doc, 1 * m, 1 * m, 1 * m)
        step = evaluate(doc).step_string(
            box,
            product_name="options-box",
            timestamp="2026-09-01T12:00:00",
            author="Ada",
            organization="Analytical Engines",
            originating_system="pncad-test",
            uncertainty=1e-9 * m,
        )
        for written in (
            "'options-box.step'",
            "'2026-09-01T12:00:00'",
            "'Ada'",
            "'Analytical Engines'",
            "'pncad-test'",
        ):
            self.assertIn(written, step)
        # The uncertainty is the schema's own length measure, so it
        # lands in the geometric context rather than the header.
        self.assertIn("UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.0E-9)", step)

    def test_the_defaults_are_the_rust_defaults(self):
        doc = Doc()
        box = unit_box(doc, 1 * m, 1 * m, 1 * m)
        ev = evaluate(doc)
        self.assertEqual(ev.step_string(box), ev.step_string(box, product_name="part"))

    def test_a_non_positive_uncertainty_is_the_writers_refusal(self):
        """Python pre-checks nothing: the rule is the writer's, and
        its refusal arrives as the export door's typed error."""
        doc = Doc()
        box = unit_box(doc, 1 * m, 1 * m, 1 * m)
        ev = evaluate(doc)
        with self.assertRaises(pncad.ExportError) as caught:
            ev.step_string(box, uncertainty=0 * m)
        self.assertEqual(caught.exception.variant, "step_refused")

    def test_export_of_a_failed_node_is_a_typed_refusal(self):
        doc = Doc()
        outer = unit_box(doc, 2 * m, 2 * m, 2 * m)
        # The pocket's floor 2 nm off the block's: in band, so it refuses.
        inner = slab(doc, (0 * m, 1 * m), (0 * m, 1 * m), (2e-9 * m, 1 * m), on=outer)
        cut = doc.insert(Node.subtract(outer, inner))
        ev = evaluate(doc)
        with self.assertRaises(pncad.ExportError) as caught:
            ev.step_string(cut)
        self.assertEqual(caught.exception.variant, "node_failed")

    def test_import_of_garbage_is_a_typed_refusal(self):
        """The tag names WHICH refusal, not that there was one.

        It used to be the literal `refused` for all twenty-one arms of
        the importer's error, so this row could not tell a malformed
        file from an unsupported entity from a tier refusal — and the
        id and line that would separate them live in the message prose.
        """
        with self.assertRaises(pncad.StepImportError) as caught:
            import_step("not a step file")
        self.assertEqual(caught.exception.variant, "syntax")

    def test_a_file_that_is_not_utf_8_imports_from_its_bytes(self):
        step = (
            "ISO-10303-21;\n"
            "HEADER;\n"
            "FILE_NAME('W\u00fcrfel','',(''),(''),'','','');\n"
            "FILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\n"
            "ENDSEC;\n"
            "DATA;\n"
            "ENDSEC;\n"
            "END-ISO-10303-21;\n"
        )
        # The file holds no body, so what is asked is that its bytes and
        # its text both get past the parser, to the same refusal.
        variants = []
        for file in (step.encode("latin-1"), step):
            with self.assertRaises(pncad.StepImportError) as caught:
                import_step(file)
            variants.append(caught.exception.variant)
        self.assertNotIn("syntax", variants)
        self.assertEqual(variants[0], variants[1])
        # What is neither says so in Python's words.
        with self.assertRaises(UnicodeEncodeError):
            import_step("\udce9")
        with self.assertRaisesRegex(TypeError, "as bytes"):
            import_step(3)

    def test_a_parsed_file_with_no_body_refuses_under_its_own_tag(self):
        """The second tag, so the row above is pinning a MAP and not a
        constant: two different refusals of the same door must not
        arrive under one name."""
        header = (
            "ISO-10303-21;\n"
            "HEADER;\n"
            "FILE_DESCRIPTION((''),'2;1');\n"
            "FILE_NAME('','',(''),(''),'','','');\n"
            "FILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\n"
            "ENDSEC;\n"
            "DATA;\n"
            "ENDSEC;\n"
            "END-ISO-10303-21;\n"
        )
        with self.assertRaises(pncad.StepImportError) as caught:
            import_step(header)
        self.assertNotEqual(caught.exception.variant, "syntax")

    def test_the_import_tolerance_is_the_callers_to_override(self):
        """`eps_in` is the reading end of the ε `step_string` writes.

        Both halves are asserted, because the door used to pass
        `ImportOptions::default()` and could only ever report the
        file's own number: omitted, the report carries what the file
        declares; given, it carries what the caller asked for — and
        the two are different numbers here, so a door that ignored the
        keyword would fail the second assertion rather than pass both.
        """
        doc = Doc()
        box = unit_box(doc, 1 * m, 1 * m, 1 * m)
        step = evaluate(doc).step_string(box, uncertainty=1e-9 * m)
        self.assertEqual(import_step(step).eps_in, 1e-9)
        self.assertEqual(import_step(step, eps_in=1e-6 * m).eps_in, 1e-6)

    def test_a_non_positive_import_tolerance_is_the_importers_refusal(self):
        """Python pre-checks nothing here either: the rule is the
        importer's, and its refusal arrives under its own tag."""
        doc = Doc()
        box = unit_box(doc, 1 * m, 1 * m, 1 * m)
        step = evaluate(doc).step_string(box)
        with self.assertRaises(pncad.StepImportError) as caught:
            import_step(step, eps_in=0 * m)
        self.assertEqual(caught.exception.variant, "invalid_eps_override")


class TestNoArenaKeysCross(unittest.TestCase):
    """§L3's boundary rule, asserted rather than assumed."""

    def test_the_module_exposes_no_key_types(self):
        exposed = set(dir(pncad))
        for forbidden in ("EntityRef", "EntityKey", "Entry", "FaceKey", "EdgeKey", "VertexKey"):
            self.assertNotIn(forbidden, exposed)

    def test_node_ids_are_the_only_identifier(self):
        doc = Doc()
        box = unit_box(doc, 1 * m, 1 * m, 1 * m)
        self.assertIsInstance(box, pncad.NodeId)


if __name__ == "__main__":
    unittest.main()


class TestDocParamEquality(unittest.TestCase):
    """LIB-PYBUNDLE rider (a): `FreeVar` mirrors Rust's `PartialEq`.

    Which is IEEE comparison of the stored value, NOT the bit
    comparison `FreeVar::bit_eq` makes — so the two spellings of zero
    are the SAME parameter here and different ones to `bit_eq`,
    exactly as in Rust. The hash follows the equality it mirrors."""

    def test_equality_is_value_and_dimension(self):
        self.assertEqual(FreeVar.length(2 * m), FreeVar.length(2 * m))
        self.assertNotEqual(FreeVar.length(2 * m), FreeVar.length(3 * m))
        self.assertNotEqual(FreeVar.length(1 * m), FreeVar.scalar(1.0))
        self.assertNotEqual(FreeVar.count(1), FreeVar.scalar(1.0))
        self.assertEqual(FreeVar.count(4), FreeVar.count(4))

    def test_the_two_zeros_are_one_parameter_and_hash_alike(self):
        plus, minus = FreeVar.length(0.0 * m), FreeVar.length(-0.0 * m)
        self.assertEqual(plus, minus)
        self.assertEqual(hash(plus), hash(minus))

    def test_equal_parameters_are_interchangeable_dict_keys(self):
        table = {FreeVar.length(2 * m): "thickness", FreeVar.count(3): "ribs"}
        self.assertEqual(table[FreeVar.length(2 * m)], "thickness")
        self.assertEqual(table[FreeVar.count(3)], "ribs")


class TestAPoseReadOffGeometry(unittest.TestCase):
    """A pose is read off a body's own geometry: a selection measures
    its distance from one of the body's faces, and a placement stands a
    body where a frame puts it."""

    def test_a_selection_measures_its_signed_distance_from_a_face(self):
        """The downstream door: `GeomPred.plane_distance` is SIGNED
        along the face's outward normal, so the face measured from is
        on its own plane and the opposite cap a metre behind it."""
        doc = Doc()
        cube = unit_box(doc, 1 * m, 1 * m, 1 * m)
        ev = evaluate(doc)
        (top,) = [f for f in ev.all_faces(cube) if ev.face_frame(cube, f).origin[2].meters == 1.0]
        faces = Selector.of(NamePat.of_kind(EntityKind.Face))
        on_it = ev.select_where(cube, faces, [GeomPred.plane_distance(top, Cmp.Approx, Formula.length_in(0, m))])
        behind = ev.select_where(cube, faces, [GeomPred.plane_distance(top, Cmp.Less, Formula.length_in(-0.9, m))])
        ahead = ev.select_where(cube, faces, [GeomPred.plane_distance(top, Cmp.Greater, Formula.length_in(0.1, m))])
        self.assertEqual(on_it, [top])
        self.assertEqual(len(behind), 1)
        self.assertNotEqual(on_it, behind)
        self.assertEqual(ahead, [])

    def test_a_body_placed_on_a_tilted_frame_stands_tilted(self):
        """The same square prism standing in the world on a frame
        leaning 45 degrees puts material above the metre the upright
        copy tops out at; a rigid tilt is volume-preserving, so where
        the material SITS is what moved."""
        zero = Formula.length_in(0, m)
        one = Formula.length_in(1, m)
        corners = [(zero, zero), (one, zero), (one, one), (zero, one)]
        doc = Doc()
        square = doc.insert(Node.polygon(corners))
        prism = doc.insert(Node.extrude(square, Formula.length_in(1, m)))
        upright = doc.place(prism, doc.world)
        leaning = placed(doc, prism, axes_at((0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 1.0)))
        ev = evaluate(doc)
        self.assertTrue(ev.succeeded(leaning))
        self.assertAlmostEqual(
            pinned(ev.value(leaning).body()).volume, 1.0, delta=1e-9
        )

        def top(node):
            return max(ev.vertex_position(node, v)[2].meters for v in ev.all_vertices(node))

        self.assertAlmostEqual(top(upright), 1.0, delta=1e-12)
        self.assertGreater(top(leaning), 1.0 + 1e-6)


class TestTheInnerArmBesideTheOpWord(unittest.TestCase):
    """The two words a refusal carries, from real documents.

    `kind` is the CARRIER's discriminant — which door refused — and
    `inner_kind` is the arm of the kernel refusal that door holds.
    They are two enums, not one division stored twice, and the rows
    below are what makes that observable: one op, two refusals, the
    same `kind` and different `inner_kind`s. A caller branching on the
    op ladder is untouched by the second word's arrival; a caller that
    needs to tell a bad angle from a bad axis no longer has to read
    prose.
    """

    @staticmethod
    def square(doc, x0=0.0, side=1.0):
        chain = (
            start((x0 * m, 0 * m))
            .line_to(((x0 + side) * m, 0 * m))
            .line_to(((x0 + side) * m, side * m))
            .line_to((x0 * m, side * m))
            .line_to(Start)
        )
        return doc.insert(Node.profile(chain))

    def revolved(self, x0, angle):
        """A square revolved about the profile's own +y through 0."""
        doc = Doc()
        profile = self.square(doc, x0)
        node = doc.insert(Node.revolve(
            profile,
            Pose2Def.moved("y"),
            Formula.literal(angle),
        ))
        with self.assertRaises(EvaluationError) as caught:
            evaluate(doc).value(node)
        return caught.exception

    def test_one_op_two_refusals_one_word_apart(self):
        # A zero sweep and a profile straddling the axis are different
        # faults with different repairs. Before the inner word they
        # were both `revolve` and differed only in prose.
        angle = self.revolved(1.0, 0 * rad)
        self.assertEqual((angle.kind, angle.inner_kind), ("revolve", "degenerate_angle"))
        across = self.revolved(-0.5, 2 * math.pi * rad)
        self.assertEqual(
            (across.kind, across.inner_kind), ("revolve", "vertex_crosses_axis")
        )
        # The op word did not move, which is the half of the ruling
        # that says why this is a second attribute and not a longer
        # first one.
        self.assertEqual(angle.kind, across.kind)
        self.assertNotEqual(angle.inner_kind, across.inner_kind)

    def test_a_blend_refusal_names_why_its_end_is_not_built(self):
        # An L prism filleted on every edge but one: leaving out a top
        # edge at the reflex corner asks that corner's odd edge with one
        # other, whose fillet stops where its edge runs into the cut-off
        # arc, and the inner word says so rather than a bare
        # `unbuilt_end`.
        doc = Doc()
        chain = (
            start((0 * m, 0 * m))
            .line_to((2 * m, 0 * m))
            .line_to((2 * m, 1 * m))
            .line_to((1 * m, 1 * m))
            .line_to((1 * m, 2 * m))
            .line_to((0 * m, 2 * m))
            .line_to(Start)
        )
        prism = doc.insert(
            Node.extrude(doc.insert(Node.profile(chain)), Formula.length_in(1, m))
        )
        edges = evaluate(doc).all_edges(prism)
        self.assertEqual(len(edges), 18)
        fillets = [
            doc.insert(
                Node.fillet(
                    prism,
                    Formula.length_in(0.1, m),
                    [e for e in edges if e != left_out],
                )
            )
            for left_out in edges
        ]
        ev = evaluate(doc)
        words = set()
        for node in fillets:
            try:
                ev.value(node)
            except EvaluationError as refused:
                words.add((refused.kind, refused.inner_kind))
        self.assertIn(("fillet", "unbuilt_end_run_out"), words)

    def test_a_second_op_speaks_its_own_arms(self):
        doc = Doc()
        flat = doc.insert(Node.extrude(self.square(doc), Formula.length_in(0, m)))
        with self.assertRaises(EvaluationError) as caught:
            evaluate(doc).value(flat)
        self.assertEqual(
            (caught.exception.kind, caught.exception.inner_kind),
            ("extrude", "degenerate_extrusion"),
        )

    def test_a_poisoned_node_carries_both_of_its_ancestors_words(self):
        # The poisoning path reports the ROOT cause, so it reports both
        # of the root cause's words or neither.
        doc = Doc()
        flat = doc.insert(Node.extrude(self.square(doc), Formula.length_in(0, m)))
        # A copy of it: a node that reads it.
        moved = doc.place(flat, doc.world)
        with self.assertRaises(EvaluationError) as caught:
            evaluate(doc).value(moved)
        self.assertEqual(caught.exception.reason, "poisoned")
        self.assertEqual(caught.exception.through, flat)
        self.assertEqual(
            (caught.exception.kind, caught.exception.inner_kind),
            ("extrude", "degenerate_extrusion"),
        )

    def test_the_edit_door_carries_the_same_pair(self):
        """`EditError` is the second carrier, and reads the same way.

        The placement frame's axis door is the reachable one: its
        refusal IS an evaluation refusal, so `inner_variant` speaks
        the vocabulary `EvaluationError.kind` speaks — a zero axis and
        a poisoned one are different repairs, scale versus direction.
        """
        with self.assertRaises(EditError) as zero:
            Frame.rotate_then_translate((0.0, 0.0, 0.0), 1 * rad, (0 * m, 0 * m, 0 * m))
        self.assertEqual(
            (zero.exception.variant, zero.exception.inner_variant),
            ("placement_axis", "degenerate_direction"),
        )
        with self.assertRaises(EditError) as poisoned:
            Frame.rotate_then_translate(
                (float("inf"), 0.0, 0.0), 1 * rad, (0 * m, 0 * m, 0 * m)
            )
        self.assertEqual(
            (poisoned.exception.variant, poisoned.exception.inner_variant),
            ("placement_axis", "non_finite_direction"),
        )

    def test_an_edit_arm_with_no_inner_refusal_says_none(self):
        doc = Doc()
        profile = self.square(doc)
        body = doc.insert(Node.extrude(profile, Formula.length_in(1, m)))
        with self.assertRaises(EditError) as caught:
            doc.insert(Node.extrude(body, Formula.length_in(1, m)))
        self.assertEqual(caught.exception.variant, "slot_var_kind")
        self.assertIsNone(caught.exception.inner_variant)

    def test_the_edit_arms_that_hold_a_refusal_are_pre_checked_elsewhere(self):
        """Why the rows above reach ONE inner word and not four.

        Of the `EditError` arms carrying an inner refusal, the
        placement axis and — through `DocEdit.set_program` — the
        provenance fault are the ones an authoring caller can reach
        (the provenance rows are `TestTheWholeProgramEdit`'s); each of
        the others is refused at a NARROWER door first, which
        is the fail-loud shape working — the refusal a caller gets
        names the thing they typed. Pinned here so that a door
        widening later shows up as this test failing rather than as a
        silent hole in the map.
        """
        doc = Doc()
        # A distribution's invariants are checked by its own
        # constructor, so `invalid_distribution` cannot be inserted.
        with self.assertRaises(pncad.DistributionFault):
            Distribution.normal(0 * m)
        # A profile program's geometry is checked by the PATHS chain,
        # so `profile_program_refused` cannot be inserted.
        with self.assertRaises(pncad.PathError):
            (
                start((0 * m, 0 * m))
                .line_to((1 * m, 0 * m))
                .toward(0.0, 1.0)
                .fillet(50 * m)
                .toward(-1.0, 0.0)
                .to((0 * m, 1 * m))
                .line_to(Start)
            )
        # `dimension` rides the expression-path edit, which has no
        # Python door that could carry a second word.
        self.assertFalse(hasattr(DocEdit, "set_expr_at"))
        self.assertEqual(len(doc.order()), 0)


#: Every attribute an `EditError` carries, in publication order — the
#: whole of the class's shape, and what "present on every arm" is a
#: claim about.
EDIT_ATTRS = (
    "variant",
    "inner_variant",
    "node",
    "input",
    "slot",
    "param",
    "name",
    "key",
    "expected",
    "found",
    "kind",
    "from_kind",
    "to_kind",
    "found_kind",
    "expected_kind",
    "count",
    "given",
    "first",
    "again",
    "value",
    "offered",
    "index",
    "mate",
    "path",
    "value_path",
    "pin",
    "fault",
    "path_fault",
)


class TestTheWholeProgramEdit(unittest.TestCase):
    """`DocEdit.set_program` — a live profile's program replaced whole.
    Each step carries the id the document minted for it (`Doc.step`
    binds the handle its verb returned to it); the edit keeps an old
    step by mapping the handle of a step of the NEW program to the old
    id, a step it does not name is new, and a name follows the steps it
    spells."""

    @staticmethod
    def chain(points):
        """A closed polygon through `points`, and the handle of each of
        its steps as its verb returned it."""
        path = start((points[0][0] * m, points[0][1] * m))
        steps = [path.step]
        for x, y in points[1:]:
            path = path.line_to((x * m, y * m))
            steps.append(path.step)
        closed = path.line_to(Start)
        steps.append(closed.step)
        return closed, steps

    def filleted_box(self):
        """A square prism with a fillet on the rim edge the top wall
        (drawn by step 3's leg) shares with the end cap;
        `(doc, profile, box, rim, ids)`, `ids` the old steps' ids."""
        doc = Doc()
        square, steps = self.chain([(0, 0), (2, 0), (2, 2), (0, 2)])
        profile = doc.insert(Node.profile(square))
        box = doc.insert(Node.extrude(profile, Formula.length_in(1, m)))
        piece = str(doc.piece(profile, 0, steps[3].leg))
        rim = [
            name
            for name in evaluate(doc).all_edges(box)
            if "RimEdge" in name and piece in name and '"End"' in name
        ]
        self.assertEqual(len(rim), 1, rim)
        doc.insert(Node.fillet(box, Formula.length_in(0.1, m), rim))
        ids = [doc.step(profile, 0, h) for h in steps]
        return doc, profile, box, rim[0], ids

    def test_the_insert_door_mints_one_id_per_authored_step(self):
        doc, profile, _box, _rim, ids = self.filleted_box()
        self.assertEqual(len(set(ids)), 5, "the start, four legs, each its own id")
        self.assertEqual(doc.step_ids(profile), [ids], "the positional reading agrees")

    def test_a_reshaped_program_keeping_the_step_keeps_the_fillets_name(self):
        """A leg inserted before the filleted wall's step moves the
        wall from segment 2 to segment 3; the step that draws it is
        kept, so the fillet's name still denotes it and the accepted
        edit reports nothing. The document round-trips through the
        persisted form."""
        doc, profile, box, rim, s = self.filleted_box()
        reshaped, new = self.chain([(0, 0), (2, 0), (3, 1), (2, 2), (0, 2)])
        keep = {new[0]: s[0], new[1]: s[1], new[3]: s[2], new[4]: s[3], new[5]: s[4]}
        doc.apply(DocEdit.set_program(profile, reshaped, [keep]))
        # The reshaped program's values are variables of its own: the
        # old ones' retirement is all the edit reports.
        self.assertEqual(strands(doc), [])
        self.assertEqual(evaluate(doc).resolve(box, rim).status, "resolved")
        self.assertEqual(doc.step(profile, 0, new[4]), s[3], "the kept step keeps its id")
        self.assertNotIn(doc.step(profile, 0, new[2]), s, "the new leg mints fresh")
        # `Doc.save` writes the document's state, so the reshaped
        # program crosses in it and the loaded document re-saves to the
        # same bytes.
        text = doc.save()
        self.assertEqual(load(text).save(), text)

    def test_a_step_the_edit_drops_strands_the_fillets_name(self):
        """The same program with the wall's step left out of `keep`:
        the fillet's name keeps its spelling and is reported as a
        `stranded_selection` read by the fillet node. Pushed back through
        `Evaluation.resolve`, it is a typed `vanished` failure — the new
        step's leg is under an id never minted before, so the name
        never comes to denote it."""
        doc, profile, box, rim, s = self.filleted_box()
        fillet = doc.order()[-1]
        reshaped, new = self.chain([(0, 0), (2, 0), (3, 1), (2, 2), (0, 2)])
        keep = {new[0]: s[0], new[1]: s[1], new[3]: s[2], new[5]: s[4]}
        doc.apply(DocEdit.set_program(profile, reshaped, [keep]))
        (row,) = strands(doc)
        self.assertEqual(row.variant, "stranded_selection")
        self.assertEqual(row.node, fillet)
        self.assertEqual(row.name, rim)
        verdict = evaluate(doc).resolve(box, row.name)
        self.assertEqual(verdict.status, "failed")
        self.assertEqual(verdict.variant, "vanished")

    def test_a_handle_off_the_new_program_refuses_before_the_edit(self):
        """The old square's closer is a `line_to(Start)` at index 4; in
        the reshaped program index 4 is a `line_to` a point, so the
        handle is off it and `set_program` refuses to build the edit."""
        _doc, profile, _box, _rim, s = self.filleted_box()
        _square, old = self.chain([(0, 0), (2, 0), (2, 2), (0, 2)])
        reshaped, _new = self.chain([(0, 0), (2, 0), (3, 1), (2, 2), (0, 2)])
        with self.assertRaises(StepHandleError) as caught:
            DocEdit.set_program(profile, reshaped, [{old[4]: s[4]}])
        self.assertEqual(caught.exception.variant, "handle_off_program")
        self.assertEqual((caught.exception.loop_, caught.exception.index), (0, 4))

    def test_an_old_id_kept_twice_refuses_before_the_program_is_read(self):
        doc, profile, _box, _rim, s = self.filleted_box()
        reshaped, new = self.chain([(0, 0), (2, 0), (3, 1), (2, 2), (0, 2)])
        with self.assertRaises(EditError) as caught:
            doc.apply(DocEdit.set_program(profile, reshaped, [{new[1]: s[1], new[2]: s[1]}]))
        self.assertEqual(caught.exception.variant, "step_ids_refused")
        self.assertEqual(caught.exception.inner_variant, "repeated")
        self.assertEqual(caught.exception.node, profile)
        self.assertEqual(doc.last_maintenance, [])

    def test_keep_is_stated_and_an_empty_dict_keeps_nothing(self):
        doc, profile, _box, _rim, s = self.filleted_box()
        reshaped, new = self.chain([(0, 0), (2, 0), (3, 1), (2, 2), (0, 2)])
        with self.assertRaises(TypeError):
            DocEdit.set_program(profile, reshaped)
        doc.apply(DocEdit.set_program(profile, reshaped, [{}]))
        fresh = [doc.step(profile, 0, h) for h in new]
        self.assertEqual(set(fresh) & set(s), set(), "every step minted fresh")

    def test_a_keep_list_short_of_the_outline_refuses(self):
        doc, profile, _box, _rim, _ids = self.filleted_box()
        reshaped, _new = self.chain([(0, 0), (2, 0), (3, 1), (2, 2), (0, 2)])
        with self.assertRaises(EditError) as caught:
            doc.apply(DocEdit.set_program(profile, reshaped, []))
        self.assertEqual(caught.exception.inner_variant, "loop_count")


class TestAuthoredStepHandles(unittest.TestCase):
    """A chain state's `.step` is the address of the step its verb
    recorded; `Doc.step` binds it to the id the placement minted, in the
    loop the author states, and its role accessors are the verb's role
    list."""

    def setUp(self):
        entry = start((0 * m, 0 * m)).toward(1, 0)
        self.bind = entry.step
        opened = entry.fillet(0.5 * m)
        self.fillet = opened.step
        far = opened.toward(0, 1).to((2 * m, 2 * m))
        self.far = far.step
        top = far.line_to((0 * m, 2 * m))
        self.top = top.step
        self.loop = top.line_to(Start)
        self.doc = Doc()
        self.a = self.doc.insert(Node.profile(self.loop))
        self.b = self.doc.insert(Node.profile(self.loop))

    def test_one_loop_placed_twice_binds_one_handle_to_two_ids(self):
        a = self.doc.step(self.a, 0, self.top)
        self.assertIsInstance(a, StepId)
        self.assertNotEqual(a, self.doc.step(self.b, 0, self.top))
        self.assertEqual(self.doc.step_ids(self.a)[0][self.top.index], a)

    def test_the_right_wall_is_the_far_ends_leg(self):
        wall = self.doc.piece(self.a, 0, self.far.leg)
        self.assertEqual(wall, Piece(self.doc.step(self.a, 0, self.far), Role.Leg))
        self.assertIn(wall, self.doc.pieces(self.a)[0])

    def test_the_accessors_are_the_verbs_role_list(self):
        self.assertEqual(self.top.leg.role, Role.Leg)
        self.assertEqual(
            [self.fillet.run_in.role, self.fillet.arc.role],
            [Role.RunIn, Role.Arc],
        )
        for handle, role in (
            (self.top, "arc"),
            (self.fillet, "leg"),
            (self.fillet, "run_out"),
            (self.bind, "leg"),
        ):
            with self.assertRaises(AttributeError, msg=f"{handle!r}.{role}"):
                getattr(handle, role)
        ring = circle_split((0 * m, 0 * m), 1 * m, 3, 0 * rad)
        self.assertEqual(ring.step.piece(2).role, Role.piece(2))
        with self.assertRaises(StepHandleError) as caught:
            ring.step.piece(3)
        self.assertEqual(caught.exception.variant, "role_not_drawn")
        self.assertEqual(caught.exception.role, Role.piece(3))

    def test_a_loop_the_profile_does_not_have_refuses(self):
        with self.assertRaises(StepHandleError) as caught:
            self.doc.step(self.a, 1, self.top)
        self.assertEqual(caught.exception.variant, "handle_off_program")
        self.assertEqual((caught.exception.loop_, caught.exception.index), (1, 5))

    def test_a_piece_prints_the_kernels_text(self):
        wall = self.doc.piece(self.a, 0, self.top.leg)
        self.assertIn('"Leg"', str(wall))
        self.assertNotEqual(str(wall), str(self.doc.piece(self.b, 0, self.top.leg)))


class TestTheEditDoorsPayload(unittest.TestCase):
    """The refusing arm's payload, off real edits.

    The document layer's `EditError` has 68 arms and many have no
    Python door — a witness, an appearance write and an
    expression-path edit are not among the `DocEdit` verbs. What the
    rows below pin is the half a Python caller can provoke: the
    payload arrives as attributes, the ids are the ids that were used,
    and the words are stable words rather than prose sliced out of the
    message. The arms with no door are pinned by construction in
    `src/tests.rs`, where they can be built; the rebind arms and the
    continuous-slot arms are provoked through their own doors in
    `tests/test_slot_edits.py`.
    """

    @staticmethod
    def slab(doc, x, y, z):
        x0, x1 = x
        y0, y1 = y
        z0, z1 = z
        profile = doc.insert(
            Node.polygon(
                [
                    (Formula.literal(x0), Formula.literal(y0)),
                    (Formula.literal(x1), Formula.literal(y0)),
                    (Formula.literal(x1), Formula.literal(y1)),
                    (Formula.literal(x0), Formula.literal(y1)),
                ],
            )
        )
        return doc.insert(Node.extrude(profile, Formula.literal(z1 - z0)))

    def set_of(self, refusal):
        """The attributes this refusal CARRIES, with the rest asserted
        present and `None` — the two halves of the rule in one read."""
        for attr in EDIT_ATTRS:
            self.assertTrue(
                hasattr(refusal, attr),
                f"`{attr}` is missing from a {refusal.variant} refusal",
            )
        return {a for a in EDIT_ATTRS if getattr(refusal, a) is not None}

    def test_an_operand_refusal_names_the_slot_and_both_kinds(self):
        # A read of the wrong kind names the operand it was written at
        # and the two kinds — the one found and the one the slot
        # admits — as words, so a caller can branch on them.
        doc = Doc()
        box = self.slab(doc, (0 * m, 1 * m), (0 * m, 1 * m), (0 * m, 1 * m))
        with self.assertRaises(EditError) as caught:
            doc.insert(Node.extrude(box, Formula.length_in(1, m)))
        refusal = caught.exception
        self.assertEqual(refusal.variant, "slot_var_kind")
        self.assertEqual(
            (refusal.slot, refusal.found, refusal.expected), ("profile", "body", "profile")
        )
        self.assertEqual(
            self.set_of(refusal), {"variant", "node", "slot", "found", "expected"}
        )

    def test_a_foreign_id_arrives_under_the_role_the_door_read_it_in(self):
        # The SAME id, refused at two doors, lands under two different
        # attributes: as the target of a read (`node`) and as the
        # unresolvable operand of an insert (`input`). The role is the
        # answer, not the id.
        doc = Doc()
        self.slab(doc, (0 * m, 1 * m), (0 * m, 1 * m), (0 * m, 1 * m))
        other = Doc()
        for _ in range(4):
            self.slab(other, (0 * m, 1 * m), (0 * m, 1 * m), (0 * m, 1 * m))
        stray = other.order()[-1]

        with self.assertRaises(EditError) as read:
            doc.node_kind(stray)
        self.assertEqual(read.exception.variant, "unknown_node")
        self.assertEqual(read.exception.node, stray)
        self.assertIsNone(read.exception.input)
        self.assertEqual(self.set_of(read.exception), {"variant", "node"})

        with self.assertRaises(EditError) as written:
            doc.insert(Node.extrude(stray, Formula.length_in(1, m)))
        self.assertEqual(written.exception.variant, "unresolved_input")
        self.assertEqual(written.exception.input, stray)
        self.assertIsNone(written.exception.node)
        self.assertEqual(self.set_of(written.exception), {"variant", "input"})

    def loft(self, doc):
        """A two-section loft, ruled at v-degree 1: the node a
        structural slot's door is aimed at."""
        square = [(0, 0), (1, 0), (1, 1), (0, 1)]
        a, b = (
            doc.insert(Node.polygon([(Formula.length_in(x, m), Formula.length_in(y, m)) for x, y in square]))
            for _ in range(2)
        )
        return doc.insert(
            Node.loft(a, [(b, [StationMove.slide("z", Formula.length_in(1, m))])], LoftMatch.in_order(), Formula.count(1))
        )

    def test_a_parameter_binding_names_the_node_the_slot_and_the_param(self):
        # A slot is a NAME, never an index: `v_degree` is the word, and
        # it is the same word whichever door refused at it.
        doc = Doc()
        box = self.slab(doc, (0 * m, 1 * m), (0 * m, 1 * m), (0 * m, 1 * m))
        loft = self.loft(doc)
        with self.assertRaises(EditError) as unknown:
            doc.apply(DocEdit.bind_v_degree_param(loft, VarName("n")))
        self.assertEqual(unknown.exception.variant, "slot_unknown_var_name")
        self.assertEqual(unknown.exception.node, loft)
        self.assertEqual(unknown.exception.slot, "v_degree")
        self.assertEqual(unknown.exception.param, "n")
        self.assertEqual(
            self.set_of(unknown.exception), {"variant", "node", "slot", "param"}
        )

        # A node with no v-degree slot at all refuses at the same door
        # and names the slot it lacks.
        with self.assertRaises(EditError) as absent:
            doc.apply(DocEdit.bind_v_degree_param(box, VarName("n")))
        self.assertEqual(absent.exception.variant, "unknown_slot")
        self.assertEqual(absent.exception.slot, "v_degree")
        self.assertEqual(self.set_of(absent.exception), {"variant", "node", "slot"})

    def test_the_dimension_pair_crosses_as_words_not_prose(self):
        # `expected` and `found` are the dimension the door required
        # and the one it was offered, in the alphabet `Formula.dimension`
        # answers in — one pair however the kernel's arm spells it.
        doc = Doc()
        loft = self.loft(doc)
        doc.apply(DocEdit.declare_var(VarName("len"), FreeVar.length(1 * m)))
        with self.assertRaises(EditError) as caught:
            doc.apply(DocEdit.bind_v_degree_param(loft, VarName("len")))
        refusal = caught.exception
        # The slot's kind refusal is one arm at every slot: `found`
        # is the kind of the variable read, `expected` what the slot
        # takes.
        self.assertEqual(refusal.variant, "slot_var_kind")
        self.assertEqual(refusal.expected, "count")
        self.assertEqual(refusal.found, "length")
        self.assertEqual(
            self.set_of(refusal),
            {"variant", "node", "slot", "param", "expected", "found"},
        )

        # The value door's own mismatch spells the offered VALUE
        # beside the declared dimension — an exact `int`, because a
        # count is exact and rounding it into a float would be the
        # fabrication this surface refuses elsewhere.
        with self.assertRaises(EditError) as offered:
            doc.apply(
                DocEdit.set_var_value(VarName("len"), FreeValue.count(3))
            )
        self.assertEqual(offered.exception.variant, "var_value_kind_mismatch")
        self.assertEqual(offered.exception.expected, "length")
        self.assertEqual(offered.exception.offered, 3)
        self.assertIsInstance(offered.exception.offered, int)
        self.assertEqual(
            self.set_of(offered.exception), {"variant", "param", "expected", "offered"}
        )

    def test_a_refused_scalar_crosses_as_itself(self):
        doc = Doc()
        self.slab(doc, (0 * m, 1 * m), (0 * m, 1 * m), (0 * m, 1 * m))
        with self.assertRaises(EditError) as eps:
            doc.apply(DocEdit.set_tolerance(-1.0))
        self.assertEqual(eps.exception.variant, "invalid_tolerance")
        self.assertEqual(eps.exception.value, -1.0)
        self.assertEqual(self.set_of(eps.exception), {"variant", "value"})

    def test_an_arm_with_no_payload_answers_none_all_the_way_down(self):
        # The placement axis refuses with an inner word and NOTHING
        # else: the axis it was given is not a document node, a slot
        # or a name, so every payload attribute is present and `None`.
        # `getattr` still answers, which is the whole point.
        with self.assertRaises(EditError) as caught:
            Frame.rotate_then_translate(
                (0.0, 0.0, 0.0), 1 * rad, (0 * m, 0 * m, 0 * m)
            )
        refusal = caught.exception
        self.assertEqual(refusal.variant, "placement_axis")
        self.assertEqual(refusal.inner_variant, "degenerate_direction")
        self.assertEqual(self.set_of(refusal), {"variant", "inner_variant"})

    def test_a_refusal_the_boundary_builds_has_the_same_shape(self):
        # `VarName` refuses BEFORE the document layer sees any edit —
        # the boundary decides it — and the exception is still one
        # shape: every attribute present, `None` where this refusal
        # carries nothing.
        with self.assertRaises(EditError) as caught:
            VarName("1 x")
        self.assertEqual(caught.exception.variant, "param_name_not_an_identifier")
        self.assertIsNone(caught.exception.inner_variant)
        self.assertEqual(self.set_of(caught.exception), {"variant"})


class TestNodeLabels(unittest.TestCase):
    """A node's label is document data beside the node: set by
    `DocEdit.set_label` or `label=` at insert, read by `Doc.label`,
    not unique, dropped with its node, saved, and said by the kernel's
    sentences as kind, quoted label and tag."""

    @staticmethod
    def sketch(doc, label):
        """A triangle profile, inserted under `label`."""
        triangle = [
            (Formula.length_in(0, m), Formula.length_in(0, m)),
            (Formula.length_in(1, m), Formula.length_in(0, m)),
            (Formula.length_in(1, m), Formula.length_in(1, m)),
        ]
        return doc.insert(Node.polygon(triangle), label=label)

    def test_insert_labels_in_one_call_and_set_label_renames_and_clears(self):
        doc = Doc()
        sketch = self.sketch(doc, "floor plan")
        box = unit_box(doc, 1 * m, 1 * m, 1 * m)
        self.assertEqual(doc.label(sketch), "floor plan")
        self.assertIsNone(doc.label(box))
        doc.apply(DocEdit.set_label(box, "base plate"))
        self.assertEqual(doc.label(box), "base plate")
        doc.apply(DocEdit.set_label(box, "plinth"))
        self.assertEqual(doc.label(box), "plinth")
        doc.apply(DocEdit.set_label(box, None))
        self.assertIsNone(doc.label(box))

    def test_two_nodes_may_share_a_label(self):
        doc = Doc()
        a = self.sketch(doc, "Bolt")
        b = self.sketch(doc, "Bolt")
        self.assertNotEqual(a, b)
        self.assertEqual((doc.label(a), doc.label(b)), ("Bolt", "Bolt"))

    def test_a_text_that_is_not_a_label_refuses_before_anything_is_applied(self):
        doc = Doc()
        sketch = self.sketch(doc, "base")
        cases = [
            ("", "label_blank"),
            ("  ", "label_blank"),
            ("two\nlines", "label_line_break"),
            ("tab\there", "label_control_character"),
            ("\u200b", "label_blank"),
            ("lid\u202e", "label_direction_control"),
        ]
        for text, variant in cases:
            with self.subTest(text=text):
                with self.assertRaises(EditError) as caught:
                    DocEdit.set_label(sketch, text)
                self.assertEqual(caught.exception.variant, variant)
                count = doc.node_count
                with self.assertRaises(EditError) as caught:
                    self.sketch(doc, text)
                self.assertEqual(caught.exception.variant, variant)
                self.assertEqual(doc.node_count, count, "nothing was inserted")

    def test_the_edit_door_refuses_a_dead_node_and_a_no_op(self):
        doc = Doc()
        sketch = self.sketch(doc, "outline")
        with self.assertRaises(EditError) as caught:
            doc.apply(DocEdit.set_label(sketch, "outline"))
        self.assertEqual(caught.exception.variant, "label_unchanged")
        self.assertEqual(caught.exception.node, sketch)
        doc.apply(DocEdit.delete_node(sketch))
        for door in (
            lambda: doc.apply(DocEdit.set_label(sketch, "back")),
            lambda: doc.label(sketch),
        ):
            with self.assertRaises(EditError) as caught:
                door()
            self.assertEqual(caught.exception.variant, "unknown_node")

    def test_a_label_round_trips_through_save_and_load(self):
        doc = Doc("node-labels-save")
        sketch = self.sketch(doc, "floor plan")
        loaded = load(doc.save())
        self.assertEqual(loaded.label(sketch), "floor plan")

    def test_a_sentence_names_a_labelled_node_by_kind_label_and_tag(self):
        doc = Doc()
        slab = doc.insert(
            Node.extrude(self.sketch(doc, "outline"), Formula.length_in(1, m)),
            label="floor slab",
        )
        with self.assertRaises(ValueError) as caught:
            doc.step_ids(slab)
        self.assertIn(
            f'"floor slab" ({tag(slab)}) is not a profile',
            str(caught.exception),
        )


class TestParamNameAdmissibility(unittest.TestCase):
    """`VarName(text)` is the boundary that turns text into a name,
    and the document layer's one rule for a name — one identifier an
    expression reads back — is held by the constructor there. Python
    holds the text until this call, so the binding calls the
    constructor here and publishes its refusal under the boundary's own
    word: a blank or a spaced name never reaches a document, and no
    door downstream has a second copy of the rule to drift."""

    def test_a_text_the_parser_cannot_read_back_refuses_at_the_constructor(self):
        for text in ["", "   ", "1 2", "a+b", " width ", "hole#", "sin("]:
            with self.subTest(text=text):
                with self.assertRaises(EditError) as caught:
                    VarName(text)
                err = caught.exception
                self.assertEqual(err.variant, "param_name_not_an_identifier")
                # The sentence quotes the bytes offered, as the parse
                # door does for text it read.
                self.assertIn(f'parameter name "{text}"', str(err))

    def test_an_identifier_is_a_name_and_the_grammar_reserves_no_words(self):
        self.assertEqual(VarName("hole_r").name, "hole_r")
        # A bare function word is looked up as a parameter — `sin` is
        # a call only when `(` follows it — so it is admissible.
        self.assertEqual(VarName("sin").name, "sin")
