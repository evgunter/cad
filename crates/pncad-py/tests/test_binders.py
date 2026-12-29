"""Repetition is written, from Python (D10 `[repetition]`).

A binder `{k in D: …}` is a scope in the recipe, and nothing repeats
outside one. `Doc.each` opens one: over a count (a binder of its own),
over several counts (one binder of several indices, outermost first),
or over a family (its own binder, re-entered, so its members are read
in lockstep). What the body answers is the binder's yields, each a
family to every reader outside. The preset writers
(`Doc.linear_pattern`, `Doc.grid`, `Doc.circular_pattern`,
`Doc.bolt_circle`) are binders around one placement.
"""

import unittest

from pncad import (
    Coord,
    Doc,
    DocEdit,
    Each,
    EditError,
    Formula,
    MateValue,
    Node,
    Placed,
    VarName,
    deg,
    evaluate,
    m,
)
from test_part_select import box, mass_of, still
from test_pattern import COUNT, PITCH, slab, z_axis


def row(doc, k, prototype):
    """The placement member `k` of a row of `prototype` stands at."""
    return doc.insert(
        Node.linear_pattern(k, prototype, doc.space(prototype), [("x", Formula.length_in(PITCH, m))])
    )


class TheBinderDoor(unittest.TestCase):
    def test_a_body_yields_what_it_answers(self):
        doc = Doc()
        cube = box(doc)
        family = doc.each(COUNT, lambda k: row(doc, k, cube))
        ev = evaluate(doc)
        self.assertEqual(ev.value(family).kind, "family")
        self.assertEqual([at for at, _ in ev.value(family).members()], [[0], [1], [2]])
        self.assertIsNotNone(doc.var(VarName("k")), "the binder's index is named k")

    def test_a_block_yields_its_ends(self):
        """`with doc.each(n) as k:` yields each node the block inserted
        inside the binder whose outputs nothing else in it reads: here
        the subtract, not the row it reads."""
        doc = Doc()
        cube = box(doc)
        with doc.each(COUNT, name=VarName("j")) as j:
            copies = row(doc, j, cube)
            # Inside the binder the row is the member itself.
            cut = doc.insert(Node.subtract(copies, cube))
        ev = evaluate(doc)
        self.assertEqual(ev.value(cut).kind, "family")
        self.assertEqual(len(ev.value(cut).members()), COUNT)
        # The row stands inside the binder and is no yield, so a reader
        # outside is refused.
        with self.assertRaises(EditError):
            doc.insert(Node.union(copies))

    def test_lockstep_reads_a_family_by_its_own_keys(self):
        """`doc.each(row, …)` re-enters the row's binder: `row[k]` there
        is the member at the same key, so `{k in row: row[k] - row[1]}`
        is the row with member 1 cut away."""
        doc = Doc()
        family = doc.each(COUNT, lambda k: row(doc, k, box(doc)))
        cut = doc.each(family, lambda k: doc.insert(Node.subtract(family[k], family[1])))
        ev = evaluate(doc)
        self.assertEqual([len(member.bodies()) for _, member in ev.value(cut).members()], [1, 0, 1])

    def test_a_slot_moves_between_a_body_and_a_member(self):
        """A read written at a slot is written whole, its indices with
        it: `cube - family[1]`, then `family[1]` less itself, and back."""
        doc = Doc()
        cube = box(doc)
        family = doc.each(COUNT, lambda k: row(doc, k, cube))
        cut = doc.insert(Node.subtract(cube, family[1]))

        def bodies():
            return len(evaluate(doc).value(cut).bodies())

        self.assertEqual(bodies(), 1)
        doc.apply(DocEdit.set_param(cut, "from", family[1]))
        self.assertEqual(bodies(), 0)
        doc.apply(DocEdit.set_param(cut, "from", cube))
        self.assertEqual(bodies(), 1)

    def test_a_placements_source_moves_to_a_body_and_to_a_member(self):
        """The value at `source` is what `Node.place` takes there."""
        doc = Doc()
        cube = box(doc)
        family = doc.each(COUNT, lambda k: row(doc, k, cube))
        place = doc.insert(Node.place(cube, doc.space(cube), Placed.of(doc, [], [])))
        cut = doc.insert(Node.subtract(place, family[1]))
        # Nothing is left where the copy is of the member cut from it.
        for source, bodies in ((family[1], 0), (cube, 1)):
            doc.apply(DocEdit.set_param(place, "source", source))
            self.assertEqual(len(evaluate(doc).value(cut).bodies()), bodies)

    def test_a_body_that_raises_leaves_the_document_as_it_was(self):
        doc = Doc()
        cube = box(doc)
        inserted = []

        def fails(k):
            inserted.append(row(doc, k, cube))
            raise RuntimeError("the body gives up")

        with self.assertRaises(RuntimeError):
            doc.each(COUNT, fails)
        self.assertIsNone(doc.var(VarName("k")), "the index went with the body")
        self.assertIsNone(doc.output(inserted[0]), "and the row with it")

    def test_a_block_that_raises_leaves_the_document_as_it_was(self):
        doc = Doc()
        cube = box(doc)
        inserted = []
        with self.assertRaises(RuntimeError):
            with doc.each(COUNT) as k:
                inserted.append(row(doc, k, cube))
                raise RuntimeError("the block gives up")
        self.assertIsNone(doc.var(VarName("k")))
        self.assertIsNone(doc.output(inserted[0]))

    def test_a_binder_that_yields_nothing_is_refused_at_the_door(self):
        """A binder whose block answers nothing yields nothing: the edit
        door refuses it, and the document is as it was."""
        doc = Doc()
        cube = box(doc)
        inserted = []
        with self.assertRaises(EditError) as caught:
            doc.each(COUNT, lambda k: inserted.append(row(doc, k, cube)))
        self.assertEqual(caught.exception.variant, "yields")
        self.assertIsNone(doc.var(VarName("k")), "the index went with the body")
        self.assertIsNone(doc.output(inserted[0]), "and the row with it")

    def test_a_reader_of_two_binders_is_refused(self):
        doc = Doc()
        cube = box(doc)
        doc.each(2, lambda k: row(doc, k, cube), name=VarName("a"))
        doc.each(2, lambda k: row(doc, k, cube), name=VarName("b"))
        with self.assertRaises(EditError) as caught:
            doc.each(
                2,
                lambda k: doc.insert(
                    Node.grid(
                        (VarName("a"), "x", Formula.length_in(PITCH, m)),
                        (VarName("b"), "y", Formula.length_in(PITCH, m)),
                        cube,
                        doc.space(cube),
                    )
                ),
            )
        self.assertEqual(caught.exception.variant, "two_binders")
        self.assertIsNone(
            doc.var(VarName("k")), "the outer binder's index went with it"
        )

    def test_a_family_at_a_one_body_seat_is_refused_by_kind(self):
        """A one-body seat handed a family refuses at the door, with the
        recourse of writing the binder."""
        doc = Doc()
        family = doc.each(COUNT, lambda k: row(doc, k, box(doc)))
        with self.assertRaises(EditError) as caught:
            doc.insert(Node.subtract(family, box(doc)))
        self.assertEqual(caught.exception.variant, "slot_var_kind")


class TheDoorsOwnRefusals(unittest.TestCase):
    """What `Doc.each` raises itself, in its own words, each leaving the
    document as it was."""

    def unchanged(self, doc, before):
        self.assertEqual(doc.save(), before, "the document is as it was")

    def test_a_count_that_is_no_count_is_refused_as_an_index(self):
        doc = Doc()
        before = doc.save()
        with self.assertRaises(EditError) as caught:
            doc.each(Formula.length_in(2, m), lambda k: None)
        self.assertEqual(caught.exception.variant, "index")
        self.assertEqual(caught.exception.inner_variant, "count_not_count")
        self.unchanged(doc, before)

    def test_an_empty_sequence_of_counts_ranges_over_nothing(self):
        doc = Doc()
        before = doc.save()
        with self.assertRaisesRegex(ValueError, "at least one count"):
            doc.each([], lambda k: None)
        self.unchanged(doc, before)

    def test_a_node_that_is_no_family_names_no_keys(self):
        doc = Doc()
        cube = box(doc)
        before = doc.save()
        with self.assertRaisesRegex(ValueError, "no family a binder yields"):
            doc.each(cube, lambda k: None)
        self.unchanged(doc, before)

    def test_a_name_with_a_family_names_nothing(self):
        doc = Doc()
        family = doc.each(COUNT, lambda k: row(doc, k, box(doc)))
        before = doc.save()
        with self.assertRaisesRegex(
            ValueError, "re-entered with the indices it already has"
        ):
            doc.each(family, lambda k: None, name=VarName("j"))
        self.unchanged(doc, before)

    def test_a_body_that_answers_no_node_or_variable_is_refused(self):
        doc = Doc()
        before = doc.save()
        with self.assertRaisesRegex(
            TypeError, "a binder yields nodes and variables, got str"
        ):
            doc.each(COUNT, lambda k: "a row")
        self.unchanged(doc, before)
        self.assertIsNone(doc.var(VarName("k")), "the index went with the body")

    def test_a_domain_of_another_type_is_refused_in_the_doors_words(self):
        doc = Doc()
        with self.assertRaisesRegex(TypeError, "a binder ranges over a count"):
            doc.each("three", lambda k: None)

    def test_a_block_is_entered_once_and_left_once(self):
        doc = Doc()
        cube = box(doc)
        block = doc.each(COUNT)
        self.assertIsInstance(block, Each)
        with self.assertRaisesRegex(ValueError, "left once, after it is entered"):
            block.__exit__(None, None, None)
        with block as k:
            row(doc, k, cube)
        with self.assertRaisesRegex(ValueError, "entered once"):
            with block:
                pass
        self.assertIsNotNone(doc.var(VarName("k")), "the first binder stands")
        self.assertIsNone(doc.var(VarName("k_2")), "no second binder was written")

    def test_last_maintenance_reports_the_whole_action(self):
        """`Doc.each` is one action, so `last_maintenance` after it is
        every edit's maintenance, not its last edit's. The body writes a
        placement's bundle over its identity, retiring the six anonymous
        zeros. Red if the binder's closing `SetYields`, which strands
        nothing, overwrites that record."""
        doc = Doc()
        cube = box(doc)
        zero = [MateValue(Coord.slide(a), 0) for a in ("x", "y", "z")] + [
            MateValue(Coord.spin(a), 0) for a in ("x", "y", "z")
        ]
        copy = doc.insert(Node.place(cube, doc.space(cube), zero))

        def body(k):
            doc.apply(DocEdit.set_constraints(copy, zero))
            return row(doc, k, cube)

        doc.each(COUNT, body)
        self.assertEqual(
            [m.variant for m in doc.last_maintenance],
            ["anonymous_var_removed"] * 6,
            "the bundle's retirements, reported for the whole action",
        )


class TheDocstrings(unittest.TestCase):
    def test_each_and_insert_say_what_they_do(self):
        self.assertIn("A binder", Doc.each.__doc__ or "")
        self.assertIn("Insert a node", Doc.insert.__doc__ or "")
        self.assertNotIn("Insert a node", Doc.each.__doc__ or "")


class ThePresetWriters(unittest.TestCase):
    def test_a_row_is_a_binder_around_one_placement(self):
        doc = Doc()
        family = doc.linear_pattern(COUNT, box(doc), doc.space(box(doc)), [("x", Formula.length_in(PITCH, m))])
        ev = evaluate(doc)
        self.assertEqual(len(ev.value(family).members()), COUNT)
        self.assertEqual(doc.recognise(family).kind, "linear")

    def test_a_grid_is_one_binder_of_two_indices(self):
        doc = Doc()
        cube = box(doc)
        grid = doc.grid(
            (2, "x", Formula.length_in(PITCH, m)),
            (3, "y", Formula.length_in(PITCH, m)),
            cube,
            doc.space(cube),
        )
        corner = still(doc, grid[1, 2])
        ev = evaluate(doc)
        self.assertEqual(
            [at for at, _ in ev.value(grid).members()],
            [[a, b] for a in range(2) for b in range(3)],
        )
        self.assertEqual(mass_of(ev, corner).volume, 4.0)

    def test_a_ring_and_a_bolt_circle_are_full_rings(self):
        for write in ("ring", "bolt"):
            with self.subTest(write=write):
                doc = Doc()
                block = slab(doc, (2, 3), (-0.5, 0.5), (0, 1))
                axis = z_axis(doc, block)
                if write == "ring":
                    ring = doc.circular_pattern(4, block, doc.space(block), (axis, axis))
                else:
                    ring = doc.bolt_circle(4, block, doc.space(block), (axis, axis))
                group = doc.insert(Node.union(ring))
                ev = evaluate(doc)
                self.assertEqual(len(ev.value(ring).bodies()), 4)
                self.assertEqual(mass_of(ev, group).volume, 4.0)
                self.assertEqual(doc.recognise(ring).kind, "circular")

    def test_a_ring_by_step_turns_its_members_that_far_apart(self):
        """Four members turned 10° apart, not the full ring's 90°: they
        overlap, so their union holds less than four blocks. Red if the
        writer ignores `step`, which writes the full ring, four disjoint
        blocks of volume 4."""
        doc = Doc()
        block = slab(doc, (2, 3), (-0.5, 0.5), (0, 1))
        axis = z_axis(doc, block)
        step = Formula.angle_in(10, deg)
        ring = doc.circular_pattern(4, block, doc.space(block), (axis, axis), step=step)
        group = doc.insert(Node.union(ring))
        volume = mass_of(evaluate(doc), group).volume
        self.assertGreater(volume, 1.0)
        self.assertLess(volume, 3.9, "members 10° apart overlap")
        self.assertEqual(doc.recognise(ring).step, step)

    def test_a_bolt_circle_is_the_full_ring_circular_pattern_writes(self):
        """`Doc.bolt_circle` is `Doc.circular_pattern` without `step`:
        the same full ring, its step a quarter turn for four."""
        steps = []
        for write in ("ring", "bolt"):
            doc = Doc()
            block = slab(doc, (2, 3), (-0.5, 0.5), (0, 1))
            axis = z_axis(doc, block)
            if write == "ring":
                ring = doc.circular_pattern(4, block, doc.space(block), (axis, axis))
            else:
                ring = doc.bolt_circle(4, block, doc.space(block), (axis, axis))
            steps.append(str(doc.recognise(ring).step))
        self.assertEqual(steps[0], steps[1])


if __name__ == "__main__":
    unittest.main()
