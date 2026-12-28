"""The workspace store, content pins, and cross-document references.

The audit's G15 row said what Python could not do: "it cannot open a
directory of them, resolve a `DocRef`, compute or compare a
`ContentPin`". This file is the positive form of that sentence, and
the oracle it is written against is `demos/tour/src/assembly.rs` —
the tour's own store, walked door for door: two part documents
written side by side, each part's `(id, pin)` reference taken off the
document that was just written, a resaved part leaving every version
it was resolving, a version no save wrote refusing rather than
retargeting, and the store's uniqueness invariant refusing two files
that claim one identity.

What is deliberately NOT here, because it is not bound: the assembly
AUTHORING half. No `InstantiatePart`, no mate, no `update_to_store` —
a reference SITE inside a document is what those need, and a site is
a node Python cannot write. The USING half landed at LIB-G18a and has
its own file: `test_assembly_eval.py` passes a store to
`evaluate(doc, resolver=...)` and evaluates the tour's own assembly
documents through it. `test_north_star` pins what is still absent;
these two pin the halves that landed.
"""

import hashlib
import os
import shutil
import tempfile
import unittest

import pncad
from pncad import (
    ContentPin,
    Doc,
    DocRef,
    Formula,
    History,
    HistoryNode,
    HistoryNodeId,
    Node,
    PersistError,
    Workspace,
    WorkspaceError,
    canonical_bytes,
    content_pin,
    evaluate,
    header_document_id,
    m,
    random_document_id,
)
from measuring import pinned


def box(doc, width, depth, height):
    """A rectangular prism rooted at the origin, so a document has
    content whose pin can move when the content does."""
    profile = doc.insert(
        Node.polygon(
            [
                (Formula.length_in(0, m), Formula.length_in(0, m)),
                (Formula.literal(width), Formula.length_in(0, m)),
                (Formula.literal(width), Formula.literal(depth)),
                (Formula.length_in(0, m), Formula.literal(depth)),
            ],
        )
    )
    return doc.insert(Node.extrude(profile, Formula.literal(height)))


class StoreCase(unittest.TestCase):
    """A fresh directory per test — a store that accumulated another
    test's documents would resolve a pin nobody wrote."""

    def setUp(self):
        self.dir = tempfile.mkdtemp(prefix="pncad-workspace-")
        self.addCleanup(shutil.rmtree, self.dir, ignore_errors=True)

    def store(self):
        return Workspace(self.dir)


class TestTheStoreHoldsDocumentsSideBySide(StoreCase):
    """G15's own sentence, executed: two documents a workspace will
    accept side by side."""

    def test_two_documents_are_two_parts_and_the_store_holds_both(self):
        ws = self.store()
        self.assertEqual(len(ws), 0)
        post, shelf = Doc(), Doc()
        self.assertNotEqual(post.id, shelf.id)
        box(post, 1 * m, 1 * m, 4 * m)
        box(shelf, 3 * m, 2 * m, 1 * m)
        post_path = ws.create(post, missing="refuse")
        shelf_path = ws.create(shelf, missing="refuse")
        self.assertEqual(len(ws), 2)

        # The file name is a pure function of the identity, so two
        # runs write the same store.
        self.assertEqual(os.path.basename(post_path), f"{post.id}.pncad")
        self.assertEqual(os.path.basename(shelf_path), f"{shelf.id}.pncad")
        self.assertEqual(
            ws.documents(), {post.id: post_path, shelf.id: shelf_path}
        )
        self.assertEqual(ws.root, self.dir)

        # A SECOND open reads the same store off the same headers —
        # the scan is the store, not a handle held open.
        self.assertEqual(self.store().documents(), ws.documents())

    def test_the_scan_ignores_what_does_not_claim_to_be_a_document(self):
        ws = self.store()
        doc = Doc()
        box(doc, 1 * m, 1 * m, 1 * m)
        ws.create(doc, missing="refuse")
        with open(os.path.join(self.dir, "notes.txt"), "w") as f:
            f.write("not a save file")
        os.mkdir(os.path.join(self.dir, "subdir"))
        self.assertEqual(len(self.store()), 1)


class TestAReferenceNamesAVersion(StoreCase):
    """`DocRef` is `(which part, which version of it)`, and resolving
    one is the store checking the second half."""

    def test_a_reference_resolves_to_the_document_it_pins(self):
        ws = self.store()
        doc = Doc()
        node = box(doc, 2 * m, 3 * m, 1 * m)
        ws.create(doc, missing="refuse")
        reference = DocRef(doc.id, content_pin(doc))
        self.assertEqual(reference.id, doc.id)

        resolved = ws.resolve(reference)
        self.assertEqual(resolved.id, doc.id)
        self.assertEqual(resolved.node_count, doc.node_count)
        # The pin holds through the full door sequence a resolve runs
        # — parse, validate, replay, epsilon reconciliation.
        self.assertEqual(content_pin(resolved), reference.pin)
        # And the geometry survives the round trip, which is the claim
        # a pin is standing in for.
        volume = pinned(evaluate(resolved).value(node).body()).volume
        self.assertEqual(volume, 6.0)

    def test_a_resaved_document_keeps_every_version_it_was(self):
        """Cargo.lock semantics: a reference names a VERSION, and the
        store keeps every version a save gave it, so a document edited
        and resaved under a reference leaves the reference resolving to
        the version it names, and both versions are live at once."""
        ws = self.store()
        doc = Doc()
        box(doc, 2 * m, 3 * m, 1 * m)
        ws.create(doc, missing="refuse")
        old = DocRef(doc.id, content_pin(doc))

        box(doc, 1 * m, 1 * m, 1 * m)
        ws.resave(doc, replaces=old.pin, missing="refuse")
        new = DocRef(doc.id, content_pin(doc))
        self.assertNotEqual(new, old)
        self.assertEqual(ws.current_pin(doc.id), new.pin)

        # Two: one box, a sketch and its extrude; four: two boxes.
        self.assertEqual(ws.resolve(old).node_count, 2)
        self.assertEqual(ws.resolve(new).node_count, 4)
        self.assertEqual(content_pin(ws.resolve(old)), old.pin)

    def test_a_version_no_save_wrote_refuses_rather_than_retargeting(self):
        """The store's whole reason for typing this arm: a version it
        never held refuses, naming the version asked for and the
        head, rather than handing back other content."""
        ws = self.store()
        doc = Doc()
        box(doc, 2 * m, 3 * m, 1 * m)
        ws.create(doc, missing="refuse")
        head = content_pin(doc)
        box(doc, 1 * m, 1 * m, 1 * m)
        unsaved = DocRef(doc.id, content_pin(doc))

        with self.assertRaises(WorkspaceError) as caught:
            ws.resolve(unsaved)
        err = caught.exception
        self.assertEqual(err.variant, "not_held")
        self.assertEqual(err.id, doc.id)
        self.assertEqual(err.wanted, unsaved.pin)
        self.assertEqual(err.found, head)
        self.assertEqual(err.path, ws.documents()[doc.id])
        # The recourse is prose the library owns, not prose this test
        # restates.
        self.assertIn(pncad.NOT_HELD_RECOURSE, str(err))

    def test_a_version_is_held_for_its_document_not_for_whichever_id_asks(self):
        """A version is a document's content with the id left out, so
        the store keeps it once under its pin and a fork shares it; but
        the store serves it only as a document's that holds it. Another
        document's pin under the post's id refuses `not_held`, naming
        the post's head, rather than drawing the shelf as the post."""
        ws = self.store()
        post, shelf = Doc(), Doc()
        box(post, 1 * m, 1 * m, 4 * m)
        box(shelf, 3 * m, 2 * m, 1 * m)
        post_path = ws.create(post, missing="refuse")
        ws.create(shelf, missing="refuse")
        with self.assertRaises(WorkspaceError) as caught:
            ws.resolve(DocRef(post.id, content_pin(shelf)))
        err = caught.exception
        self.assertEqual(err.variant, "not_held")
        self.assertEqual(err.id, post.id)
        self.assertEqual(err.wanted, content_pin(shelf))
        self.assertEqual(err.path, post_path)
        self.assertEqual(err.found, content_pin(post))

    def test_every_write_door_requires_what_to_do_about_a_version_not_held(self):
        """`missing` has no default at any write door, whatever the
        document pins: the call refuses, naming the argument, and
        writes nothing. Each door's docstring says what the two values
        mean."""
        ws = self.store()
        doc = Doc()
        for name, args, kwargs in (
            ("create", (doc,), {}),
            ("resave", (doc,), {"replaces": "overwrite"}),
            ("save_at", (doc, "a.pncad"), {"replaces": "overwrite"}),
            ("save_as_new_document", (doc, "a.pncad"), {}),
        ):
            with self.subTest(door=name):
                with self.assertRaisesRegex(TypeError, "required keyword argument: 'missing'"):
                    getattr(ws, name)(*args, **kwargs)
                for value in ('`"refuse"`', '`"keep"`'):
                    self.assertIn(value, getattr(Workspace, name).__doc__)
        self.assertEqual(len(ws), 0)

    def test_a_save_names_the_head_it_replaces(self):
        """Two handles on one folder: the second saves first, so the
        first's save, naming the head it read, refuses and writes
        nothing; "overwrite" replaces whatever is there. `replaces` is
        required, and nothing else spells it."""
        first = self.store()
        doc = Doc()
        box(doc, 1 * m, 1 * m, 1 * m)
        first.create(doc, missing="refuse")
        read = content_pin(doc)
        second = self.store()

        theirs = pncad.load(doc.save())
        box(theirs, 2 * m, 2 * m, 2 * m)
        second.resave(theirs, replaces=read, missing="refuse")

        box(doc, 3 * m, 3 * m, 3 * m)
        with self.assertRaises(WorkspaceError) as caught:
            first.resave(doc, replaces=read, missing="refuse")
        err = caught.exception
        self.assertEqual(err.variant, "head_moved")
        self.assertEqual(err.id, doc.id)
        self.assertEqual(err.wanted, read)
        self.assertEqual(err.found, content_pin(theirs))
        self.assertIn(pncad.HEAD_MOVED_RECOURSE, str(err))
        self.assertEqual(first.current_pin(doc.id), content_pin(theirs))

        first.resave(doc, replaces="overwrite", missing="refuse")
        self.assertEqual(first.current_pin(doc.id), content_pin(doc))
        for version in (read, content_pin(theirs), content_pin(doc)):
            first.resolve(DocRef(doc.id, version))

        with self.assertRaises(TypeError):
            first.resave(doc, missing="refuse")
        with self.assertRaises(ValueError):
            first.resave(doc, replaces="latest", missing="refuse")


class TestThePinIsOfContent(StoreCase):
    """Identity answers WHICH PART; the pin answers WHICH VERSION.
    Two questions, two values, and the tests below are the difference
    between them."""

    def test_the_pin_is_the_sha256_of_the_canonical_bytes(self):
        doc = Doc()
        box(doc, 2 * m, 3 * m, 1 * m)
        digest = hashlib.sha256(canonical_bytes(doc)).hexdigest()
        self.assertEqual(content_pin(doc).hex, digest)
        self.assertEqual(len(digest), 64)

    def test_identity_survives_an_edit_and_the_pin_does_not(self):
        doc = Doc()
        box(doc, 1 * m, 1 * m, 1 * m)
        before_id, before_pin = doc.id, content_pin(doc)
        box(doc, 2 * m, 2 * m, 2 * m)
        self.assertEqual(doc.id, before_id)
        self.assertNotEqual(content_pin(doc), before_pin)

    def test_identity_is_not_content(self):
        """MEASURED, and it is the design: `canonical_bytes` is the
        document's serde form with the `id` key REMOVED, so two
        different PARTS authored alike share a pin.

        That is not a collision to be fixed — it is why a reference is
        a PAIR. A pin answers "which version", never "which part"; a
        `DocRef` carries the id beside it, and `Workspace.resolve`
        locates the file by id first and only then checks the pin. A
        pin that folded identity in would say the same thing twice and
        would make an otherwise-unchanged document's pin move when it
        was renamed."""
        one, two = Doc("post"), Doc("shelf")
        box(one, 1 * m, 1 * m, 4 * m)
        box(two, 1 * m, 1 * m, 4 * m)
        self.assertNotEqual(one.id, two.id)
        self.assertEqual(content_pin(one), content_pin(two))
        # And the pair still separates them, which is the point.
        self.assertNotEqual(
            DocRef(one.id, content_pin(one)), DocRef(two.id, content_pin(two))
        )

    def test_same_content_is_the_same_pin(self):
        """Canonical means canonical: two documents authored alike pin
        alike, whether or not they are the same part."""
        one, two = Doc("shelf"), Doc("shelf")
        box(one, 3 * m, 2 * m, 1 * m)
        box(two, 3 * m, 2 * m, 1 * m)
        self.assertEqual(one.id, two.id)
        self.assertEqual(content_pin(one), content_pin(two))
        self.assertEqual(canonical_bytes(one), canonical_bytes(two))

    def test_a_pin_is_a_value_that_compares_and_hashes(self):
        doc = Doc()
        box(doc, 1 * m, 1 * m, 1 * m)
        pin = content_pin(doc)
        self.assertEqual(ContentPin(pin.hex), pin)
        self.assertEqual(len({pin, ContentPin(pin.hex)}), 1)
        self.assertIn(pin.hex, repr(pin))
        self.assertEqual(str(pin), pin.hex)

    def test_a_pin_text_that_is_not_canonical_refuses_at_the_boundary(self):
        for text in ("", "abc", "A" * 64, "f" * 63, "g" * 64):
            with self.subTest(text=text), self.assertRaises(ValueError):
                ContentPin(text)


class TestTheReferenceIsAValue(StoreCase):
    def test_a_docref_compares_hashes_and_reads_back(self):
        doc = Doc()
        box(doc, 1 * m, 1 * m, 1 * m)
        pin = content_pin(doc)
        one, two = DocRef(doc.id, pin), DocRef(doc.id, pin)
        self.assertEqual(one, two)
        self.assertEqual(len({one, two}), 1)
        self.assertEqual(one.id, doc.id)
        self.assertEqual(one.pin, pin)

    def test_a_reference_can_name_a_version_no_store_holds(self):
        """Constructing one consults nothing — which is exactly what
        a stale reference IS."""
        doc = Doc()
        box(doc, 1 * m, 1 * m, 1 * m)
        DocRef(random_document_id(), content_pin(doc))

    def test_an_id_that_is_not_canonical_refuses_at_the_boundary(self):
        doc = Doc()
        pin = content_pin(doc)
        for text in ("", "abc", "F" * 32, "0" * 31, "z" * 32):
            with self.subTest(text=text), self.assertRaises(ValueError):
                DocRef(text, pin)


class TestIdentityMinting(StoreCase):
    def test_random_ids_are_canonical_and_distinct(self):
        first, second = random_document_id(), random_document_id()
        self.assertNotEqual(first, second)
        for got in (first, second):
            self.assertEqual(len(got), 32)
            self.assertEqual(got, got.lower())
            int(got, 16)

    def test_the_header_answers_a_saved_documents_id(self):
        """The store's scan door: the id without the body."""
        doc = Doc()
        box(doc, 1 * m, 1 * m, 1 * m)
        self.assertEqual(header_document_id(doc.save()), doc.id)

    def test_a_text_that_is_not_a_save_file_refuses_typed(self):
        with self.assertRaises(PersistError) as caught:
            header_document_id("not a save file")
        self.assertIsInstance(caught.exception.variant, str)


class TestASaveIsTwoActs(StoreCase):
    """A4, ruled: saving a document at a path keeps its identity and
    refuses typed when the store already holds that id under another
    filename; saving it AS A NEW DOCUMENT mints a fresh id, an
    explicit fork."""

    def listing(self):
        """The folder's heads: its `*.pncad` files."""
        return sorted(name for name in os.listdir(self.dir) if name.endswith(".pncad"))

    def test_saving_a_copy_beside_the_original_refuses_before_it_exists(self):
        """The act the store used to be bricked by. The refusal is at
        the SAVE door, so the second file never exists and the
        directory still scans clean afterwards — which is the whole
        point."""
        ws = self.store()
        doc = Doc()
        box(doc, 1 * m, 1 * m, 1 * m)
        original = ws.save_at(doc, "original.pncad", replaces="overwrite", missing="refuse")
        before = self.listing()

        with self.assertRaises(WorkspaceError) as caught:
            ws.save_at(doc, "copy.pncad", replaces="overwrite", missing="refuse")
        err = caught.exception
        self.assertEqual(err.variant, "save_would_duplicate_id")
        self.assertEqual(err.id, doc.id)
        self.assertEqual(err.first, original)
        self.assertEqual(err.second, os.path.join(self.dir, "copy.pncad"))
        # Nothing was written: the refusal came before the file.
        self.assertEqual(self.listing(), before)
        self.assertNotIn("copy.pncad", before)

        # And the store is NOT bricked — a later scan still opens, and
        # still resolves the document it holds.
        rescanned = self.store()
        self.assertEqual(rescanned.documents(), {doc.id: original})
        self.assertEqual(rescanned.current_pin(doc.id), content_pin(doc))

    def test_a_save_at_the_scanned_path_is_a_resave(self):
        ws = self.store()
        doc = Doc()
        box(doc, 1 * m, 1 * m, 1 * m)
        original = ws.save_at(doc, "part.pncad", replaces="overwrite", missing="refuse")
        before = content_pin(doc)

        box(doc, 2 * m, 2 * m, 2 * m)
        self.assertEqual(ws.save_at(doc, "part.pncad", replaces=before, missing="refuse"), original)
        self.assertEqual(self.listing(), ["part.pncad"])
        self.assertEqual(len(ws), 1)
        # Identity did not move; content did.
        self.assertEqual(ws.documents(), {doc.id: original})
        self.assertNotEqual(ws.current_pin(doc.id), before)
        self.assertEqual(ws.current_pin(doc.id), content_pin(doc))

    def test_an_unclaimed_id_creates_at_the_chosen_filename(self):
        ws = self.store()
        doc = Doc()
        box(doc, 1 * m, 1 * m, 1 * m)
        path = ws.save_at(doc, "chosen-name.pncad", replaces="overwrite", missing="refuse")
        self.assertEqual(path, os.path.join(self.dir, "chosen-name.pncad"))
        self.assertNotEqual(os.path.basename(path), f"{doc.id}.pncad")
        # The store gained it, and a cold scan agrees.
        self.assertEqual(len(ws), 1)
        self.assertEqual(self.store().documents(), {doc.id: path})
        # The root written out names the same file as the bare name.
        self.assertEqual(ws.save_at(doc, path, replaces=content_pin(doc), missing="refuse"), path)

    def test_a_target_that_is_not_a_file_of_this_store_refuses(self):
        ws = self.store()
        doc = Doc()
        box(doc, 1 * m, 1 * m, 1 * m)
        for target in (
            "notes.txt",
            "sub/part.pncad",
            os.path.join(self.dir, "sub", "part.pncad"),
            os.path.join(tempfile.gettempdir(), "another-store", "part.pncad"),
        ):
            with self.subTest(target=target):
                with self.assertRaises(WorkspaceError) as caught:
                    ws.save_at(doc, target, replaces="overwrite", missing="refuse")
                err = caught.exception
                self.assertEqual(err.variant, "save_target_not_in_store")
                self.assertEqual(err.path, target)
        self.assertEqual(self.listing(), [])

    def test_saving_as_a_new_document_mints_a_fresh_identity(self):
        ws = self.store()
        doc = Doc()
        box(doc, 1 * m, 1 * m, 1 * m)
        original = ws.save_at(doc, "original.pncad", replaces="overwrite", missing="refuse")
        inbound = DocRef(doc.id, content_pin(doc))
        self.assertEqual(len(ws), 1)

        new_id, new_path = ws.save_as_new_document(doc, "copy.pncad", missing="refuse")
        self.assertNotEqual(new_id, doc.id)
        self.assertEqual(new_path, os.path.join(self.dir, "copy.pncad"))
        # `doc` itself is untouched: the fresh identity is answered,
        # never assigned to the caller's value.
        self.assertEqual(doc.id, inbound.id)

        # The ORIGINAL is untouched, so the old reference still names
        # it — that is what a fork means.
        self.assertEqual(ws.documents()[doc.id], original)
        self.assertEqual(ws.resolve(inbound).id, doc.id)

        # The new id resolves to the fork, under the SAME pin:
        # identity is not content, so a copy under a fresh id is
        # detectably the same version.
        self.assertEqual(ws.current_pin(new_id), inbound.pin)
        forked = ws.resolve(DocRef(new_id, inbound.pin))
        self.assertEqual(forked.id, new_id)
        self.assertEqual(content_pin(forked), content_pin(doc))
        # The two save FILES differ, in the `id:` header and the
        # snapshot's own id.
        def header_of(path):
            with open(path) as f:
                return header_document_id(f.read())

        self.assertEqual(header_of(original), doc.id)
        self.assertEqual(header_of(new_path), new_id)

        # Both coexist in one scan, and the store grew by one.
        self.assertEqual(len(ws), 2)
        self.assertEqual(self.listing(),
                         sorted(["copy.pncad", "original.pncad"]))
        self.assertEqual(self.store().documents(), ws.documents())


class TestTheStoreRefusesLoudly(StoreCase):
    """Every arm the bound doors can reach, and each carries its own
    payload rather than prose to be parsed."""

    def test_two_files_cannot_claim_one_identity(self):
        ws = self.store()
        one, two = Doc("shelf"), Doc("shelf")
        box(one, 3 * m, 2 * m, 1 * m)
        box(two, 9 * m, 9 * m, 9 * m)
        first = ws.create(one, missing="refuse")
        with self.assertRaises(WorkspaceError) as caught:
            ws.create(two, missing="refuse")
        err = caught.exception
        self.assertEqual(err.variant, "duplicate_id")
        self.assertEqual(err.id, one.id)
        # Both paths are `{id}.pncad`, because the name IS a function
        # of the identity: `first` is the file that already claims the
        # id and `second` the file this create would have written, and
        # for this door they are necessarily the same path.
        self.assertEqual(err.first, first)
        self.assertEqual(err.second, first)
        # Nothing was written, so the store still holds the FIRST
        # document's content.
        self.assertEqual(len(self.store()), 1)
        self.assertEqual(ws.current_pin(one.id), content_pin(one))

    def test_the_store_refuses_an_id_it_does_not_hold(self):
        ws = self.store()
        held = Doc()
        box(held, 1 * m, 1 * m, 1 * m)
        ws.create(held, missing="refuse")
        absent = random_document_id()
        # A version no save wrote, so the id's absence is all there is:
        # a held version is served under any id that asks.
        box(held, 2 * m, 2 * m, 2 * m)
        stale = DocRef(absent, content_pin(held))
        for name, door in (
            ("current_pin", lambda: ws.current_pin(absent)),
            ("head", lambda: ws.head(absent)),
            ("history", lambda: ws.history(absent)),
            ("resolve", lambda: ws.resolve(stale)),
        ):
            with self.subTest(door=name), self.assertRaises(WorkspaceError) as caught:
                door()
            self.assertEqual(caught.exception.variant, "unknown_id")
            self.assertEqual(caught.exception.id, absent)

    def test_resave_never_creates(self):
        ws = self.store()
        doc = Doc()
        box(doc, 1 * m, 1 * m, 1 * m)
        with self.assertRaises(WorkspaceError) as caught:
            ws.resave(doc, replaces="overwrite", missing="refuse")
        self.assertEqual(caught.exception.variant, "unknown_id")
        self.assertEqual(caught.exception.id, doc.id)
        self.assertEqual(len(self.store()), 0)

    def test_a_file_claiming_to_be_a_document_must_scan_clean(self):
        path = os.path.join(self.dir, "broken.pncad")
        with open(path, "w") as f:
            f.write("this has no header at all\n")
        with self.assertRaises(WorkspaceError) as caught:
            self.store()
        err = caught.exception
        self.assertEqual(err.variant, "header")
        self.assertEqual(err.path, path)

    def test_a_directory_that_is_not_there_refuses_naming_it(self):
        missing = os.path.join(self.dir, "no-such-store")
        with self.assertRaises(WorkspaceError) as caught:
            Workspace(missing)
        err = caught.exception
        self.assertEqual(err.variant, "io")
        self.assertEqual(err.path, missing)

    def test_every_arm_carries_every_attribute(self):
        """`None` where an arm does not apply, never absent: error
        handling reads `err.wanted` without branching on `variant`
        first."""
        ws = self.store()
        doc = Doc()
        box(doc, 1 * m, 1 * m, 1 * m)
        ws.save_at(doc, "held.pncad", replaces="overwrite", missing="refuse")
        fields = ("variant", "path", "id", "first", "second", "wanted", "found")
        doors = (
            ("unknown_id", lambda: ws.current_pin(random_document_id())),
            (
                "save_would_duplicate_id",
                lambda: ws.save_at(doc, "copy.pncad", replaces="overwrite", missing="refuse"),
            ),
            (
                "save_would_replace_document",
                lambda: ws.save_at(Doc(), "held.pncad", replaces="overwrite", missing="refuse"),
            ),
            (
                "save_target_not_in_store",
                lambda: ws.save_at(doc, "notes.txt", replaces="overwrite", missing="refuse"),
            ),
        )
        for variant, door in doors:
            with self.subTest(variant=variant):
                with self.assertRaises(WorkspaceError) as caught:
                    door()
                err = caught.exception
                self.assertEqual(err.variant, variant)
                for field in fields:
                    self.assertTrue(hasattr(err, field), f"{field} is absent")
                self.assertIsNone(err.wanted)
                self.assertIsNone(err.found)
                self.assertIsInstance(err, pncad.PncadError)


def assembly_of(part):
    """A document that pins `part`'s current version, by one instance
    of it in the world."""
    doc = Doc()
    reference = DocRef(part.id, content_pin(part))
    doc.insert(Node.instantiate_part(reference, doc.world))
    return doc, reference


class TestTheHeadIsRead(StoreCase):
    """`head(id)` is the document a head's file holds and the pin it
    hashes to; `current_pin(id)` is its second half."""

    def test_the_head_is_the_document_and_its_pin(self):
        ws = self.store()
        doc = Doc()
        box(doc, 2 * m, 3 * m, 1 * m)
        ws.create(doc, missing="refuse")
        first = content_pin(doc)
        box(doc, 1 * m, 1 * m, 1 * m)
        ws.resave(doc, replaces=first, missing="refuse")

        head, pin = ws.head(doc.id)
        self.assertEqual(head.id, doc.id)
        self.assertEqual(head.node_count, 4)
        self.assertEqual(pin, content_pin(doc))
        self.assertNotEqual(pin, first)
        self.assertEqual(content_pin(head), pin)
        self.assertEqual(ws.current_pin(doc.id), pin)

    def test_each_head_is_its_own_documents(self):
        """Three documents of distinct content side by side: each id's
        head is that document and its pin, never a neighbour's."""
        ws = self.store()
        docs = []
        for size in (1, 2, 3):
            doc = Doc()
            for _ in range(size):
                box(doc, size * m, 1 * m, 1 * m)
            ws.create(doc, missing="refuse")
            docs.append(doc)
        self.assertEqual(len({content_pin(d) for d in docs}), 3)
        for doc in docs:
            with self.subTest(id=doc.id):
                head, pin = ws.head(doc.id)
                self.assertEqual(head.id, doc.id)
                self.assertEqual(head.node_count, doc.node_count)
                self.assertEqual(pin, content_pin(doc))
                self.assertEqual(content_pin(head), pin)
                self.assertEqual(ws.current_pin(doc.id), pin)

    def test_a_head_id_that_is_not_canonical_refuses_at_the_boundary(self):
        ws = self.store()
        with self.assertRaises(ValueError):
            ws.head("not-an-id")


class TestAStoreInMemory(StoreCase):
    """`Workspace.in_memory()` is a store no door reads from or writes
    to disk, read by every door as a folder's store is."""

    def test_an_in_memory_store_writes_reads_and_touches_no_disk(self):
        ws = Workspace.in_memory()
        self.assertEqual(len(ws), 0)
        self.assertEqual(ws.root, "")
        doc = Doc()
        box(doc, 2 * m, 1 * m, 1 * m)
        path = ws.create(doc, missing="refuse")
        self.assertEqual(path, f"{doc.id}.pncad")
        self.assertFalse(os.path.exists(path), "an in-memory store wrote a file")
        self.assertEqual(ws.documents(), {doc.id: path})
        self.assertIn("in_memory", repr(ws))

        old = content_pin(doc)
        box(doc, 1 * m, 1 * m, 1 * m)
        ws.resave(doc, replaces=old, missing="refuse")
        self.assertEqual(ws.head(doc.id)[1], content_pin(doc))
        self.assertEqual(ws.resolve(DocRef(doc.id, old)).node_count, 2)
        with self.assertRaises(WorkspaceError) as caught:
            ws.resave(doc, replaces=old, missing="refuse")
        self.assertEqual(caught.exception.variant, "head_moved")
        self.assertEqual(caught.exception.wanted, old)

    def test_two_in_memory_stores_share_nothing(self):
        one, two = Workspace.in_memory(), Workspace.in_memory()
        doc = Doc()
        box(doc, 1 * m, 1 * m, 1 * m)
        one.create(doc, missing="refuse")
        self.assertEqual(len(one), 1)
        self.assertEqual(len(two), 0)
        with self.assertRaises(WorkspaceError) as caught:
            two.resolve(DocRef(doc.id, content_pin(doc)))
        self.assertEqual(caught.exception.variant, "unknown_id")


class TestASaveCopiesFromItsSources(StoreCase):
    """`from_=` names the stores a write door copies a pinned version
    from, the first half of `NOT_HELD_RECOURSE`."""

    def setUp(self):
        super().setUp()
        self.parts = Workspace.in_memory()
        self.part = Doc()
        box(self.part, 1 * m, 2 * m, 3 * m)
        self.parts.create(self.part, missing="refuse")

    def test_every_write_door_copies_a_pinned_version_from_a_source(self):
        doors = (
            ("create", lambda ws, doc, **kw: ws.create(doc, missing="refuse", **kw)),
            (
                "save_at",
                lambda ws, doc, **kw: ws.save_at(doc, "a.pncad", replaces="overwrite", missing="refuse", **kw),
            ),
            (
                "save_as_new_document",
                lambda ws, doc, **kw: ws.save_as_new_document(doc, "a.pncad", missing="refuse", **kw),
            ),
        )
        for name, door in doors:
            with self.subTest(door=name):
                ws = Workspace.in_memory()
                doc, reference = assembly_of(self.part)
                with self.assertRaises(WorkspaceError) as caught:
                    door(ws, doc)
                self.assertEqual(caught.exception.variant, "not_held")
                self.assertEqual(caught.exception.wanted, reference.pin)
                self.assertEqual(len(ws), 0, "a refused save wrote a head")

                door(ws, doc, from_=self.parts)
                self.assertEqual(content_pin(ws.resolve(reference)), reference.pin)

    def test_a_resave_copies_what_its_new_version_pins(self):
        ws = Workspace.in_memory()
        doc = Doc()
        ws.create(doc, missing="refuse")
        before = content_pin(doc)
        reference = DocRef(self.part.id, content_pin(self.part))
        doc.insert(Node.instantiate_part(reference, doc.world))
        with self.assertRaises(WorkspaceError) as caught:
            ws.resave(doc, replaces=before, missing="refuse")
        self.assertEqual(caught.exception.variant, "not_held")
        ws.resave(doc, replaces=before, from_=[self.parts], missing="refuse")
        self.assertEqual(content_pin(ws.resolve(reference)), reference.pin)

    def test_an_in_memory_source_lands_in_a_folder_and_outlives_the_session(self):
        doc, reference = assembly_of(self.part)
        Workspace(self.dir).create(doc, from_=(Workspace.in_memory(), self.parts), missing="refuse")
        reopened = Workspace(self.dir)
        self.assertEqual(content_pin(reopened.resolve(reference)), reference.pin)
        self.assertNotIn(self.part.id, reopened.documents(), "a pinned version is not a head")

    def test_a_source_that_does_not_hold_the_version_is_no_source(self):
        doc, reference = assembly_of(self.part)
        ws = self.store()
        with self.assertRaises(WorkspaceError) as caught:
            ws.create(doc, from_=[Workspace.in_memory(), ws], missing="refuse")
        self.assertEqual(caught.exception.variant, "not_held")
        self.assertEqual(caught.exception.wanted, reference.pin)

    def test_saving_anyway_carries_what_a_source_holds_and_leaves_the_rest_not_held(self):
        """`missing="keep"` with a source: the version the source holds
        is copied, and the one nothing holds stays not held. The target
        has no head of the unheld part, so resolving it is
        `unknown_id`."""
        unsaved = Doc()
        box(unsaved, 9 * m, 9 * m, 9 * m)
        lost = DocRef(unsaved.id, content_pin(unsaved))
        doc, held = assembly_of(self.part)
        doc.insert(Node.instantiate_part(lost, doc.world))
        ws = self.store()
        with self.assertRaises(WorkspaceError) as caught:
            ws.create(doc, from_=self.parts, missing="refuse")
        self.assertEqual(caught.exception.variant, "not_held")
        self.assertEqual(caught.exception.wanted, lost.pin)
        self.assertEqual(len(ws), 0)

        ws.create(doc, from_=self.parts, missing="keep")
        self.assertEqual(content_pin(ws.resolve(held)), held.pin)
        with self.assertRaises(WorkspaceError) as still:
            ws.resolve(lost)
        self.assertEqual(still.exception.variant, "unknown_id")
        self.assertEqual(still.exception.id, lost.id)

    def test_a_source_that_is_not_a_store_refuses_at_the_boundary(self):
        doc, _ = assembly_of(self.part)
        ws = self.store()
        for bad in (self.dir, [self.parts, "elsewhere"], 3):
            with self.subTest(source=bad), self.assertRaises(TypeError):
                ws.create(doc, from_=bad, missing="refuse")
        self.assertEqual(len(ws), 0)


# The history area's spelling on disk, written here by hand: Python
# reads a history and writes none, so a fixture history is files.
STORE_DIR = ".pncad-store"


class TestAHistoryIsRead(StoreCase):
    """`Workspace.history(id)`: a document's nodes as the store holds
    them, a node's parent and children, its state, and the node the
    head is."""

    def write_node(self, doc_id, parent, pin):
        """Write a history node, answering its name."""
        parent_hex = "-" if parent is None else parent.hex
        data = f"pncad-history-node\nid {doc_id}\nparent {parent_hex}\npin {pin.hex}\n".encode()
        name = hashlib.sha256(data).hexdigest()
        self.write(("history", "nodes", doc_id, name), data)
        return HistoryNodeId(name)

    def write_state(self, doc):
        """Write `doc`'s state into the history area, answering its pin."""
        pin = content_pin(doc)
        self.write(("history", "states", pin.hex), canonical_bytes(doc))
        return pin

    def write(self, parts, data):
        path = os.path.join(self.dir, STORE_DIR, *parts)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as f:
            f.write(data)

    def setUp(self):
        """A head at v1 whose history ran v1 -> v2 -> v3, then undid to
        v2 and returned to v1 by another action: n1 -> n2 -> {n3, n4},
        n1 and n4 both at v1."""
        super().setUp()
        self.ws = self.store()
        doc = Doc()
        box(doc, 1 * m, 1 * m, 1 * m)
        self.ws.create(doc, missing="refuse")
        self.id = doc.id
        self.v1 = content_pin(doc)
        box(doc, 2 * m, 2 * m, 2 * m)
        self.v2 = self.write_state(doc)
        box(doc, 3 * m, 3 * m, 3 * m)
        self.v3 = self.write_state(doc)
        self.n1 = self.write_node(self.id, None, self.v1)
        self.n2 = self.write_node(self.id, self.n1, self.v2)
        self.n3 = self.write_node(self.id, self.n2, self.v3)
        self.n4 = self.write_node(self.id, self.n2, self.v1)

    def test_a_history_is_a_tree_of_nodes(self):
        history = self.ws.history(self.id)
        self.assertIsInstance(history, History)
        self.assertEqual(history.id, self.id)
        nodes = history.nodes()
        self.assertEqual(set(nodes), {self.n1, self.n2, self.n3, self.n4})
        self.assertEqual(len(history), 4)
        self.assertEqual(history.skipped, [])
        for name, node in nodes.items():
            self.assertIsInstance(node, HistoryNode)
            self.assertEqual(node.name, name)
            self.assertEqual(node.id, self.id)
        self.assertEqual(nodes[self.n3].pin, self.v3)

        self.assertIsNone(history.parent(self.n1))
        self.assertEqual(history.parent(self.n3), nodes[self.n2])
        self.assertEqual(history.parent(self.n4).name, self.n2)
        self.assertEqual(
            [n.name for n in history.children(self.n2)],
            sorted([self.n3, self.n4], key=lambda n: n.hex),
        )
        self.assertEqual(history.children(self.n3), [])
        self.assertEqual([n.name for n in history.children(self.n1)], [self.n2])

    def test_a_nodes_state_is_its_version_from_either_area(self):
        history = self.ws.history(self.id)
        for name, pin, count in ((self.n1, self.v1, 2), (self.n2, self.v2, 4), (self.n3, self.v3, 6)):
            with self.subTest(pin=pin.hex):
                state = history.state(name)
                self.assertEqual(state.id, self.id)
                self.assertEqual(content_pin(state), pin)
                self.assertEqual(state.node_count, count)

    def test_the_head_is_the_cursors_node_else_the_least_named(self):
        """n1 and n4 both pin the head's version: with no cursor the one
        with the smaller name is the head's, and a cursor naming either
        one decides."""
        least = min(self.n1, self.n4, key=lambda n: n.hex)
        self.assertEqual(self.ws.history(self.id).at, least)
        for chosen in (self.n1, self.n4):
            self.write(("cursors", self.id), f"{chosen.hex}\n".encode())
            self.assertEqual(self.ws.history(self.id).at, chosen)
        # A cursor naming a node that is not the head's version is not
        # where the head attaches.
        self.write(("cursors", self.id), f"{self.n3.hex}\n".encode())
        self.assertEqual(self.ws.history(self.id).at, least)

    def test_a_head_with_no_history_reads_as_none(self):
        doc = Doc()
        box(doc, 5 * m, 1 * m, 1 * m)
        self.ws.create(doc, missing="refuse")
        history = self.ws.history(doc.id)
        self.assertEqual(history.nodes(), {})
        self.assertIsNone(history.at)

    def test_a_document_with_nodes_and_no_head_has_a_history(self):
        other = random_document_id()
        root = self.write_node(other, None, self.v2)
        history = self.ws.history(other)
        self.assertEqual(list(history.nodes()), [root])
        self.assertIsNone(history.at)
        self.assertEqual(content_pin(history.state(root)), self.v2)

    def test_a_bad_node_file_costs_its_node_and_undo_stops_at_the_gap(self):
        # n3's file holds bytes that are not n3: passed over, said.
        self.write(("history", "nodes", self.id, self.n3.hex), b"not a node\n")
        # A node above a parent the store does not hold.
        missing = HistoryNodeId(hashlib.sha256(b"gone").hexdigest())
        orphan = self.write_node(self.id, missing, self.v2)

        history = self.ws.history(self.id)
        self.assertNotIn(self.n3, history.nodes())
        self.assertIn(orphan, history.nodes())
        [skipped] = history.skipped
        self.assertIsInstance(skipped, WorkspaceError)
        self.assertEqual(skipped.variant, "version_hash")
        self.assertTrue(skipped.path.endswith(self.n3.hex))
        self.assertEqual(history.children(self.n2), [history.nodes()[self.n4]])
        with self.assertRaises(WorkspaceError) as caught:
            history.parent(orphan)
        self.assertEqual(caught.exception.variant, "io")
        self.assertTrue(caught.exception.path.endswith(missing.hex))

    def test_a_state_the_store_does_not_hold_refuses(self):
        doc = Doc()
        box(doc, 7 * m, 1 * m, 1 * m)
        lost = self.write_node(self.id, self.n1, content_pin(doc))
        with self.assertRaises(WorkspaceError) as caught:
            self.ws.history(self.id).state(lost)
        self.assertEqual(caught.exception.variant, "io")

    def test_a_head_that_does_not_read_costs_no_history(self):
        """A corrupt head file: the nodes read all the same, the head's
        refusal rides on the answer, the cursor says where the head
        was, and an earlier state is served."""
        self.write(("cursors", self.id), f"{self.n4.hex}\n".encode())
        path = self.ws.documents()[self.id]
        with open(path, "r", encoding="utf-8") as f:
            header = f.readline()
        with open(path, "w", encoding="utf-8") as f:
            f.write(header + "this is no document body\n")
        with self.assertRaises(WorkspaceError):
            self.ws.head(self.id)

        history = self.ws.history(self.id)
        self.assertIsInstance(history.head_refused, WorkspaceError)
        self.assertEqual(history.head_refused.variant, "load")
        self.assertEqual(set(history.nodes()), {self.n1, self.n2, self.n3, self.n4})
        self.assertEqual(history.at, self.n4)
        self.assertEqual(history.parent(self.n4).name, self.n2)
        self.assertEqual(content_pin(history.state(self.n3)), self.v3)
        self.assertEqual(content_pin(history.state(self.n1)), self.v1)

        # Without a cursor nothing says which node the head was.
        os.remove(os.path.join(self.dir, STORE_DIR, "cursors", self.id))
        self.assertIsNone(self.ws.history(self.id).at)

    def test_a_head_that_reads_refuses_nothing(self):
        self.assertIsNone(self.ws.history(self.id).head_refused)

    def test_a_document_whose_every_node_file_is_bad_reads_empty_and_says_why(self):
        other = random_document_id()
        name = hashlib.sha256(b"x").hexdigest()
        self.write(("history", "nodes", other, name), b"not a node\n")
        history = self.ws.history(other)
        self.assertEqual(history.nodes(), {})
        self.assertIsNone(history.at)
        self.assertIsNone(history.head_refused)
        self.assertEqual([e.variant for e in history.skipped], ["version_hash"])

    def test_a_name_the_history_does_not_hold_is_a_key_error(self):
        history = self.ws.history(self.id)
        absent = HistoryNodeId(hashlib.sha256(b"absent").hexdigest())
        for door in (history.parent, history.children, history.state):
            with self.subTest(door=door.__name__), self.assertRaises(KeyError):
                door(absent)

    def test_a_node_id_is_a_value(self):
        same = HistoryNodeId(self.n1.hex)
        self.assertEqual(same, self.n1)
        self.assertEqual(hash(same), hash(self.n1))
        self.assertNotEqual(self.n1, self.n2)
        self.assertEqual(str(self.n1), self.n1.hex)
        with self.assertRaises(ValueError):
            HistoryNodeId(self.n1.hex.upper())


if __name__ == "__main__":
    unittest.main()
