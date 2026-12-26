"""Patterns are binders, from Python (D10 `[repetition]`).

A binder `{k in 0..N: …}` declares the index `k` and yields what reads
it, each yield a family of `N` members. The pattern writers
(`Node.linear_pattern`, `Node.grid`, `Node.circular_pattern`,
`Node.bolt_circle`) author the placement inside one, and the presets on
`Doc` (`Doc.linear_pattern` and its kin) write the whole binder; one
member is read `row[i]` (`row[i, j]` for a grid), the family whole is
`Node.union(row)`, and `Doc.recognise` reads a placement back as the row
or ring it is.

The Python mirror of `crates/editor-core/tests/lib_placedunion.rs` and
the member rows of `crates/editor-core/tests/docm2_part.rs`, asserted
through the bound doors.
"""

import unittest

from pncad import (
    Doc,
    DocEdit,
    EditError,
    EntityKind,
    EvaluationError,
    Formula,
    Frame,
    FreeVar,
    MeasurePrimitive,
    NamePat,
    Node,
    PoseDef,
    RoleRead,
    SegPat,
    SegTag,
    SelectRefusal,
    Selector,
    VarDecl,
    VarName,
    deg,
    evaluate,
    m,
)

from placing import against, own_frame, placed
from measuring import pinned
from test_part_select import box, mass_of, refusal, still

#: A row's member count and its pitch along x, clear of the box's 2 m
#: width.
COUNT = 3
PITCH = 3.0


def index(doc, name, count, after=None):
    """`name = index(count)`, declared in `doc`; answers its name."""
    k = VarName(name)
    doc.apply(DocEdit.declare_var(k, VarDecl.index(count, after)))
    return k


def row_of(doc, prototype, count=COUNT, pitch=PITCH, name="k"):
    """`count` copies of `prototype` in its own space, member `k` slid
    `k` pitches along x: the binder `{k in 0..count: place(…)}`
    `Doc.linear_pattern` writes."""
    return doc.linear_pattern(
        count,
        prototype,
        doc.space(prototype),
        [("x", Formula.length_in(pitch, m))],
        name=VarName(name),
    )


def slab(doc, x, y, z):
    """The box [x0,x1] x [y0,y1] x [0, z1 - z0] in its own coordinates,
    in metres."""
    profile = doc.insert(
        Node.polygon(
            [
                (Formula.length_in(x[0], m), Formula.length_in(y[0], m)),
                (Formula.length_in(x[1], m), Formula.length_in(y[0], m)),
                (Formula.length_in(x[1], m), Formula.length_in(y[1], m)),
                (Formula.length_in(x[0], m), Formula.length_in(y[1], m)),
            ],
        )
    )
    return doc.insert(Node.extrude(profile, Formula.length_in(z[1] - z[0], m)))


def z_axis(doc, block):
    """The z axis through the origin of the block `slab(doc, (2, 3),
    (-0.5, 0.5), ...)` draws, read off its geometry: its frame at its
    corner `(2, -0.5, 0)`, its z slid back to the origin."""
    frame = own_frame(doc, block, (2.0, -0.5, 0.0), (3.0, -0.5, 0.0))
    return PoseDef.slide(
        PoseDef.slide(RoleRead(frame, "z"), RoleRead(frame, "x"), -2 * m),
        RoleRead(frame, "y"),
        0.5 * m,
    )


# The heat-sink fin, constant for constant with the corpus document
# `heat_sink_fins`: footprint 0.1875 x 0.75, extruded 0.8125, stepped
# 0.3125 apart.
FIN_PITCH = 0.3125
FIN_VOLUME = 0.1875 * 0.75 * 0.8125
FIN_AREA = 2 * 0.140625 + 2 * (0.1875 + 0.75) * 0.8125


def fin_only(doc):
    """The fin prototype alone."""
    return slab(doc, (0.25, 0.4375), (0.125, 0.875), (0.1875, 1.0))


def fins(doc, count=5):
    """The fin row and its union."""
    row = row_of(doc, fin_only(doc), count=count, pitch=FIN_PITCH)
    return row, doc.insert(Node.union(row))


class TestTheRowIsAFamily(unittest.TestCase):
    """A row's value is its members, and its union one body."""

    def test_the_rows_value_is_plural_and_a_members_is_not(self):
        doc = Doc()
        family = row_of(doc, box(doc))
        middle = still(doc, family[1])
        ev = evaluate(doc)
        self.assertEqual(ev.value(family).kind, "family")
        self.assertEqual(len(ev.value(family).bodies()), COUNT)
        self.assertEqual(
            [at for at, _ in ev.value(family).members()], [[i] for i in range(COUNT)]
        )
        self.assertEqual(len(ev.value(middle).bodies()), 1)

    def test_a_family_with_an_empty_member_lists_its_bodies(self):
        """`{k: row[k] - row[1]}`: member 1 cuts itself away. The family is
        still a family of bodies, and `bodies()` is each present
        member's body, the empty member's place denoting none."""
        doc = Doc()
        family = row_of(doc, box(doc))
        cut = doc.each(family, lambda k: doc.insert(Node.subtract(family[k], family[1])))
        ev = evaluate(doc)
        value = ev.value(cut)
        self.assertEqual(value.kind, "family")
        self.assertEqual(
            [len(member.bodies()) for _, member in value.members()], [1, 0, 1]
        )
        bodies = value.bodies()
        self.assertEqual(len(bodies), COUNT - 1)
        for body in bodies:
            self.assertEqual(pinned(body).volume, 2.0 * 2.0 * 1.0)

    def test_a_family_every_member_of_which_is_empty_lists_no_body(self):
        """`{k: row[k] - row[k]}`: every member cuts itself away. The family
        is still a family of bodies, holding none."""
        doc = Doc()
        family = row_of(doc, box(doc))
        cut = doc.each(family, lambda k: doc.insert(Node.subtract(family[k], family[k])))
        value = evaluate(doc).value(cut)
        self.assertEqual(value.kind, "family")
        self.assertEqual(len(value.members()), COUNT)
        self.assertEqual(value.bodies(), [])

    def test_a_family_that_is_no_one_value_answers_its_coincidences(self):
        """`{k: solids(row[k])}`: a family of measures is no one value, so
        `value` raises, and its coincidences are its members': none."""
        doc = Doc()
        family = row_of(doc, box(doc))
        counts = doc.each(
            family, lambda k: doc.insert(Node.measure(MeasurePrimitive.solids(family[k])))
        )
        ev = evaluate(doc)
        self.assertTrue(ev.succeeded(counts))
        with self.assertRaises(EvaluationError) as caught:
            ev.value(counts)
        self.assertEqual(caught.exception.reason, "node_members")
        self.assertEqual(ev.coincidences(counts), [])

    def test_each_member_weighs_what_the_row_says_it_weighs(self):
        doc = Doc()
        family = row_of(doc, box(doc))
        reads = [still(doc, family[i]) for i in range(COUNT)]
        ev = evaluate(doc)
        bodies = ev.value(family).bodies()
        for i, read in enumerate(reads):
            with self.subTest(member=i):
                self.assertEqual(mass_of(ev, read).volume, pinned(bodies[i]).volume)
                # A rigid step moves a body and changes neither oracle.
                self.assertEqual(mass_of(ev, read).volume, 2.0 * 2.0 * 1.0)

    def test_a_member_is_an_ordinary_operand(self):
        """The middle member, lifted by a placement."""
        doc = Doc()
        family = row_of(doc, box(doc))
        lifted = placed(doc, family[1], Frame.translation((0 * m, 0 * m, 2 * m)))
        ev = evaluate(doc)
        self.assertTrue(ev.succeeded(lifted))
        self.assertEqual(mass_of(ev, lifted).volume, 2.0 * 2.0 * 1.0)

    def test_the_fin_union_is_one_body(self):
        doc = Doc()
        _row, group = fins(doc)
        mass = mass_of(evaluate(doc), group)
        self.assertEqual(mass.volume, 5 * FIN_VOLUME)
        self.assertEqual(mass.surface_area, 5 * FIN_AREA)

    def test_the_fin_union_equals_the_placement_union_chain(self):
        """The row's union and the chain it replaces — each later fin a
        copy placed against the first, `i` pitches along x — are the
        same solid on both oracles and in their census."""
        chain_doc = Doc()
        fin = fin_only(chain_doc)
        acc = fin
        for i in range(1, 5):
            copy = against(chain_doc, fin, fin, Frame.translation((i * FIN_PITCH * m, 0 * m, 0 * m)))
            acc = chain_doc.insert(Node.union([acc, copy]))
        row_doc = Doc()
        _row, group = fins(row_doc)
        chain_ev, row_ev = evaluate(chain_doc), evaluate(row_doc)
        chain, grouped = mass_of(chain_ev, acc), mass_of(row_ev, group)
        self.assertEqual(chain.volume, grouped.volume)
        self.assertEqual(chain.surface_area, grouped.surface_area)

        def census(ev, node):
            return (len(ev.all_faces(node)), len(ev.all_edges(node)), len(ev.all_vertices(node)))

        self.assertEqual(census(chain_ev, acc), census(row_ev, group))

    def test_every_member_is_one_member_segment_deep(self):
        """The family's table holds every member's faces, each distinct,
        and one member read by index answers its own: the fin's six
        faces, under no member segment."""
        doc = Doc()
        fin = fin_only(doc)
        row = row_of(doc, fin, count=5, pitch=FIN_PITCH)
        ev = evaluate(doc)
        names = ev.all_faces(row)
        # Six faces per fin, five fins, all distinct.
        self.assertEqual(len(names), 30)
        self.assertEqual(len(set(names)), 30)
        faces = Selector.of(NamePat.of_kind(EntityKind.Face))
        one_deep = Selector.of(NamePat.of_kind(EntityKind.Face).path([SegPat.tag(SegTag.Member)]))
        self.assertEqual(sorted(ev.select(row[3], faces)), sorted(ev.select(fin, faces)))
        self.assertEqual(len(ev.select(row[3], faces)), 6)
        self.assertEqual(ev.select(row[3], one_deep), [])


class TestASelectionReadsOneBody(unittest.TestCase):
    """A selection reads one body (REFERENCES DM3): the selectors read
    one member of a family, `row[i]`, by its own names, and refuse the
    family read whole, naming the read to write."""

    def test_a_family_read_whole_refuses_at_the_selectors(self):
        doc = Doc()
        row = row_of(doc, box(doc))
        ev = evaluate(doc)
        faces = Selector.of(NamePat.of_kind(EntityKind.Face))
        for ask in (lambda: ev.select(row, faces), lambda: ev.select_where(row, faces, [])):
            with self.assertRaises(SelectRefusal) as caught:
                ask()
            self.assertEqual(caught.exception.reason, "family")
            self.assertIn("xs[i]", str(caught.exception))

    def test_a_member_answers_its_own_names(self):
        doc = Doc()
        prototype = box(doc)
        row = row_of(doc, prototype)
        ev = evaluate(doc)
        edges = Selector.of(NamePat.of_kind(EntityKind.Edge))
        own = ev.select(prototype, edges)
        self.assertEqual(ev.select(row[1], edges), own)
        self.assertEqual(ev.select_where(row[1], edges, []), own)
        with self.assertRaises(SelectRefusal) as caught:
            ev.select(row[COUNT], edges)
        self.assertEqual(caught.exception.reason, "no_member")
        self.assertIn(f"no member at [{COUNT}]:", str(caught.exception))

    def test_a_fillet_of_a_member_reads_that_member(self):
        doc = Doc()
        prototype = box(doc)
        row = row_of(doc, prototype)
        edges = evaluate(doc).select(row[1], Selector.of(NamePat.of_kind(EntityKind.Edge)))
        blend = doc.insert(Node.fillet(row[1], Formula.length_in(0.05, m), edges[:1]))
        self.assertLess(mass_of(evaluate(doc), blend).volume, mass_of(evaluate(doc), prototype).volume)


class TestAMemberReadReadsAFamily(unittest.TestCase):
    """`xs[i]` reads a family and nothing else, refused at insert: a
    plain body and a split's half are one body each (`slot_var_kind`),
    and a split named alone is two (`ambiguous_output`)."""

    def test_every_mismatch_refuses_at_insert(self):
        doc = Doc()
        cube = box(doc)
        split = doc.insert(
            Node.split(cube, PoseDef.plane(cube, sorted(evaluate(doc).all_faces(cube))[0]))
        )
        for of, label, tag in (
            (cube, "a plain body", "slot_var_kind"),
            (doc.output(split, 0), "a split's half", "slot_var_kind"),
            (split, "a split named alone", "ambiguous_output"),
        ):
            with self.subTest(case=label):
                with self.assertRaises(EditError) as caught:
                    doc.insert(Node.union([of[0]]))
                self.assertEqual(caught.exception.variant, tag)


class TestAListLeavesOutMembers(unittest.TestCase):
    """`xs.less(k)`: a family as one entry of a list, less the members
    at its keys."""

    def test_the_members_that_stay_are_read_beside_other_bodies(self):
        """Alone or in a list, over a node or its variable; a count that
        goes up brings its new members, and `xs.less()` is every one."""
        doc = Doc()
        doc.apply(DocEdit.declare_var(VarName("n"), FreeVar.count(COUNT)))
        one = box(doc)
        family = row_of(doc, one, count=doc.parse_formula("n"))
        volume = mass_of(evaluate(doc), one).volume
        lists = {
            "alone": (family.less(1), COUNT - 1),
            "every one": ([family.less()], COUNT),
            "beside a member": ([doc.output(family, 0).less(1, 0), family[0]], COUNT - 1),
        }
        nodes = {
            what: (doc.insert(Node.union(members)), held)
            for what, (members, held) in lists.items()
        }
        for more in (0, 2):
            doc.apply(DocEdit.define_var(VarName("n"), FreeVar.count(COUNT + more)))
            ev = evaluate(doc)
            for what, (node, held) in nodes.items():
                with self.subTest(list=what, count=COUNT + more):
                    self.assertAlmostEqual(mass_of(ev, node).volume, (held + more) * volume)

    def test_a_shorter_key_is_a_row_of_a_grid(self):
        """`g[i].less()` lists one row and `g.less(i)` all but one, and both
        follow the inner count. A row is no one body, so without `less()`
        it is refused."""
        doc = Doc()
        doc.apply(DocEdit.declare_var(VarName("n"), FreeVar.count(2)))
        one = box(doc)
        i = index(doc, "i", 3)
        j = index(doc, "j", doc.parse_formula("n"), after=i)
        pitch = Formula.length_in(PITCH, m)
        grid = doc.insert(Node.grid((i, "x", pitch), (j, "y", pitch), one, doc.space(one)))
        doc.apply(DocEdit.set_yields(i, [doc.output(grid)]))
        volume = mass_of(evaluate(doc), one).volume
        rows = {
            "one row": (doc.insert(Node.union([grid[1].less()])), lambda n: n),
            "one less a member": (doc.insert(Node.union(grid[1].less((1, 0)))), lambda n: n - 1),
            "all but one": (doc.insert(Node.union([grid.less(1)])), lambda n: 2 * n),
        }
        for count in (2, 4):
            doc.apply(DocEdit.define_var(VarName("n"), FreeVar.count(count)))
            ev = evaluate(doc)
            for what, (node, held) in rows.items():
                with self.subTest(list=what, count=count):
                    self.assertAlmostEqual(mass_of(ev, node).volume, held(count) * volume)
        self.assertTrue(repr(grid[1].less((1, 0))).endswith("[1].less((1, 0))"))
        for entry, tag in (
            (grid[1], "index_rank"),
            (grid[1, 0].less(), "spliced_member"),
            (grid[1].less(1), "left_out_row"),
        ):
            with self.subTest(refused=tag), self.assertRaises(EditError) as caught:
                doc.insert(Node.union([entry]))
            self.assertEqual(caught.exception.inner_variant, tag)

    def test_a_family_named_beside_a_body_is_refused_in_words(self):
        """The refusal says to list the members, and prints no spelling
        that Python lacks (a splice's `…`)."""
        doc = Doc()
        one = box(doc)
        family = row_of(doc, one)
        with self.assertRaises(EditError) as caught:
            doc.insert(Node.union([family, one]))
        self.assertEqual(caught.exception.variant, "slot_var_kind")
        said = str(caught.exception)
        self.assertIn("list the members of", said)
        self.assertNotIn("…", said)

    def test_a_key_is_one_member_once(self):
        """A key past the family refuses at evaluation, as a left-out key; a
        key written twice, or of another rank, at the door, and
        `set_members` keeps the same rules."""
        doc = Doc()
        family = row_of(doc, box(doc))
        past = doc.insert(Node.assemble([family.less(COUNT)]))
        self.assertEqual(refusal(self, doc, past), "member_left_out")
        for entry, tag in (
            (family.less(1, 1), "left_out_twice"),
            (family.less((0, 1)), "left_out_rank"),
        ):
            for write in (
                lambda entry=entry: doc.insert(Node.assemble([entry])),
                lambda entry=entry: doc.apply(DocEdit.set_members(past, entry)),
            ):
                with self.subTest(refused=tag), self.assertRaises(EditError) as caught:
                    write()
                self.assertEqual(caught.exception.variant, "indexed_read")
                self.assertEqual(caught.exception.inner_variant, tag)
        doc.apply(DocEdit.set_members(past, family.less(0)))
        self.assertTrue(evaluate(doc).succeeded(past))


class TestTheRefusalsAreTyped(unittest.TestCase):
    """The family's own refusals, by their tags."""

    def test_a_member_outside_the_count_refuses(self):
        """At the count and below zero, one refusal: neither is
        wrapped nor clamped."""
        doc = Doc()
        family = row_of(doc, box(doc))
        for at in (COUNT, -1):
            with self.subTest(member=at):
                node = still(doc, family[at])
                self.assertEqual(refusal(self, doc, node), "member_out_of_range")

    def test_lowering_the_count_under_a_live_read_refuses(self):
        """A member is judged against the count as it stands NOW, so an
        edit of the index's count can invalidate a read of it — and says
        so rather than quietly reading a neighbour."""
        doc = Doc()
        doc.apply(DocEdit.declare_var(VarName("n"), FreeVar.count(COUNT)))
        family = row_of(doc, box(doc), count=doc.parse_formula("n"))
        live = still(doc, family[2])
        self.assertTrue(evaluate(doc).succeeded(live))
        doc.apply(DocEdit.define_var(VarName("n"), FreeVar.count(2)))
        self.assertTrue(evaluate(doc).succeeded(family), "the row is Ok at two")
        self.assertEqual(refusal(self, doc, live), "member_out_of_range")

    def test_a_key_is_of_the_indices_it_was_written_for(self):
        """`xs[2, 1]` names no member once its family's indices are nested
        under another, and neither does a left-out row; put back, both
        name what they named."""
        doc = Doc()
        one = box(doc)
        i = index(doc, "i", 3)
        j = index(doc, "j", 3, after=i)
        pitch = Formula.length_in(PITCH, m)
        grid = doc.insert(Node.grid((i, "x", pitch), (j, "y", pitch), one, doc.space(one)))
        doc.apply(DocEdit.set_yields(i, [doc.output(grid)]))
        member = doc.insert(Node.assemble([grid[2, 1]]))
        row = doc.insert(Node.assemble([grid.less(1)]))
        self.assertTrue(evaluate(doc).succeeded(member))
        h = index(doc, "h", 2)
        doc.apply(DocEdit.define_var(i, VarDecl.index(3, after=h)))
        for node in (member, row):
            self.assertEqual(refusal(self, doc, node), "member_key_unfit")
        doc.apply(DocEdit.define_var(i, VarDecl.index(3)))
        ev = evaluate(doc)
        self.assertTrue(ev.succeeded(member) and ev.succeeded(row))

    def test_an_index_says_the_index_it_comes_after(self):
        """`VarDecl.index(n, after=…)` reads back as it is written: its
        `after` is the outer index read as a count, its repr spells the
        keyword, and a binder's first index comes after none."""
        inner = VarDecl.index(3, after=VarName("k"))
        self.assertEqual(str(inner.after), 'Formula("k", count)', "the outer index read as a count")
        self.assertIn("after=k", repr(inner))
        self.assertIsNone(VarDecl.index(3).after)

    def test_an_index_is_declared_as_a_count_after_an_index(self):
        """`declare_var` refuses an index whose count is no count, or
        which is declared after a variable that is no index."""
        doc = Doc()
        doc.apply(DocEdit.declare_var(VarName("n"), FreeVar.count(2)))
        for decl, inner, found in (
            (VarDecl.index(Formula.length_in(2, m)), "count_not_count", "length"),
            (VarDecl.index(2, after=VarName("n")), "after_no_index", None),
        ):
            with self.subTest(case=inner):
                with self.assertRaises(EditError) as caught:
                    doc.apply(DocEdit.declare_var(VarName("q"), decl))
                self.assertEqual(caught.exception.variant, "index")
                self.assertEqual(caught.exception.inner_variant, inner)
                self.assertEqual(caught.exception.param, "q")
                self.assertEqual(caught.exception.found, found)

    def test_one_reader_of_two_binders_is_refused(self):
        doc = Doc()
        cube = box(doc)
        k, j = index(doc, "k", 2), index(doc, "j", 2)
        with self.assertRaises(EditError) as caught:
            doc.insert(
                Node.grid(
                    (k, "x", Formula.length_in(PITCH, m)),
                    (j, "y", Formula.length_in(PITCH, m)),
                    cube,
                    doc.space(cube),
                )
            )
        self.assertEqual(caught.exception.variant, "two_binders")

    def test_a_pitch_is_a_length(self):
        doc = Doc()
        cube = box(doc)
        k = index(doc, "k", 2)
        with self.assertRaises(ValueError):
            Node.linear_pattern(k, cube, doc.space(cube), [("x", Formula.angle_in(90, deg))])
        with self.assertRaises(ValueError):
            Node.linear_pattern(k, cube, doc.space(cube), [("w", Formula.length_in(1, m))])


class TestTheCountIsTheIndexs(unittest.TestCase):
    """The count is the index's definition, so one `define_var` of a
    parameter it reads recounts the family, and a member read at a
    count variable is moved by one edit too."""

    def test_one_param_edit_recounts_the_family(self):
        doc = Doc()
        doc.apply(DocEdit.declare_var(VarName("n"), FreeVar.count(2)))
        family = row_of(doc, box(doc), count=doc.parse_formula("n"))
        for n in (2, 3, 5, 0):
            with self.subTest(count=n):
                doc.apply(DocEdit.define_var(VarName("n"), FreeVar.count(n)))
                self.assertEqual(len(evaluate(doc).value(family).bodies()), n)

    def test_one_param_edit_recounts_the_fins(self):
        doc = Doc()
        doc.apply(DocEdit.declare_var(VarName("fins"), FreeVar.count(5)))
        row = row_of(doc, fin_only(doc), count=doc.parse_formula("fins"), pitch=FIN_PITCH)
        group = doc.insert(Node.union(row))
        for count in (5, 7, 9):
            with self.subTest(fins=count):
                doc.apply(DocEdit.define_var(VarName("fins"), FreeVar.count(count)))
                mass = mass_of(evaluate(doc), group)
                self.assertEqual(mass.volume, count * FIN_VOLUME)
                self.assertEqual(mass.surface_area, count * FIN_AREA)

    def test_one_param_edit_moves_which_member_is_read(self):
        doc = Doc()
        doc.apply(DocEdit.declare_var(VarName("which"), FreeVar.count(0)))
        family = row_of(doc, box(doc))
        chosen = still(doc, family[doc.parse_formula("which")])
        for which in (0, 1, 2):
            with self.subTest(which=which):
                doc.apply(DocEdit.define_var(VarName("which"), FreeVar.count(which)))
                ev = evaluate(doc)
                self.assertEqual(
                    mass_of(ev, chosen).volume,
                    pinned(ev.value(family).bodies()[which]).volume,
                )
        doc.apply(DocEdit.define_var(VarName("which"), FreeVar.count(COUNT)))
        self.assertEqual(refusal(self, doc, chosen), "member_out_of_range")


class TestTheGridAndTheRing(unittest.TestCase):
    def test_a_grid_is_indexed_outer_then_inner(self):
        doc = Doc()
        cube = box(doc)
        i = index(doc, "i", 2)
        j = index(doc, "j", 3, after=i)
        grid = doc.insert(
            Node.grid(
                (i, "x", Formula.length_in(PITCH, m)),
                (j, "y", Formula.length_in(PITCH, m)),
                cube,
                doc.space(cube),
            )
        )
        doc.apply(DocEdit.set_yields(i, [doc.output(grid)]))
        corner = still(doc, grid[1, 2])
        ev = evaluate(doc)
        self.assertEqual(
            [at for at, _ in ev.value(grid).members()],
            [[a, b] for a in range(2) for b in range(3)],
        )
        self.assertEqual(mass_of(ev, corner).volume, 4.0)
        self.assertEqual(len(ev.value(grid).bodies()), 6)

    def test_a_ring_places_around_an_axis(self):
        doc = Doc()
        block = slab(doc, (2, 3), (-0.5, 0.5), (0, 1))
        axis = z_axis(doc, block)
        k = index(doc, "k", 4)
        ring = doc.insert(
            Node.circular_pattern(
                doc, k, block, doc.space(block), (axis, axis), step=Formula.angle_in(90, deg)
            )
        )
        doc.apply(DocEdit.set_yields(k, [doc.output(ring)]))
        group = doc.insert(Node.union(ring))
        self.assertEqual(mass_of(evaluate(doc), group).volume, 4.0)

    def test_a_bolt_circle_is_a_full_ring(self):
        doc = Doc()
        block = slab(doc, (2, 3), (-0.5, 0.5), (0, 1))
        axis = z_axis(doc, block)
        k = index(doc, "k", 4)
        ring = doc.insert(Node.bolt_circle(doc, k, 4, block, doc.space(block), (axis, axis)))
        doc.apply(DocEdit.set_yields(k, [doc.output(ring)]))
        group = doc.insert(Node.union(ring))
        ev = evaluate(doc)
        self.assertEqual(len(ev.value(ring).bodies()), 4)
        self.assertEqual(mass_of(ev, group).volume, 4.0)

    def test_a_bolt_circle_about_a_read_axis_needs_no_mate(self):
        # Spun about an axis read in the target, each member turns from
        # where the block stands: the same four as the mated ring.
        doc = Doc()
        block = slab(doc, (2, 3), (-0.5, 0.5), (0, 1))
        axis = z_axis(doc, block)
        k = index(doc, "k", 4)
        ring = doc.insert(Node.bolt_circle(doc, k, 4, block, doc.space(block), axis))
        doc.apply(DocEdit.set_yields(k, [doc.output(ring)]))
        group = doc.insert(Node.union(ring))
        ev = evaluate(doc)
        self.assertEqual(len(ev.value(ring).bodies()), 4)
        self.assertEqual(mass_of(ev, group).volume, 4.0)
        self.assertEqual(doc.recognise(ring).kind, "circular")
        with self.assertRaises(TypeError):
            Node.circular_pattern(doc, k, block, doc.space(block), axis, count=4, slide=1 * m)

    def test_a_ring_takes_exactly_one_spacing(self):
        doc = Doc()
        block = slab(doc, (2, 3), (-0.5, 0.5), (0, 1))
        axis = z_axis(doc, block)
        k = index(doc, "k", 4)
        for spacing in ({}, {"count": 4, "step": Formula.angle_in(90, deg)}):
            with self.subTest(spacing=sorted(spacing)):
                with self.assertRaises(TypeError):
                    Node.circular_pattern(doc, k, block, doc.space(block), (axis, axis), **spacing)


class TestTheReadSide(unittest.TestCase):
    """What a reader sees: a row is a placement, read back as the
    pattern it is; a read of a member strands typed when the row is
    deleted."""

    def test_a_row_is_a_placement_recognised_as_a_row(self):
        doc = Doc()
        cube = box(doc)
        family = row_of(doc, cube)
        self.assertEqual(doc.node_kind(family), "place")
        seen = doc.recognise(family)
        self.assertEqual(seen.kind, "linear")
        self.assertEqual(doc.var_name(seen.index), VarName("k"))
        self.assertEqual([axis for axis, _ in seen.steps], ["x"])
        self.assertIsNone(seen.step)
        self.assertIsNone(doc.recognise(cube))

    def test_a_row_along_a_read_direction_reads_back_its_read(self):
        # The row runs along the block's own frame's x, read through its
        # role, its other slides along y and z.
        doc = Doc()
        block = slab(doc, (2, 3), (-0.5, 0.5), (0, 1))
        frame = own_frame(doc, block, (2.0, -0.5, 0.0), (3.0, -0.5, 0.0))
        k = index(doc, "k", COUNT)
        row = doc.insert(
            Node.linear_pattern(
                k,
                block,
                doc.space(block),
                [(RoleRead(frame, "x"), Formula.length_in(PITCH, m))],
                across=["y", "z"],
            )
        )
        doc.apply(DocEdit.set_yields(k, [doc.output(row)]))
        group = doc.insert(Node.union(row))
        self.assertEqual(mass_of(evaluate(doc), group).volume, float(COUNT))
        seen = doc.recognise(row)
        self.assertEqual(seen.kind, "linear")
        [(along, _)] = seen.steps
        self.assertIsInstance(along, RoleRead)
        self.assertEqual(along.role, "x")

    def test_a_ring_is_recognised_as_a_ring(self):
        doc = Doc()
        block = slab(doc, (2, 3), (-0.5, 0.5), (0, 1))
        axis = z_axis(doc, block)
        k = index(doc, "k", 4)
        ring = doc.insert(Node.bolt_circle(doc, k, 4, block, doc.space(block), (axis, axis)))
        doc.apply(DocEdit.set_yields(k, [doc.output(ring)]))
        seen = doc.recognise(ring)
        self.assertEqual(seen.kind, "circular")
        self.assertEqual(seen.steps, [])
        self.assertEqual(seen.step.dimension, "angle")

    def test_a_grid_is_recognised_as_a_grid(self):
        doc = Doc()
        cube = box(doc)
        i = index(doc, "i", 2)
        j = index(doc, "j", 3, after=i)
        grid = doc.insert(
            Node.grid(
                (i, "x", Formula.length_in(PITCH, m)),
                (j, "y", Formula.length_in(PITCH, m)),
                cube,
                doc.space(cube),
            )
        )
        doc.apply(DocEdit.set_yields(i, [doc.output(grid)]))
        seen = doc.recognise(grid)
        self.assertEqual(seen.kind, "grid")
        self.assertEqual(doc.var_name(seen.index), VarName("i"))
        self.assertEqual(doc.var_name(seen.inner_index), VarName("j"))
        self.assertEqual([axis for axis, _ in seen.steps], ["x"])
        self.assertEqual([axis for axis, _ in seen.inner_steps], ["y"])
        self.assertIsNone(seen.step)

    def test_the_member_read_is_a_read(self):
        """Deleting the row a member read reads is accepted, says the
        read it strands, and leaves the reader refusing until
        re-pointed."""
        doc = Doc()
        family = row_of(doc, box(doc))
        one = still(doc, family[0])
        doc.apply(DocEdit.delete_node(family))
        stranded = [s for s in doc.last_maintenance if s.variant == "stranded_read"]
        self.assertEqual([s.node for s in stranded], [one])
        self.assertEqual(refusal(self, doc, one), "unresolved_read")


if __name__ == "__main__":
    unittest.main()
