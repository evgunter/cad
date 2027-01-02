"""Type stubs for the `pncad` extension module.

`pncad` is a B-rep CAD kernel. Python speaks its DOCUMENT layer: you
insert nodes describing what to build, evaluate the document, and read
typed values out. `docs/GUIDE.md` §2.8 walks the canonical journey and
`crates/pncad-py/examples/bracket.py` is a complete script.

LIBRARY-DESIGN §L4's two-layer story: these stubs are the STATIC
layer, checked by `ty`; the runtime layer lives once at the Rust
boundary and never re-verifies inside Python. `tests/test_stubs.py`
compares this file name-for-name against the compiled module, so the
two cannot drift.

Refusals are typed: every exception below carries its payload as
ATTRIBUTES, never as prose to be parsed.

Profile authoring is the PATHS lattice (`start`, `Open`, `PathOpen`,
`PathPoint`, `PathDirectedPoint`, `PathAngle`, `PathDirected`,
the arrival builders, `Start`, `circle`,
`circle_split`, `ellipse`, `rectangle`) plus the straight-segment shortcut
`Node.polygon`;
one loop or a list of them, drawn on the profile's own xy. Arcs — sharp legs
and the fillet family alike — are authored by SPEC MODE (`Bulge`,
`Via`, `Center`, `Radius`, `Sweep`, `ArcLen`, `End`); an ellipse's arc is
`ellipse_to(Stretched(...))`.

Selection is materialize-then-store: the `Evaluation.all_*` doors
answer a whole kind, and `Evaluation.select` / `select_where` narrow
one — structurally (`Selector`, a union of `NamePat` role-path
shapes) and geometrically (`GeomPred`: carrier kind, adjacent-surface
kinds, distance from a face's plane). Every answer is opaque name TEXT, the one
alphabet `Node.fillet` reads; narrowing happens through these doors,
never by parsing a name.

The mesh door is `Body.tessellate(chordal)` and the `Mesh` it
answers: one shared position buffer, one triangle patch per face, and
STL out. The mesh-vs-exact cross-check is a computation the CALLER
writes over those triangles — `docs/guide/meshing.md` shows it — so
it is genuinely a second measure and not a second reading.

The ASSEMBLY vocabulary is the layer above a single document:
`Workspace` holds the parts, `Node.instantiate_part` references one,
a placement's bundle of `Mate`s and `MateValue`s places each copy
(`Doc.place`, `Doc.constrain`, `Placed`), `solve_document` poses
them, and `product` gathers what
the document IS.
`split`, `inline` and `flatten` refactor across the seam, and
`update_references` moves a pin at its sites.

The advisory CHECKS registry is `run_checks`: a report over an
evaluated document — bodies in pieces, unproven coincidences, and
whether it is valid at rest — that gates nothing. `evaluate` does not run it and no finding stops
anything; `enforce_checks` is the one door that turns findings the
caller marked `Severity.Error` into a refusal, which is how a program
chooses to gate rather than having the kernel choose for it.

A continuous parameter can say how much it VARIES: `Distribution`'s
four forms annotate one, `analyzed_box` derives the interval the
analysis varies each parameter over, and the box prices its tail and
its leaves. Annotation is opt-in — a parameter with none is fixed, a
constant of the analysis and no axis of it —
and a `band` states limits with no shape, so it refuses to be priced
rather than being read as a uniform.

A recipe slot is not always a number. `Doc.parse_formula` reads text as
a dimension-checked `Formula` against the document's declared
parameters, and `Doc.eval` / `Doc.eval_count` answer what one is
worth right now — which is what a panel showing `width / 2.0 -
margin` needs and cannot compute for itself. Reading only: putting an
expression INTO an authoring step is still a named gap.

Text goes the other way too. `Length.format` / `Angle.format` render
a quantity in a unit — `"25 mm"` — choosing digits so that
`Doc.parse_formula` reads the text back to the value's exact bits. That
pin is the reason to use them rather than an f-string over
`in_unit`'s bare float, which does not round-trip; the price is that
a value with no exact spelling in the unit asked for falls back to
metres or radians, so read the suffix off the text.

Deliberately ABSENT, and tracked as named gaps in
`docs/guide/north-star-audit.md`: sweep. Repetition is written in a
binder (`Doc.each`, D10 `[repetition]`): a pattern is one placement
inside a binder whose values read its index, yielded so that every
reader outside sees its copy as a family. `Node.union(row)` fuses it,
and `row[i]` reads one member. `Doc.linear_pattern` and its kin write
the whole binder; `VarDecl.index` and `DocEdit.set_yields` write it
edit by edit.
"""

from collections.abc import Callable, Sequence
from typing import Any, Final, Generic, Literal, NoReturn, Optional, TypeAlias, TypeVar, Union, overload

# --- errors -----------------------------------------------------------
# Every subclass carries its refusal as ATTRIBUTES, never as parsed
# prose.

class PncadError(Exception):
    """Base class for every refusal this module raises."""

class EditError(PncadError):
    """The document layer refused an edit.

    `variant` is which edit refused; `inner_variant` is the arm of the
    refusal that edit carries, `None` where it carries none. See
    EvaluationError for why the second word is a second attribute.

    Everything after those two is the refusing arm's PAYLOAD, and
    every field is present on every arm — `None` where that arm does
    not carry it — so `getattr` never raises and a caller need not
    branch on `variant` first. The names are the kernel's own field
    names where the kernel gives one concept one name; where two arms
    name one concept differently, the concept has ONE attribute:

    - `node` is the node the refusal is ABOUT, under all three kernel
      spellings (`id` at the doors that take a target, `node` at the
      doors that write one, `at` where the fault is a position in the
      graph). `input` is a node the subject NAMES — an operand that
      does not resolve, an input reached twice, the measure an
      assertion constrains.
    - `expected` and `found` are the DIMENSION pair — what the door
      required and what it was offered — under every spelling the
      kernel gives them (`expected`/`found`, `declared`/`referenced`,
      `measured`/`bound`). They are dimension words (`length`,
      `angle`, `count`, `scalar`), the same alphabet `Formula.dimension`
      answers in. A slot's kind refusal (`slot_var_kind`) spells them
      as kinds: `found` the kind of the variable read, `expected` the
      kind its read takes (`length`, `body`, `profile`, ..., or
      `placeable`, `measured`) — at an operand the slot's kind, at a
      formula the leaf's: the slot's own at the root, and the leaf's
      inside a function (`sin(w)` at a length slot reads `w` as an
      angle).
    - `slot` is the slot's word; at an operand it is the field's
      (`profile`, `target`, `from`, `cut`, `member`, ...), with
      `index` the position of a section or a member.
    - `count` is how many nodes a definition expands to
      (`definition_too_large`), or how many names a selection holds
      where its kind holds another count (`selection_shape`,
      `name_count`: a singleton holds exactly one, a set of edges at
      least one), or how many sections a loft holds
      (`loft_section_count`, beside `given`, how many the edit handed).
      It is NOT `found`: a count and a dimension are two types, and one
      attribute carries one.
    - `first` and `again` are POSITIONS in a selection's names, and
      the fault (`fault`) decides what `first` means. On `repeated` (a
      face set names a face twice) the two are the entry's first
      occurrence and the position it is named again. On
      `not_canonical` (an edge set out of sorted order) `first` alone
      is the entry that does not sort strictly before the one after
      it, and `again` is `None` — the break is between that entry and
      its successor, so the second position is the first plus one and
      is not carried. On `name_kind` (a stored selection holding a name
      of another entity kind than its own) and on the
      `selection_name_kind` arm (the same, authored at a seat) `first`
      alone is that name's position.
    - `slot` is the named expression slot (`distance`, `count`,
      `axis_slide_x`); a slot is a NAME, never an index. `param` is a
      document parameter's name and `name` a stable name's text.
    - `path` is an expression address's child indices below the slot,
      and `value_path` where inside a metadata value an offending
      float sits — different addresses in different trees, so they are
      two attributes.
    - `mate` is a constraint's address (`MateRef`): the placement
      `node` names with the constraint the refusal is about — an id
      the bundle does not hold (`unknown_constraint`).
    - `from_kind` and `to_kind` are a rebind's two entity kinds.
      Neither keeps the kernel's bare word because `from` is a Python
      keyword.
    - `found_kind` and `expected_kind` are the entity kind a
      selection's name denotes and the one its seat reads:
      `selection_name_kind` carries both, with the name, its position
      in `first` and the seat in `slot`; `selection_shape` carries both
      on `name_kind` and `found_kind` alone on `seat`. They are not
      `found`/`expected`, which are dimensions.

    An arm carrying a NESTED refusal projects the carrier's own
    payload and nothing more: `inner_variant` names the arm of the
    refusal it holds, and the fields inside it belong to that type's
    own door. The one exception is `mate_refused`, the edit door's
    structural admission of a constraint being added: `fault` carries
    its `MateFault` WHOLE — the type `SolvedPoses.fault` answers in —
    so its payload and its recourse are read off the type a caller
    already knows, and `inner_variant` is that fault's word
    (`mate_kinds_differ`, `mate_overconstrained`, …). The other is a
    program that is no path's: `inner_variant` is `not_a_path`, and
    `path_fault` says why (`loop_count`, `complete_loop`, `drawn_on`,
    `block`).
    """

    variant: str
    inner_variant: Optional[str]
    node: Optional[NodeId]
    input: Optional[NodeId]
    slot: Optional[str]
    param: Optional[str]
    name: Optional[str]
    key: Optional[str]
    expected: Optional[str]
    found: Optional[str]
    kind: Optional[str]
    from_kind: Optional[EntityKind]
    to_kind: Optional[EntityKind]
    found_kind: Optional[EntityKind]
    expected_kind: Optional[EntityKind]
    count: Optional[int]
    given: Optional[int]
    first: Optional[int]
    again: Optional[int]
    value: Optional[float]
    offered: Optional[float | int]
    index: Optional[int]
    mate: Optional[MateRef]
    path: Optional[tuple[int, ...]]
    value_path: Optional[str]
    pin: Optional[ContentPin]
    fault: Optional[MateFault]
    path_fault: Optional[str]

class EvaluationError(PncadError):
    """A node produced no value, or produced the wrong kind.

    `reason` is `unknown_node`, `wrong_kind`, `empty_boolean`,
    `node_failed`, or `poisoned`. `kind` (which door refused),
    `inner_kind` (the arm of the kernel refusal that door holds),
    `place` (where along its path a `path_sweep` refused),
    `capped` (the cap the node reached, where allowing more work may
    answer it),
    `through` (the nearest failed ancestor) and `document` (the part
    the node is in) are always present, `None` where the reason has none
    (attributes never go missing).

    The message speaks the failed node as the document holds it: its
    label and its tag, `"base plate" (3fa9c1d2a0b1)`, or its kind and
    tag when it has no label, `Extrude 3fa9c1d2a0b1`.
    It is read off the document the evaluation is OF, the one
    `evaluate` was handed. So a label set after `evaluate` shows on the
    next evaluation, not on this one's errors. `node` is the `NodeId`,
    every bit of it.

    TWO WORDS BECAUSE THERE ARE TWO ENUMS, and each is projected where
    it lives. `kind` is the carrier's discriminant — `revolve`,
    `tube`, `shell`, `boolean` — fixed by the node's kind before any
    payload is read, which is what a caller branching on the op ladder
    holds. `inner_kind` is the kernel refusal's OWN arm, which exists
    only once the carrier has said which refusal it holds:
    `wall_exceeds_radius` under `tube`, `sliver_rim` under `revolve`,
    `open_faces_disconnect` under `shell`. Neither is a coarser
    spelling of the other, which is why the second is an attribute
    rather than a longer first word: folding them into one vocabulary
    would move every `kind` value already shipped and leave a caller
    splitting words by prefix to get back the question it started
    with.

    `inner_kind` is `None` on an arm whose refusal has no arms of its
    own — a payload of numbers, ids or nothing at all — and on the
    three arms whose `kind` is ALREADY the payload's word (a mate
    fault, a part fault, a placement-rule fault read their
    discriminant straight through). A payload FIELD that is a value
    rather than a fault — which split half, which entity kind — is a
    different question and is not this attribute's.

    `capped` is a `ReachedCap` when the node ran out of the work the run
    allowed while its search was still narrowing, and `None` when more
    work is not what it lacks. It is all a retry needs to read:

        run, factor = None, 1
        while True:
            run = evaluate(doc, prior=run, work_factor=factor)
            try:
                body = run.value(node)
                break
            except EvaluationError as refused:
                if refused.capped is None or factor >= 64:
                    raise
                factor *= 2

    A refusal that CARRIES another node's refusal — `part_product_failed`,
    a part whose product reads a node that failed, `part_product_poisoned`,
    a part whose product reads a node that never ran because a node
    upstream of it failed,
    and `mate_side_unevaluated`, a mate whose pose did not evaluate —
    names the node that failed and points at it, and
    never quotes it. The carried refusal is `__cause__`: an
    `EvaluationError` raised for that node as its own evaluation raises
    it, whose `node` is in the id space of its `document`: the part's
    `DocRef` for a part's node, or `None` for a node of the evaluated
    document itself. A part inside a part is a
    chain of causes, one per document, ending at the node that refused.
    A chain links at most 256 causes, so every interpreter can print
    it: past that depth the last cause is raised for the node that
    refused, and its message holds every level it stands for, one line
    each, deepest first.
    """

    reason: str
    node: NodeId
    kind: Optional[str]
    inner_kind: Optional[str]
    place: Optional[PathPlace]
    capped: Optional[ReachedCap]
    through: Optional[NodeId]
    document: Optional[DocRef]

class ReachedCap:
    """A cap a refused node reached (`EvaluationError.capped`, and
    `AtRestEvidence.capped` for a node of a part): the search was still
    narrowing its answer when the work it was allowed ran out, so a run
    with a larger `work_factor=` may answer it.

    `cap` names the cap, `unit` says what it counts, `allowed` is how
    much the run allowed and `spent` how much the search used before the
    step that did not fit. `work_factor` is the factor the run was given;
    a retry passes a larger one. A frozen value with no constructor."""

    @property
    def cap(self) -> str: ...
    @property
    def unit(self) -> str: ...
    @property
    def allowed(self) -> int: ...
    @property
    def spent(self) -> int: ...
    @property
    def work_factor(self) -> int: ...
    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class ValidationFinding:
    """ONE failure a validator found, as words a caller branches on.

    The value class behind `ValidationError.findings`, and THE SINGLE
    PLACE ON THIS SURFACE WHERE A REFUSAL'S DISCRIMINANT CROSSES IN A
    SEQUENCE rather than as a scalar attribute. That is argued by the
    door's own shape and by nothing else: `Body.validate*` is the one
    refusal that reports MANY faults at once — `failure_count` has said
    so since it was bound — so one `variant` string could only name one
    of them. Everywhere else a refusal reports a single fault and its
    word is a plain attribute. Read this as the exception it is, not as
    a second convention.

    `ImportReport.findings` holds the same values where nothing is
    raised: what lies between two solids of an imported body.

    A frozen value with no constructor: findings come off a refusal, or
    off an import's report.
    Two that say the same thing compare equal; it does not hash.

    `variant` is which validator arm refused (`unrecorded_contact`,
    `census_undecidable`, `negative_volume`, …). The others are
    that arm's payload and are `None` on an arm that carries none, so
    reading one never raises `AttributeError`:

    - `subject_kind` — what a census refusal is ABOUT: `"entity"` (one
      carrier outside the certifiable inventory), `"cell_of_pair"` (one
      carrier again, read to decide a pair) or `"face_pair"` (a
      candidate contact). The repair is to simplify or certify the
      carrier, or to move the geometry so the pair separates.
    - `entity_kind` — the kind of the entity that did not read (`"face"`,
      `"edge"`, `"vertex"`, `"loop"`, `"half_edge"`, `"shell"`,
      `"solid"`); `None` for a `"face_pair"`.
    - `pair_kinds` — the kinds of the two cells of the pair the census
      was deciding, on each arm that names one it could not decide
      (`"census_escalated"`, `"census_undecidable"`, and the
      `"cell_of_pair"` and `"face_pair"` subjects). The two are
      unordered.
    - `contact_kind` — which coincidence the tier-3′ census found
      (`"vertex_on_face"`, `"edge_edge_cross"`, `"edge_face_pierce"`,
      …). The branch that matters: an `edge_face_pierce` is
      interpenetration and cannot be declared, while an
      `edge_edge_overlap` can be.
    - `crossing_side` — an `edge_edge_cross`'s side verdict:
      `"same_side"` is interpenetration, `"opposite_sides"` a contact,
      `"undecided"` neither; `None` on every other finding.
    - `stale_kind` — which contact record the tier-3′ census could
      not confirm (`"vertex_vertex"`, `"vertex_on_face"`,
      `"vertex_on_edge"`, `"edge_edge"`, `"edge_face"`, `"patch"`).
      A record a declaration made is withdrawn or re-seated at that
      granularity, and withdrawing another one leaves the refusal
      standing. `"vertex_on_edge"` and `"edge_edge"` are records an op
      wrote, never a declaration: a stale one is the op's defect, and
      there is nothing to withdraw.
    - `ring_contact_kind` — how a ring meets its face's own outer loop,
      or another ring of that face (`"vertex_vertex"`,
      `"vertex_on_edge"`, `"vertex_on_ring_edge"`, `"edge_along_edge"`,
      `"edge_edge_point"`).
      The word says where the ring has to move: a shared position one
      vertex clears, a shared arc no single vertex move separates, or
      a crossing or touching point no vertex carries.
    - `volume` — a `volume_sign_unresolved` finding's volume bracket
      `(lo, hi)` in m³, read outward: the walk ran every face to its
      own stop and the bracket still holds zero, and the true volume
      lies in it. `None` on every other finding.
    - `solids` — which two solids of an imported body the finding is
      between: their places in `ImportReport.instances`, smaller first,
      so `report.instances[finding.solids[0]].solid` is the file's
      record of one. `None` on a finding that a refusal carries.

    No arena key crosses. A `Body` is an opaque handle, so WHICH face
    or vertex a refusal's finding names stays in the kernel's own prose
    on the exception's message, and an import's finding says its two
    solids; these words are what a caller acts on.
    """

    @property
    def variant(self) -> str: ...
    @property
    def subject_kind(self) -> Optional[str]: ...
    @property
    def entity_kind(self) -> Optional[str]: ...
    @property
    def pair_kinds(self) -> Optional[tuple[str, str]]: ...
    @property
    def contact_kind(self) -> Optional[str]: ...
    @property
    def crossing_side(self) -> Optional[str]: ...
    @property
    def stale_kind(self) -> Optional[str]: ...
    @property
    def ring_contact_kind(self) -> Optional[str]: ...
    @property
    def volume(self) -> Optional[tuple[float, float]]: ...
    @property
    def solids(self) -> Optional[tuple[int, int]]: ...
    def __eq__(self, other: object) -> bool: ...

class ValidationError(PncadError):
    """A body failed a validator, or mass properties could not be taken.

    `door` names the rung that spoke (`validate`, `validate_closed`,
    `validate_geometric`, `validate_pseudomanifold`), `failure_count`
    is how many failures it found, and `findings` is one
    `ValidationFinding` per failure, in the kernel's own deterministic
    report order — so `len(findings) == failure_count` always. The
    message is unchanged: every finding's own prose sentence, with its
    recourse, joined.

    ONE raise per call, whatever the count. That is why `findings` is a
    sequence where every other refusal on this surface projects its
    discriminant as a scalar word; `ValidationFinding` argues the
    exception at the class it lives on.
    """

    door: str
    failure_count: int
    findings: list[ValidationFinding]

class QuantityOpMismatch(PncadError):
    """An operator applied to two QUANTITIES whose dimensions do not
    admit it — `1 * m + 1 * rad`.

    The class is the Rust type's own name. This is the quantity
    boundary only, and not the library's only dimension check: the
    document layer's own refusal type reaches Python at FIVE doors
    under four DOOR names rather than one type name — LiteralError
    (literal construction and the recorded-program lift), ParseError with `variant ==
    "dimension"` (`Doc.parse_formula`), EditError (`Doc.apply`), and
    PersistError with `variant == "dimension"` (`load`). Each carries
    the failing check's own tag, so which check refused is branchable
    at every one."""

    op: str
    left: str
    right: str

class FmtQuantityError(PncadError):
    """`Length.format` or `Angle.format` refused a value: it is NaN or
    ±∞, and a non-finite quantity has no display form.

    `value` is the refused float, `variant` the stable tag
    (`"non_finite"`).

    Reachable, which is why it is typed. The quantity newtypes are
    plain value wrappers that refuse no float, so `float("inf") * mm`
    is an ordinary Length; poison is stopped at the doors values LEAVE
    through, and rendering one for a reader is one of those. The tag
    is deliberately the same string LiteralError uses for a non-finite
    literal — same fact, opposite doors — and the CLASS is what says
    which door refused."""

    variant: str
    value: float

class LiteralError(PncadError):
    """A value the expression layer refused (`Formula::literal`'s own
    curated error). `value` is the offending number.

    Not QuantityOpMismatch, which is the quantity boundary's operator
    check and a different type. The expression layer's refusal type has
    dimension-mismatch arms too, and reaches Python at five doors under
    four class names in all: `load` does, from a hand-edited save file,
    and they arrive as PersistError with `variant == "dimension"` and
    the check's own tag as `inner_variant`; `Doc.apply` does, as
    EditError; `Doc.parse_formula` does, and they arrive as ParseError;
    and literal construction and the recorded-program lift arrive on
    THIS class."""

    kind: str
    value: Optional[float]

class ParseError(PncadError):
    """`Doc.parse_formula` could not read the source as an expression.

    `pos` is the byte offset in the source, and for a parser that is
    the recourse: it says where to edit. The rest of the payload is
    the refusing arm's own and is None where the arm does not carry
    it — `char`, `expected`, `found`, `text`, `symbol`, `name`,
    `arity`/`given` (a function's declared arity and the count
    supplied), and `kind`.

    `given` rather than `args`: an exception's `args` is
    `BaseException`'s own and CPython requires a tuple there.

    `kind` is the dimension checker's tag, on `variant ==
    "dimension"`. The text door runs every smart constructor as it
    reduces, so a dimension mismatch inside the source refuses HERE
    rather than as LiteralError — with the position that one has
    nowhere to put."""

    variant: str
    pos: int
    char: Optional[str]
    expected: Optional[str]
    found: Optional[str]
    text: Optional[str]
    symbol: Optional[str]
    name: Optional[str]
    arity: Optional[int]
    given: Optional[int]
    kind: Optional[str]

class EvalError(PncadError):
    """`Doc.eval` or `Doc.eval_count` refused an expression.

    `name` is the parameter at fault, `expected` and `found` are
    dimension tags, `count` the offending integer; each is None where
    the arm does not carry it.

    Two words come from the edit door's lowering of a formula's names,
    before anything is evaluated: `unlowered_name`, a name no variable
    holds at the dimension it is read at (the lowering's own refusal,
    which no evaluation step speaks), and `var_kind_mismatch` where a
    variable holds it at another kind (the same word the evaluator
    gives a stored reader of the wrong kind). `GeomPred.plane_distance`
    raises them too, lowering its comparand with no document in scope.

    Numeric domain is deliberately NOT here. Division by zero and
    out-of-domain trig are not refusals in the expression layer — the
    evaluator has no branches to hide them behind — so they follow the
    kernel's poison-value policy through the arithmetic and reach a
    caller as `non_finite_result` on the finished value."""

    variant: str
    name: Optional[str]
    expected: Optional[str]
    found: Optional[str]
    count: Optional[int]

class PersistError(PncadError):
    """A save or load the persistence doors refused.

    `variant` is the refusing arm's tag — `non_finite`,
    `profile_program`, `distribution`, `display_unit`, `serialize`,
    `header_id`, `id_mismatch`, `file_missing`, `file_mismatched`,
    `file_unnamed`, `parse`, `unreadable`, `dimension`,
    `index_before_binders`, `snapshot`, `tolerance_conflict` or
    `tolerance_invalid`. `file_missing` is a font that the document names
    and the file does not carry, `file_unnamed` the other way round, and
    `file_mismatched` one whose bytes are not its own.

    Four arms wrap a refusal of their own, and its word rides beside
    the carrier's on `inner_variant`: a profile-program fault, a
    distribution fault, a snapshot invariant, or the dimension check a
    saved expression failed. The nested refusal's own payload is the
    inner door's surface and stays in the message.

    Two names are shared by arms that carry one concept under
    different spellings: `detail` is the underlying reporter's own
    words (the serializer's, the JSON reader's, the deserializer's),
    and `document` is the document's recorded epsilon, whether the arm
    reports it beside the process's or alone.

    `site` is where a non-finite float sits, as the kernel's own
    prose.

    Every field is present on every arm, `None` where that arm does
    not carry it."""

    variant: str
    inner_variant: Optional[str]
    site: Optional[str]
    node: Optional[NodeId]
    name: Optional[str]
    unit: Optional[str]
    declared: Optional[str]
    detail: Optional[str]
    found: Optional[str]
    header: Optional[str]
    snapshot: Optional[str]
    line: Optional[int]
    column: Optional[int]
    process: Optional[float]
    document: Optional[float]

class ExportError(PncadError):
    """The document-layer export door refused.
    `through` (poisoning ancestor) and `kind` (the wrong-kind value's
    tag) are always present, `None` where inapplicable."""

    variant: str
    node: NodeId
    through: Optional[NodeId]
    kind: Optional[str]

class TessellateError(PncadError):
    """The tessellator refused a body.

    `variant` is the refusing arm's tag —
    `invalid_chordal_tolerance`, `unsupported_nurbs_face`,
    `unsupported_curve`, `domain_unread`, `missing_entity`,
    `resolution_overflow`, `step_not_positive`, `certificate_exceeded`,
    `triangulation`, `self_touching_trim_loop` or `unresolved_winding`.

    The offending face or edge is an arena KEY and does not cross, so
    what a caller reads beside the tag is the arm's NUMBERS, always
    present and `None` where inapplicable: `value` (the refused
    budget, the overflowed count, the refused step, or an unresolved
    triangle's height over its longest side), `bound` / `requested` (a
    failed deviation certificate against the budget it was checked
    to; for `unresolved_winding`, `bound` is the rounding allowance the
    height does not exceed), and `note` (the arm's own prose about
    which lane would be needed)."""

    variant: str
    value: Optional[float]
    bound: Optional[float]
    requested: Optional[float]
    note: Optional[str]

class StlError(PncadError):
    """An STL export refused.

    `variant` is, from the writers' door (the read of whether each
    solid's mesh bounds a region, on the coordinates the file holds):
    `unbalanced_edge`, `winding`, `triangle_side`, `index_out_of_range` or
    `not_finite`; from the writers: `no_triangles`
    (the mesh is empty, so there is no solid to write), `degenerate_triangle`,
    `too_many_triangles`, `io` or `not_utf8`; or
    `solid_name_unrepresentable`, `binary_header_too_long` or
    `binary_header_sniffs_ascii` from the two validated option values
    — which are keyword arguments here, so they refuse the same call
    and share this class and its tag namespace.

    The arm's payload rides beside it: `triangle` (the offending
    facet's three position indices), `index` (a position index out of
    range, or one with no finite `f32` coordinates), `count` (a
    triangle count binary STL cannot number), `character` (the
    character the `solid <name>` grammar does not admit), `len` (the
    header's byte length), and `detail` — the underlying reporter's
    own words, whether that reporter is the output sink or the UTF-8
    decoder.

    A mesh that bounds no region carries `chordal`, the δ it was
    tessellated at (a finer δ may separate its faces), and what failed:
    `edge`, its two ends, used `forward` times one way and `backward`
    the other; or a point `at` on the mesh, beside which points wind
    `winding` (neither 0 nor 1), or behind and in front of a triangle of
    patch `patch` wind `behind` and `front` (not 1 and 0). `patches`
    are the indices `Mesh.patch` takes, of the patches around
    what failed.

    Every field is present on every arm, `None` where that arm does
    not carry it."""

    variant: str
    triangle: Optional[tuple[int, int, int]]
    index: Optional[int]
    count: Optional[int]
    character: Optional[str]
    len: Optional[int]
    detail: Optional[str]
    chordal: Optional[Length]
    edge: Optional[
        tuple[tuple[Length, Length, Length], tuple[Length, Length, Length]]
    ]
    forward: Optional[int]
    backward: Optional[int]
    at: Optional[tuple[Length, Length, Length]]
    winding: Optional[int]
    patch: Optional[int]
    behind: Optional[int]
    front: Optional[int]
    patches: Optional[list[int]]

class StepImportError(PncadError):
    """A STEP text the importer refused, or one that parsed to a
    non-solid.

    `variant` is the importer's own refusal tag — `syntax`,
    `dangling_reference`, `wrong_entity_type`, `malformed_record`,
    `unsupported_entity`, `unsupported_unit`, `nothing_to_import`,
    `structure`, `missing_uncertainty`, `invalid_eps_override`,
    `unbanded_uncertainty`,
    `malformed_real`, `topology`,
    `assembly`, `adoption`, `not_yet_supported`, `build_escalated`,
    `build_spent`, `placements_crossed`, `uses_unplaced`, `assembly_spent`,
    `wall_column_structure`, `recognition_ambiguous`,
    `join`, `singularity_undecided`, `singularity_side_undecided`,
    `singularity_meet_unread`, `interpretation`, `placement`,
    `instance`, `c0_knot_unsplit`, `class_unheld` (the merge a solid
    ends with reads no record of a face class holding it whole) or
    `tier_invalid` — or `wireframe`, which is not a refusal at all:
    the file parsed, to something this door does not adopt.

    `recognition_ambiguous` neither forwards nor withholds. The word
    names the CONDITION — a face that cannot import without promotion
    sits on a surface whose recognition estimator is ill-conditioned at
    the file's own tolerance, so no answer exists at the interpretation
    budget — and `promoted_kind` carries beside it which analytic
    kind's estimator declined, one of `plane`, `cylinder`, `cone`,
    `sphere` and `torus` (the cylinder's is the one estimator with a
    conditioning margin, so it is the one that declines). The two lead
    different places: a plane that will not certify is a flatness
    question at the import tolerance, a cylinder that will not is an
    ill-conditioned axis and wants more of the patch. The face and
    surface entity ids and the conditioning margin are in the message.

    Every field is present on every arm, `None` where that arm does not
    carry it."""

    variant: str
    promoted_kind: Optional[str]

class PathError(PncadError):
    """The PATHS authoring algebra refused the geometry, at the call
    site of the verb that wrote it.

    `corners` is the `no_corner_of_pair` envelope: one
    `(x, y, reason)` row per REFUSING corner — not per derived corner,
    since a carrier pair derives up to two and most refusals list only
    one of them — nearest the bracketing anchors first, with `reason`
    one of `behind_incoming_ray`, `behind_arrival_anchor`,
    `point_off_trimmed_run`, `through_point_off_run`, `offset_carriers_disjoint`, `no_corner_side_candidate`,
    `anchor_outside_trimmed_extent`, `encloses_leg_carrier`,
    `coincides_with_leg_carrier` or `near_half_turn`. It is
    `None` on every refusal that names no corner."""

    variant: str
    corners: list[tuple[float, float, str]] | None

class SelectRefusal(PncadError):
    """`Evaluation.select_where` could not answer — the Rust door's
    own typed refusal, crossing under its own name.

    `reason` is `in_band`, `tied_disagrees`, `unreadable`, `lean_unread`
    (a face whose lean nothing bounds), `turn_unread` (an edge whose turn
    its body keeps no answer to), `no_turn_asked` (`GeomPred.edge_turn`
    given an empty list), `frame_refused` (a candidate's body could not be read into the
    frame of the plane it is measured from), `not_a_plane`,
    `face_unresolved`, `not_a_length`, `bad_value`,
    `band`, `family` (`select` or `select_where` asked of a family
    read whole: a selection reads one body, so ask one member,
    `xs[i]`), `unmarked` (every name of the read is an instance's copy's,
    and the pattern matches `name` only with the mark left off: put it
    under an `OfPart` segment), `no_member` (`xs[i]` at values the read
    holds no member at), `read_not_an_output` (`Evaluation.resolve` asked in a read
    that is no body output, so no table to ask), or `node_not_held`
    (`Evaluation.resolve` at a node handle the document no longer
    holds, for a name it did not mint). The other attributes are the
    refusing arm's payload, always present and `None` where
    inapplicable: `name` (the candidate's opaque name text),
    `predicate` (the funnel site), `matched`/`candidates` (a tied
    name's disagreement counts), `face` (the opaque name text of the
    face a distance measures from, where it is not planar or the body
    does not hold it), `dim` (a non-length comparand's dimension
    tag)."""

    reason: str
    name: Optional[str]
    predicate: Optional[str]
    matched: Optional[int]
    candidates: Optional[int]
    face: Optional[str]
    dim: Optional[str]

class MateError(PncadError):
    """The mate solve could not place a copy.

    `variant` is the refusing arm's stable tag; `fault` is the
    `MateFault` VALUE carrying the arm's payload.

    The solve itself is TOTAL and never raises — a refusing bundle
    must not fail an unrelated one, so `solve_document` records the
    fault per placement and `SolvedPoses.fault` hands back the same value
    this exception carries. Raised only where an answer is a pose or
    nothing: `SolvedPoses.placement`."""

    variant: str
    fault: MateFault

class NoFinerMate(PncadError):
    """No one mate says what two say together (`Doc.finer_mate`).

    `variant` is the stable tag. A mate that refuses alone keeps the word
    of that refusal, and `which` says which of the two it is, `held` or
    `by`: `mate_unoriented` (a plane or an axis mate with no sense, or a
    flag mate with one), `mate_kinds_differ`, `mate_reversed`,
    `mate_unread` (a side that reads what the document does not hold) and
    `mate_side_unevaluated`, with the `side` and the `error` tag of its
    own refusal. For the two together: `one_mate_enough` (`which` holds
    what the other asks: write it alone), `no_finer_pose` (they do not cross
    on `side`, `error`), `mates_opposite` (write the other sense in one of
    them), `axis_not_square` (a pivot leaves a turn that the plane mate
    does not: write a frame through the axis and a point), `mates_misfit`
    (no copy holds both), `one_mate_unwritten` (a `side` that no document
    stores) and `mates_undecided` (within the tolerance).
    An attribute is `None` where the reason has none."""

    variant: str
    which: Optional[str]
    side: Optional[MateSide]
    error: Optional[str]

class ProductError(PncadError):
    """The whole-document gather refused. A product is the body the
    document's product slot reads (`Doc.set_product`), gathered whole
    or not at all — there are no partial products.

    Its message names each node as the evaluation's own document holds
    it (its label and tag, or its kind and tag with no label): the document the gather was taken of.
    `node` and `through` carry the full ids: a failed or poisoned
    operation and the failed node that poisoned it, or, on
    `read_refused`, the node whose read refused (a yielded split half
    one of whose members' halves is empty, or a family that is no one
    value). `empty_product` is
    a slot reading nothing; `stranded_product` a slot whose body is
    gone and `product_outside_world` one an edit moved out of the
    world, `read` then the variable it reads, and `None` on every other
    arm."""

    variant: str
    node: Optional[NodeId]
    through: Optional[NodeId]
    read: Optional[Var]

class SplitError(PncadError):
    """The `split` refactoring refused. `variant` is the stable tag;
    `stopped` is the evaluation that reads the document's world stopping
    short — it ran out of its member budget, the budget in the message —
    so the cut was not tried and nothing was written."""

    variant: str
    node: Optional[NodeId]
    consumer: Optional[NodeId]
    input: Optional[NodeId]
    param: Optional[str]
    name: Optional[str]
    id: Optional[str]
    """`no_material`: `node` is the cut's first node."""
    moving: Optional[str]
    staying: Optional[str]
    """`definition_straddles_cut`: `param` is the tied variable, `moving`
    a variable it reads that the cut moves, `staying` one that stays or
    that the document no longer holds.

    `space_straddles_cut`: `node` is a cut placement into the space,
    `input` a kept one, and `param` the space."""

class InlineError(PncadError):
    """The `inline` refactoring refused.

    Inline crosses the same document seam evaluation does, so a
    reference that will not resolve refuses under the SEAM's tags —
    `part_not_held`, `part_epsilon_seam`, `part_unresolved`. A pin
    the store does not hold is refused, never silently retargeted.

    A named selection or pose that no node reads crosses all the same,
    but for a direction, a pivot, a flag and a sketch's line, which cross
    only with a node that reads them: `unread_in_part` for one of the
    referenced document, `unread_uncarried` for one of this document that
    reads the instance's copy. `param` is the variable in both."""

    variant: str
    node: Optional[NodeId]
    name: Optional[str]
    param: Optional[str]
    key: Optional[str]
    host_epsilon: Optional[float]
    part_epsilon: Optional[float]
    """`unplaceable_part`: `node` is the instance whose part has no
    product: its slot reads nothing, or a body that is gone.
    `selection_spans_members`: `node` reads a selection of the
    instance's copy whose entities lie in two members of the family the
    copy was built from; spliced, the family is no one body to select
    them in."""

class FlattenError(PncadError):
    """The `flatten` refactoring refused: `not_a_placement`,
    `not_the_identity` (the bundle is not the identity as written),
    `not_a_new_space` (the source is not in one `Doc.new_space()`),
    `space_shared` (`by` another placement reading out of the space),
    `read_uncarried` (`by` a read of the copy naming no one shape it
    copies), `selection_spans_members` (`by` a read of the copy whose
    entities lie in two members of the family a `⊔` member of it is),
    `unread_uncarried` (`param` a named direction, pivot or flag of the
    copy, or a named selection that lies in two members of a family, that
    no node reads),
    `both_named` (`name` the copy's, `param` the shape's),
    `product_of_member` (`node` copies one member of a family, and the
    product reads the copy), `pick_of_member` (`node` copies one member
    of a family, and a pick reaches into the copy), `pick_of_no_piece`
    (`param` a pick into the copy that names no one piece of it),
    `member_name_uncarried` (`node` places a family, and `name` says an
    entity as a member of it), `appearance_uncarried` (`node`'s copy has
    appearance and is of a pick or of one member of a family, which hold
    none),
    `unknown_node`, or `flatten_edit`."""

    variant: str
    node: Optional[NodeId]
    by: Optional[NodeId]
    name: Optional[str]
    param: Optional[str]

class UpdateError(PncadError):
    """A whole-document pin update produced no edit list.

    `variant` is `no_such_reference` (a typo or a stale id — never a
    silent success) or `already_pinned` (a completed update). Both
    name `id`, because "which part did you mean" is the only question
    an author can act on here; `pin` rides `already_pinned` alone."""

    variant: str
    id: str
    pin: Optional[ContentPin]

class ReadbackError(PncadError):
    """A read-back door could not say what a name denotes or where it
    sits.

    Two refusals share this class because they refuse the same CALL —
    "where is the entity this name denotes". The NAME half resolves
    the name against the evaluation (`no_such_name`, `ambiguous`,
    `wrong_kind`, `whole_body`, `no_bodies`, `no_such_body`,
    `several_outputs` — the node was named alone and defines several
    outputs that carry names, so the read names the output — and the
    node ladder `node_not_evaluated` / `node_failed` /
    `node_poisoned` / `node_members`, the last a node evaluated once
    per member that is no one value); the GEOMETRY half reads the carrier and arrives
    under its OWN tags rather than a wrapper tag (`dangling_entity`,
    `no_canonical_frame`, `no_carrier`, `pending_surface`). `dangling_entity` is a stale
    or foreign handle.

    `ambiguous` is the one to read twice: a tie is a naming success
    and a referencing failure, and the door refuses rather than
    picking a candidate. `Evaluation.denotation` is how a caller asks
    before reading a frame. It is asked AFTER `wrong_kind`: a door
    handed a name of a kind it does not read is not a door that has
    to pick a candidate, so such a name refuses `wrong_kind` whether
    or not it is tied, and narrowing it is never the recourse.

    Every field is present on every arm, `None` where that arm does
    not carry it."""

    variant: str
    node: Optional[NodeId]
    through: Optional[NodeId]
    candidates: Optional[int]
    wanted: Optional[EntityKind]
    found: Optional[EntityKind]
    index: Optional[int]
    payload: Optional[str]
    carrier: Optional[str]

class HitTestError(PncadError):
    """A hit test could not answer.

    A MISS is not this. The ray hitting no offered triangle is `None`,
    typed, and an error is never flattened into it — so catching this
    class never means "nothing was there".

    Four arms are the standing ladder, spelled exactly as
    `ReadbackError` spells it (`node_not_evaluated`, `node_failed`,
    `node_poisoned`, `node_members`): a mesh displayed for a node this evaluation did
    not produce cannot belong to it, so the pick refuses up front
    rather than inverting against a table that is not there.

    `NodePick.patch_names` and `NodePick.boundary_names` raise this
    class too when they refuse the whole call — the pairing below, or
    one of those four — under the same words and fields; their
    message says a name lookup refused, because no hit test ran.

    `evaluation_of_another_document` is the pairing refusal, the same
    word `Doc.product`, the checks and the name-level edit door already
    answer with: the index and the evaluation handed to it are of two
    documents. Node ids are minted per document, so a twin recipe's
    evaluation answers every lookup — confidently, about other
    geometry — which is why `NodePick.patch_names`,
    `NodePick.boundary_names` and `Evaluation.pick_face` all check it
    before reading anything. It names two documents, which the fields
    below cannot carry and the message states.

    `ambiguous` is the tie BETWEEN FACES, and it is the one to read
    twice. The ray met several faces the run's band does not order —
    each crossing within K·ε of another's face, as at a cube's shared
    edge, a corner, or two coincident faces — so nothing says which is
    in front and nothing else is allowed to: neither where the model
    sits nor the order the targets were offered in. The door names
    them all, on `hits`, one `PickHit` per tied face; each is TRUE, and
    the list is complete. Several triangles of ONE face are not this —
    they are one answer, at the least `t` among them. A face is met at
    any slope; a ray lying exactly in a face's plane crosses nothing
    there, and the face's edges and neighbours answer.

    `across_spaces` is a pick whose targets live in different spaces:
    no ray in one space's coordinates meets both, so nothing orders
    their hits. The message names the two spaces; the fields below
    carry neither.

    `unnamed` is a KERNEL BUG report — the node evaluated and the
    entity has no name in its table — and it carries the entity's
    `kind` and `body`, never its arena key. It is also the one arm
    that appears as a VALUE rather than a raise:
    `NodePick.patch_names` puts it in the slot of the patch it
    concerns, because one naming-emission bug must not cost a consumer
    the names of every other patch it is drawing.

    Every field is present on every arm, `None` where that arm does not
    carry it — and the pairing arm and `across_spaces` carry none of
    them."""

    variant: str
    node: Optional[NodeId]
    through: Optional[NodeId]
    kind: Optional[EntityKind]
    body: Optional[int]
    hits: Optional[list[PickHit]]

class NodePickError(PncadError):
    """A pick index could not be built — `NodePick.build` and
    `NodePick.build_all`.

    `not_a_body` and `no_such_body` are different states and stay
    apart: a profile, declaration or mate NEVER draws, while a
    node that draws nothing today (an annihilated boolean, an empty
    split side) draws again after an edit. Only the second changes
    under an edit, which is why the two are not one arm.

    Two arms FORWARD rather than wrap. The standing ladder arrives
    under the tags `HitTestError` answers with, because it is the same
    standing; a tessellation refusal arrives under the tessellator's own tag and
    prose. A forwarded arm does not bring the inner refusal's extra
    ATTRIBUTES: a tessellation refusal's `value`, `bound`, `requested`
    and `note` stay on `TessellateError`, where `Body.tessellate`
    raises them.

    `mesh_index` neither forwards nor withholds. The word names the
    door whose invariant broke — the pick INDEX's, not the
    tessellator's and not the evaluation's — and `index_variant`
    carries the payload's own discriminant beside it,
    `position_out_of_range` today. Its three numbers come with it:
    `patch` and `triangle` are the offending triangle's position in
    the mesh value, and `index` the position it referenced outside the
    buffer. They describe a mesh that violates its own invariant — a
    bug report rather than something to branch on — and they are
    attributes rather than prose because that is what a bug report is
    assembled from. The payload's type is not raisable and so has no
    door of its own to carry them.

    Every field is present on every arm, `None` where that arm does not
    carry it."""

    variant: str
    node: Optional[NodeId]
    through: Optional[NodeId]
    kind: Optional[EntityKind]
    body: Optional[int]
    hits: Optional[list[PickHit]]
    index_variant: Optional[str]
    patch: Optional[int]
    triangle: Optional[int]
    index: Optional[int]

class ChecksError(PncadError):
    """The advisory-check registry could not RUN.

    `variant` is `placement_without_value` (a placement produced no value in
    this evaluation — checks are defined over copies that evaluated, and
    a report over a partial one would claim more than was checked),
    `evaluation_of_another_document` (the evaluation is not an evaluation
    of this document — DI3, refused before any check runs), `product_unavailable` (the
    document's product did not gather, so the registry has no subject
    for a check that reads one) or `canceled` (the coincidence door's
    replay was canceled by the token the evaluation ran under). `node`
    names the placement on the first arm and is `None` on the others. Its message names each
    node as the evaluation's own document holds it, the gather's included.

    NOT a finding. A check that ran and disagreed is a value in the
    report; this class means nothing was checked."""

    variant: str
    node: Optional[NodeId]

class CheckRefusal(PncadError):
    """`enforce_checks` refused: the report carries findings whose
    check the CALLER configured at `Severity.Error`.

    The registry's one refusing path, and it refuses on nothing the
    caller did not ask to be refused on — no resident defaults to
    `Error`, a finding an assertion quiets never refuses, and nor does
    one the at-rest check could not look at. `findings` is every
    refusing finding, in report order, and the message speaks each placement
    from the document the checks ran over."""

    findings: list[CheckFinding]

class FrameError(PncadError):
    """A frame constructor refused its inputs — a direction that was
    not DEFINITELY usable, a direction whose length is not a finite
    number, or a tolerance yielding no usable band.

    `variant` is `degenerate_aim`, `degenerate_roll_reference`,
    `non_finite_aim`, `non_finite_roll_reference`, `underflowed_aim`,
    `underflowed_roll_reference`, `band`, or `non_finite`, a number
    that states no motion. WHICH input was refused is
    that word and nothing else: the tag is minted per input, so there
    is no second attribute spelling the same fact.

    The `non_finite_*` words are a different situation from the
    `degenerate_*` ones and are kept apart for that reason: the
    direction is not zero and not in any band — its components
    overflow the norm (past ~1e154) or one of them is not a number —
    so lowering the tolerance cannot reach it and the recourse is to
    scale the geometry into the session's range. Like an exactly-zero
    degenerate refusal it carries no classifier payload: nothing was
    classified.

    A degenerate refusal carries the classifier's payload when the
    margin landed in the ambiguity band, and carries none of it when
    the margin was a definite zero: `margin` is the in-band value,
    `margin_low` / `margin_high` the enclosure's bounds where the
    classifier saw an enclosure rather than a value, `zero` and
    `escalate` the band it was classified against, and `predicate`
    the decision's name where the kernel attached one. A poisoned
    margin carries the band and no number. This is diagnostic data,
    for error text only and not a decision input: the escalation
    contract is that no sound branch exists here, so
    the recourse is the message's own levers — move the geometry,
    or lower the tolerance.

    `band` wraps a band-construction refusal, whose word rides on
    `inner_variant` (`invalid_value`, `invalid_lever_arm`, `empty`)
    with `field` (`zero` or `escalate`) and `value` beside it; a band
    that could not be formed reports its attempted thresholds on the
    same `zero` / `escalate` pair.

    Every field is present on every arm, `None` where that arm does
    not carry it."""

    variant: str
    inner_variant: Optional[str]
    margin: Optional[float]
    margin_low: Optional[float]
    margin_high: Optional[float]
    zero: Optional[float]
    escalate: Optional[float]
    predicate: Optional[str]
    field: Optional[str]
    value: Optional[float]

class IdentityError(PncadError):
    """A document identity could not be minted. Identity is never
    defaulted — two documents sharing an id are the same part, and a
    workspace refuses to hold both.

    `variant` is the workspace refusal's own tag:
    `randomness_unavailable`, `io`, `duplicate_id`, `header`,
    `unknown_id`, `load`, `pin`, `not_held`, `version_hash`,
    `store_format`, `head_moved`, `would_drop_head`, `save`,
    `save_would_duplicate_id`, `save_would_replace_document`,
    `save_target_not_in_store` or `update`.
    Only `randomness_unavailable` is reachable through this door today
    — minting an identity has one failure mode, the OS entropy source
    refusing — but the tag names the refusal that actually occurred, so
    a second one would arrive under its own name rather than this
    one."""

    variant: str

class WorkspaceError(PncadError):
    """The workspace store refused. Fail-loud throughout: no scan is
    best-effort and no reference is silently retargeted.

    `variant` is the refusing arm's stable tag. The arm's payload rides
    as attributes, every one present on every arm and `None` where
    that arm does not carry it — so error handling reads `err.wanted`
    without first branching on `variant`. What each attribute means
    is the arm's, so each arm is listed with the ones it sets:

    - `io`: `path`, the file or directory the door touched.
    - `duplicate_id`: `id`; `first` and `second`, the two files
      claiming it, the one scanned first first.
    - `save_would_duplicate_id`: `id`; `first`, the file that already
      claims it, and `second`, the file the refused save would have
      written — the same pair as `duplicate_id`'s.
    - `header`, `load`, `pin`: `path`, the refusing file.
    - `unknown_id`, `save`: `id`.
    - `not_held`: `id`; `wanted`, the version asked for; and where the
      document has a head, `path`, the head, and `found`, the version
      the head is.
    - `version_hash`: `path`, a version file, and `found`, the pin its
      bytes hash to.
    - `head_moved`: `id`; `path`, the head; `wanted`, the version the
      save named as the head it replaces; `found`, the version the
      head is now, or `None` where there is no head.
    - `store_format`: `path`, the store's format file; the message
      says what it holds.
    - `would_drop_head`: `path`, the head a save would replace and
      cannot keep; the message says why it does not read.
    - `save_would_replace_document`: `id`, the document the target
      file holds, and `path`, that file.
    - `save_target_not_in_store`: `path`, the refused target.
    - `randomness_unavailable`, `update`: none.

    `save_would_duplicate_id` is the SAVE door's refusal and
    `duplicate_id` the SCAN's, because the recourse differs: a scan's
    duplicate is two files that already exist and is fixed by deleting
    one, while a save's is a write that has not happened and is fixed
    by choosing an act — resave in place, or `save_as_new_document`.

    `not_held` is the arm the store exists to make loud: a `DocRef`
    names a VERSION, and a version the store never held refuses
    rather than resolving to other content. The message ends on
    `NOT_HELD_RECOURSE`. A save whose head another writer moved refuses
    `head_moved`, ending on `HEAD_MOVED_RECOURSE`."""

    variant: str
    path: Optional[str]
    id: Optional[str]
    first: Optional[str]
    second: Optional[str]
    wanted: Optional[ContentPin]
    found: Optional[ContentPin]

class DistributionFault(PncadError):
    """A `Distribution` constructor was handed offsets that break an
    ERROR-DESIGN E2 invariant.

    `variant` is `non_finite`, `sigma_not_positive` or
    `nominal_outside_support`; `field`, `sigma`, `lo`, `hi` are the
    arms' payloads, present on every arm and `None` where that arm
    does not carry one. `field` is `sigma`, `lo` or `hi`.

    The kernel's own `Distribution::check` decides this — the same
    function the edit door and the persistence validator run — so a
    distribution these constructors accept is one a document accepts,
    and a document that would refuse to load cannot be authored. What
    the constructor adds is TIMING: the sigma refuses where it is
    written, not at the `Doc.apply` three lines later. The same fault
    reaches `EditError` as `invalid_distribution` for a document
    edited or loaded some other way."""

    variant: str
    field: Optional[str]
    sigma: Optional[float]
    lo: Optional[float]
    hi: Optional[float]

class MeasureUnavailable(PncadError):
    """A mass could not be priced: the parameter carries a BAND, which
    states limits without a shape.

    `variant` is `band_has_no_measure` and `param` is the parameter
    that blocked the pricing.

    A REFUSAL, not an absence. A band is the author saying they know
    the extremes and not the distribution, and promoting one to a
    uniform would be a strictly stronger claim than they made. So the
    mass doors refuse anything whose answer would depend on the shape,
    and answer only the two cases every measure on the band agrees
    about: an interval covering the whole support holds mass 1, a
    disjoint one holds 0."""

    variant: str
    param: str

class McRefusal(PncadError):
    """A Monte-Carlo run produced nothing (ERROR-DESIGN E11.1).

    `variant` is the stable tag; `param`, `node` and `cause` are the
    arms' payloads, present on every arm and `None` where that arm
    does not carry one.

    Four ways a run has no estimate. A varying parameter carries a
    BAND, which states limits without a shape and cannot be drawn from
    (`band_has_no_measure`, with `param`) — the run refuses WHOLE
    rather than sampling the rest, because a mean over a subset of the
    parameters is an estimate of a different document. The request
    asked for zero samples, and an estimator over no draws has no
    estimate (`no_samples`). Or the document does not build at its
    nominal, so there is nothing to replay
    (`nominal_does_not_build`, with `node` and `cause`). Its message
    speaks that node as the document holds it, label and tag (kind and tag with no label);
    `node` keeps the full id. Or an evaluation the run made — its
    nominal build or a sample — stopped short (`stopped`): this door
    takes no `cancel=`, so it ran out of its member budget, the budget
    in the message, and the first such evaluation in sample order is the
    one reported.

    The band arm's `variant` is MeasureUnavailable's own word, because
    it carries that refusal: one fault, one word, whichever door
    said no."""

    variant: str
    param: Optional[str]
    node: Optional[NodeId]
    cause: Optional[str]

class RangeRefusal(PncadError):
    """A certified range could not be searched.

    `variant` is the stable tag; the rest are the arms' payloads,
    present on every arm and `None` where that arm does not carry one.

    Decided before any geometry runs: the seed does not bracket the
    field's current value (`seed_not_a_bracket`, the offsets asked for
    as `lo` and `hi`, in the kernel's units); the document declares no
    such continuous parameter (`not_a_continuous_param`, `param`), or
    defines it by a formula, so it has no interval of its own
    (`param_is_defined`, `param`); it
    has no such node (`unknown_node`, `node`), or the node carries no
    such slot (`unknown_slot`, `node` and `slot`); the slot holds a
    count, which has no interval (`count_slot`); or the slot reads a
    variable defined by a formula, which has no interval of its own (`slot_is_defined`). A
    `built` evaluation of another document is
    `evaluation_of_another_document` at the kernel's door; this door
    raises ValueError for it first.

    From the nominal build: a node does not build, or builds past a
    question that no reading answers, so there is no build to prove an
    interval the same as (`witness_does_not_build`, `node` and
    `cause`), or the build was stopped (`stopped`).

    `derivation` (`cause`), `seed_is_not_the_analyzed_axis` (`lo`,
    `hi` and `analyzed`), `more_than_one_axis_varies` (`varying`) and
    `nothing_varies` are the kernel's guards on a document it derives
    itself; reading one is a kernel defect."""

    variant: str
    lo: Optional[float]
    hi: Optional[float]
    analyzed: Optional[tuple[float, float]]
    param: Optional[str]
    node: Optional[NodeId]
    slot: Optional[str]
    cause: Optional[str]
    varying: Optional[int]

class AnalysisPolicyError(PncadError):
    """An `AnalysisPolicy` that cannot be honoured: `quantile_mass` is
    not a finite number strictly inside `(0, 1)`.

    `variant` is `quantile_mass_out_of_range` and `mass` the requested
    share. Mass 1 asks for an infinite box and mass 0 for an empty
    one, and neither is a box."""

    variant: str
    mass: float

class StepHandleError(PncadError):
    """An authored step handle that does not bind in the profile it was
    read against.

    `variant` is the stable tag; `loop_` and `index` are the address
    and `role` the role asked for, each `None` where the arm has none.

    `handle_off_program`: the stated loop has no step with the
    handle's index and shape — a handle is valid for the program it
    was authored for, a value edit keeps it valid, and across
    `set_program` a step is held by its `StepId`. `role_not_drawn`:
    the step's verb never draws that role. `repeated_loop`: the stated
    loop is a block (`each k { loop }`), drawn once per value of its
    index, so the handle names no one piece of it.

    `unminted` and `step_ids` are the Rust door's refusals for a
    program outside a document, or one whose ids are malformed; `Doc`
    never raises them, because a profile it holds carries one minted id
    per step."""

    variant: str
    loop_: Optional[int]
    index: Optional[int]
    role: Optional[Role]

class ToleranceError(PncadError):
    """The environment sets a tolerance the kernel refuses, so this
    process has none to decide at. Every door that decides geometry
    raises it.

    `variant` is `unparsable`, `invalid` or `below_floor`;
    `variable` is the environment variable (`CAD_TOLERANCE_EPS` or
    `CAD_AMBIGUITY_K`) and `raw` the text it holds. Unset the variable to
    run at the default."""

    variant: str
    variable: str
    raw: str

# --- quantities -------------------------------------------------------
# Canonical metres and radians underneath. The arithmetic is
# exactly `crates/quantity`'s infallible subset; anything else raises
# QuantityOpMismatch.

class Length:
    """A length. Construct as `25 * mm`.

    Compares as IEEE on the canonical metres, mirroring the Rust
    newtype's derived `PartialEq`/`PartialOrd`: a NaN length equals
    nothing, not even itself, and orders against nothing; `-0.0 * m`
    equals `0.0 * m`. UNHASHABLE, mirroring the newtype's absent
    `Hash` — a magnitude is not a key, and `set`/`dict` say so with
    `TypeError`. `WrittenLength` is the authored record that keys.
    """

    @property
    def meters(self) -> float: ...
    def in_unit(self, unit: LengthUnit) -> float: ...
    def format(self, unit: LengthUnit) -> str: ...
    def __add__(self, other: Length) -> Length: ...
    def __sub__(self, other: Length) -> Length: ...
    def __neg__(self) -> Length: ...
    def __mul__(self, other: float) -> Length: ...
    def __rmul__(self, other: float) -> Length: ...
    def __truediv__(self, other: float) -> Length: ...
    def __lt__(self, other: Length) -> bool: ...
    def __le__(self, other: Length) -> bool: ...
    def __gt__(self, other: Length) -> bool: ...
    def __ge__(self, other: Length) -> bool: ...
    def __eq__(self, other: object) -> bool: ...

class Angle:
    """An angle. Construct as `90 * deg`.

    `Length`'s mirror: IEEE comparisons on the canonical radians, and
    unhashable. `WrittenAngle` is the authored record that keys.
    """

    @property
    def radians(self) -> float: ...
    def in_unit(self, unit: AngleUnit) -> float: ...
    def format(self, unit: AngleUnit) -> str: ...
    def __add__(self, other: Angle) -> Angle: ...
    def __sub__(self, other: Angle) -> Angle: ...
    def __neg__(self) -> Angle: ...
    def __mul__(self, other: float) -> Angle: ...
    def __rmul__(self, other: float) -> Angle: ...
    def __truediv__(self, other: float) -> Angle: ...
    def __lt__(self, other: Angle) -> bool: ...
    def __le__(self, other: Angle) -> bool: ...
    def __gt__(self, other: Angle) -> bool: ...
    def __ge__(self, other: Angle) -> bool: ...
    def __eq__(self, other: object) -> bool: ...

class Count:
    """A dimensionless integer count.

    Has no arithmetic, mirroring `quantity::Count`: D4's checked count
    algebra lives in the expression layer, not in this newtype.
    """

    def __init__(self, value: int) -> None: ...
    @property
    def value(self) -> int: ...
    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class LengthUnit:
    @property
    def symbol(self) -> str: ...
    @property
    def factor(self) -> float: ...
    def __mul__(self, value: float) -> Length: ...
    def __rmul__(self, value: float) -> Length: ...
    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class AngleUnit:
    @property
    def symbol(self) -> str: ...
    @property
    def factor(self) -> float: ...
    def __mul__(self, value: float) -> Angle: ...
    def __rmul__(self, value: float) -> Angle: ...
    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class WrittenLength:
    """A length as it was AUTHORED: canonical metres plus the notation
    it was written in.

    `Length` erases — `25 * mm` is metres and the `mm` is gone at the
    multiply — which is what the kernel below wants and what makes its
    arithmetic closed. This is the record of what was TYPED, so a
    document reads back the way it was written; `FreeVar.written_length`
    is the door it opens.

    No arithmetic, deliberately: there is no answer to what notation
    the sum of a millimetre and an inch is written in. Compute on the
    `Length` inside and author the result with `canonical_in`.

    Equality compares BOTH halves, so the same magnitude authored in
    two units is two authorings."""

    @staticmethod
    def in_unit(value: float, unit: LengthUnit) -> WrittenLength:
        """`value` written in `unit` — `25 * mm` that remembers the
        `mm`. The multiply happens here."""

    @staticmethod
    def canonical_in(value: Length, unit: LengthUnit) -> WrittenLength:
        """An ALREADY-canonical length that records `unit` as its
        notation — the door for a value arrived at by computing."""
    @property
    def length(self) -> Length:
        """The canonical value: the erasure door."""
    @property
    def meters(self) -> float: ...
    @property
    def unit(self) -> LengthUnit:
        """The notation this was authored in."""
    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class WrittenAngle:
    """An angle as it was AUTHORED — `WrittenLength`'s mirror,
    canonical radians plus its notation. Everything that class says
    holds here."""

    @staticmethod
    def in_unit(value: float, unit: AngleUnit) -> WrittenAngle:
        """`value` written in `unit` — `90 * deg` that remembers the
        `deg`."""

    @staticmethod
    def canonical_in(value: Angle, unit: AngleUnit) -> WrittenAngle:
        """An already-canonical angle that records `unit`."""
    @property
    def angle(self) -> Angle:
        """The canonical value: the erasure door."""
    @property
    def radians(self) -> float: ...
    @property
    def unit(self) -> AngleUnit:
        """The notation this was authored in."""
    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

mm: Final[LengthUnit]
cm: Final[LengthUnit]
m: Final[LengthUnit]
inch: Final[LengthUnit]  # `in` is a Python keyword; `quantity` spells it IN
deg: Final[AngleUnit]
rad: Final[AngleUnit]
pi_rad: Final[AngleUnit]  # the half-turn, symbol `pi rad`: a NOTATION carried as a unit row

# --- profile authoring: the PATHS lattice ------------------------------
# PATHS-DESIGN §2. The tip's state is exactly which of {position,
# angle} it has bound, and each state is its OWN class exposing only
# its legal continuations — so a double director, `.tangent()` on a
# plain point, or a leading `.fillet` is a static error here and an
# AttributeError at runtime, exactly as it is an E0599 in Rust.
#
# Two spellings of one verb (an authored point, or `Start`) are
# @overload pairs, because the RETURN follows the target: targeting
# `Start` — bare or `Start.arrives_tangent()` — closes the loop.

class StartToken:
    """The type of `Start`, the bound entry as a value."""

    def __call__(self, direction: Direction) -> StartArrives:
        """`Start` with the direction `arc_onto` arrives along; the seam
        is classified as every seam is."""
    def arrives_tangent(self) -> ArrivesTangentToken:
        """`Start` with the seam's tangent joint DECLARED: the kernel
        checks the arriving direction against `Start`'s own."""

class ArrivesTangentToken:
    """The type of `Start.arrives_tangent()`, the seam's declared
    tangent arrival. Every closer takes it: where the leg's data fix its
    end direction it is checked; `arc_onto` and the `Via` arrival take
    `Start`'s direction from it and close at the verb."""

class Direction:
    """A written direction: `toward(dx, dy)` or `angle(theta)`."""

def angle(theta: Angle) -> Direction:
    """The direction at `theta` from the profile's +x."""

def toward(dx: float, dy: float) -> Direction:
    """The direction of the ray `(dx, dy)`, kept exactly; only its ratio
    is read."""

class StartArrives:
    """The type of `Start(direction)`, a closing target of `arc_onto`."""

# A target of `arc_onto` that closes the loop.
_OntoClose: TypeAlias = StartArrives | ArrivesTangentToken

# A closing target: `Start`, with or without the seam's declaration.
_Close: TypeAlias = StartToken | ArrivesTangentToken

class ArcSweep:
    """Travel sense about a centre — structural, never a value."""

    Ccw: Final[ArcSweep]
    Cw: Final[ArcSweep]

class ClosedLoop:
    """A closed loop and the program that produced it."""

    @property
    def vertex_count(self) -> int:
        """How many vertices the drawn loop has. A loop written with a
        formula is drawn only when the document evaluates it, and
        raises ValueError."""
    @property
    def step_count(self) -> int: ...
    @property
    def step(self) -> AuthoredStep:
        """The handle of the loop's last step — the closing verb's, or
        the one step of a `circle`, `circle_split`, `ellipse` or
        `rectangle`."""

class OpenPath:
    """An ended path: the open chain and the program that produced it."""

    @property
    def leg_count(self) -> int: ...
    @property
    def step_count(self) -> int: ...
    @property
    def step(self) -> AuthoredStep:
        """The handle of the path's last step."""

class PathPlace:
    """Where along its path a path sweep refused: a drawn leg, or the
    corner after one (`EvaluationError.place`).

    `variant` is which (`"leg"` or `"corner_after"`), and `index` the
    drawn leg, or the drawn leg before the corner. Legs count from zero
    in the order the path draws them, corners not counted; the refusal's
    message spells the same place from one. A frozen value with no
    constructor."""

    @property
    def variant(self) -> Literal["leg", "corner_after"]: ...
    @property
    def index(self) -> int: ...
    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

_T = TypeVar("_T")

class ArcSide:
    """Which half-plane of the departure tangent a DERIVED centre sits
    on — structural, the one discrete bit the derived modes carry."""

    Left: Final[ArcSide]
    Right: Final[ArcSide]

# The `ArcData` spec modes (PATHS-DESIGN §2c). Each is a standalone
# value; which ones a verb accepts IS the admissibility matrix, and the
# target parameter carries whether the mode ENDS the chain: `p=Start`
# closes, so the mode's own type says what the verb returns.

class Bulge(Generic[_T]):
    """`Bulge(p, b)` — chord-relative: legs and fused incomings only."""

    def __init__(self, p: _T, b: float) -> None: ...

class Via(Generic[_T]):
    """`Via(q, p)` — the arc through an authored point."""

    def __init__(self, q: tuple[Length, Length], p: _T) -> None: ...

class Center(Generic[_T]):
    """`Center(c, winding, p)` — the arc about an authored centre."""

    def __init__(
        self, c: tuple[Length, Length], winding: ArcSweep, p: _T
    ) -> None: ...

class Stretched(Generic[_T]):
    """`Stretched(c, along, factor, winding, p)` — `ellipse_to`'s spec:
    the circle about `c` through the tip, stretched by `factor` along
    `along`, a direction of any length, ending at `p`. `p` must lie on that ellipse, and
    is checked, never moved. One that passes slightly off it can still
    refuse at validation, where the next leg leaves at a shallow angle. A
    factor may be as near 1 as you like, and 1 draws a circle's arc."""

    def __init__(
        self,
        c: tuple[Length, Length],
        along: tuple[float, float],
        factor: float,
        winding: ArcSweep,
        p: _T,
    ) -> None: ...

class Radius:
    """`Radius(r, side)` — centre DERIVED from the directed anchor."""

    def __init__(self, r: Length, side: ArcSide) -> None: ...

class Sweep:
    """`Sweep(r, side, angle)` — endpoint-free, extent as an angle."""

    def __init__(self, r: Length, side: ArcSide, angle: Angle) -> None: ...

class ArcLen:
    """`ArcLen(r, side, len)` — endpoint-free, extent as arc length."""

    def __init__(self, r: Length, side: ArcSide, len: Length) -> None: ...

class End(Generic[_T]):
    """`End(p)` — the arc leaving along the bound direction and ending
    at `p`: radius, side and extent are DERIVED."""

    def __init__(self, p: _T) -> None: ...

_Pt: TypeAlias = tuple[Length, Length]
# The self-aiming modes at an interior target, at `Start`, and the
# incoming-side set (a fused verb's incoming ends at its own anchor, so
# `Start` is not one of them).
_PointLeg: TypeAlias = Bulge[_Pt] | Via[_Pt] | Center[_Pt]
_BulgeClose: TypeAlias = Bulge[StartToken] | Bulge[ArrivesTangentToken]
_PointClose: TypeAlias = (
    _BulgeClose
    | Via[StartToken]
    | Via[ArrivesTangentToken]
    | Center[StartToken]
    | Center[ArrivesTangentToken]
)
# The arrivals that close at the verb: `Center` at `Start` (checked
# when declared), and `Via` with the declaration supplying its director.
_ArrivalClose: TypeAlias = (
    Center[StartToken] | Center[ArrivesTangentToken] | Via[ArrivesTangentToken]
)
_Tangent: TypeAlias = Sweep | ArcLen
# A DIRECTED tip's fused-incoming set: `End` runs on past its point, and
# `Radius` is the circle tangent to the bound direction at the tip.
_DirectedIncoming: TypeAlias = _Tangent | End[_Pt] | Radius

class AheadToken:
    """The type of `Ahead`, the side of a fillet that is the ray along the
    bound direction."""

Ahead: Final[AheadToken]

class Along:
    """The type of `Line.along((p, direction))`."""

class EndsAt(Generic[_T]):
    """The type of `Line.ends_at(end)`."""

class ArrivingRadius:
    """The type of `Arc.radius(r, side, at, direction)`."""

class ArrivingVia(Generic[_T]):
    """The type of `Arc.via(q, end)`."""

class Line:
    """The lines a fillet arrives on."""

    @staticmethod
    def along(line: tuple[_Pt, Direction], /) -> Along:
        """The line through a point along a direction. The fillet ends at
        its tangent point on it. The point only fixes the line: it need not
        be on the path."""
    @overload
    @staticmethod
    def ends_at(end: tuple[_Pt, Direction], /) -> EndsAt[_Pt]:
        """The line that ends at a point along a direction. At
        `Start(direction)` it closes the loop at a corner, and at
        `Start.arrives_tangent()` smoothly, along the entry's own line."""
    @overload
    @staticmethod
    def ends_at(end: _OntoClose, /) -> EndsAt[StartToken]: ...

class Arc:
    """The arcs a fillet arrives on."""

    @staticmethod
    def center(c: _Pt, winding: ArcSweep, p: _T) -> Center[_T]:
        """The arc about `c` that ends at `p`, the same value as
        `Center(c, winding, p)`."""
    @staticmethod
    def radius(
        r: Length, side: ArcSide, at: _Pt, direction: Direction
    ) -> ArrivingRadius:
        """The arc of radius `r` that arrives at `at` along `direction`, its
        centre on `side` of it."""
    @overload
    @staticmethod
    def via(q: _Pt, end: tuple[_Pt, Direction]) -> ArrivingVia[_Pt]:
        """The arc through `q` that ends at `end`, as `Line.ends_at` writes
        it. A fillet that would trim past `q` refuses."""
    @overload
    @staticmethod
    def via(q: _Pt, end: _OntoClose) -> ArrivingVia[StartToken]: ...

# The sides of a fillet: the arcs it arrives on, and each kind of side as it
# ends at a point of the path or closes the loop.
_ArcTo: TypeAlias = Center[_Pt] | ArrivingRadius | ArrivingVia[_Pt]
_ArcClose: TypeAlias = (
    Center[StartToken] | Center[ArrivesTangentToken] | ArrivingVia[StartToken]
)
_LineTo: TypeAlias = Along | EndsAt[_Pt]
_LineClose: TypeAlias = EndsAt[StartToken]

class Open:
    """The entry of a chain whose first side is an arc that a fillet
    trims, which names the chain's first point itself. Every other
    chain begins with `start(p)`. A token, not a value you construct."""

    @staticmethod
    def arc_fillet(spec: Center[_Pt], radius: Length) -> PathOpen: ...
    @overload
    @staticmethod
    def arc_fillet_arc(
        spec: Center[_Pt], radius: Length, spec2: Center[_Pt]
    ) -> PathDirectedPoint: ...
    @overload
    @staticmethod
    def arc_fillet_arc(
        spec: Center[_Pt], radius: Length, spec2: _ArrivalClose
    ) -> ClosedLoop: ...
    @overload
    @staticmethod
    def arc_fillet_arc(
        spec: Center[_Pt], radius: Length, spec2: Radius
    ) -> PathRadiusArrival: ...
    @overload
    @staticmethod
    def arc_fillet_arc(
        spec: Center[_Pt], radius: Length, spec2: Via[_Pt]
    ) -> PathViaArrival: ...
    @overload
    @staticmethod
    def arc_fillet_arc(
        spec: Center[_Pt], radius: Length, spec2: Via[StartToken]
    ) -> PathViaArrivalStart: ...

class PathOpen:
    """A fillet's freshly opened LINE arrival side: nothing bound, and
    `Start` reachable because the entry is behind us. An ARC arrival is
    authored in the fillet verb itself, never here."""

    @property
    def step(self) -> AuthoredStep:
        """The handle of the step the verb that produced this state
        recorded: what `Doc.step` and `Doc.piece` bind."""
    def at(self, p: tuple[Length, Length]) -> PathPoint: ...
    def angle(self, theta: Angle) -> PathAngle: ...
    def toward(self, dx: float, dy: float) -> PathAngle: ...
    def to(self, target: StartToken) -> ClosedLoop: ...

class PathAngle:
    """Direction bound, position pending."""

    @property
    def step(self) -> AuthoredStep:
        """The handle of the step the verb that produced this state
        recorded: what `Doc.step` and `Doc.piece` bind."""
    def at(self, p: tuple[Length, Length]) -> PathDirected: ...
    def to(self, anchor: tuple[Length, Length]) -> PathDirectedPoint: ...

class PathRadiusArrival:
    """A `Radius` arrival awaiting both binders, in either order."""

    @property
    def step(self) -> AuthoredStep:
        """The handle of the step the verb that produced this state
        recorded: what `Doc.step` and `Doc.piece` bind."""
    def at(self, p: tuple[Length, Length]) -> PathRadiusArrivalAt: ...
    def angle(self, theta: Angle) -> PathRadiusArrivalDir: ...
    def toward(self, dx: float, dy: float) -> PathRadiusArrivalDir: ...

class PathRadiusArrivalAt:
    """A `Radius` arrival with its anchor bound, director pending."""

    @property
    def step(self) -> AuthoredStep:
        """The handle of the step the verb that produced this state
        recorded: what `Doc.step` and `Doc.piece` bind."""
    def angle(self, theta: Angle) -> PathDirectedPoint: ...
    def toward(self, dx: float, dy: float) -> PathDirectedPoint: ...

class PathRadiusArrivalDir:
    """A `Radius` arrival with its director bound, anchor pending."""

    @property
    def step(self) -> AuthoredStep:
        """The handle of the step the verb that produced this state
        recorded: what `Doc.step` and `Doc.piece` bind."""
    def at(self, p: tuple[Length, Length]) -> PathDirectedPoint: ...

class PathViaArrival:
    """A `Via` arrival: the anchor rides the spec, one director left."""

    @property
    def step(self) -> AuthoredStep:
        """The handle of the step the verb that produced this state
        recorded: what `Doc.step` and `Doc.piece` bind."""
    def angle(self, theta: Angle) -> PathDirectedPoint: ...
    def toward(self, dx: float, dy: float) -> PathDirectedPoint: ...

class PathViaArrivalStart:
    """A `Via` arrival that CLOSES: one director left, at the entry."""

    @property
    def step(self) -> AuthoredStep:
        """The handle of the step the verb that produced this state
        recorded: what `Doc.step` and `Doc.piece` bind."""
    def angle(self, theta: Angle) -> ClosedLoop: ...
    def toward(self, dx: float, dy: float) -> ClosedLoop: ...

class PathPoint:
    """A plain point: position bound, no incoming carrier. There is
    nothing to inherit here, so `tangent` and `turn` are absent."""

    @property
    def step(self) -> AuthoredStep:
        """The handle of the step the verb that produced this state
        recorded: what `Doc.step` and `Doc.piece` bind."""
    def angle(self, theta: Angle) -> PathDirected: ...
    def toward(self, dx: float, dy: float) -> PathDirected: ...
    @overload
    def line_to(self, target: tuple[Length, Length]) -> PathDirectedPoint: ...
    @overload
    def line_to(self, target: _Close) -> ClosedLoop: ...
    @overload
    def arc_to(self, spec: _PointLeg) -> PathDirectedPoint: ...
    @overload
    def arc_to(self, spec: _PointClose) -> ClosedLoop: ...
    @overload
    def ellipse_to(self, spec: Stretched[_Pt]) -> PathDirectedPoint: ...
    @overload
    def ellipse_to(
        self, spec: Stretched[StartToken] | Stretched[ArrivesTangentToken]
    ) -> ClosedLoop: ...
    @overload
    def arc_onto(self, target: tuple[_Pt, Direction]) -> PathDirectedPoint: ...
    @overload
    def arc_onto(self, target: _OntoClose) -> ClosedLoop: ...
    @overload
    def fillet_one(
        self, from_: _PointLeg, round: Radius, to: _LineTo | _ArcTo, /
    ) -> PathDirectedPoint:
        """The fillet off the arc `from_` onto `to`, both sides written
        here. `round`'s side is the way the path turns at the corner."""
    @overload
    def fillet_one(
        self, from_: _PointLeg, round: Radius, to: _LineClose | _ArcClose, /
    ) -> ClosedLoop: ...
    def arc_fillet(self, spec: _PointLeg, radius: Length) -> PathOpen: ...
    @overload
    def arc_fillet_arc(
        self, spec: _PointLeg, radius: Length, spec2: Center[_Pt]
    ) -> PathDirectedPoint: ...
    @overload
    def arc_fillet_arc(
        self, spec: _PointLeg, radius: Length, spec2: _ArrivalClose
    ) -> ClosedLoop: ...
    @overload
    def arc_fillet_arc(
        self, spec: _PointLeg, radius: Length, spec2: Radius
    ) -> PathRadiusArrival: ...
    @overload
    def arc_fillet_arc(
        self, spec: _PointLeg, radius: Length, spec2: Via[_Pt]
    ) -> PathViaArrival: ...
    @overload
    def arc_fillet_arc(
        self, spec: _PointLeg, radius: Length, spec2: Via[StartToken]
    ) -> PathViaArrivalStart: ...

class PathDirectedPoint:
    """A leg end: position bound, and the leg's incoming end tangent
    available as read-only intrinsic data."""

    @property
    def step(self) -> AuthoredStep:
        """The handle of the step the verb that produced this state
        recorded: what `Doc.step` and `Doc.piece` bind."""
    def angle(self, theta: Angle) -> PathDirected: ...
    def toward(self, dx: float, dy: float) -> PathDirected: ...
    def tangent(self) -> PathDirected: ...
    def cusp(self) -> PathDirected: ...
    def turn(self, delta: Angle) -> PathDirected: ...
    @overload
    def line_to(self, target: tuple[Length, Length]) -> PathDirectedPoint: ...
    @overload
    def line_to(self, target: _Close) -> ClosedLoop: ...
    @overload
    def arc_to(self, spec: _PointLeg) -> PathDirectedPoint: ...
    @overload
    def arc_to(self, spec: _PointClose) -> ClosedLoop: ...
    @overload
    def ellipse_to(self, spec: Stretched[_Pt]) -> PathDirectedPoint: ...
    @overload
    def ellipse_to(
        self, spec: Stretched[StartToken] | Stretched[ArrivesTangentToken]
    ) -> ClosedLoop: ...
    @overload
    def arc_onto(self, target: tuple[_Pt, Direction]) -> PathDirectedPoint: ...
    @overload
    def arc_onto(self, target: _OntoClose) -> ClosedLoop: ...
    @overload
    def fillet_one(
        self, from_: _PointLeg, round: Radius, to: _LineTo | _ArcTo, /
    ) -> PathDirectedPoint:
        """The fillet off the arc `from_` onto `to`, both sides written
        here. `round`'s side is the way the path turns at the corner."""
    @overload
    def fillet_one(
        self, from_: _PointLeg, round: Radius, to: _LineClose | _ArcClose, /
    ) -> ClosedLoop: ...
    def arc_fillet(self, spec: _PointLeg, radius: Length) -> PathOpen: ...
    @overload
    def arc_fillet_arc(
        self, spec: _PointLeg, radius: Length, spec2: Center[_Pt]
    ) -> PathDirectedPoint: ...
    @overload
    def arc_fillet_arc(
        self, spec: _PointLeg, radius: Length, spec2: _ArrivalClose
    ) -> ClosedLoop: ...
    @overload
    def arc_fillet_arc(
        self, spec: _PointLeg, radius: Length, spec2: Radius
    ) -> PathRadiusArrival: ...
    @overload
    def arc_fillet_arc(
        self, spec: _PointLeg, radius: Length, spec2: Via[_Pt]
    ) -> PathViaArrival: ...
    @overload
    def arc_fillet_arc(
        self, spec: _PointLeg, radius: Length, spec2: Via[StartToken]
    ) -> PathViaArrivalStart: ...
    def end(self) -> OpenPath:
        """End the path here, OPEN: the chain as it stands, its last leg
        ending at this tip. A leg end is the one state that ends a path;
        `Node.path` makes the result a document node."""


class PathDirected:
    """Both bits bound — the only state legs and `fillet` consume.
    The outgoing angle slot is full, so no second director exists."""

    @property
    def step(self) -> AuthoredStep:
        """The handle of the step the verb that produced this state
        recorded: what `Doc.step` and `Doc.piece` bind."""
    def line(self, len: Length) -> PathDirectedPoint: ...
    @overload
    def line_to(self, target: tuple[Length, Length]) -> PathDirectedPoint:
        """A straight leg along the bound direction to `target`, which
        must lie on it."""
    @overload
    def line_to(self, target: _Close) -> ClosedLoop: ...
    def fillet(self, radius: Length) -> PathOpen: ...
    @overload
    def fillet_arc(self, radius: Length, spec: Center[_Pt]) -> PathDirectedPoint: ...
    @overload
    def fillet_arc(self, radius: Length, spec: _ArrivalClose) -> ClosedLoop: ...
    @overload
    def fillet_arc(self, radius: Length, spec: Radius) -> PathRadiusArrival: ...
    @overload
    def fillet_arc(self, radius: Length, spec: Via[_Pt]) -> PathViaArrival: ...
    @overload
    def fillet_arc(
        self, radius: Length, spec: Via[StartToken]
    ) -> PathViaArrivalStart: ...
    @overload
    def arc_to(self, spec: _Tangent | End[_Pt] | _PointLeg) -> PathDirectedPoint: ...
    @overload
    def arc_to(
        self, spec: End[StartToken] | End[ArrivesTangentToken] | _PointClose
    ) -> ClosedLoop: ...
    @overload
    def arc_onto(self, target: tuple[_Pt, Direction]) -> PathDirectedPoint:
        """The arc to a point and the direction it arrives along, its
        derived departure CHECKED against the bound direction."""
    @overload
    def arc_onto(self, target: _OntoClose) -> ClosedLoop: ...
    @overload
    def fillet_one(
        self, from_: AheadToken, round: Length, to: _LineTo, /
    ) -> PathDirectedPoint:
        """The fillet between two sides, both written here: from `Ahead`,
        the ray along the bound direction, or off an arc, onto a `Line` or
        an `Arc`. `round` is a length between two straight sides, and where
        a side is an arc `Radius(r, side)`, `side` being the way the path
        turns at the corner."""
    @overload
    def fillet_one(
        self, from_: AheadToken, round: Length, to: _LineClose, /
    ) -> ClosedLoop: ...
    @overload
    def fillet_one(
        self, from_: AheadToken, round: Radius, to: _ArcTo, /
    ) -> PathDirectedPoint: ...
    @overload
    def fillet_one(
        self, from_: AheadToken, round: Radius, to: _ArcClose, /
    ) -> ClosedLoop: ...
    @overload
    def fillet_one(
        self, from_: _PointLeg | _DirectedIncoming, round: Radius, to: _LineTo | _ArcTo, /
    ) -> PathDirectedPoint: ...
    @overload
    def fillet_one(
        self,
        from_: _PointLeg | _DirectedIncoming,
        round: Radius,
        to: _LineClose | _ArcClose,
        /,
    ) -> ClosedLoop: ...
    def arc_fillet(self, spec: _DirectedIncoming, radius: Length) -> PathOpen: ...
    @overload
    def arc_fillet_arc(
        self, spec: _DirectedIncoming, radius: Length, spec2: Center[_Pt]
    ) -> PathDirectedPoint: ...
    @overload
    def arc_fillet_arc(
        self, spec: _DirectedIncoming, radius: Length, spec2: _ArrivalClose
    ) -> ClosedLoop: ...
    @overload
    def arc_fillet_arc(
        self, spec: _DirectedIncoming, radius: Length, spec2: Radius
    ) -> PathRadiusArrival: ...
    @overload
    def arc_fillet_arc(
        self, spec: _DirectedIncoming, radius: Length, spec2: Via[_Pt]
    ) -> PathViaArrival: ...
    @overload
    def arc_fillet_arc(
        self, spec: _DirectedIncoming, radius: Length, spec2: Via[StartToken]
    ) -> PathViaArrivalStart: ...
    @overload
    def ellipse_to(self, spec: Stretched[_Pt]) -> PathDirectedPoint: ...
    @overload
    def ellipse_to(
        self, spec: Stretched[StartToken] | Stretched[ArrivesTangentToken]
    ) -> ClosedLoop: ...

Start: Final[StartToken]

def start(p: tuple[Length, Length]) -> PathPoint:
    """Starts a chain at `p`, its first vertex. Its first direction
    follows it (`.angle`, `.toward`), or is the one a self-aiming leg
    leaves along."""

def circle(centre: tuple[_LengthArg, _LengthArg], radius: _LengthArg) -> ClosedLoop:
    """The whole circle as one step. Written in `Length`s it is drawn
    here, and a refusal is raised here. With a `Var` or a `Formula`
    among its arguments it is drawn when the document evaluates it, at
    the values its variables hold then, so a radius that reads a
    parameter follows every edit of it; `Node.profile` checks each
    argument against its slot. It is drawn as two half turns
    counterclockwise: `Role.piece(0)` from `(r, 0)` off the centre over
    the top to `(-r, 0)`, and `Role.piece(1)` back under it."""
def circle_split(
    centre: tuple[_LengthArg, _LengthArg],
    radius: _LengthArg,
    n: int,
    phase: _AngleArg,
) -> ClosedLoop:
    """The circle as `n` arcs of equal sweep, the first vertex at
    `phase` from x: `Role.piece(0)` starts there and runs
    counterclockwise, and each piece after it starts where the last
    ended. Its arguments are read as `circle`'s are; `n` is structural, a
    plain integer."""
def ellipse(
    centre: tuple[_LengthArg, _LengthArg],
    along: tuple[_ScalarArg, _ScalarArg],
    a: _LengthArg,
    b: _LengthArg,
) -> ClosedLoop:
    """The whole ellipse as one step: its semi-axis `a` lies along
    `along`, and `b` across it, either the longer. Only the ratio of
    `along` is read, but its length is checked as a length in metres is:
    one within the tolerance of zero refuses, so write it near 1. It is one turn counterclockwise from the end of `a`, its
    `Role.piece(0)`. The two may be equal, and then it is a circle. Its arguments are read as `circle`'s are.
    Not yet, unless the tolerance reads it as a circle: a profile of an
    ellipse and another loop refuses, and so does an `extrude`, a
    `revolve`, a `loft` or a `sweep` of one."""
def rectangle(
    centre: tuple[_LengthArg, _LengthArg],
    width: _LengthArg,
    height: _LengthArg,
) -> ClosedLoop:
    """The axis-aligned rectangle as written: one step keeping its
    centre, width and height, lowered to four legs counterclockwise
    from the lower-left corner. Its sides are `Role.piece(0)` to
    `Role.piece(3)`: bottom, right, top, left. Its arguments are read
    as `circle`'s are."""

# --- a profile drawn on a frame, tracing faces --------------------------
# A chain written in the document's own vocabulary: the document replays
# it at every evaluation, against the traces of the faces it reads then.

class TraceTarget:
    """Where a traced chain's piece runs to, beyond a point and `Start`:
    a crossing of a face's trace, or the point along the heading at a
    written sketch coordinate."""

    @staticmethod
    def on_trace(face: int, passage: str, nth: Optional[int] = None) -> TraceTarget:
        """The `nth` (from 1) crossing where the piece enters
        (`"enter"`), or leaves (`"leave"`), the material of traced face
        `face` (its place in the profile's `faces`); with no `nth`, the kernel's
        `TraceCrossing::first`. A straight piece runs along its heading
        to it, an arc about its centre."""

    @staticmethod
    def at_x(x: _LengthArg) -> TraceTarget:
        """The point along the heading whose sketch `x` is `x`, for a
        `line_to` alone. The piece's end has that `x`, to the bit. A
        heading that meets it behind the pen, or outside the session box,
        or never, refuses at `evaluate`, as does a pen standing on it."""

    @staticmethod
    def at_y(y: _LengthArg) -> TraceTarget:
        """The same for the sketch's `y`."""

_ChainTarget: TypeAlias = TraceTarget | StartToken | tuple[_LengthArg, _LengthArg]

class Chain:
    """A chain written step by step: start it with `Chain.start`; each
    method answers the chain with one more step. The document holds the
    steps as they are written, and checks them at `evaluate`: a step
    that cannot follow the one before it refuses there, and a chain
    that has not closed yet is unfinished (`Evaluation.unfinished`)."""

    @staticmethod
    def start(x: _LengthArg, y: _LengthArg) -> Chain:
        """A chain starting at `(x, y)`."""

    def angle(self, theta: _AngleArg) -> Chain:
        """The departure as an angle from the sketch's `x`."""

    def toward(self, dx: _ScalarArg, dy: _ScalarArg) -> Chain:
        """The departure as components, their ratio read."""

    def tangent(self) -> Chain:
        """The departure along the previous piece's end tangent."""

    def line(self, length: _LengthArg) -> Chain:
        """A straight leg of `length` along the heading."""

    def line_to(self, target: _ChainTarget) -> Chain:
        """A straight leg to a point `(x, y)` or to `Start`, either of
        which must lie along a director written before it; or, along a
        director, to a `TraceTarget`. `tangent().line_to(target)` runs
        straight on from the previous piece."""

    def arc_about(
        self, centre: tuple[_LengthArg, _LengthArg], winding: ArcSweep, target: _ChainTarget
    ) -> Chain:
        """An arc about `centre`, turning `winding`, to a point, `Start`
        or a crossing."""

    def along_trace(self, sense: str) -> Chain:
        """The heading along the trace the previous piece ran onto:
        `"with"` it (the face's material on the left) or `"against"`
        it."""

    def __len__(self) -> int:
        """How many steps the chain holds."""

# --- authored steps and pieces ----------------------------------------
# A chain state's `.step` is the address of the step its verb recorded;
# a profile binds it to the id that placement minted (`Doc.step`) and
# spells a piece from one of its roles (`Doc.piece`).

class StepId:
    """A minted profile step id: what a piece's name spells. NOT a
    position."""

    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class SectionId:
    """A minted loft section id: what a loft's wall, seam and ring
    names spell. NOT a position."""

    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class StrutId:
    """The minted id of a strut of a loft's match: what the names of the
    parts at a strut that ends within a side spell. NOT a position."""

    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class Role:
    """Which of its step's pieces a piece is."""

    Leg: Final[Role]
    RunIn: Final[Role]
    Arc: Final[Role]
    RunOut: Final[Role]
    @staticmethod
    def piece(k: int) -> Role:
        """Piece `k` of a complete-loop form (`circle`, `circle_split`,
        `ellipse`, `rectangle`)."""
    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class Piece:
    """A profile piece: the step that drew it, by its minted id, and its
    role in that step's list. `str()` is the kernel's text for it."""

    def __init__(self, step: StepId, role: Role) -> None: ...
    @property
    def step(self) -> StepId: ...
    @property
    def role(self) -> Role: ...
    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class AuthoredStep:
    """The address of an authored step: its index in its loop and the
    loop's shape up to it, values erased.

    Its role accessors are its verb's role list, generated from the
    kernel's one list: `.leg` on a leg; `.run_in` and `.arc` on a
    fillet, and `.run_out` too on a fused verb that authors its arrival
    arc (`fillet_arc`, `arc_fillet_arc`); `.piece(k)` on a carrier form, `k`
    checked against its count; none on a binder. An accessor the step's
    verb does not draw raises `AttributeError`.

    A handle binds wherever the stated loop's program has its prefix:
    a wrong loop of the same shape, or a handle from an earlier program
    whose prefix the new one still has, binds without error. Equal
    handles are equal, so they are one key in a `set_program` keep
    dict."""

    @property
    def index(self) -> int: ...
    @property
    def verb(self) -> str: ...
    @property
    def leg(self) -> StepRole: ...
    @property
    def run_in(self) -> StepRole: ...
    @property
    def arc(self) -> StepRole: ...
    @property
    def run_out(self) -> StepRole: ...
    def piece(self, k: int) -> StepRole: ...
    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class CarrierPieces:
    """`h.piece` on a carrier form's handle: `h.piece(k)` is its piece
    `k`, and a `k` at or past the form's count raises
    `StepHandleError` `role_not_drawn`."""

    def __call__(self, k: int) -> StepRole: ...

class StepRole:
    """One role of an authored step, as a handle's accessor answers it:
    what `Doc.piece` binds to a `Piece`."""

    @property
    def step(self) -> AuthoredStep: ...
    @property
    def role(self) -> Role: ...

# --- document ---------------------------------------------------------

class NodeId:
    """A recipe node's identity. NOT an arena key."""

    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...
    def __getitem__(self, index: _CountArg | tuple[_CountArg, ...]) -> IndexedRead:
        """One member of the family this node's output is (a pattern's),
        at `index`, one count per index of the family: `xs[i]`, or
        `xs[i, j]` for a grid, taken at every body seat."""
    def less(self, *keys: _CountArg | tuple[_CountArg, ...]) -> SplicedRead:
        """The family this node's output is, as one entry of a list:
        every member but those at `keys`. `xs.less()` leaves none out."""

class PickRead:
    """One piece of a copy (`Doc.pick`): the placement's copy and the
    path to the piece's variable in its source. Taken at every operand
    seat; the insert mints it as an anonymous variable."""

    def __repr__(self) -> str: ...

class IndexedRead:
    """One member of a family, read by index: `xs[i]`, or `xs[i, j]`
    for a family of two indices, written on the family's operand
    (`NodeId` or `Var`) with one count per index. It reads the
    family, not a variable: an operation reading it names the member's
    entities by the family's read, so `Node.union(xs)` and
    `Node.union([xs[0], xs[1], xs[2]])` name alike. Every body seat
    takes one; reading a node that is not a family refuses
    `slot_var_kind` at `Doc.insert`, and an index outside the family
    refuses `member_out_of_range` at `evaluate`. The index is a
    structural slot of the reading node (slot word `index`).

    Fewer counts than the family has indices name a row of it, `g[i]`
    of a grid, which a list takes as `g[i].less()`."""

    def less(self, *keys: _CountArg | tuple[_CountArg, ...]) -> SplicedRead:
        """The row this read names, as one entry of a list, less the
        members at `keys`, each written as the family's own key:
        `g[1].less((1, 0))`."""
    def __repr__(self) -> str: ...

class SplicedRead:
    """A family as one entry of a list: `xs.less(k)` is every member of
    the family `xs` but the one at `k`, in index order, each keeping its
    own index and names. A grid's key is a tuple, `g.less((i, j))`.
    A shorter key is a prefix, outermost index first, and names every
    member under it: `g.less(i)` leaves a whole row out, and
    `g[i].less()` is one row and no other. Both follow the inner count.
    A key of one member names no row (`g[i, j].less()` refuses
    `spliced_member`: write `g[i, j]`), and a row left out of itself lists
    nothing (`left_out_row`).
    Every list seat takes one, alone or beside other reads:
    `Doc.assemble([bosses.less(3), result])` shows the result in place
    of boss 3, and members a larger count adds join the list. A key
    outside the family, or two keys that come to one value, refuse
    `member_left_out` at `evaluate`, and one written twice
    `left_out_twice` at the door. Each index is a structural slot of the
    reading node (slot word `left_out`)."""

    def __repr__(self) -> str: ...

class TubeWindow:
    """A tube's traversed window — the full ring, or an arc of it.

    Two spellings and no third. A class rather than an optional pair
    of angles, because "the full ring" is one of two things a caller
    chooses between, not the shape you get by not saying anything —
    and the kernel refuses an arc that reaches one full period
    precisely so the two never blur.
    """

    @staticmethod
    def full() -> TubeWindow: ...
    @staticmethod
    def arc(t0: _AngleArg, t1: _AngleArg) -> TubeWindow: ...
    def __repr__(self) -> str: ...

class ScrewStance:
    """The axis a screw sweep turns about, and how its section stands to
    it."""

    @staticmethod
    def beside(axis: Pose2Def) -> ScrewStance:
        """A closed profile beside the axis, in a plane that holds it: a
        spring's wire. `axis` is a line in the profile's own coordinates,
        as `Node.revolve`'s is, and never a piece of the profile itself,
        which would touch it."""
    @staticmethod
    def around(axis: Pose2Def) -> ScrewStance:
        """An open outline, a `Node.path`, in a plane that holds the
        axis, whose end is its start moved along the axis by one climb:
        the screw closes it about the axis into a threaded rod. `axis` is
        a line in the path's own coordinates: its x or y axis, moved, and
        never a piece of it."""
    @staticmethod
    def across(at: tuple[_LengthArg, _LengthArg]) -> ScrewStance:
        """A closed profile in the plane square to the axis: a twisted
        bar. `at` is where the axis crosses that plane, in the profile's
        coordinates; the slots `across_x` and `across_y`."""
    def __repr__(self) -> str: ...

class SweepMotion:
    """How a sweep's section moves (`Node.sweep`)."""

    @staticmethod
    def path(path: _Operand, heading: _AngleArg) -> SweepMotion:
        """Along a path, carried rigidly without turning about it.

        The path's start frame stands on the profile: its start at the
        profile's origin, its start tangent along the profile's +z, and
        its left, the side a counterclockwise turn bends toward, along
        `heading` in the profile's plane (`Formula.zero("angle")` along
        x, `Formula.turn_over(4)` along y). Each line leg extrudes the
        section, each arc leg revolves it, and a corner turns it about
        the corner.

        A cusp, a section reaching across a turn's axis or not wholly
        outside a corner's bend, and the chain sweep's other refusals
        arrive as `kind` `path_sweep`, `place` naming the leg or
        corner."""
    @overload
    @staticmethod
    def screw(
        stance: ScrewStance, climb: _LengthArg, turns: _ScalarArg, *, length: None = None
    ) -> SweepMotion:
        """Along a screw: turned about an axis as it rises along it, by
        `climb` for each turn, over `turns` turns or until the body is
        `length` long along the axis.

        `stance` is the axis and how the section stands to it: a profile
        beside the axis (`ScrewStance.beside`, a spring) or across it
        (`ScrewStance.across`, a twisted bar), or a path around it
        (`ScrewStance.around`, a threaded rod). `climb` is a signed
        length: positive turns right-handed, negative left-handed.
        `turns` is a positive number, whole or not, and `length` a
        positive length; exactly one is given, and the document keeps
        that one, so a change of the climb changes the other. Each is a
        slot by its name. The flat ends are square to the axis.

        A section that reaches the axis, a turn that meets the next, an
        outline that does not close onto itself and the screw's other
        refusals arrive as `kind` `screw_sweep`."""
    @overload
    @staticmethod
    def screw(
        stance: ScrewStance, climb: _LengthArg, turns: None = None, *, length: _LengthArg
    ) -> SweepMotion: ...
    def __repr__(self) -> str: ...

class StationMove:
    """One move of a loft section's station: a slide along, or a spin
    about, one of the first section's own axes (`"x"`, `"y"` or `"z"`)
    through its origin, by one length or one angle. Its number is the
    loft's `station_slide` / `station_spin` slot."""

    @staticmethod
    def slide(axis: Literal["x", "y", "z"], by: _LengthArg) -> StationMove: ...
    @staticmethod
    def spin(axis: Literal["x", "y", "z"], by: _AngleArg) -> StationMove: ...
    @property
    def kind(self) -> Literal["slide", "spin"]: ...
    @property
    def axis(self) -> Literal["x", "y", "z"]: ...
    @property
    def by(self) -> Formula: ...
    def __eq__(self, other: object) -> bool: ...
    def __repr__(self) -> str: ...

class LoftStrutEnd:
    """Where a strut of a loft's match ends on one section: at the start
    of a piece its profile draws, or part way along one by arc length.
    The fraction is the loft's `strut_fraction` slot."""

    @staticmethod
    def vertex(piece: Piece) -> LoftStrutEnd:
        """At the vertex, or the station, where `piece` starts."""
    @staticmethod
    def along(piece: Piece, fraction: _ScalarArg) -> LoftStrutEnd:
        """A `fraction` of the way along `piece` from its start as drawn,
        strictly between 0 and 1."""
    @property
    def piece(self) -> Piece: ...
    @property
    def fraction(self) -> Formula | None: ...
    def __eq__(self, other: object) -> bool: ...

class LoftMatch:
    """Which points of a loft's sections join, as a rule. A loft always
    has one, and none is assumed."""

    @staticmethod
    def in_order() -> LoftMatch:
        """Each vertex to the vertex of the same place in every section's
        loop, in the order drawn."""
    @staticmethod
    def wrap() -> LoftMatch:
        """The points where the sections face the same way: a straight side
        meets a parallel side or a point, and a corner fans over what faces
        as it does. It reads no order the sections are drawn in. Every
        outline is convex and every section parallel to the first, or the
        loft refuses at `evaluate`. A wall that comes to a corner needs
        v-degree 1. At v-degree 1 two holes that would meet refuse, and at
        2 or more nothing checks that holes keep clear."""
    @staticmethod
    def struts(
        struts: Sequence[tuple[Sequence[LoftStrutEnd], StrutId | None]],
    ) -> LoftMatch:
        """The author's own list: each strut is one `LoftStrutEnd` for
        each section, first to last, with the `StrutId` of the old strut
        it keeps (`Doc.strut_ids`), or `None` for one it adds. Every
        vertex of every section lies on one, or the loft refuses at
        `evaluate`, naming the vertex."""
    def __eq__(self, other: object) -> bool: ...

class Frame:
    """An ABSOLUTE placement: a rotation and a translation.

    What a placement's pose reads back as (`SolvedPoses.pose`,
    `SolvedPoses.placement`, `PlacedInstance.placement`). No edit door takes one: a placement is
    written as its bundle of mates and values (`Placed`). The
    constructors build a frame from its meaning, to compare a read-back
    against, and each builds a rigid motion or refuses; its matrix is
    read (`columns`) and never written. A mirror is a construction
    (`Node.mirror`), never a frame.
    """

    @staticmethod
    def translation(v: tuple[Length, Length, Length]) -> Frame:
        """The pure translation by `v`. A component that is not a
        finite number raises FrameError, variant `non_finite`."""
    @staticmethod
    def rotate_then_translate(
        axis: tuple[float, float, float],
        angle: Angle,
        v: tuple[Length, Length, Length],
    ) -> Frame:
        """Rotate about `axis` through the WORLD ORIGIN, THEN
        translate.

        The axis is DECIDED here: an axis of no definite direction raises EditError with tag
        `placement_axis`, naming the axis and its role, rather than
        building a frame that is refused later for not being
        finite. An angle or a translation that is not finite raises
        FrameError, variant `non_finite`. A run whose
        tolerance forms no band to decide it in raises FrameError with
        `variant` `band`."""

    @staticmethod
    def rotate_by_turns_then_translate(
        axis: tuple[float, float, float],
        num: int,
        den: int,
        v: tuple[Length, Length, Length],
    ) -> Frame:
        """Rotate by `num/den` of a turn about `axis` through the WORLD
        ORIGIN, THEN translate: the rotation's sine and cosine read from
        the fraction, so a whole number of quarter turns about a
        coordinate axis has columns of `0` and `±1` exactly. The axis
        is decided as `rotate_then_translate`'s is, with its EditError
        and its FrameError; a zero `den` raises ValueError."""

    @staticmethod
    def point_at(
        eye: tuple[Length, Length, Length],
        target: tuple[Length, Length, Length],
        roll_reference: tuple[float, float, float],
    ) -> Frame:
        """The frame at `eye` whose local +Z aims at `target`, rolled
        by `roll_reference`. A reference parallel to the aim, or a
        zero-length aim, raises FrameError."""

    @property
    def columns(self) -> tuple[
        tuple[float, float, float],
        tuple[float, float, float],
        tuple[float, float, float],
    ]: ...
    @property
    def origin(self) -> tuple[Length, Length, Length]:
        """The image of the coordinate origin — the Rust value's
        own `origin`. `translation` is this class's pure-translation
        constructor."""

    @property
    def determinant(self) -> float: ...
    def __eq__(self, other: object) -> bool: ...

    # Equality is BIT-exact — Rust's `RigidMotion::bit_eq`, crossing
    # unchanged: a frame carries no epsilon, so `-0.0` keeps its own
    # identity rather than being folded into `0.0`. No `__hash__`: the
    # kernel's `RigidMotion` has no `Hash`.

_CellRef: TypeAlias = tuple[NodeId | Var | IndexedRead, str]
"""A cell, by where it is read and its name there: a node, read at its
one output, one of several outputs (`Doc.output(node, port)`), or one
member of a family (`xs[i]`)."""

_MeasureRef: TypeAlias = _CellRef | PoseDef | Var

class MeasurePrimitive:
    """Which closed-form measurement a measure computes, and of which
    references.

    Five verbs: `distance` and `angle` are the geometric readings,
    `gap` is CONTACT-DESIGN C5's signed mating gap, `diameter` is how
    wide one round face or edge is, and `solids` counts a body's
    solids. A clearance is not a measure but a requirement,
    `Node.clearance`.

    Each reference is a `(node, name)` pair: the entity's stable name
    and the node its carrier is READ AT; or `(doc.output(node, port),
    name)` for a node with several outputs, such as a revolve or a screw
    (the node alone refuses `ambiguous_output` at insert); or
    `(xs[i], name)`, one member of a family by the member's own name. A
    text that is not a name raises ValueError here.
    """

    @staticmethod
    def distance(a: _MeasureRef, b: _MeasureRef) -> MeasurePrimitive:
        """The distance between two referenced entities — a length.
        Each reference names a face, an edge or a vertex, or is a pose:
        a point, an axis or a plane read off a cell (`PoseDef.point`,
        `PoseDef.axis`, `PoseDef.plane`), or a pose `Var` such as a
        split's tool (another kind refuses `slot_var_kind` at insert).
        Two axes read as one scalar, zero where they are one line or
        meet. A carrier pair the v1 closed forms have no arm for refuses
        at `evaluate` (`measure_unsupported`), naming the pair."""

    @staticmethod
    def angle(
        a: _CellRef, b: _CellRef
    ) -> MeasurePrimitive:
        """The angle between two referenced entities — an angle. Each
        reference names a face or an edge (another kind refuses
        `slot_var_kind` at insert)."""

    @staticmethod
    def gap(outer: _MeasureRef, inner: _MeasureRef) -> MeasurePrimitive:
        """C5's SIGNED gap between a mating pair — a length.

        Argument order is the mating ROLE, not a symmetry: `outer` is
        the containing carrier (the plane the offset is measured from,
        the outer of two nested faces) and `inner` the contained one,
        authored rather than inferred from which radius is larger. Two
        faces are read by both material sides: an opposed pair (a rod on
        a plate, two rods side by side, a pin in a bore) reads the same
        in either order, an aligned one (a flush pair) negates. Each
        reference names a face, an edge or a vertex, or is a plane pose
        (a split's tool) against a vertex (a body refuses
        `slot_var_kind` at insert). Between a face and an edge or a
        vertex, or an edge and a vertex, the higher-dimensional cell's
        material reads the other in either seat; between two edges or
        two vertices the outer's reads the inner."""

    @staticmethod
    def solids(of: NodeId | Var | IndexedRead) -> MeasurePrimitive:
        """The number of solids in a body — a count: `0` for the empty
        value, the body of no solids, which every body seat reads by its
        algebra. An assertion over it states that a body exists
        (`solids(x) >= 1`) or is one piece (`solids(x) = 1`). The body
        is a node, a variable, or one member of a family, `xs[k]`, so
        inside a binder `solids(xs[k])` counts each member in turn. A
        reference that is no body refuses `slot_var_kind` at insert."""

    @staticmethod
    def diameter(of: _CellRef | Var) -> MeasurePrimitive:
        """The diameter of what is round — a `Length`: twice the radius
        of a cylinder's or a sphere's face, or of a circular edge, whole
        or a part of its turn. A face or an edge that is not round
        refuses at `evaluate` (`measure_unsupported`), naming what it
        is; a reference of another kind refuses `slot_var_kind` at
        insert."""

    @property
    def verb(self) -> str:
        """`distance`, `angle`, `gap`, `solids` or `diameter` — the same
        word this primitive's refusals name themselves with."""

    @property
    def dimension(self) -> str:
        """`length`, `angle` or `count`. Fixed per verb."""

    @property
    def refs(
        self,
    ) -> (
        tuple[_MeasureRef, _MeasureRef]
        | tuple[NodeId | Var | IndexedRead]
        | tuple[_CellRef | Var]
    ):
        """The references, in ARGUMENT order and as they were passed
        — a gap's pair reads `(outer, inner)` and is not re-sorted, a
        `solids` its one body, and a `diameter` its one cell."""

    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...
    def __repr__(self) -> str: ...

class AssertionRelation:
    """The relation a `Node.assertion` states between its value and its
    bound: `AtLeast`, `AtMost` or `Equal` (equal at the document's
    tolerance)."""

    AtLeast: Final[AssertionRelation]
    AtMost: Final[AssertionRelation]
    Equal: Final[AssertionRelation]

    @property
    def symbol(self) -> str:
        """The relation as a report reads it: `">="`, `"<="` or `"="`."""

class OpeningMode:
    """How a shell's walls end beside a face it opens. Every `Opening`
    states one. `Flat` puts every rim in the opened face, and is the one
    built today; `Square` (straight in from the edge, square to the wall)
    and `Mitred` (where the wall meets the opened face moved in as well)
    refuse at `evaluate`."""

    Flat: Final[OpeningMode]
    Square: Final[OpeningMode]
    Mitred: Final[OpeningMode]

class Opening:
    """The faces a shell opens, by name in designation order, and how its
    walls end beside them: what `Node.shell` takes. Raises `ValueError`
    for no faces, since a closed shell takes `None`."""

    def __init__(self, faces: list[str], mode: OpeningMode) -> None: ...
    @property
    def faces(self) -> list[str]: ...
    @property
    def mode(self) -> OpeningMode: ...
    def __eq__(self, other: object) -> bool: ...

class Node:
    """A recipe node, before insertion."""

    @staticmethod
    def polygon(points: list[tuple[_LengthArg, _LengthArg]]) -> Node:
        """A closed polygonal sketch, drawn on its own xy. A profile is
        2-D: where a body built from it stands is that body's
        placement's."""
    @overload
    @staticmethod
    def profile(outline: ClosedLoop) -> Node: ...
    @overload
    @staticmethod
    def profile(outline: list[ClosedLoop]) -> Node: ...
    @staticmethod
    def path(path: OpenPath) -> Node:
        """The path an ended PATHS chain authors, drawn on its own xy:
        one open chain of line, arc and ellipse arc legs. Built from the
        chain's RECORDED program, as `Node.profile` is from a closed loop's. A
        path builds no body; `Node.sweep` reads it."""
    @staticmethod
    def sweep(section: _Operand, motion: SweepMotion) -> Node:
        """Sweep a section by one motion: along a path
        (`SweepMotion.path`), or along a screw (`SweepMotion.screw`),
        which makes a spring, a threaded rod or a twisted bar. The
        section is a profile, or, for a screw it stands around, a path.
        The body lies in the section's coordinates. A sweep along a screw
        has a second output, `Doc.output(sweep, 1)`: the axis it turns
        about, which other nodes read. One along a path has none.

        The motion's refusals arrive at `evaluate` as `EvaluationError`
        `kind` `path_sweep` or `screw_sweep`."""
    @staticmethod
    def extrude(
        profile: _Operand,
        distance: _LengthArg,
        slide: tuple[_LengthArg, _LengthArg] | None = None,
    ) -> Node:
        """Extrude a profile by a signed depth, straight or leaning.

        `distance` mints a LITERAL in the node's `distance` slot, a
        signed depth. The body lies in the profile's coordinates,
        between its xy and `distance` along z: a `+` depth is a boss up
        z, a `-` depth a pocket's tool down it. A depth that is zero,
        or that the band cannot sign, is refused at `evaluate`.

        `slide` is how far the far end stands sideways of the profile
        along the profile's x and along its y, the node's `slide_x` and
        `slide_y` slots; left out, the extrude is straight. The depth
        stays the distance between the two end planes. A lean by an
        angle is a formula, `depth * tan(lean)`.

        `DocEdit.set_param(node, "distance", expr)` moves the depth,
        and makes it a named, editable number: a literal is a new
        document per value, a parameter reference is one
        `set_var_value` per value."""

    @staticmethod
    def revolve(profile: _Operand, axis: Pose2Def, angle: _AngleArg) -> Node:
        """Revolve a profile about `axis`, a line in the profile's own
        coordinates: along one of its straight pieces, or its x or y
        axis moved (`Pose2Def`). A half disc turned about its own
        straight side is a ball. The line may be of another profile
        drawn on the same frame; a line in other coordinates refuses
        `axis_line` at the edit. The revolve's second output,
        `Doc.output(revolve, 1)`, is the line lifted to 3-D, an axis
        other nodes read. `angle` mints a literal in the node's
        `revolve_angle` slot, driven afterwards by `DocEdit.set_param`
        as an extrude's `distance` is."""
    @staticmethod
    def tube(
        major_radius: _LengthArg,
        window: TubeWindow,
        minor_radius: _LengthArg,
    ) -> Node:
        """A solid ring torus, or an elbow of one, from its intent parameters.

        The tube lies in its own coordinates: its spine is the circle
        about its own z through its own origin, and its own x is the
        reference direction the window's angles are measured from; where
        it stands is its placement's. Every number
        is STORED, never reconstructed, so `minor_radius` comes back
        out of the body bit for bit.

        There is no wall argument — a tube with a wall is
        `Node.hollow_tube`, a different node kind.
        """

    @staticmethod
    def hollow_tube(
        major_radius: _LengthArg,
        window: TubeWindow,
        minor_radius: _LengthArg,
        wall: _LengthArg,
    ) -> Node:
        """`Node.tube`'s sibling with a WALL, which is REQUIRED.

        `minor_radius` is the OUTER radius; the inner wall stores
        `minor_radius - wall`. A full window builds a torus shell whose
        cavity is a void, an arc an open elbow of annular section.

        A non-positive wall, a wall that eats the bore, and a wall
        whose realized gap collapses at the stored radii are the three
        refusals only this door raises.
        """

    @staticmethod
    def loft(
        first: _Operand,
        then: Sequence[tuple[_Operand, Sequence[StationMove]]],
        matching: LoftMatch,
        v_degree: _CountArg,
    ) -> Node:
        """A skinned solid through two or more sections: `first`'s
        profile, then each later section as `(profile, station)`, the
        `StationMove`s that carry the first section's plane to its own
        (slides along and spins about the first section's own axes, in
        the order written). Order is data. The loft lies in its first
        section's coordinates. `matching` says which points of the
        sections join, one wall lying between each strut and the next.
        `v_degree` is a count (`Formula.count`), and sets the faces too:
        at 1 through three sections or more the loft is one wall per
        strut per slab between two consecutive sections, each interior
        section a ring of edges; at 2 or more one wall per strut spans
        every section. `DocEdit.set_members` re-points the sections'
        profiles, one per section (else `loft_section_count`), and
        `DocEdit.set_loft_sections` writes them whole with their
        stations."""
    @staticmethod
    def chamfer(target: _BodyArg, distance: _LengthArg, selection: list[str]) -> Node:
        """Equal-setback flat chamfers on named edges of `target`.

        `Node.fillet`'s twin: `selection` is edge names as TEXT and the
        set FREEZES at authoring time. `distance` is the SETBACK along
        each support, not a radius. An empty selection refuses at the
        insert (`EditError` `selection_shape`, `name_count`); an
        unresolvable name refuses typed at `evaluate`, and so does an
        edge that is neither between two planes nor where two surfaces
        about one axis meet (planes square to it, cylinders, cones,
        spheres and tori): a whole rim, an arc of one between flat
        faces through its axis, or the arcs of a rounded outline. `distance` mints a literal in the node's
        `chamfer_distance` slot, moved by `DocEdit.set_param`; the
        selection is repaired by `DocEdit.rebind`.
        """

    @staticmethod
    def shell(target: _BodyArg, thickness: _LengthArg, open: Opening | None) -> Node:
        """Hollow `target` to a wall of `thickness`, opening the faces of
        `open` into rims, or none of them for `None`, the SEALED hollow.

        An `Opening` is the faces and the `OpeningMode` the walls end in
        beside them, which has no default. The faces are names as TEXT —
        materialized or minted — IN THE ORDER GIVEN: a chart's
        rim is its FIRST designated face, so name first the face that
        should carry the rim's identity. A repeat keeps its first
        occurrence. A mode that is not built yet refuses at `evaluate`
        (`shell`, inner `mode_not_built`), and `DocEdit.set_shell_open`
        changes the mode of a live shell.
        Every face of one solid on a chart is named together (naming
        only some of them refuses). An unresolvable name, a name that is not a
        face, a non-positive or unaffordable wall, or a curved
        designated face refuses typed at `evaluate`. `thickness` mints
        a literal in the node's `shell_thickness` slot, moved by
        `DocEdit.set_param`; a designation that has come to denote the
        wrong face is repaired by `DocEdit.rebind`.

        A wall that has no exact offset is fitted, and `evaluate`'s
        `work_factor=` multiplies the two caps of that fit.
        """

    @staticmethod
    def draft(
        target: _BodyArg,
        walls: list[str],
        neutral: _PoseRead,
        pull: _PoseRead,
        angle: _AngleArg,
    ) -> Node:
        """Tilt plane walls of `target` so that each makes `angle` with
        the `pull`, turning about the line it meets the `neutral` plane
        in.

        `walls` is face names as TEXT, in any order; a repeat keeps its
        first occurrence. `neutral` is a plane, or a frame's coordinate
        plane read through its role; its normal may point either way.
        `pull` is a direction or an axis, or a role that is one
        (`RoleRead(plane, "normal")`). Both read `target`'s space alone,
        as a split's tool does.

        `angle` is the wall's OWN angle with the pull afterwards, not an
        amount added to the lean it had. A positive angle turns the
        wall's outward normal toward the pull, so an outside wall and a
        pocket's wall drafted together both release along it; at zero the
        wall is parallel to the pull.

        The drafted body keeps `target`'s names for every face, edge and
        vertex. An empty selection, a name of the wrong kind, or a plane
        or pull of the wrong kind, refuses at the insert; an unresolvable
        name (`select_resolve`), a curved wall or
        neighbour, a plane that misses a wall, or walls that run into
        each other (`draft`) refuse typed at `evaluate`, each naming its
        walls as the document does. `angle` mints a literal in the node's
        `draft_angle` slot, and the plane and the pull are its `neutral`
        and `pull` slots, each a pose's `Var`, all moved by
        `DocEdit.set_param`; a wall that
        has come to denote the wrong face is repaired by
        `DocEdit.rebind`."""

    @staticmethod
    def fillet(target: _BodyArg, radius: _LengthArg, selection: list[str]) -> Node:
        """Constant-radius blends on named edges of `target`: a body, or
        one member of a family, `xs[i]`, named by that member's own
        names (`Evaluation.select(xs[i], ...)`).

        `selection` is edge names as TEXT — the strings
        `Evaluation.all_edges` answers with, or the ones a role-name
        door mints (`band_rim` and its five siblings) for a node no
        evaluation has reached yet. The set FREEZES at
        authoring time. An empty one refuses at the insert (`EditError`
        `selection_shape`, `name_count`); an unresolvable name or an
        edge the roller cannot enter refuses typed at `evaluate`. `radius`
        mints a literal in the node's `radius` slot, moved by
        `DocEdit.set_param`; one name of the selection is repaired by
        `DocEdit.rebind`.
        """

    @staticmethod
    def split(target: _BodyArg, tool: _PoseRead) -> Node:
        """Split `target` by `tool` (a plane: a `PoseDef` of kind
        plane, or a frame's coordinate plane read
        through its role, `RoleRead(frame, "xy")`). The value is a split — read it with
        `Value.split()`, not `Value.body()`. Its two outputs are its
        halves, read by port (`doc.output(split, 0)` is the half above
        the plane's normal); a half the cut left with no material is
        the empty value, which every body seat reads by its algebra."""

    @staticmethod
    def drawn_profile(
        frame: _Operand, faces: list[tuple[_BodyArg, str]], outline: Chain | list[Chain]
    ) -> Node:
        """A profile drawn on `frame`, tracing `faces`: its chain (a
        `Chain`, or a list of them, in any order) reads the trace of each
        face, by its place in `faces`, in the frame's xy plane — a run
        onto a crossing (`TraceTarget.on_trace`), a heading along the
        trace (`Chain.along_trace`). `frame` is a frame pose of a body's
        space and each face a `(body, name)` of that space; the profile,
        and every sweep of it, is in that space. A step whose trace
        refuses refuses at `evaluate` (`trace`), naming the step and the
        face."""

    @staticmethod
    def mirror(body: _BodyArg, plane: _PoseRead) -> Node:
        """The mirror image of `body`: `body` reflected across `plane`
        (a plane: a `PoseDef` of kind plane, or a frame's coordinate
        plane read through its role, `RoleRead(frame, "xy")`), a new
        body in `body`'s own space whose cells keep `body`'s names.
        The plane reads that space alone, as a split's tool does: one
        read off another construction refuses at `evaluate`
        (`space_mismatch`). A symmetric part is
        `Node.union([body, mirror])` across one of `body`'s own
        faces."""

    @staticmethod
    def place(
        source: _BodyArg,
        target: _SpaceArg,
        constraints: _BundleArg,
    ) -> Node:
        """One copy of `source` placed into `target` by `constraints`:
        the operation whose output is a copy, one body. Inserting it is
        `Doc.place`.

        `source` is one body argument; several bodies are placed
        together by placing their `⊔` (`Node.assemble`). `target` is
        the space it places into (`Doc.place`'s). `constraints` is the
        bundle, written whole: a `Placed`, or `Mate`s and `MateValue`s.
        Every bundle pins its copy: the insert refuses one that leaves a
        freedom unwritten (`mate_unpinned`)."""

    @staticmethod
    def assemble(members: Sequence[_Entry] | _Operand | SplicedRead) -> Node:
        """The ASSEMBLE (`⊔`): the members side by side as the pieces of
        one body, none decided against another. Its door runs the
        at-rest census over the pieces, one arrival per member, once:
        a placement of the `⊔` carries its verdict, so its meetings are
        decided and reported once, at the `⊔`, however often it is
        placed or read. Inserting it is `Doc.assemble`.

        Its result reads like any body. A `subtract` cutting it, or an
        `intersect` meeting it, acts on each piece and keeps what it
        made as pieces: `(p ⊔ q) − t` is `(p − t) ⊔ (q − t)`."""

    @staticmethod
    def datum(
        target: _SpaceArg,
        constraints: Optional[_BundleArg] = None,
    ) -> Node:
        """A datum: a placement whose source is nothing, placing a bare
        frame into `target` by `constraints`, written whole as
        `Node.place`'s are; `None` stands the frame at the space's
        origin, by the identity bundle. Its one output is the frame
        (`Doc.output(node)`): read a plane or an axis off it through a
        role (`RoleRead(frame, "xy")`). A mate of its bundle reads the
        datum's own frame on its `on` side, plainly or through its
        `"xy"` plane, `"z"` axis or `"origin"`, so it is written once
        the datum is (`DocEdit.set_constraints`); any other `on` refuses
        `mate_not_the_datums_own`."""

    @staticmethod
    def space() -> Node:
        """A space of its own, reading nothing: a target a placement
        places copies into beside the world's. Inserting it is
        `Doc.new_space`."""

    @staticmethod
    def union(members: Sequence[_Entry] | _Operand | SplicedRead) -> Node:
        """The UNION: the material in any member, folded into ONE body
        in the members' order.

        `members` is a sequence of reads, each on its own (an operand,
        or one member of a family, `xs[i]`), or ONE operand, written as
        a list of it: a body, or a whole family — a pattern's output —
        whose bodies are the members in index order. Any count is a union:
        one member is that body, none is the typed empty body, and a
        read listed twice is the same material twice (`[a, a]` is
        `a`). Beside other reads a family is written `xs.less()`, all of
        its members, or `xs.less(k)`, all but the one at `k`
        (`SplicedRead`): `[a, xs.less()]`. Written bare there it refuses
        at `Doc.insert` (`slot_var_kind`), as does a member the document
        does not hold (`unresolved_input`). Whether a member is a BODY
        is the kernel's question at `evaluate`.

        The membership is data, which `DocEdit.set_members` rewrites
        on the live node.

        Members whose faces a margin decides on one surface glue there,
        and each such coincidence is recorded for the
        `unproven_coincidence` check. A refusal only a fold step raises
        is `kind == "fold_step"`, naming the member it folds in.

        A closed surface of one member that lies wholly on another's —
        one read at two seats, or a member carried into a union
        unchanged — is answered where every face of it is the same face
        as one of the other's, by recipe or by a decided margin; where they
        do not show that, the evaluation refuses with
        `inner_kind == "coincident_shell"`."""

    @staticmethod
    def intersect(members: Sequence[_Entry] | _Operand | SplicedRead) -> Node:
        """The INTERSECT: the material in every member, folded in the
        members' order.

        `members` is `union`'s, read the same way: a
        sequence of operands or one family read, any count — one
        member is that body, none is the typed empty body, and
        `[a, a]` is `a`. A fold step whose members share no material
        is the typed empty body, not a refusal. `DocEdit.set_members`
        rewrites the list on the live node. A member that is an
        `assemble`, or a copy of one, is met piece by piece, and the
        result keeps each piece's meet as a piece."""

    @staticmethod
    def subtract(from_: _BodyArg, tool: Sequence[_Entry] | _Entry) -> Node:
        """The SUBTRACT: `from_` with the material of every tool cut away.

        The one pair node — difference neither commutes nor associates
        — so its operands are named slots: `from` (spelled `from_`,
        since `from` is a Python keyword; its slot word is `from`) and
        `tool`, read as `union`'s members are: one operand (a body, or a
        family read whole, which is every member — a pattern's output),
        or a sequence of reads, each on its own (an operand, one member
        `xs[i]`, or a family's members beside others, `xs.less()`; slot
        word `cut`, completed by its position, and `cuts` for a family
        read whole). The cut is the fold
        `from − t1 − … − tn`, order-free in the tools, and fuses no tool
        with another, so two tools that overlap each cut where they
        stand. `Node.subtract(body, Node.union([t1, t2]))` cuts by their
        union, as before. A body cut by itself, `Node.subtract(a, a)`,
        is the typed empty body. A `from_` that is an `assemble`, or a
        copy of one, is cut piece by piece, and the result keeps each
        piece's cut as a piece; a piece the cut empties drops out."""

    @staticmethod
    def linear_pattern(
        index: Var | VarName,
        source: _BodyArg,
        target: _SpaceArg,
        steps: Sequence[tuple[Literal["x", "y", "z"] | _PoseRead, _LengthArg]],
        across: Optional[Sequence[Literal["x", "y", "z"]]] = None,
    ) -> Node:
        """A ROW: `source` copied into `target`, member `k` slid
        `scalar(k)·pitch` along each `(direction, pitch)` of `steps`,
        with no mate — a `Node.place` whose values read the index
        `index`: a `Var` (the handle `Doc.each` hands its body) or the
        name of one the document declares. This is the step a binder
        holds: `Doc.linear_pattern` writes it inside a binder that
        yields it, so its copy is a family of `n` members. A direction is a target axis (`"x"`, `"y"`, `"z"`) or
        a `Direction` or `Axis` read off a body in the target space,
        plainly or through a role, so the row follows that body. Every
        other freedom is the constant `0`, its slides along the target
        axes `across` names (independent of the row's directions), or
        `x`, `y` and `z` in order. Each pitch is a length (ValueError
        otherwise)."""

    @staticmethod
    def grid(
        outer: tuple[Var | VarName, Literal["x", "y", "z"] | _PoseRead, _LengthArg],
        inner: tuple[Var | VarName, Literal["x", "y", "z"] | _PoseRead, _LengthArg],
        source: _BodyArg,
        target: _SpaceArg,
        across: Optional[Sequence[Literal["x", "y", "z"]]] = None,
    ) -> Node:
        """A GRID: `linear_pattern` over two indices, each
        `(index, direction, pitch)`, `inner`'s the binder's second index
        after `outer`'s (`Doc.grid`, or `VarDecl.index(n, after=outer)`
        edit by edit) — the family indexed
        `[outer, inner]`; along two read directions, a parallelogram
        lattice."""

    @staticmethod
    def circular_pattern(
        doc: Doc,
        index: Var | VarName,
        source: _BodyArg,
        target: _SpaceArg,
        axis: tuple[_Operand, _Operand] | _PoseRead,
        *,
        count: Optional[_CountArg] = None,
        step: Optional[_AngleArg] = None,
        slide: Optional[_LengthArg] = None,
    ) -> Node:
        """A RING: `source` copied into `target`, member `k` spun
        `scalar(k)·step` about `axis`: `(on, to)`, one `Axis` mate
        equating an axis read off the copy with one in the target, each
        member slid `slide` (zero where None) along the mated direction;
        or an `Axis` read off a body in the target space, each member
        spun about that line with no mate (TypeError with a `slide`).
        Exactly one of `count` (a full ring of that many) and `step`
        (the angle as written), or TypeError. `doc` reads the mate's
        kinds, as `Placed.of`'s."""

    @staticmethod
    def bolt_circle(
        doc: Doc,
        index: Var | VarName,
        count: _CountArg,
        source: _BodyArg,
        target: _SpaceArg,
        axis: tuple[_Operand, _Operand] | _PoseRead,
    ) -> Node:
        """A BOLT CIRCLE: a full ring of `count` copies of `source`
        about `axis` (`circular_pattern(..., count=count)`)."""

    @staticmethod
    def instantiate_part(
        reference: DocRef,
        target: _SpaceArg,
        constraints: Optional[_BundleArg] = None,
    ) -> Node:
        """An instance of another document's product: a LEAF whose
        material crosses the document seam.

        `reference` is which part, at which version — Cargo.lock
        semantics, so an edit to the referenced document never
        retargets it and moving the pin is its own recorded edit
        (`DocEdit.update_reference`, or `update_references` for every
        site at once).

        Placed into `target` by `constraints`: an instance IS a
        placement, its part's world placed into the space `target`
        (`Doc.place`'s) and moved by its bundle, written whole as
        `Doc.place`'s is. `None` stands it where the part's world
        stands, by the identity bundle (`Placed.identity()`), the "place
        part" gesture. A bundle that leaves a freedom
        unwritten, `[]` among them, refuses at the insert
        (`mate_unpinned`). No interface record either: an AUTHORED instance crosses nothing, and a non-empty
        record is mintable only by the `split` that observed
        declarations crossing its cut.

        Evaluating one needs a resolver: `evaluate(doc,
        resolver=workspace)`. Without one it refuses typed
        (`part_no_resolver`) rather than pretending the part is
        empty."""

    @staticmethod
    def measure(primitive: MeasurePrimitive) -> Node:
        """One measurement: a `Measure` node holds one closed-form
        primitive and defines one observed scalar, its output
        (`Doc.output(node)`), which only an assertion reads, directly
        or through a definition. Arithmetic over measured values is an
        ordinary `Formula` over the outputs.

        The read site is what makes a measure report PLACED geometry: a
        placement's copy is named under the placement, and resolving at
        the minting node measures the construction in its own
        coordinates. Select a face from the placement's own selection
        door and name that placement for the placed number; name the
        minting node for the authored one. Both are legal and
        they are different questions.

        These references ARE recipe edges: each is a selection of the
        named
        node's body (or, for a whole body, a read of it), so deleting a
        referenced node is accepted and reported on the measure
        (`stranded_read` and `stranded_selection`), like any other
        reader's.

        What each primitive reads is checked at insert: `distance` a
        face, an edge or a vertex, `angle` a face or an edge, `gap` a
        face, an edge or a vertex; any other refuses `slot_var_kind`. The rest are the kernel's own typed
        refusals at `evaluate`: a name that no longer resolves
        (`select_resolve`), a carrier pair with no v1 closed form
        (`measure_unsupported`) and a non-finite result
        (`measure_non_finite`)."""

    @staticmethod
    def assertion(value: _SlotArg, relation: AssertionRelation, bound: Formula) -> Node:
        """A recorded tolerance requirement: design intent as document
        data, in the versioned recipe rather than in a script beside
        it.

        `value` is the scalar this bounds: a measure's output
        (`Doc.output(measure)`, one of `Doc.measure`'s `outputs`), or
        any formula or variable — a variable read at its own kind,
        anything else at the bound's dimension. A failed or
        poisoned measure under it poisons the assertion rather than
        producing a verdict about nothing.

        The bound is a `Formula` and not a typed quantity, because its
        DIMENSION is the value's: it may be an angle, a count or a plain
        scalar as readily as a length. `Doc.parse_formula("0.5 mm")` is
        the one spelling, and it reaches document parameters
        (`"min_web"`) in the same call — which is what makes an
        assertion re-decidable by a parameter edit. It is the node's
        `bound` slot, which `DocEdit.set_param` rewrites.

        That the value's dimension is the bound's is checked at
        `Doc.apply` (EditError `assertion_dimension`): a document never
        carries a comparison of radians with metres.

        REPORT-ONLY, structurally: no operation accepts a verdict as an
        operand, the product gather skips an assertion as it skips a
        declaration, and nothing downstream changes shape because one
        is `Violated`. Read it with `Value.assertion`."""

    @staticmethod
    def clearance(
        a: _CellRef,
        b: _CellRef,
        *,
        at_least: Optional[Formula] = None,
        at_most: Optional[Formula] = None,
        equal: Optional[Formula] = None,
    ) -> Node:
        """A recorded clearance requirement: the clearance between seats
        `a` and `b` lies within the bounds. A clearance is a requirement
        and never a value — the minimum distance is not computed, and no
        formula reads it.

        Each seat is a `(node, name)` pair, or `(doc.output(node, port),
        name)` for a node with several outputs: a BODY name selects every
        face of that body, a FACE name the one. An edge or a vertex
        refuses when the node is inserted (`slot_var_kind`).

        The bounds are lengths from `Doc.parse_formula`, in exactly one
        shape: `at_least`, `at_most`, both (a band), or `equal` alone.
        Any other combination raises ValueError. Each is a slot of the
        node, `clearance_low` (`at_least`, `equal`, a band's lower end)
        or `clearance_high` (`at_most`, a band's upper end), which
        `DocEdit.set_param` rewrites.

        The verdict needs the certified sweep, which reads enclosures.
        At the `f64` scalar this library evaluates at it is the third
        state: `Value.assertion` answers status `"Refused"`, `holds`
        None, `refusal` `"needs_certifying_lane"`, and a `reason` naming
        the lane that answers. The node evaluates; it is not failed."""

    @staticmethod
    def releases(body: _BodyArg, pull: _PoseRead) -> Node:
        """A recorded requirement that `body` releases along `pull`: some
        mould in two parts, opening along the pull, lets it go.

        `body` and `pull` are read as `draft` reads its target and its
        pull. The claim has no bound. Whether the body releases does not
        turn on which way the pull runs, but whether it is decided can: a
        claim left `"NotDecided"` along a pull may be `"Violated"` along
        its flip.

        `Value.assertion` answers it: status `"Holds"`; `"Violated"`,
        with the line that shows it on `undercut`; or `"NotDecided"`,
        with `holds` None and why on `reason`."""

    @staticmethod
    def least_draft(
        body: _BodyArg,
        faces: Optional[list[str]],
        pull: _PoseRead,
        angle: _AngleArg,
    ) -> Node:
        """A recorded requirement that faces of `body` lean from `pull` by
        at least `angle` at every point.

        `faces` is face names as TEXT, or None for every face the body
        has. `angle` is the angle `draft` leaves a wall at, so one
        variable can serve both. A face square to the pull leans by 90
        degrees, and a wall parallel to it by none.

        `Value.assertion` answers it: status `"Holds"`; `"Violated"`,
        with a face that falls behind on `short`; or `"NotDecided"`, with
        `holds` None and why on `reason`. Another face may fall behind by
        more than the one told, by up to about a quarter.

        A claim that asks nothing has no verdict. One of no faces is
        refused when the node is inserted (`selection_shape`). One at an
        angle that is not from 0 to below 90 degrees fails its node
        (`least_draft`).

        `angle` is the node's `least_draft` slot, `faces` its `leaning`
        slot and `pull` its `pull` slot, all moved by
        `DocEdit.set_param`."""

_SlotArg: TypeAlias = Var | Formula | WrittenLength | WrittenAngle | Length | Angle | float | int
"""What a slot takes: a variable the document holds (every slot handed
it reads that one variable), a `Formula`, or a value — written, keeping
its unit, or bare (canonical units; a `float` is dimensionless, an `int`
a count). A value or a formula mints the slot's own anonymous variable.
A door whose slot's dimension is fixed takes the one row of it that
measures that dimension, so a bare number at a length slot is a type
error rather than a refusal; `DocEdit.set_param`, whose slot is a
word, takes them all and refuses at the edit door."""
_LengthArg: TypeAlias = Var | Formula | WrittenLength | Length
_AngleArg: TypeAlias = Var | Formula | WrittenAngle | Angle
_ScalarArg: TypeAlias = Var | Formula | float
_CountArg: TypeAlias = Var | Formula | int
_Operand: TypeAlias = NodeId | Var | PoseDef | PickRead
"""What an operand takes: a node, read at its one output (a node with
several, a revolve's body and axis or a split's two halves, refuses
`ambiguous_output`: read its port with `Doc.output(node, port)`), a
variable — an output by `Doc.output`, or a named one — a pose defined
at the seat (`PoseDef`), or one piece of a copy (`Doc.pick`). The slot admits one kind, and a read
of another refuses `slot_var_kind`."""

_PoseRead: TypeAlias = _Operand | RoleRead
"""What a pose seat takes: an operand, or a finer pose read through a
role (`RoleRead`)."""

_BodyArg: TypeAlias = NodeId | Var | IndexedRead
"""What a body seat takes: an operand, or one member of a family
(`xs[i]`, `IndexedRead`)."""

_Entry: TypeAlias = _BodyArg | SplicedRead
"""What one entry of a list takes: a body, or a family less some of its
members (`xs.less(k)`, `SplicedRead`)."""

_SpaceArg: TypeAlias = NodeId | Var
"""What a placement's target takes: a node, read at its space — the
world (`Doc.world`), a `Doc.new_space()`, or a construction, whose body
is born in a space of its own — or a `Space` variable (`Doc.space`)."""

_ConstraintArg: TypeAlias = Mate | MateValue
"""One entry of a bundle written whole: a mate, or a value."""

_BundleArg: TypeAlias = Placed | Sequence[_ConstraintArg]
"""A bundle written whole: a `Placed` (its one constructor, which writes
the constant zero on each freedom left unnamed), or its mates and
values, in order."""

class RoleRead:
    """A finer pose read through a role, at a seat of a coarser kind: a
    frame's `"x"`, `"y"` or `"z"` axis, its `"origin"`, or its `"xy"`,
    `"yz"` or `"zx"` plane; a plane's `"normal"`; an axis's
    `"direction"`; a pivot's `"axis"` or `"point"`; a flag's `"plane"` or
    `"line"`. The role is part of the read, so a frame read through
    its z axis is still the frame's one variable. A role the pose's kind
    does not offer, or one whose projection the seat does not admit,
    refuses at the edit door; another word raises `ValueError`."""

    def __init__(self, of: _Operand, role: str) -> None: ...
    @property
    def role(self) -> str:
        """The role, as its word."""

class Pose2Def:
    """The line a revolve or a screw turns its section about, in the
    section's own coordinates. Every form lies in the profile's plane and has a
    direction."""

    @staticmethod
    def along(piece: Piece) -> Pose2Def:
        """The line along the straight `piece` (`Doc.piece`), through
        its start and the way it is drawn. It follows the piece through
        every edit of the profile. An arc refuses `axis_line` at the
        edit. A piece the profile no longer draws refuses `axis_piece`
        at `evaluate`, and the line is never pointed at another."""
    @staticmethod
    def moved(
        axis: Literal["x", "y"],
        slides: tuple[_LengthArg, _LengthArg] | None = None,
        spin: _AngleArg | None = None,
    ) -> Pose2Def:
        """The profile's `axis` slid by `slides` along x and y and
        turned by `spin` about where it stands, counterclockwise. Each
        number is a slot of the revolve (`axis_slide_x`, `axis_slide_y`,
        `axis_spin`), and one left out is zero."""
    @property
    def kind(self) -> Literal["along", "moved"]: ...
    @property
    def piece(self) -> Piece | None:
        """The piece the line runs along; `None` for a moved axis."""
    @property
    def axis(self) -> Literal["x", "y"] | None:
        """The axis moved; `None` for a line along a piece."""
    @property
    def slides(self) -> tuple[Formula, Formula] | None:
        """The slides along x and y, as written; `None` for a line along
        a piece."""
    @property
    def spin(self) -> Formula | None:
        """The turn, as written; `None` for a line along a piece."""
    def __eq__(self, other: object) -> bool: ...
    def __repr__(self) -> str: ...

class PoseDef:
    """A pose defined where it is read: pass it to an operand that reads
    a pose (a split's `tool`, a profile's frame, a circular rule's
    axis), and the edit door mints the pose variable there. No pose is
    free and none is defined from nothing: each constructor reads
    geometry, moves another pose by a length along or an angle about
    what it reads, or constructs from other poses. No argument is a
    component of a direction."""

    @staticmethod
    def plane(at: _BodyArg, face: str) -> PoseDef:
        """A face read as a plane: its carrier's plane, with the face's
        outward normal. `at` may be one member of a family, `xs[i]`,
        read by the member's own name. A curved face refuses
        `pose_read` at `evaluate`."""
    @staticmethod
    def axis(at: _BodyArg, name: str) -> PoseDef:
        """A cylinder's, a cone's or a torus's axis, a straight edge's
        line, or a circular edge's axis."""
    @staticmethod
    def point(at: _BodyArg, name: str) -> PoseDef:
        """A sphere's, a torus's or a circle's centre, a cone's apex, or
        a vertex's point."""
    @staticmethod
    def flag(at: _BodyArg, face: str, edge: str) -> PoseDef:
        """A flag read off a face and one of its edges: the face's plane,
        the edge's line, and the side of it the face lies on. Two flags
        mated put the edges on one line and lay the faces in one plane,
        looking the same way: a flag mate has no sense, so to stack two
        faces, flip one side,
        `Mate(PoseDef.flag(block, bottom, low), PoseDef.flip(PoseDef.flag(plate, top, front)))`.
        Unflipped, the block stands inside the plate. A curved
        face, a curved edge, an edge of another face, and an edge the
        face lies on both sides of refuse `pose_read` at `evaluate`."""
    @staticmethod
    def cut(pose: _PoseRead, by: _PoseRead) -> PoseDef:
        """A pose cut by one that crosses it: `pose` held whole, and `by`
        read only for what `pose` leaves open.

        - A plane cut by a plane is a flag: the line the two cross in, and
          the side of it behind `by`, where the material of a face read as
          `by` is. The two faces need share no edge. Its `"line"` is the
          axis the two planes meet in,
          `RoleRead(PoseDef.cut(a, b), "line")`.
        - A plane cut by an axis, or an axis cut by a plane, is a pivot on
          the first, at the point where they cross.
        - A flag cut by a plane is a frame: its origin where the flag's
          line crosses the plane, `z` the flag's normal and `x` along its
          line.

        So three faces place a block in a corner, with no value left:
        `cut(cut(bottom, side), front)` mated to the same of the plate's,
        its first plane flipped inside, `cut(cut(flip(top), side), front)`,
        for the two that face each other. A flip of the whole frame is
        another turn, about its x, and stands the block across the line.

        Any other pair refuses `pose_shape` at the edit, and two that do
        not cross refuse `pose_degenerate` at `evaluate`."""
    @staticmethod
    def pivot(at: _BodyArg, name: str) -> PoseDef:
        """A pivot, an axis with a point on it: a circular edge's axis
        and centre, a cone's axis and apex, or a torus's axis and centre.
        Any other carrier refuses `pose_read` at `evaluate`."""
    @staticmethod
    def pivot_at(at: _BodyArg, face: str, vertex: str) -> PoseDef:
        """A pivot read off a flat face and one of its vertices: the axis
        through the vertex along the face's outward normal. A curved face
        and a vertex of another face refuse `pose_read` at `evaluate`."""
    @staticmethod
    def slide(pose: _PoseRead, along: _PoseRead, by: _LengthArg) -> PoseDef:
        """Any pose but a direction slid along a direction,
        or an axis read for its direction, by `by`: its kind kept. A
        standoff is a plane slid along its own normal,
        `PoseDef.slide(p, RoleRead(p, "normal"), by)`."""
    @staticmethod
    def spin(pose: _PoseRead, about: _PoseRead, by: _AngleArg) -> PoseDef:
        """Any pose spun about an axis by `by`, right-handed: its kind
        kept."""
    @staticmethod
    def point_in(
        frame: _Operand, x: _LengthArg, y: _LengthArg, z: _LengthArg
    ) -> PoseDef:
        """The point at `(x, y, z)` in `frame`: its origin slid along its
        x, y and z axes, each by its length."""
    @staticmethod
    def through(axis: _PoseRead, point: _PoseRead) -> PoseDef:
        """The frame through an axis and a point: origin the foot of the
        point on the axis, `z` the axis, `x` towards the point. A point
        on the axis refuses `pose_degenerate` at `evaluate`."""
    @staticmethod
    def flip(pose: _PoseRead) -> PoseDef:
        """The opposite sense of any pose but a point (a flag keeps the
        side its face lies on). A flip of a flip is the pose it flips:
        the edit door normalises it, and a point, which has no sense,
        refuses. A plane, axis, pivot or direction mate holds its own
        sense (`MateSense`), so a flip on such a mate's side, or a
        frame's flip read through a plane or axis it reverses, refuses
        `mate_reversed`; a flag or a frame turned over is a flip on its
        mate's side."""

class Formula:
    """A dimension-checked expression — the recipe's arithmetic, as a
    value.

    `Doc.parse_formula` and the four literal constructors below are the
    doors that build one, and the dimension checker runs at every one
    of them, so an ill-dimensioned tree does not exist to be handed
    around. `Doc.eval` and `Doc.eval_count` are what read its value
    back.

    It is what every dimensioned slot takes —
    `Node.extrude(profile, Formula.written_length(w))` — which is the
    Rust edit's own authored type reaching Python unchanged, lowered
    to the stored `Expr` at the edit door. So one seat takes
    a literal, a literal that remembers its notation, and a parsed
    tree, and a slot is given a number through
    `Formula.literal(25 * mm)` (canonical `0.025 m`) or
    `Formula.length_in(25.0, mm)` (`25 mm`, the notation kept — the one
    call for `Formula.written_length(WrittenLength.in_unit(25.0, mm))`).

    `dimension` says what it measures and is the fact that decides
    which evaluator answers. `text` is the source it reads back as —
    a rendering, not your original string. `params` names the document
    parameters it references, which is what tells you when a value you
    displayed has gone stale.

    An expression nests at most 128 levels along its longest chain
    from the root to a leaf; a constructor that would nest deeper
    refuses (`kind` `"nested_too_deep"`). The operators associate to
    the left, so a flat chain of more than 128 terms refuses, and the
    same terms grouped (`(a + b) + (c + d)`) nest less.

    Unhashable on purpose. Equality is the kernel's `PartialEq`, an
    IEEE comparison of the literals inside, so `0.0` and `-0.0` are
    equal expressions whose bit patterns are not — and no hash
    respects the first without lying about the second."""

    @staticmethod
    def literal(value: Length | Angle | float) -> Formula:
        """A continuous literal in the CANONICAL unit for its
        dimension. The argument's own type is the dimension, so
        `Formula.literal(25 * mm)` is a length and reads back `0.025 m`;
        `Formula.written_length` is the door that keeps the `mm`.

        `LiteralError` for a non-finite value. A count is not
        reachable here — it is exact, and `Formula.count` is its door."""
    @staticmethod
    def written_length(written: WrittenLength) -> Formula:
        """A continuous literal from an AUTHORED length — the value
        and the notation together, so the document reads back `25 mm`
        rather than the canonical `0.025 m`.

        `LiteralError` for a non-finite value, and nothing else: an
        authored length names a length unit, so there is no dimension
        for the notation to disagree with."""
    @staticmethod
    def written_angle(written: WrittenAngle) -> Formula:
        """`Formula.written_length`'s mirror for an authored angle."""
    @staticmethod
    def length_in(value: float, unit: LengthUnit) -> Formula:
        """A length authored as `value` in `unit`, in ONE call —
        exactly `Formula.written_length(WrittenLength.in_unit(value,
        unit))`, with the same stored notation and the same
        `LiteralError` for a non-finite value.

        The spelling for an authored number; `Formula.written_length`
        stays the door for a `WrittenLength` already in hand."""
    @staticmethod
    def angle_in(value: float, unit: AngleUnit) -> Formula:
        """`Formula.length_in`'s mirror — exactly
        `Formula.written_angle(WrittenAngle.in_unit(value, unit))`."""
    @staticmethod
    def count(value: int) -> Formula:
        """An exact integer: a constant inside a formula, and at a
        structural slot's root the count it takes. Total: every integer
        is a count."""
    @staticmethod
    def ratio(num: int, den: int) -> Formula:
        """The exact rational constant `num / den`: a constant inside a
        formula, a written dimensionless value at a slot's root.
        `LiteralError` (`kind` `"constant_out_of_range"`) for a
        denominator that is not positive, or a reduced numerator or
        denominator past 2^53, however wide the int; its `value` is the
        quotient, or the numerator where there is none."""
    @staticmethod
    def turn() -> Formula:
        """One full rotation, the exact angle constant: a right angle is
        `turn / 4`."""
    @staticmethod
    def turn_over(den: int) -> Formula:
        """The exact angle `turn / den`: a right angle is
        `Formula.turn_over(4)`. `LiteralError` (`kind`
        `"constant_out_of_range"`) for a denominator that is not
        positive or is past 2^53, however wide the int; its `value` is
        the denominator, or zero for one no float holds."""
    @staticmethod
    def zero(dimension: str) -> Formula:
        """The constant zero at `dimension` (`"length"`, `"angle"`,
        `"scalar"` or `"count"`): a lone `0`, which writes no value,
        where `0 * mm` is a written length. Another word raises
        `ValueError`."""
    @property
    def dimension(self) -> str:
        """`"length"`, `"angle"`, `"count"` or `"scalar"`."""
    @property
    def text(self) -> str:
        """The source text this reads back as (`unparse`)."""
    @property
    def literal_value(self) -> Optional[float]:
        """The number a lone written value or dimensionless number
        carries, in canonical kernel units, or None for anything else —
        including a count, since handing a count back as a float is
        the implicit promotion the expression language refuses."""
    @property
    def params(self) -> list[VarName]:
        """The variable names this reads, sorted and without
        repeats."""
    def __eq__(self, other: object) -> bool: ...

class Expr:
    """A stored expression — what a document holds once the edit door
    has lowered a `Formula`: every variable it reads, read by id.

    Read-only: a document hands one back (`Doc.definition`), and a
    caller reads it, or writes it into another formula through its
    text. `Doc.unparse` reads one; nothing else takes one, for an edit
    carries a `Formula`. Unhashable, for `Formula`'s reason."""

    @property
    def dimension(self) -> str:
        """`"length"`, `"angle"`, `"count"` or `"scalar"`."""
    @property
    def text(self) -> str:
        """The source text this reads back as, a variable written as
        its full id, `#<ordinal>:<16 hex>`; `Doc.unparse` writes the names a
        document holds."""
    def __eq__(self, other: object) -> bool: ...

class VarName:
    """A document-level parameter name (guide §3.2): one identifier,
    the same name the recipe's expressions reference. NOT an arena
    key.

    A name must be one an expression can read back as this parameter,
    and that IS refused here: text that is blank, padded with
    whitespace, or not exactly one identifier raises `EditError` with
    `variant == "param_name_not_an_identifier"` at this call rather
    than reaching a document."""

    def __init__(self, name: str) -> None: ...
    @property
    def name(self) -> str: ...
    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class Measured:
    """What `Doc.measure` inserted: the measures, one per primitive in
    order, and their outputs in the same order."""

    @property
    def measures(self) -> list[NodeId]: ...
    @property
    def outputs(self) -> list[Var]: ...

class Var:
    """A document variable's identity: the id the document minted it,
    which every expression reading it holds. A rename moves the name
    and keeps this handle; a delete leaves it naming nothing the
    document holds, and the id is never minted again. Read one off
    `Doc.var` or `Doc.vars`."""

    @property
    def hex(self) -> str:
        """The whole id: its mint ordinal, a colon, and its digest as
        sixteen lowercase hex digits — the key a saved file's variable
        table holds it under. (Named for when an id was its hex digest
        alone.)"""
    @property
    def kind(self) -> str | None:
        """What the variable holds, fixed at minting: a scalar's
        dimension word ("length", "angle", "scalar", "count"), a
        pose's ("point", "direction", "axis", "plane", "pivot",
        "flag", "frame"), a profile's line ("axis_line"), a shape's
        ("body", "bodies", "profile", "path"), a space's ("space"), or
        "text" and "font".
        None for a handle read where the document held no such
        variable."""
    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...
    def __getitem__(self, index: _CountArg | tuple[_CountArg, ...]) -> IndexedRead:
        """One member of the family this variable holds, at `index`, one
        count per index of the family."""
    def less(self, *keys: _CountArg | tuple[_CountArg, ...]) -> SplicedRead:
        """The family this variable holds, as one entry of a list: every
        member but those at `keys`. `xs.less()` leaves none out."""

# --- parameter uncertainty and the analysis lane ----------------------
# ERROR-DESIGN E1/E2. A distribution is inert document metadata: it
# feeds no evaluation, no content key and no predicate, and the
# analysis doors below are its ONE interpreter. Offsets are typed
# quantities in the PARAMETER's dimension — the annotation carries no
# dimension of its own, so it borrows the one the parameter declares,
# and a mismatch is a QuantityOpMismatch at the door rather than a
# plausible number later.

_Offset: TypeAlias = Length | Angle | float

class Distribution:
    """A parameter's uncertainty: offsets from its nominal, in its own
    dimension, in one of four forms.

    The differences are CLAIMS, not conveniences. `band` states limits
    and no shape; `uniform` states the same limits and says every
    value between them is equally likely; `normal` states a spread
    with unbounded support; `truncated_normal` restricts a normal to a
    window and renormalizes it. A parameter with NO distribution is
    FIXED — annotation is opt-in, and the analysis never guesses a
    spread nobody stated.

    Every offset in one distribution must be the same dimension, and
    the wrapper remembers which: `Distribution.band(-0.1 * mm, 1 * deg)`
    is a QuantityOpMismatch. Construction also runs the kernel's own E2
    check, so a broken invariant refuses here as `DistributionFault`
    rather than at the edit."""

    @staticmethod
    def band(lo: _Offset, hi: _Offset) -> Distribution:
        """Worst-case limits with NO shape claim: `[lo, hi]` bounds the
        parameter and prices nothing. The mass doors refuse
        (`MeasureUnavailable`) wherever the answer would depend on the
        shape."""

    @staticmethod
    def uniform(lo: _Offset, hi: _Offset) -> Distribution:
        """The same limits a band states, plus the shape claim a band
        withholds — so it answers exactly where the band refuses."""

    @staticmethod
    def normal(sigma: _Offset) -> Distribution:
        """A zero-mean normal, `sigma > 0`, with UNBOUNDED support: the
        analyzed box is the analysis's knob, and what a box leaves out
        is reported as tail mass rather than cut off."""

    @staticmethod
    def truncated_normal(
        sigma: _Offset, lo: _Offset, hi: _Offset
    ) -> Distribution:
        """A normal restricted to `[lo, hi]` and RENORMALIZED, not
        clipped: its own support holds all of its mass, so its tail is
        identically zero."""
    @property
    def kind(self) -> str:
        """`band`, `uniform`, `normal` or `truncated_normal`."""
    @property
    def dimension(self) -> str:
        """The dimension its offsets are in — the parameter's own."""
    @property
    def lo(self) -> Optional[_Offset]:
        """The lower offset, `None` for the unbounded `normal`."""
    @property
    def hi(self) -> Optional[_Offset]:
        """The upper offset, `None` for the unbounded `normal`."""
    @property
    def sigma(self) -> Optional[_Offset]:
        """The UNDERLYING normal's standard deviation, `None` for the
        two forms that state no shape parameter. For a
        `truncated_normal` this is what the form was written with; the
        truncated law's own spread is a derived number and a different
        question."""
    def __eq__(self, other: object) -> bool: ...

    # Equality is IEEE on the offsets and the dimension is part of the
    # value, exactly as it is for FreeVar. No `__hash__`: the kernel's
    # `Distribution` derives `PartialEq` and no `Hash`, and this class
    # mirrors its derives.

DEFAULT_QUANTILE_MASS: Final[float]

class AnalysisPolicy:
    """How a run chooses its analyzed box: request configuration,
    never a global.

    `quantile_mass` is the share of each unbounded parameter's mass the
    box is asked to cover, defaulting to `DEFAULT_QUANTILE_MASS` — the
    ±3σ convention. Moving it moves mass between the analyzed and the
    tail columns; it never moves truth, because the tail is reported
    rather than dropped. Outside `(0, 1)` raises
    `AnalysisPolicyError`."""

    def __init__(self, quantile_mass: Optional[float] = None) -> None: ...
    @property
    def quantile_mass(self) -> float: ...
    def __eq__(self, other: object) -> bool: ...

class AnalyzedParam:
    """One axis of the analyzed box: the parameter's nominal, the
    offset interval the analysis varies it over, and the distribution
    that interval came from.

    A parameter with no tolerance is no axis: the analysis reads it as
    a constant at its nominal (VR8)."""

    @property
    def dimension(self) -> str: ...
    @property
    def nominal(self) -> _Offset: ...
    @property
    def offsets(self) -> tuple[_Offset, _Offset]:
        """The analyzed offsets around the nominal, `(lo, hi)`."""
    @property
    def width(self) -> _Offset: ...
    @property
    def is_fixed(self) -> bool: ...
    @property
    def distribution(self) -> Optional[Distribution]: ...
    def absolute(self) -> tuple[_Offset, _Offset]:
        """The analyzed interval in ABSOLUTE parameter values."""

class AnalyzedBox:
    """One axis per CONTINUOUS document parameter, in name order.
    Derived on request, never stored, never seen by evaluation.

    `Count` parameters are not axes: a structural count is fixed under
    any error analysis."""

    @property
    def names(self) -> list[VarName]: ...
    @property
    def varying(self) -> list[VarName]:
        """The axes that actually vary — the non-degenerate
        dimensions."""
    def get(self, name: VarName) -> Optional[AnalyzedParam]: ...
    def tail_mass(self, name: VarName) -> Optional[float]:
        """What this box's interval for `name` leaves OUTSIDE.

        `None` when the box carries no such axis — a name the
        document does not declare, or a parameter with no tolerance,
        a constant of the analysis (VR8). Raises MeasureUnavailable
        when the axis carries a band whose support escapes the
        interval.

        The three inputs — the name, the distribution and the interval
        — come from ONE axis of one box, so they cannot disagree. The
        kernel's free `tail_mass` takes them as three loose arguments
        and Python has no compile step that would catch a mispairing,
        which is why only this spelling crosses."""
    def box_mass(
        self, name: VarName, lo: _Offset, hi: _Offset
    ) -> Optional[float]:
        """What the axis's distribution puts INSIDE the offset interval
        `(lo, hi)` — the leaf-pricing door.

        The offsets are quantities in the axis's own dimension; another
        dimension is a QuantityOpMismatch. `None` when the box carries
        no such axis — a name the document does not declare, or a
        parameter with no tolerance (VR8). A band raises
        MeasureUnavailable unless the interval covers its whole support
        or misses it entirely."""
    def __len__(self) -> int: ...

def analyzed_box(
    doc: Doc, policy: Optional[AnalysisPolicy] = None
) -> AnalyzedBox:
    """The analyzed box of a document under a policy.

    Per continuous parameter: the bounded support for `band`,
    `uniform` and `truncated_normal`; the symmetric quantile interval
    `±z·sigma` for `normal`; and a width-zero interval at the nominal
    for a parameter with no distribution."""

DEFAULT_SAMPLES: Final[int]
DEFAULT_SEED: Final[int]

class McConfig:
    """How one Monte-Carlo run is configured (ERROR-DESIGN E11.1).

    A knob not given is the kernel's `McConfig::default()`'s — the
    shipped dials, the seed recorded rather than drawn from the clock,
    because an advisory number whose seed is not in the report is a
    number nobody can reproduce. A caller who wants a tail resolved
    further asks for more samples and pays linearly, one full document
    evaluation each.

    `parallel` is a RUNTIME switch, and the property it exists to let
    a caller check is that it changes nothing: each sample is seeded
    from its own index, so the two schedules produce bit-identical
    reports."""

    def __init__(
        self,
        samples: Optional[int] = None,
        seed: Optional[int] = None,
        parallel: Optional[bool] = None,
    ) -> None: ...
    @property
    def samples(self) -> int: ...
    @property
    def seed(self) -> int: ...
    @property
    def parallel(self) -> bool: ...
    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class McMeasure:
    """One measure node's empirical summary — ADVISORY, and not
    reachable without the McReport that carries the label.

    The statistics are over the samples that HAD a value; `unmeasured`
    counts the rest and is never averaged over. A measure that refuses
    at every draw is unmeasured at every draw, which is why the count
    sits beside the statistics rather than behind them."""

    @property
    def node(self) -> NodeId: ...
    @property
    def mean(self) -> float: ...
    @property
    def sigma(self) -> float:
        """The sample standard deviation, the `N - 1` form."""
    @property
    def min(self) -> float: ...
    @property
    def max(self) -> float: ...
    @property
    def measured(self) -> int: ...
    @property
    def unmeasured(self) -> int: ...
    def __eq__(self, other: object) -> bool: ...

class McValue:
    """One asserted value's empirical summary — ADVISORY: the scalar an
    assertion reads (a measure's output, or a formula over outputs such
    as a web), read per sample with its measures bound. The statistics
    are over the samples that HAD a value; `unmeasured` counts the rest
    and is never averaged over."""

    @property
    def var(self) -> Var: ...
    @property
    def mean(self) -> float: ...
    @property
    def sigma(self) -> float:
        """The sample standard deviation, the `N - 1` form."""
    @property
    def min(self) -> float: ...
    @property
    def max(self) -> float: ...
    @property
    def measured(self) -> int: ...
    @property
    def unmeasured(self) -> int: ...
    def __eq__(self, other: object) -> bool: ...

class McAssertion:
    """One assertion node's empirical summary.

    The three counts partition the samples, and `unevaluated` is kept
    OUT of `violation_fraction`: an undecided sample is not a passing
    one, and folding it into either side would invent the verdict
    E10's third state exists to withhold."""

    @property
    def node(self) -> NodeId: ...
    @property
    def holds(self) -> int: ...
    @property
    def violated(self) -> int: ...
    @property
    def unevaluated(self) -> int: ...
    @property
    def violation_fraction(self) -> Optional[float]:
        """`violated / (holds + violated)`, or None when no sample
        decided this assertion."""
    def __eq__(self, other: object) -> bool: ...

class McReport:
    """The E11.1 advisory report: every number an ESTIMATE, with the
    sample count and the seed that produced it at the top.

    It never gates, it is never persisted as an assertion, and it
    never enters the mass accounting. The certified answer covers the
    analyzed box; this one draws from the WHOLE distribution, tail
    included, so it estimates the quantity the certified lane
    deliberately does not."""

    @property
    def samples(self) -> int: ...
    @property
    def seed(self) -> int: ...
    @property
    def measures(self) -> list[McMeasure]:
        """Per measure node, in the document's own node order."""
    @property
    def values(self) -> list[McValue]:
        """Per value an assertion reads, each once, in the order of the
        first assertion reading it."""
    @property
    def assertions(self) -> list[McAssertion]:
        """Per assertion node, in the document's own node order."""
    @property
    def outside_box(self) -> float:
        """The fraction of samples that fell outside the analyzed box
        — the empirical twin of E2's tail term, and the one number
        here a reader can check against the certified side."""
    def render(self) -> str:
        """The human form, with the advisory label and the dials on
        every line that carries an estimate. Each node is spoken from
        the document the run was drawn from, with its label as that
        document held it."""

def monte_carlo(
    doc: Doc, analyzed: AnalyzedBox, config: Optional[McConfig] = None
) -> McReport:
    """Replay the document at `f64` over draws from its own
    distributions, and summarize (ERROR-DESIGN E11.1).

    `analyzed` decides which parameters VARY and which offsets count
    as outside, so the box is the caller's explicit choice rather than
    a default hidden inside the run.

    ADVISORY, and the label is structural: the count and the seed ride
    on the report and on every line `McReport.render` writes. Raises
    McRefusal for a varying parameter carrying a band, a zero-sample
    request, or a document that does not build at its nominal."""

def sample_offset(param: VarName, dist: Distribution, u: float) -> _Offset:
    """The offset `dist` puts at quantile `u` — inverse-transform
    sampling's one door, and the advisory lane's only way to draw a
    parameter value.

    `u` is a uniform draw in `[0, 1)`. The answer is an OFFSET from
    the nominal in the distribution's own dimension, so a Length
    parameter's offset is a Length. It draws from the WHOLE law, never
    from the analyzed box: the tail the box excludes is exactly the
    region the certified answer does not cover. Raises
    MeasureUnavailable for a band, which `param` names."""

class RangeField:
    """The field a certified range is asked about: one document
    parameter, or one slot of one node.

    A slot is boxed through the free variable it reads, so the range is
    that variable's — every slot reading it moves with it — reported
    against the slot it was asked through.

    A value, not a lookup: a parameter written by name is resolved in
    the document each door is handed, and a name that document does
    not hold refuses there (RangeRefusal, `not_a_continuous_param`)."""

    @staticmethod
    def param(var: Var | VarName) -> RangeField:
        """A document parameter, by identity or by name."""
    @staticmethod
    def slot(node: NodeId, slot: str) -> RangeField:
        """One slot of `node`, by the slot's own word (`"distance"`,
        `"radius"`) — the word `Doc.slot` and `DocEdit.set_param`
        take. A word outside the slot alphabet is a ValueError."""
    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class RangeSeed:
    """How far a range search looks, as OFFSETS from the field's
    nominal in the field's own dimension: `lo <= 0 <= hi` with some
    width.

    Constructing one checks only that its two offsets share a
    dimension (QuantityOpMismatch). Whether it brackets the field's
    value is asked where the seed meets a field (RangeRefusal,
    `seed_not_a_bracket`), and a seed written in another dimension
    than the field's is a QuantityOpMismatch there."""

    def __init__(self, lo: _Offset, hi: _Offset) -> None: ...
    @staticmethod
    def symmetric(w: _Offset) -> RangeSeed:
        """The symmetric seed `[-w, w]`."""
    @staticmethod
    def of(doc: Doc, field: RangeField) -> RangeSeed:
        """The seed the kernel chooses for `field`: from zero to twice
        its current value, and `±1` for a field at zero. What every
        range door searches when it is handed no seed. Raises
        RangeRefusal for a field with no axis."""
    @property
    def lo(self) -> _Offset: ...
    @property
    def hi(self) -> _Offset: ...
    @property
    def dimension(self) -> str: ...
    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class Admission:
    """What `admit_range` resolved a request to."""

    @property
    def axis(self) -> Var:
        """The free variable the field is boxed through: the parameter
        itself, or the variable the slot reads."""
    @property
    def nominal(self) -> _Offset:
        """The field's value in the document."""
    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class ProvenDifferent:
    """A point at which the document is proven NOT the nominal's
    build: the near edge of the nearest interval the search decided
    definitely otherwise."""

    @property
    def at(self) -> _Offset:
        """The point, as an offset from the field's nominal."""
    @property
    def kind(self) -> str:
        """`"standing_change"` — a node that built does not, or the
        reverse — or `"builds_differently"`: every node stands as it
        did and a recorded decision goes the other way, which is the
        boundary of the CERTIFICATE and not of validity."""
    @property
    def node(self) -> Optional[NodeId]:
        """The first node whose standing changed; `None` for
        `"builds_differently"`."""

class NotDecided:
    """Ground a range search did not decide, outward from `past`.

    Not a bound, and never to be shown as one: nothing here says the
    document is valid past `past`, or that it is not."""

    @property
    def past(self) -> _Offset:
        """The offset the undecided ground starts at: the proven
        frontier."""
    @property
    def reason(self) -> str:
        """Why the side is undecided at its frontier: `"unfinished"`
        (the search still had work here when it stopped), `"stalled"`
        (halvings past the proof's last move decided nothing), `"budget"`
        (the search's own bound on halving a side, `max_depth`), or the
        driver's own reason for the frontier interval:
        `"resolution"` (the interval has no midpoint on the float grid,
        so no budget moves it), `"sliver_terminal"`,
        `"reads_no_variable"` (the deciding node does not read the
        field, so no halving settles it), `"parted"`
        (the replay's decisions part from the current build's with none
        answered the other way), `"flip_crossing"` (a flip at the current
        value: never a difference), `"bifurcation"` or `"infeasible"`."""
    @property
    def replays(self) -> Optional[int]:
        """The replays the search had taken, for `"unfinished"`: budget
        spent, not a cap."""
    @property
    def width(self) -> Optional[_Offset]:
        """The width of the interval that last moved the proof, for
        `"stalled"`."""
    @property
    def budget(self) -> Optional[str]:
        """Which bound a `"budget"` ran out of, `"depth"` (the
        halvings one side may take), and `None` for another reason."""
    @property
    def predicate(self) -> Optional[str]:
        """The predicate a `"sliver_terminal"` could not decide."""
    @property
    def more_time_helps(self) -> bool:
        """Whether more replays can change this side's answer: only
        `"unfinished"` answers yes. A larger `max_depth` can move a
        `"depth"` budget; more replays cannot."""

class RangeSide:
    """One side of a certified range.

    `proven_to` is the far end of the proven interval on this side.
    Between it and a point proven `different` lies ground the search
    did NOT decide (`not_decided`), which is never valid by default.

    `reached_seed_end` and `different` say how the side ends, and both
    are empty exactly when the side is undecided with nothing proven
    different beyond; `not_decided` is `None` exactly when the proven
    interval reaches the seed's end, or runs up to the point proven
    different."""

    @property
    def proven_to(self) -> _Offset:
        """The far end of the proven interval, as an offset: zero when
        nothing is proven."""
    @property
    def reached_seed_end(self) -> bool:
        """Whether everything from the current value to the seed's end
        is proven. Never a claim about values outside the seed, which
        were not replayed."""
    @property
    def different(self) -> Optional[ProvenDifferent]: ...
    @property
    def not_decided(self) -> Optional[NotDecided]: ...

class CertifiedRange:
    """A range search's answer: a proven interval around the field's
    current value, and one RangeSide per direction.

    A CONDITIONAL answer that carries its condition: `pinned` are the
    parameters held at their nominals for the whole certificate."""

    @property
    def field(self) -> RangeField: ...
    @property
    def nominal(self) -> _Offset:
        """The field's value in the document: the origin every offset
        here is measured from."""
    @property
    def seed(self) -> RangeSeed:
        """How far the search looked."""
    @property
    def pinned(self) -> list[Var]:
        """The parameters whose declared distribution the search
        cleared, in declaration order; empty means the document
        declared no other spread. By identity, because a parameter
        carrying a spread need not be named; `Doc.var_name` speaks a
        handle."""
    @property
    def steps(self) -> int:
        """How many replays this answer is the answer after."""
    @property
    def lo(self) -> RangeSide: ...
    @property
    def hi(self) -> RangeSide: ...
    @property
    def proven_offsets(self) -> tuple[_Offset, _Offset]:
        """The proven interval as offsets: every value in it builds
        exactly what the nominal built, with `pinned` at their
        nominals. Both zero when nothing is proven."""
    @property
    def proven_interval(self) -> tuple[_Offset, _Offset]:
        """The proven interval in ABSOLUTE field values. The proof is
        over the offsets; this sum rounds."""
    @property
    def nothing_proven(self) -> bool: ...
    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class RangeSearch:
    """The stepped search for a certified range: over which interval
    around a field's current value the document is PROVABLY the same
    build.

    Constructing one admits the request and builds the document once,
    at its nominal; `step` replays ONE interval; `answer` can be read
    after any step and is a function of the request and the number of
    steps taken, so stopping keeps what was proven and a later `step`
    continues it. The search works only where its answer can still
    move, and takes the two sides level by level together.

    `seed` is the kernel's own (`RangeSeed.of`) where none is handed.
    `max_depth` is how many times one side may be halved, and defaults
    to what the seed needs to reach a width a curved field certifies
    at. `max_replays` bounds how many intervals the search will ever
    replay and defaults to no bound: the loop calling `step` is the
    budget. `resolver` is how a document that instantiates parts
    reaches them, as `evaluate` takes it. `cancel` stops the nominal
    build; each `step` takes its own.

    Raises RangeRefusal: the request's own refusals before any
    geometry runs, then a nominal that does not build or was
    stopped."""

    def __init__(
        self,
        doc: Doc,
        field: RangeField,
        seed: Optional[RangeSeed] = None,
        *,
        max_depth: Optional[int] = None,
        max_replays: Optional[int] = None,
        resolver: Optional[Workspace] = None,
        cancel: Optional[CancelToken] = None,
    ) -> None: ...
    def step(self, *, cancel: Optional[CancelToken] = None) -> str:
        """One replay. `"advanced"` when an interval was replayed,
        `"finished"` when nothing was — the search has no work left
        that could change its answer, or `max_replays` is spent — and
        `"stopped"` when the replay stopped short (`cancel`) and
        decided nothing; a later `step` continues the search."""
    @property
    def steps(self) -> int:
        """How many intervals have been replayed."""
    def answer(self) -> CertifiedRange:
        """The answer after the steps taken so far."""

def admit_range(
    doc: Doc,
    field: RangeField,
    seed: Optional[RangeSeed] = None,
    *,
    built: Optional[Evaluation] = None,
) -> Admission:
    """Whether a certified range can be searched at all, decided with
    no geometry run.

    `built` is the caller's finished evaluation of this same document,
    where it holds one: a node that did not build there, or left a
    question that no reading answers, refuses as the nominal build
    would (`witness_does_not_build`) without building it
    again. An evaluation of another document is a ValueError.

    Raises RangeRefusal: a seed that does not bracket the field's
    value, then a field with no axis."""

def certified_range(
    doc: Doc,
    field: RangeField,
    seed: Optional[RangeSeed] = None,
    *,
    max_replays: int,
    max_depth: Optional[int] = None,
    resolver: Optional[Workspace] = None,
    cancel: Optional[CancelToken] = None,
) -> CertifiedRange:
    """The certified range of one field: a RangeSearch stepped until
    it finishes, `max_replays` is spent, or `cancel` stops it.

    `max_replays` is required: a replay is a document evaluation at
    the certified scalar, and a field that certifies only near the
    tolerance never finishes a wide seed, so no count this door could
    choose is one a caller should wait for. `max_depth` defaults as on
    RangeSearch. A stop after the nominal build keeps what was proven
    and is not a refusal. Raises RangeRefusal as RangeSearch does."""

DEFINITION_NODE_BOUND: Final[int]
"""The most expression nodes a variable's expansion through the
definitions it reads may hold: a definition past it refuses
`definition_too_large`, whose `count` is the expansion's size."""

class Recognised:
    """A placement read back as the pattern it is (`Doc.recognise`): a
    row (`kind == "linear"`, its `steps`), a grid (`kind == "grid"`,
    `steps` along `index` and `inner_steps` along `inner_index`) or a
    ring (`kind == "circular"`, its `step`), under `index`."""

    @property
    def kind(self) -> Literal["linear", "grid", "circular"]: ...
    @property
    def index(self) -> Var:
        """The index: a grid's outer."""
    @property
    def inner_index(self) -> Var | None:
        """A grid's inner index; None for a row or a ring."""
    @property
    def steps(self) -> list[tuple[Literal["x", "y", "z"] | Var | RoleRead, Formula]]:
        """A row's slides, or a grid's along its outer index, each axis
        and its pitch per member; empty for a ring."""
    @property
    def inner_steps(self) -> list[tuple[Literal["x", "y", "z"] | Var | RoleRead, Formula]]:
        """A grid's slides along its inner index; empty for a row or a
        ring."""
    @property
    def step(self) -> Formula | None:
        """A ring's turn per member; None for a row."""
    def __repr__(self) -> str: ...

class ThreadTable:
    """A table of threads: what its numbers were taken from, and its rows,
    each a thread's name, its nominal diameter and its pitch. Raises
    `EditError` for no source (`thread_table_no_source`), a name that is
    empty or has a space around it (`thread_table_name`), two rows of one
    name (`thread_table_twice`), or a length that is not positive
    (`thread_table_not_positive`)."""

    def __init__(
        self, source: str, rows: Sequence[tuple[str, WrittenLength, WrittenLength]]
    ) -> None: ...
    @staticmethod
    def iso_metric_coarse() -> ThreadTable:
        """The ISO metric coarse threads, M1.6 to M24 (60 degrees)."""
    @property
    def source(self) -> str: ...
    @property
    def rows(self) -> list[tuple[str, WrittenLength, WrittenLength]]:
        """Its rows, in the order written: name, diameter, pitch."""
    def __eq__(self, other: object) -> bool: ...
    def __repr__(self) -> str: ...

class ThreadSize:
    """A thread's size as a document holds it (`Doc.thread_size`): a row
    of its table by `name`, or a `diameter` and a `pitch` written out."""

    @property
    def table(self) -> Var:
        """The table that it is a size of."""
    @property
    def name(self) -> str | None:
        """The row's name, or None for a size written out."""
    @property
    def diameter(self) -> Expr | None:
        """The written diameter, or None for a row, whose diameter the
        table holds."""
    @property
    def pitch(self) -> Expr | None:
        """The written pitch, or None for a row."""
    def __repr__(self) -> str: ...

class VarDecl:
    """A variable's definition as an edit carries it: a free value, a
    `Formula` over other variables, which the edit door lowers (its
    names resolved against the document's) and stores, or an index."""

    @staticmethod
    def free(value: FreeVar) -> VarDecl:
        """A free variable holding `value`."""
    @staticmethod
    def defined(expr: Formula) -> VarDecl:
        """A variable defined by `expr`, of `expr`'s dimension: its
        value is `expr`'s, re-evaluated whenever a variable it reads
        moves, and it takes no value, unit or distribution of its
        own."""
    @staticmethod
    def index(count: _CountArg, after: Optional[Var | VarName] = None) -> VarDecl:
        """An INDEX `k = index(count)` (D10 `[repetition]`): a count
        taking each value `0 .. count`, so a placement whose values read
        it is a family of `count` members. `after` names the index this
        one comes after in one binder (a grid's first); an index after
        none opens a binder of its own. `Doc.each((m, n), …)` writes such
        a binder as one action; this is its edit-by-edit spelling.
        `declare_var` refuses a count of another dimension, an `after`
        that is no index, or one another index already comes after
        (`index`); one node reading the indices of two binders refuses
        `two_binders`."""
    @staticmethod
    def source(body: _BodyArg) -> VarDecl:
        """A SOURCE `bracket = B` (VARIABLES VR4): a body variable defined
        as a read of `body` (a node, a port, a member `op[i]`, a pick or
        another source), which placements read their body through.
        Declared under a name, several placements share it
        (`Doc.place(bracket, …)`); redefining it re-points every placement
        reading it."""
    @staticmethod
    def threads(table: ThreadTable) -> VarDecl:
        """A TABLE OF THREADS (`[variables.threads]`), whose rows the
        sizes that `thread_size` writes refer to."""
    @overload
    @staticmethod
    def thread_size(
        table: Var | VarName, name: str, *, diameter: None = None, pitch: None = None
    ) -> VarDecl:
        """A THREAD'S SIZE: the row `name` of the table `table`, or a
        `diameter` and a `pitch` written out. A formula reads its lengths
        as `screw.diameter` and `screw.pitch`, so M6 becomes M8 by one
        `define_var`. A name that the table does not have refuses where
        the size is read (`EvalError`, `no_thread`), and so does a
        diameter or a pitch of zero or less
        (`thread_length_not_positive`). One that is no length refuses
        here in the edit."""
    @overload
    @staticmethod
    def thread_size(
        table: Var | VarName,
        name: None = None,
        *,
        diameter: _LengthArg,
        pitch: _LengthArg,
    ) -> VarDecl: ...
    @property
    def expr(self) -> Formula | None:
        """The defining expression, or None for any other declaration
        than `defined`."""
    @property
    def value(self) -> FreeVar | None:
        """The free value, or None for a defined variable or an index."""
    @property
    def count(self) -> Formula | None:
        """An index's count, or None for any other declaration."""
    @property
    def after(self) -> Formula | None:
        """The index an index comes after in its binder, read as a
        count, or None for a binder's first index."""
    def __repr__(self) -> str: ...

class FreeVar:
    """A named parameter's declared dimension and exact stored value
    (guide §3.2): what `DocEdit.declare_var` writes. Continuous
    values arrive as typed quantities, so the dimension rides the
    constructor. A non-finite value is refused typed at `Doc.apply`
    (`non_finite_var`), not pre-checked here.

    The three continuous constructors take an optional `distribution`
    (ERROR-DESIGN E1/E2) whose offsets must be in the dimension the
    constructor declares — a mismatch is a QuantityOpMismatch. `count`
    takes none and cannot: a structural count is fixed under any error
    analysis."""

    @staticmethod
    def length(
        value: Length, distribution: Optional[Distribution] = None
    ) -> FreeVar: ...
    @staticmethod
    def angle(
        value: Angle, distribution: Optional[Distribution] = None
    ) -> FreeVar: ...
    @staticmethod
    def written_length(value: WrittenLength) -> FreeVar:
        """A Length parameter that REMEMBERS its notation — `25 mm`
        stays `mm` in the document and in the file, where `length`
        records the canonical metre row.

        No `distribution=`: the kernel's own notation door carries no
        annotation, so neither does this. Annotate a parameter declared
        here with `DocEdit.set_var_distribution`, which carries
        the notation forward; `length` takes both at once and records
        the canonical metre row."""

    @staticmethod
    def written_angle(value: WrittenAngle) -> FreeVar:
        """An Angle parameter that remembers its notation."""

    @staticmethod
    def scalar(
        value: float, distribution: Optional[Distribution] = None
    ) -> FreeVar: ...
    @staticmethod
    def count(value: int) -> FreeVar: ...
    @property
    def dimension(self) -> str: ...
    @property
    def unit(self) -> Optional[str]:
        """The notation this was authored in, as the unit's own symbol
        — `"mm"`, `"deg"`, `"m"`. A Scalar names the dimensionless row,
        whose symbol is empty; a Count answers None, having no notation
        to carry."""
    @property
    def distribution(self) -> Optional[Distribution]:
        """The parameter's uncertainty, or `None` if it declared none —
        carrying the parameter's own dimension, which is where an
        annotation's dimension lives."""
    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

    # Equality mirrors Rust's `PartialEq` — the IEEE comparison of the
    # stored value, NOT `FreeVar::bit_eq`'s. So the two spellings of
    # zero are the same parameter, and the hash folds `-0.0` to match.

class FreeValue:
    """The VALUE half of a document parameter: what
    `DocEdit.set_var_value` writes into an ALREADY-DECLARED one.

    The safe "just change the number" spelling. It carries no
    declaration, so it cannot replace one — the parameter keeps its
    dimension and any distribution a file gave it."""

    @staticmethod
    def length(value: Length) -> FreeValue: ...
    @staticmethod
    def angle(value: Angle) -> FreeValue: ...
    @staticmethod
    def scalar(value: float) -> FreeValue: ...
    @staticmethod
    def count(value: int) -> FreeValue: ...
    def __eq__(self, other: object) -> bool: ...

class DocEdit:
    """A single edit — the one edit vocabulary the GUI, the bindings and
    headless tests all speak."""

    @staticmethod
    def insert_node(node: Node) -> DocEdit: ...
    @staticmethod
    def delete_node(id: NodeId) -> DocEdit: ...
    @staticmethod
    def set_label(node: NodeId, label: Optional[str]) -> DocEdit:
        """Set or clear a node's label: `label` replaces the label the
        node has, `None` clears it. A label is document data beside the
        node — not unique, never identity — so the edit recomputes
        nothing; it does move the content pin, as a recolour does.

        Raises EditError at this call for a text that is not a label
        (`label_blank`, `label_line_break`, `label_control_character`,
        `label_direction_control`), and at `apply` for a node the
        document does not hold (`unknown_node`) or an edit that would
        leave the label as it is (`label_unchanged`)."""
    @staticmethod
    def set_bound_shape(
        node: NodeId, shape: Literal["at_least", "at_most", "equal", "within"]
    ) -> DocEdit:
        """Write how an assertion bounds what it checks. A value claim
        takes the relation and keeps its bound. A clearance keeps each
        end both shapes hold, `"equal"` being both ends at its one
        bound: made a band it reads that bound at both ends, and a band
        made `"equal"` keeps its low end. An end it gains is written at
        `0`, and an end it drops goes, reported `bound_dropped` where it
        read a named variable.

        Raises ValueError at this call for another word, and EditError
        at `apply` for a node the document does not hold
        (`unknown_node`) or one that cannot take the shape
        (`bound_shape`: `not_an_assertion`, `band_over_value`,
        `unchanged`: the shape it already has)."""
    @staticmethod
    def set_members(node: NodeId, members: Sequence[_Entry] | _Operand | SplicedRead) -> DocEdit:
        """Replace a node's whole LIST input — a `Node.union`'s or a
        `Node.intersect`'s members, a `Node.subtract`'s tools, a
        `Node.loft`'s sections — with the
        list stated in full. `members` takes `Node.union`'s shape: a
        sequence of operands, `xs.less(k)` among them for a family less
        a member, or one operand reading a family whole.

        The one edit that changes a live node's inputs: no positional
        spelling and no per-entry arm, so nothing is inferred about
        which old entry survived. Dropping a member is this edit
        without it plus `delete_node` of the orphan.

        Every input check `Doc.insert` makes is remade of the
        REWRITTEN node — `unresolved_input`, `slot_var_kind` (a family
        written bare beside other reads, where `xs.less()` lists its
        members), `would_cycle`. Any count is a list:
        one member, or none, is a union or intersect still. A loft's
        sections are spelled one read each, so a family there refuses
        `loft_sections_spelled`, a count other than the loft's sections
        refuses `loft_section_count` (each section keeps its station;
        `set_loft_sections` adds or drops one), and a node carrying no
        list refuses `set_members_on_non_list`."""

    @staticmethod
    def set_drawn_on(
        node: NodeId, frame: _Operand | None, traced: Sequence[_Operand] | None = None
    ) -> DocEdit:
        """Put a live profile on a frame, or take it off one: the frame
        it is drawn on (a datum, or a `PoseDef` such as a face's chart)
        and the faces it traces, written whole; `frame` `None` makes it
        free. Every reader of the profile moves with it.
        `DocEdit.set_param` at its `frame` slot re-points the frame alone.

        Every check `Doc.insert` makes of a profile is remade of the
        rewritten one: `slot_var_kind`, `would_cycle` for a frame that
        reads the profile, `reads_its_reader` for one that reads it through
        a space read by name, `profile_program_refused` for a step reading a
        trace the new frame and list do not hold (any trace, drawn free).
        A node that is no profile refuses
        `set_drawn_on_non_profile`. Raises `ValueError` for faces traced
        with no frame."""

    @staticmethod
    def set_shell_open(node: NodeId, target: _BodyArg, open: Opening | None) -> DocEdit:
        """Write what a live shell opens, whole: the body hollowed and the
        `Opening`, or `None` for a closed shell, as `Node.shell` takes
        them. The edit that changes how the walls end beside the open
        faces, opens a closed shell, or closes an opened one; the
        thickness is kept. Every check `Doc.insert` makes of a shell is
        remade. A node that is no shell refuses
        `set_shell_open_on_non_shell`."""

    @staticmethod
    def set_loft_sections(
        node: NodeId,
        first: tuple[_Operand, SectionId | None],
        then: Sequence[tuple[_Operand, Sequence[StationMove], SectionId | None]],
        matching: LoftMatch,
    ) -> DocEdit:
        """Write a `Node.loft`'s sections whole, each with its station:
        `first` as `(profile, keep)`, then each later section as
        `(profile, station, keep)`, `Node.loft`'s own shape with each
        section's `keep` last. The edit that adds, drops or reorders a
        loft's sections, and that writes its match; the degree is kept.

        It admits a loft exactly where `Doc.insert` would, through the
        same kernel checks: `slot_var_kind` for a section that is not a
        profile, `slot_dimension_mismatch` for a station move of the
        wrong dimension, `loft_shape` (`fault`: `too_few_sections`,
        `empty_station`, `strut_ends`, `strut_piece`,
        `strut_undrawn`). A station or degree its values make degenerate
        is admitted and refused at evaluation. A node that is not a
        loft refuses `set_loft_sections_on_non_loft`.

        Each section's `keep` is the `SectionId` of the old section it
        keeps (`Doc.section_ids`), or `None` for one it adds; it is part
        of the tuple, so none is left out by omission. A loft's walls,
        seams and rings are named by their sections' ids, so a kept
        section's names survive the edit. Refuses `section_ids_refused`
        (`inner_variant`: `not_this_lofts`, `repeated`) for a `keep`
        this loft does not hold, or one kept twice. A strut of
        `matching` keeps its id the same way, refusing
        `strut_ids_refused`."""

    @staticmethod
    def set_param(
        node: NodeId, slot: str, value: _SlotArg | _PoseRead | IndexedRead | Pose2Def
    ) -> DocEdit:
        """Replace a CONTINUOUS slot's expression on a live node — an
        extrude's `distance`, a fillet's `radius`, a revolve's
        `revolve_angle`, an assertion's `bound` — after the constructor that minted it.

        The constructors take numbers, so a node arrives with its
        slots holding literals. This moves one afterwards, and puts an
        EXPRESSION there: `Doc.parse_formula("plate_t * 2")` drives the
        slot from a document parameter, as `bind_v_degree_param` drives a
        structural one.

        The slot is named by its WORD — the same word `EditError.slot`
        answers in, so a refusal is an address to retry at. A word
        outside the alphabet is a `ValueError` at the boundary.
        Structural slots (`count`, `instance`, `v_degree`,
        `stations`) refuse `structural_slot_needs_structural_edit`
        here; the `bind_*_param` trio is where they are edited.

        An operand is a slot too: at an operand's word (`profile`,
        `target`, `from`, `source`, ...) the value is the read that the
        node's constructor takes there: a `NodeId`, read at
        its output in that seat, a `Var`, a `PoseDef`, a `RoleRead`, a
        `PickRead` or a member `xs[i]`. The node reads it from then on,
        in place of what it read, the role and the indices of that read
        included. The names that a blend's `selection`, a shell's `open`
        and a draft's `walls` take in their constructors are not taken
        here. The word `tool` is a split's plane. A placement's target is the
        word `target_space`: re-targeting it is admitted, and a read it
        leaves across two spaces is reported (`stranded_space`) and
        refuses `space_mismatch` at evaluation. A loft's `section`, a
        union's or an intersect's `member` and a subtract's `cut` carry a
        position the word does not; `set_members` writes those lists
        whole. The line a
        revolve turns about is the word `axis_line`, and its value a
        `Pose2Def`.

        Refuses typed: `unknown_node`, `unknown_slot` naming the slot
        the node lacks, `slot_dimension_mismatch` carrying what the
        slot takes and the offered dimension (an expression at an
        operand among them), `assertion_dimension` for a `bound` of
        another dimension than its value, and `slot_unknown_var_name` /
        `slot_var_kind` for a read the slot does not take; at an
        operand also `operand_unresolved`, `ambiguous_output`,
        `defines_nothing` and `would_cycle`."""

    @staticmethod
    def set_tolerance(eps: float) -> DocEdit: ...
    @staticmethod
    def declare_var(name: VarName, value: FreeVar | Formula | VarDecl) -> DocEdit:
        """Declare a variable: mint its id and hold `name` beside it.

        Refuses typed on a name the document already holds
        (`var_name_taken`), and on a broken annotation:
        `invalid_distribution` for an E2 invariant,
        `non_finite_var` for a NaN or infinite nominal or
        offset.

        A `Formula` (or `VarDecl.defined`) declares a DEFINED variable,
        whose value is the expression's over the variables it reads. It
        refuses `definition_unknown_var_name`,
        `definition_unresolved_var` and `definition_var_kind` for a read
        the document does not answer, `definition_cycle` for one that
        reads the variable back, and `definition_too_large` for an
        expansion past the bound."""
    @staticmethod
    def define_var(var: Var | VarName, value: FreeVar | Formula | VarDecl) -> DocEdit:
        """Replace a variable's definition, keeping its identity, its
        name and its kind. A `Formula` (or `VarDecl.defined`) makes it a
        defined variable; a `FreeVar` makes it free again.

        The whole definition is replaced, so a `FreeVar` rebuilt from
        a dimension and a number has no distribution and the annotation
        the old one carried is gone. `Doc.params` reads a definition
        back and `FreeVar.length(value, distribution)` restates it —
        but moving a NUMBER is `set_var_value`'s job, because that door
        cannot drop what it never takes.

        Refuses typed on a name the document does not hold
        (`unknown_var`), on a definition of another kind
        (`var_kind_fixed` — a kind is fixed when a variable is
        declared), and on `declare_var`'s annotation and definition
        faults."""
    @staticmethod
    def set_var_value(var: Var | VarName, value: FreeValue) -> DocEdit:
        """Write a new VALUE into a declared variable, keeping its
        definition — dimension and distribution alike.

        Prefer this over `define_var` to move a number: that one
        replaces the whole definition, so rebuilding a `FreeVar` to
        move a number DELETES any distribution the variable carried,
        with no refusal. Refuses typed on an undeclared name
        (`unknown_var`) and on a kind mismatch
        (`var_value_kind_mismatch`)."""
    @staticmethod
    def set_var_unit(var: Var | VarName, unit: LengthUnit | AngleUnit) -> DocEdit:
        """Write a new NOTATION onto a declared variable, keeping its
        definition — dimension, exact value and distribution alike.

        `set_var_value`'s mirror over the other field of the same
        definition, and preferable over `define_var` for the same
        reason. A notation change is not a redefinition — the display
        unit is presentation metadata, excluded from `FreeVar.bit_eq`.

        The unit is one of the typed unit objects (`mm`, `deg`, ...),
        so an off-table notation is a `TypeError` here rather than a
        kernel refusal; a `Scalar` variable has only the dimensionless
        row and needs no door. Refuses typed on an undeclared name
        (`unknown_var`), on a `Count`
        (`var_count_has_no_unit`) and on a unit that does not
        measure the declared dimension (`var_unit_mismatch`)."""
    @staticmethod
    def set_var_distribution(
        var: Var | VarName, distribution: Distribution | None
    ) -> DocEdit:
        """Write an E1/E2 ANNOTATION onto a declared variable, keeping
        its definition — dimension, exact value and notation alike.

        The third of the carry-forward doors, one per field of the
        definition, and preferable over `define_var` for its siblings'
        reason: the annotated authoring spelling writes the CANONICAL
        notation, so annotating through a whole definition re-spells a
        variable authored in millimetres.

        `None` CLEARS the annotation, through this same door: the field
        is optional and "no annotation" is a value of the definition,
        not a row removed from a map.

        The distribution's own dimension is not checked here: a kernel
        distribution is dimension-free offsets, so the `dim` this value
        carries is dropped at the door, as `set_var_value` drops its
        quantity's (LIB's
        `doc-param-edit-doors-drop-the-python-dimension`).

        Refuses typed on an undeclared name (`unknown_var`), on a
        `Count` (`var_count_has_no_distribution` — a count takes
        no annotation, for the reason `FreeVar.count` gives) and on a
        broken E2 invariant (`invalid_distribution`,
        `non_finite_var`)."""
    @staticmethod
    def set_constraints(placement: NodeId, constraints: _BundleArg) -> DocEdit:
        """Write `constraints` as `placement`'s bundle, in place of the
        one it holds, each id minted by the edit (`Doc.set_constraints`
        answers their addresses). Written whole, as `Doc.place`'s bundle
        is: a `Placed`, or `Mate`s and `MateValue`s. Refuses
        typed on `EditError`: `constraint_on_non_placement`,
        `mate_refused` with the door's fault (`mate_unpinned` for a
        bundle that leaves a freedom unwritten), and `space_mismatch`
        for a mate whose `to` is outside the placement's target."""

    @staticmethod
    def add_constraint(placement: NodeId, mate: Mate) -> DocEdit:
        """Add `mate` to `placement`'s bundle, the bundle written whole
        again with it by `Placed`'s rule: the values the mates still
        leave kept, the rest of the freedoms they leave written `0`. The
        constraint's id is minted by the edit (`Doc.constrain` answers
        its address). Refuses typed on `EditError`:
        `constraint_on_non_placement` (the node holds no bundle), and
        `mate_refused` with the door's fault — `mate_not_on_the_copy`,
        `mate_kinds_differ`, `mate_overconstrained` where the other
        mates already fix what it fixes."""

    @staticmethod
    def remove_constraint(mate: MateRef) -> DocEdit:
        """Remove the constraint `mate` addresses from its placement's
        bundle, the bundle written whole again without it by `Placed`'s
        rule: each value the remaining mates leave kept, each freedom
        they leave that no value sets written `0`, so the copy stays
        pinned (`Doc.remove_mate` answers the values it wrote). Refuses
        typed on `EditError`: `constraint_on_non_placement` and
        `unknown_constraint` (the bundle holds no such id)."""

    @staticmethod
    def update_reference(node: NodeId, new_pin: ContentPin) -> DocEdit:
        """Move ONE instance's pin to a new version of the same
        document. The id does not move.

        The new pin is RECIPE DATA, not a resolution: `apply` has no
        resolver and no store, so a pin naming content that does not
        exist is accepted here and refused at EVALUATION. Checking at
        the edit door would make the edit's meaning depend on which
        store was mounted when it was recorded — which is exactly what
        a recorded, replayable log must not carry.

        Refuses `update_on_non_instance`, and `pin_unchanged` when the
        site already names that version."""

    @overload
    @staticmethod
    def set_program(
        node: NodeId,
        outline: ClosedLoop,
        keep: list[dict[AuthoredStep, StepId]],
    ) -> DocEdit: ...
    @overload
    @staticmethod
    def set_program(
        node: NodeId,
        outline: OpenPath,
        keep: list[dict[AuthoredStep, StepId]],
    ) -> DocEdit: ...
    @overload
    @staticmethod
    def set_program(
        node: NodeId,
        outline: list[ClosedLoop],
        keep: list[dict[AuthoredStep, StepId]],
    ) -> DocEdit:
        """Replace a live profile's PROGRAM whole — its loops, their
        verbs, order and count, arc modes and targets — as one
        edit. The plane is not carried and does not move.

        `outline` is the description `Node.profile` takes — one closed
        loop, or `[outer, hole, hole]` — read through the same door.
        `keep` is one dict per new loop in that order, mapping the
        handle of a step of that loop's NEW program (the `.step` its
        verb returned) to the `StepId` of the old step it keeps
        (`Doc.step` reads them). A step no entry names is new and the
        door mints it; a loop that keeps nothing is `{}`. The editor that
        reshaped the program knows which leg it inserted; the door is
        told, never guesses. A handle that is not a step of its loop's
        new program raises `StepHandleError` `handle_off_program`, and
        an old id kept twice refuses `step_ids_refused` with
        `inner_variant` `repeated`.

        A name on a profile piece spells its step's id, so a name on a
        kept step keeps denoting its piece wherever the new program
        draws it and is not touched. A step the new program does not
        keep takes its id with it: every name on it — a fillet's
        selection, a shell's mouth, a derived frame's face, a paint —
        keeps its spelling, resolves to nothing, and is reported
        `strand` or `stranded_appearance` on `Doc.last_maintenance`
        until `rebind` repairs it. So is a name on a kept step's piece
        the new program stops drawing, as a fillet inserted before a
        leg takes the leg's segment.

        Refuses `step_ids_refused` before the program is replayed
        (`inner_variant`: `loop_count`, `shape`, `not_this_profiles`,
        or `repeated`; `not_minted`, an id the log lacks, is the load
        door's word for the same family),
        `set_program_on_non_profile`, and then everything an insert
        refuses of a profile: `slot_unknown_var_name` and its
        siblings over every argument, `profile_program_refused` for a program
        that is no path's on a path node, a `circle_split` of fewer than
        two arcs, and a trace the profile does not hold. The order of a
        chain's steps is not judged here: a program that does not
        follow, close, replay or validate is held, and refuses at
        `evaluate`."""

    @staticmethod
    def rebind(from_name: str, to_name: str, body: Var | None = None) -> DocEdit:
        """Repair a stored name, addressed by body and name: with `body`
        (`Doc.output(node)`), rewrite every selection of that body that
        names `from_name` EXACTLY to name `to_name`; with no body, every
        site no selection holds (a mate's heads, an appearance key).

        THE name repair, and the only one. A selection stores stable
        names — a fillet's edges, a chamfer's, a shell's open faces, a
        draft's walls — and an upstream edit can leave one denoting something else or
        nothing at all. This says what it now denotes, ONCE: no alias
        table persists and nothing follows automatically, so a second
        name needing the same repair is a second edit. Each rewritten
        selection re-canonicalizes as its kind does — an edge set
        re-sorts, a face set drops a repeat.

        Neither half keeps the kernel's bare word (`from` is a Python
        keyword), so both take the role suffix, as
        `EditError.from_kind` / `to_kind` do.

        Refuses typed: `rebind_identity`, `rebind_kind_mismatch`
        carrying both kinds (a face reference cannot come to denote an
        edge), `rebind_target_missing_node`, `rebind_unknown_name` (a
        source this document never minted is a typo; a
        deleted-but-once-lived node is the repair case and is
        allowed), and `rebind_no_references` — nothing references the
        source, so there is nothing to repair: a GUI's selection is
        not document state, and repairing one is re-selecting."""

    @staticmethod
    def rename_var(var: Var | VarName, name: VarName | None) -> DocEdit:
        """Name, rename or unname a variable: writes the name and
        nothing else, so nothing recomputes and a `Var` handle keeps
        naming the same variable. `None` clears the name.

        Refuses typed on a variable the document does not hold
        (`unknown_var`), a name another variable holds
        (`var_name_taken`), the name it already has
        (`var_name_unchanged`), and clearing the name of a variable
        nothing reads (`anonymous_var_unread`) or more than one reader
        reads (`shared_var_needs_name`: an unnamed variable has one)."""
    @staticmethod
    def delete_var(var: Var | VarName) -> DocEdit:
        """Delete a named variable. Its readers stay, unresolved:
        evaluation refuses at each (`unresolved_var`), and the id is
        never minted again.

        Refuses typed on a variable the document does not hold
        (`unknown_var`) and on an anonymous one, whose lifecycle is its
        readers' (`delete_anonymous_var`)."""
    @staticmethod
    def set_yields(binder: Var | VarName, yields: Sequence[Var | VarName]) -> DocEdit:
        """Write what a binder yields (D10 `[repetition]`), whole and in
        order: `binder` is its first index, each of `yields` a variable
        inside it (a pattern's copy, `Doc.output(row, 0)`) that every
        reader outside reads as a family. A binder that yields nothing
        is refused at the edit door (`EditError` `yields`).

        Refuses typed (`yields`) an index that opens no binder
        (`not_a_binder`), a yield that is an index (`yield_is_index`), is
        listed twice (`yield_twice`), is another binder's
        (`yield_elsewhere`) or reads none of the binder's indices
        (`yield_outside`), empty yields (`no_yields`), and one that
        leaves a reader reading a
        family at a seat for one body (`slot_var_kind`)."""
    @staticmethod
    def bind_v_degree_param(node: NodeId, name: VarName) -> DocEdit:
        """Bind `node`'s STRUCTURAL v-degree slot to the document
        parameter `name` — a loft's v-direction interpolation degree
        as a named, editable number.

        Deliberately narrow: the slot is named by the door and the
        expression is a parameter reference, so no expression algebra
        crosses and the edit cannot be aimed at a continuous slot. A
        degree says how the skin interpolates BETWEEN sections. Refuses on a node
        with no v-degree slot — from Python, every node but a
        `Node.loft` — and on an unknown or wrongly dimensioned
        parameter. The kernel's rule on the VALUE
        (`1 <= v_degree <= len(profiles) - 1`) is checked at
        `evaluate`, bound or literal alike."""

class Each:
    """A binder over a block, `with doc.each(n) as k:` (`Doc.each`
    without a body). Entering declares the binder and answers its index
    (a `Var`, or a tuple of them); leaving writes the block's ends as
    its yields: each node the block inserted inside the binder whose
    outputs nothing else in the block reads; an assertion in it is no
    yield. A raise in the block, or a refusal of the yields, leaves the
    document as it was. A block is entered once (ValueError after)."""

    def __enter__(self) -> Any: ...
    def __exit__(self, kind: Any, value: Any, traceback: Any) -> bool: ...

class Doc:
    """A parametric document: the recipe, not the geometry."""

    def __init__(self, seed: Optional[str] = None) -> None:
        """An empty document.

        `Doc()` mints a FRESH random identity, so two documents
        authored here are two parts and one workspace holds both.
        `Doc(seed)` derives the id from the seed text instead — same
        seed, same id, on every platform, which makes it the
        reproducible spelling and, deliberately, the one that makes
        two same-seed documents the SAME part. (The seed is not a
        label: a node's label is `Doc.label`.) Raises IdentityError
        if the OS entropy source refuses."""
    @property
    def id(self) -> str:
        """This document's identity as 32 lowercase hex digits — the
        save file's `id:` header, and the workspace store's key.
        Identity survives every edit; it is not a content hash."""
    def apply(self, edit: DocEdit) -> Optional[NodeId]:
        """Apply one edit, answering the minted node id if the edit
        minted one.

        A constraint the door refuses — an `on` that does not read the
        copy, poses of two kinds, a world read whose moves do not
        compose, a class outside the vocabulary, a value on a freedom
        its mate's kind does not leave — raises `EditError` with
        variant `mate_refused` at this edit; `fault` is the
        `MateFault`; a constraint the rest of its bundle already pins
        raises it with `mate_overconstrained`. The doors decide edits
        and the evaluation decides states: everything that needs pose
        values (a pair that contradicts, a pose that does not evaluate,
        an escalated verdict) is the placement's own refusal where it
        evaluates."""

    def section_ids(self, loft: NodeId) -> list[SectionId]:
        """The minted id of every section of the loft at `loft`, first
        to last: what `DocEdit.set_loft_sections` keeps a section by.
        Raises `ValueError` for a node that is not a loft."""

    def strut_ids(self, loft: NodeId) -> list[StrutId]:
        """The minted id of every strut the match of the loft at `loft`
        lists, in the list's order; empty for `LoftMatch.in_order()`.
        Raises `ValueError` for a node that is not a loft."""

    def step_ids(self, profile: NodeId) -> list[list[StepId]]:
        """The minted id of every step of the profile at `profile`, one
        list per loop in program order — the positional reading, for a
        caller that holds no handle. Raises `ValueError` for a node
        that is not a profile."""

    def step(self, profile: NodeId, loop: int, h: AuthoredStep) -> StepId:
        """The id the profile at `profile` minted for the step `h`
        addresses in its loop `loop`, which the author states. `h` is
        the `.step` of the chain state (or closed loop) the step's verb
        returned.

        Raises `StepHandleError` `handle_off_program` where the loop's
        program has no step at that index with that shape up to it — a
        handle is valid for the program it was authored for, and a
        value edit keeps it valid — and `ValueError` for a node that is
        not a profile. The check is the prefix alone: a wrong loop of
        the same shape, or a stale handle whose prefix still matches,
        binds without error."""

    def piece(self, profile: NodeId, loop: int, role: StepRole) -> Piece:
        """The piece `role` of an authored step of the profile at
        `profile`, in its loop `loop`: `role` is a handle's accessor
        (`h.leg`, `h.run_out`, `h.piece(k)`). A role the step's verb
        draws is a piece whether or not the current values draw it; a
        name on one they do not resolves `Vanished` until they do.

        Raises what `step` raises, `StepHandleError` `repeated_loop`
        where a block repeats the loop, and `ValueError` for a piece a
        member of a block drew, which a `Piece` does not name."""

    def pieces(self, profile: NodeId) -> list[list[Piece]]:
        """The piece every canonical segment of the profile at
        `profile` is, one list per canonical loop (each region's
        outer loop, then its holes, the regions in the order their
        outer loops are written in), one piece per canonical
        segment in the loop's canonical traversal from its authored
        start — under the document's current parameter values.

        The positional reading, for a caller that holds no handle;
        `piece` spells one from the handle its authoring call
        returned. A piece stays the name of that piece whatever later
        moves the segment.

        Raises `ValueError` for a node that is not a profile, whose
        program does not replay and validate under the current values,
        or one of whose pieces a member of a block drew, which a
        `Piece` does not name."""

    @property
    def last_maintenance(self) -> list[Maintenance]:
        """The maintenance the LAST accepted edit performed: the names
        its delete or reshaping stranded — read `variant`, never a
        position. Empty after an edit that stranded no name, and on a
        document that has
        applied none; a REFUSED edit leaves it untouched, as it
        leaves the document untouched.

        The reading begins at the load boundary: a Doc from `load` or
        `Workspace.resolve` starts empty — a file holds the document's
        state and no edits — so "the last accepted edit" means the last
        one accepted through this object."""

    def placements(self) -> list[NodeId]:
        """The placements, in document order: every `Place` and
        `InstantiatePart` node, the nodes whose copies a bundle of
        constraints places, into the world or another space
        (`Doc.space`). Which body is the product is the product slot's
        (`Doc.set_product`), never derived from these. Written through `place` and
        `Node.instantiate_part`, and nothing else: no edit places as a
        side effect."""

    @property
    def world(self) -> NodeId:
        """The world: the node every document holds from its creation,
        which no edit deletes or writes (`world_is_undeletable`). A
        placement whose `target` is it places its copy into the world's
        space; it is not among the document's nodes (`order`,
        `node_count`)."""

    def new_space(self, *, label: Optional[str] = None) -> NodeId:
        """A new space, reading nothing, and its node: the insert of
        `Node.space()`. A placement whose `target` is it places copies
        into it, beside the world's; a placement of a body of it into
        the world puts what it holds in the product."""

    def space(self, node: NodeId) -> Optional[Var]:
        """The space `node`'s body is in, as its `Space` variable,
        derived from the recipe with nothing evaluated: a
        construction's body is in its own space (its `space` output), a
        placed copy in its placement's `target`, an operator's result in
        the space its operands share. `None` for a node that builds no
        body — a profile, a measure, a space itself — or one this
        document does not hold."""

    def set_constraints(
        self, placement: NodeId, constraints: _BundleArg
    ) -> list[MateRef]:
        """Write `constraints` as `placement`'s bundle, in place of the
        one it holds, and answer their addresses in order: the edit
        `DocEdit.set_constraints`. The bundle is written whole, as
        `Doc.place`'s is: a `Placed`, or `Mate`s and `MateValue`s, each
        id minted by the edit. Refuses typed on `EditError`: `constraint_on_non_placement`,
        `mate_refused` (`mate_unpinned` for a bundle that leaves a
        freedom unwritten, `[]` among them; `mate_overconstrained`),
        `space_mismatch` for a mate whose `to` is outside the
        placement's target, and the slot doors' refusals."""

    def bundle(self, placement: NodeId) -> list[tuple[MateRef, Mate | MateValue]]:
        """A placement's bundle: each constraint by its address, with
        its mate or its value as written, in the
        bundle's order. Raises `EditError`
        (`constraint_on_non_placement`) for a node that holds no bundle,
        and (`unknown_node`) for one this document does not hold."""

    def finer_mate(
        self, held: Mate, by: Mate, *, resolver: Optional[Workspace] = None
    ) -> Mate | None:
        """The one mate that says what `held` and `by` say together, or
        `None` where their kinds make none in this order: a flag mate for
        two plane mates, a pivot mate for a plane and an axis mate, a
        frame mate for a flag and a plane mate or an axis and a point
        mate. `held` is held whole, and `by` places only what `held`
        leaves open. A pivot mate keeps `held`'s sense; in a flag or a
        frame mate, a `to` pose is flipped where its mate is opposed.
        Three plane mates are one frame mate, asked twice. A plane mate and
        an axis mate read off an edge of each plane's own face are a flag
        mate.

        It evaluates the document and writes the mate only where every
        place it leaves the copy holds both. The one exception is that
        flag where the plane mate stands off: its two edges stand off by
        as much, one over the other, and are not on one line. `resolver=` reads an
        instance's part. Raises NoFinerMate."""

    def constrain(self, placement: NodeId, mate: Mate) -> MateRef:
        """Add `mate` to `placement`'s bundle and answer the
        constraint's address: the gesture over `DocEdit.add_constraint`,
        which writes the bundle whole again with the mate, read off the
        copy where it stands — a mate fixing a direction with no
        `orient` written the orientation nearest where the least turn
        carrying the copy's direction onto the mated one stands it (at
        that turn's pole, the one the pole refusal names); each value
        the mates then still leave kept; each number on a freedom new to
        the bundle, or read through the chart the mate changes, written
        the number it reads where the copy stands seated on the mates (a
        number the bundle held reported `value_remeasured`), a named
        variable or an expression kept — the id minted by the edit. The
        gesture reads the copy's geometry for which slides those are;
        the raw edit, which reads none, writes them in axis order and
        the identity orientation, and the solve refuses
        `slides_do_not_span` where they do not span, naming the slides
        to write. Refuses typed on `EditError`:
        `constraint_on_non_placement`, `mate_refused` (the door's
        fault — `mate_not_on_the_copy`, `mate_kinds_differ`,
        `mate_overconstrained` where the other mates already fix what it
        fixes), `seat_unread` where the mate's `orient` is unwritten and
        the copy reads no seat where it stands, and the slot doors'
        refusals."""

    def place_mated(
        self,
        source: _BodyArg,
        target: _SpaceArg,
        mates: list[Mate],
        *,
        label: Optional[str] = None,
        resolver: Optional[Workspace] = None,
    ) -> NodeId:
        """Place a fresh copy of `source` into `target` on `mates` and
        answer the placement: the gesture over `Doc.place` with mates.
        The copy stands where its body's own coordinates put it, so a
        mate fixing a direction with no `orient` is written the
        orientation nearest where the least turn carrying its direction
        onto the mated one stands it from the identity, as
        `Doc.draw_on_face` writes a profile's; the slides
        are the ones the mates leave read off the copy's geometry; and
        every freedom is the constant `0`, so the copy stands at its
        chart's zero. `resolver=` reads an instance's part. One action;
        `label=` labels the placement. Refuses typed on `EditError`: the
        insert door's refusals, `mate_refused` with the door's fault,
        and `seat_unread` where that mate's `orient` is unwritten and the
        copy reads no seat."""

    def remove_mate(self, mate: MateRef) -> list[MateRef]:
        """Remove the constraint `mate` addresses: the gesture over
        `DocEdit.remove_constraint`, the bundle written whole again
        without it, so the copy stays pinned — each value the remaining
        mates still leave kept, each freedom they leave that no value
        then sets written the constant `0`, the slides read off the
        copy's geometry as `Doc.constrain` reads them. Answers
        the addresses of the values that rewrite wrote. Raises
        `EditError`: `unknown_node`, `constraint_on_non_placement`,
        `unknown_constraint` (no such id)."""

    def reference(self, node: NodeId) -> Optional[DocRef]:
        """The `(id, pin)` an instantiate node carries, or `None` for
        any other node — the read side of `Node.instantiate_part`."""

    def interface(self, node: NodeId) -> Optional[InterfaceRecord]:
        """The interface record an instantiate node carries, or `None`
        for any other node. Empty for a directly-authored instance;
        non-empty only on one a `split` minted."""

    def node_kind(self, node: NodeId) -> str:
        """What KIND of node `node` is: one stable word per recipe
        node, and the read half of the `Node.*` constructor family.

        The vocabulary, in full: `profile`, `path`, `extrude`, `revolve`,
        `tube`, `hollow_tube`, `loft`, `sweep`, `fillet`, `chamfer`,
        `shell`, `draft`, `split`, `mirror`, `union`, `intersect`, `assemble`,
        `subtract`, `place`, `datum`, `world`, `space`,
        `instantiate_part`, `measure`, `assertion`.

        This is the NODE's kind, never its VALUE's: an extrude, a
        placement and a union all evaluate to a value whose
        `kind` is `"body"`, because that is the PAYLOAD's shape.
        Telling the recipes apart is what this door is for, and it
        answers with no evaluation in hand at all.

        A node this document does not hold raises EditError
        (`unknown_node`) rather than answering a word or `None`."""

    def label(self, node: NodeId) -> Optional[str]:
        """The label a person gave `node`, or `None` when it has none.
        Set or cleared by `DocEdit.set_label`, or by `label=` at
        insert. A node this document does not hold raises EditError
        (`unknown_node`): `None` answers only for a held node."""

    @overload
    def each(
        self,
        domain: _CountArg | Sequence[_CountArg] | NodeId,
        body: Callable[[Any], _T],
        *,
        name: Optional[VarName] = None,
    ) -> _T:
        """A BINDER `{k in domain: …}` (D10 `[repetition]`), written as
        one action: its indices, its steps and its yields land together
        or not at all (`VarDecl.index` and `DocEdit.set_yields` write
        the same binder edit by edit). `domain` is a count, a sequence of counts
        (one binder of several indices, outermost first), or a family (a
        pattern's node or a yield's `Var`) whose own binder is re-entered
        so its members are read in lockstep.

        With `body`, declares the binder's indices (named `name`,
        default `k`, made fresh where taken), calls `body` with the
        index (a `Var`, or a tuple of them), writes what it returns — a
        node, a variable, or a sequence of them — as the binder's
        yields, and answers it. Without `body`, answers a block
        (`with doc.each(n) as k:`) whose yields are its ends. One
        action: a raise, or a refusal (`index`, `yields`,
        `slot_var_kind`), leaves the document as it was. A binder that
        yields nothing is refused there too (`yields`); an assertion in
        a block is no yield. ValueError for `name=` with a family (its
        binder keeps its own indices), an empty sequence of counts, or
        a node that is no family a binder yields; TypeError for a
        `domain` of another type or a body's return that is not a node,
        a variable or a sequence of them. `last_maintenance` afterwards
        reports the whole action."""
    @overload
    def each(
        self,
        domain: _CountArg | Sequence[_CountArg] | NodeId,
        body: None = None,
        *,
        name: Optional[VarName] = None,
    ) -> Each: ...
    def linear_pattern(
        self,
        count: _CountArg,
        source: _BodyArg,
        target: _SpaceArg,
        steps: Sequence[tuple[Literal["x", "y", "z"] | _PoseRead, _LengthArg]],
        across: Optional[Sequence[Literal["x", "y", "z"]]] = None,
        *,
        name: Optional[VarName] = None,
    ) -> NodeId:
        """A ROW, as a binder: `Node.linear_pattern`'s placement inside
        a binder of `count` members that yields it. Answers the
        placement, a family."""
    def grid(
        self,
        outer: tuple[_CountArg, Literal["x", "y", "z"] | _PoseRead, _LengthArg],
        inner: tuple[_CountArg, Literal["x", "y", "z"] | _PoseRead, _LengthArg],
        source: _BodyArg,
        target: _SpaceArg,
        across: Optional[Sequence[Literal["x", "y", "z"]]] = None,
        *,
        name: Optional[VarName] = None,
    ) -> NodeId:
        """A GRID, as one binder of two indices, each `(count,
        direction, pitch)`, outermost first. Answers the placement, the
        family indexed `[i, j]`."""
    def circular_pattern(
        self,
        count: _CountArg,
        source: _BodyArg,
        target: _SpaceArg,
        axis: tuple[_Operand, _Operand] | _PoseRead,
        *,
        step: Optional[_AngleArg] = None,
        slide: Optional[_LengthArg] = None,
        name: Optional[VarName] = None,
    ) -> NodeId:
        """A RING, as a binder of `count` members: full (`turn /
        count`) without `step`, `step` apart with it."""
    def bolt_circle(
        self,
        count: _CountArg,
        source: _BodyArg,
        target: _SpaceArg,
        axis: tuple[_Operand, _Operand] | _PoseRead,
        *,
        name: Optional[VarName] = None,
    ) -> NodeId:
        """A BOLT CIRCLE, as a binder: a full ring of `count` copies of
        `source` about `axis`."""

    def insert(
        self,
        node: Node,
        *,
        label: Optional[str] = None,
    ) -> NodeId:
        """Insert a node, answering its minted id — `apply` of
        `DocEdit.insert_node`.

        `label=` labels the new node in the same call: the insert and
        `DocEdit.set_label`, both applied or neither. A text that is
        not a label raises EditError before anything is applied. See
        `apply` for what a mate refuses here (`mate_refused`). A
        placement of a source whose own body was deleted refuses
        `source_body_gone`."""
    def measure(self, primitives: list[MeasurePrimitive]) -> Measured:
        """Insert measures: one `Measure` node per primitive, in order,
        as one action — all land or none does. Answers a `Measured`:
        the measures and their outputs, the observed values an assertion
        reads. Arithmetic over them is an ordinary `Formula`: name an
        output (`DocEdit.rename_var`) and write the arithmetic with
        `Doc.parse_formula`; an assertion reads the formula, or
        `DocEdit.declare_var` names it.

        Exactly `insert(Node.measure(p))` per primitive, recorded as one
        action and answered with the outputs."""
    def assert_quieting(self, quieting: Quieting) -> NodeId:
        """Author the assertion a check carries (`CheckEvidence.quieting`)
        as one action: a split's unnamed tool named first, the measure,
        then the assertion holding its output to the claim's bound; all
        land or none does.
        Answers the assertion's id, the node the quieted finding names.
        Where this document already holds an assertion that says it, that
        one is answered and nothing is written; where another count of the
        same body was written since the checks ran, `EditError` is raised
        with variant `count_outdated`: one body has one count.
        A `quieting` the checks of another document found raises
        `EditError` with variant `evaluation_of_another_document`; a
        refusal of the insert door raises its own `EditError`."""
    def recount(self, recount: Recount) -> NodeId:
        """Write the number a failing count's finding carries
        (`CheckEvidence.recount`) in its assertion, one edit. Answers the
        assertion's id, the node the quieted finding names: the same node,
        its label kept. Where the assertion says the number already, nothing
        is written. A `recount` the checks of another document found
        raises `EditError` with variant `evaluation_of_another_document`,
        and one whose assertion says anything but `recount.was` raises it
        with variant `count_outdated`."""
    def place(
        self,
        source: _BodyArg,
        target: _SpaceArg,
        constraints: Optional[_BundleArg] = None,
        *,
        label: Optional[str] = None,
    ) -> NodeId:
        """Place one copy of `source` into `target`, placed by
        `constraints`, and return the placement's id: the insert of
        `Node.place(source, target, constraints)`.

        `source` is one body argument; several bodies are placed
        together by placing their `⊔` (`Doc.assemble`). `target` is the
        space the copy is placed into, always written: the world
        (`Doc.world`), a `Doc.new_space()`, or a construction's own
        space (the construction, or `Doc.space`'s `Var`).
        `constraints` is the bundle, written whole: a `Placed` (its one
        constructor, which writes the constant zero on each freedom left
        unnamed), or `Mate`s and `MateValue`s. Every bundle pins its
        copy: a sequence that leaves a freedom unwritten, `[]` among
        them, raises `EditError` (`mate_unpinned`). `None` is the
        identity bundle, `Placed.identity()`: the copy stands in
        `target` where its body's own coordinates put it — the "place
        part" gesture.

        Nothing places as a side effect, and nothing a placement does
        puts its copy in the product: the product is the body
        `Doc.set_product` names. A split's half is placed by its output,
        `place(doc.output(split, 1), doc.world)`. Two placements of one
        body are two copies. `label=` labels the placement in the same
        call, as `insert`'s does."""

    def assemble(
        self,
        members: Sequence[_Entry] | _Operand | SplicedRead,
        *,
        label: Optional[str] = None,
    ) -> NodeId:
        """**The assemble** (`⊔`): `members` side by side as the pieces
        of one body, none decided against another, and return its id:
        the insert of `Node.assemble(members)`. Its door runs the
        at-rest census over the pieces, one arrival per member; its
        result is a body like any other, which a boolean cuts or joins
        piece by piece, and which `Doc.set_product` makes the
        document's product."""

    def pick(self, placement: _Operand, of: Sequence[Var]) -> PickRead:
        """**One piece of the copy `placement` reads**: `of` is the path
        to the piece's variable in the source, each step an operand of
        the `⊔` the walk reaches through the placements before it —
        `[bolt]` for the bolt of a copy of `bolt ⊔ plate`. Read at a
        seat; a path through any other operator raises `EditError`
        (`pick_path`) at the insert."""

    def set_product(self, body: Optional[_Operand]) -> None:
        """**Set the product**: the one body the document delivers, read
        in the world, or `None` for an empty product. What export writes
        and an instance of the document copies. The slot reads its body
        as a node's body seat does, a pick (`Doc.pick`) among them. A
        body in another space, or a pick of no piece, raises `EditError`
        (`product_read`)."""

    @property
    def product(self) -> Optional[Var]:
        """**The product** (`Doc.set_product`): the variable the slot
        reads, `None` for an empty product."""

    def corner_frame(
        self,
        body: _Operand,
        corner: tuple[Length, Length, Length],
        up: tuple[Length, Length, Length],
        toward: tuple[Length, Length, Length],
        *,
        resolver: Optional[Workspace] = None,
    ) -> PoseDef:
        """`body`'s own frame at a corner it has, as a pose to read: the
        frame through its straight edge from `corner` to `up` (its `z`,
        that way) and its vertex at `toward` (its `x` the way to it),
        each picked where the evaluation puts it exactly, in `body`'s
        own coordinates. A frame moved from it by exact turns
        (`PoseDef.spin` by `Formula.turn_over(4)`) stands exactly where
        it is meant. A body with no such edge and vertex raises
        `EditError` under the pin refusal's word."""

    def take_over(
        self,
        copies: list[NodeId],
        result: _Operand,
        *,
        resolver: Optional[Workspace] = None,
    ) -> list[tuple[NodeId, str, str]]:
        """A takeover: each of `copies` re-pointed to copy `result`,
        which replaces the body they copied, and every selection that
        read one of them rebound where the result carries its entity
        (a face, an edge or a vertex) as one entity; one the result
        splits, ties or consumes stays stale. One action. Answers each
        name moved as `(copy, old name, new name)`.

        Reading where a name went evaluates the document under
        `resolver=`, as `evaluate` does: a document with instances needs
        the workspace their parts resolve in, or their copies evaluate
        to nothing and no name of them moves. A node down a chain of
        name-carrying edges from a copy (a copy of the copy, a mirror of
        it, a split of it) carries the same names, and answers them
        too."""

    def draw_on_face(
        self,
        body: _BodyArg,
        face: str,
        outline: ClosedLoop | Chain | list[ClosedLoop | Chain],
        *,
        orient: Optional[Orientation] = None,
        spin: Optional[_AngleArg] = None,
        slides: Optional[tuple[_LengthArg, _LengthArg]] = None,
        traced: Optional[list[tuple[_BodyArg, str]]] = None,
        label: Optional[str] = None,
        resolver: Optional[Workspace] = None,
    ) -> NodeId:
        """A profile drawn on a face: `outline` drawn on the chart of
        `face` of `body`, the frame a plane placement onto the face
        gives, as one profile node in `body`'s space; nothing is
        placed. `outline` is a `ClosedLoop` (as `Node.profile` takes
        one) or a traced `Chain` (as `Node.drawn_profile` takes one),
        or a list of them, in any order; `traced` is the faces of that
        space a chain reads the trace of, each `(body, name)`, by its
        place in the list. `face` is opaque name text from
        `Evaluation.all_faces` / `select`; on one member of a family,
        `body` is `xs[i]` and `face` the member's own name.

        The chart's `z` is the face's outward normal; its `x` and
        origin are the space's under `orient`, carried onto the face by
        the least turn, then turned `spin` about the normal and moved
        by the two `slides`, each zero when `None`. The slides run
        along the space's own axes: the two other than the one `orient`
        puts the chart's `z` most along, in `x`, `y`, `z` order.
        `orient=None` writes the orientation nearest the face, read off
        it as it evaluates under `resolver=`; one putting `z` opposite
        the normal refuses at `evaluate` (`pose_degenerate`,
        `face_chart_backwards`), naming the orientation to write. A face
        that is no plane refuses there too.

        One action, answering the profile's id; `label=` labels it. A
        boss is `Node.extrude(profile, d)` united with `body`; a pocket
        is the same profile extruded `-d` and subtracted from it."""

    @property
    def node_count(self) -> int: ...
    def order(self) -> list[NodeId]:
        """The document's nodes in id order, the order they were
        inserted in. The world (`Doc.world`) is no inserted node, so it
        is not among them, as `node_count` does not count it."""
    @property
    def params(self) -> dict[VarName, FreeVar]:
        """The document's named free parameters, by name, in
        declaration order. A defined variable is listed by
        `Doc.definitions` instead.

        The read side of a free `DocEdit.declare_var`, and the only
        door that answers a whole parameter back: `Doc.eval` answers a
        parameter reference's number with the dimension and the
        authored notation both erased. A snapshot, not a view."""
    @property
    def definitions(self) -> dict[VarName, Expr]:
        """The document's named defined variables, by name, in
        declaration order: each one's definition, reading variables by
        id (`Doc.unparse` writes it by name). With `Doc.params` it
        lists every named number once; any other variable is found by
        its name (`Doc.var`). A snapshot, not a view."""
    @property
    def vars(self) -> dict[Var, FreeVar]:
        """The document's free variables that hold a number, by identity,
        in declaration order — the named ones and the anonymous ones. A
        text and a font are free too, and are not among them. A snapshot,
        not a view. A defined variable's definition is
        `Doc.definition`."""
    def definition(self, var: Var) -> Expr | None:
        """The expression `var` is defined by, reading variables by id,
        or None for a free variable or one the document does not
        hold."""
    def thread_table(self, var: Var) -> ThreadTable | None:
        """The table of threads `var` holds, or None for any other
        variable."""
    def thread_size(self, var: Var) -> ThreadSize | None:
        """The thread's size `var` is, or None for any other variable. Its
        lengths are a formula's to read (`Doc.eval` of `screw.pitch`)."""
    def var(self, name: VarName) -> Var | None:
        """The variable this document names `name`, or None."""
    def output(self, node: NodeId, port: Optional[int] = None) -> Var | None:
        """The variable port `port` of `node` defines, or with no `port`
        its first (`Doc::first_output`): an operation's output, which lives exactly as long as its node. None for a
        node the document does not hold; a port the live node's
        signature does not have raises ValueError."""
    def slot(self, node: NodeId, slot: str) -> Var | None:
        """The variable a node's slot reads, at an operand its read, or
        None for a node or a slot the document does not hold. Every
        slot reads one: a value
        written there is its own anonymous variable, and passing the
        handle to another slot is how two slots share it."""
    def axis_line(self, node: NodeId) -> Pose2Def | None:
        """The line a revolve or a screw turns its section about, as it was
        written,
        or None for a node that turns about none."""
    def recognise(self, placement: NodeId) -> Recognised | None:
        """What pattern `placement` is, for display: a row where it is
        a placement under exactly one index with no mate whose every
        non-zero value is a slide a multiple of the index, a grid where
        it is under two and slides along each, a ring where it has one
        mate and its spin is that multiple. None for any other node. It
        reads the recipe as written and decides nothing."""
    def var_name(self, var: Var) -> VarName | None:
        """The name this document holds for `var`, or None — for an
        anonymous variable, or one the document no longer holds."""
    def unparse(self, expr: Formula | Expr) -> str:
        """The text of `expr`, each variable it reads written by the
        name this document holds for it; one with no name here writes
        its full id, `#<ordinal>:<16 hex>`."""
    @property
    def epsilon(self) -> float: ...
    def bit_eq(self, other: Doc) -> bool: ...
    def parse_formula(self, source: str) -> Formula:
        """Read `source` as an expression against this document's
        declared parameters (`parse_formula`).

        The one door inward, and a CHECKING one: every reduction runs
        the expression layer's smart constructors, so text that
        survives it is a dimension-checked tree, and the whole algebra
        — operators, `sin`/`cos`/`tan`/`atan2`/`min`/`max`/`scalar`,
        unit suffixes, parameter references — is reachable through
        this one call.

        The declarations come from the document, not from you: a bare
        identifier references a parameter this document declares and
        carries that parameter's dimension. `"width / 2.0"` parses
        where `width` is declared and refuses `unknown_param` where it
        is not, and `no_number` where it names a variable that is no
        number: a thread's size is read by its lengths, as
        `"screw.pitch"`. Note the `2.0`: a bare integer is an exact `count`,
        and dividing a length by one needs an explicit promotion, so
        the decimal is what makes the divisor dimensionless.

        An expression nests at most 128 levels along its longest chain
        from the root to a leaf, and a text nested deeper refuses
        `variant == "dimension"`, `kind == "nested_too_deep"`. The
        operators associate to the left, so a flat chain of more than
        128 terms (`"a + b + ..."`) refuses; the same terms grouped
        (`"(a + b) + (c + d)"`) nest less. Brackets alone nest nothing.

        Raises ParseError, carrying `variant` and the byte offset
        `pos`."""

    def eval(self, expr: Formula | Var) -> Length | Angle | float:
        """This expression's value under the document's current
        parameter values (`eval`). A `Var` evaluates as the lone reader
        of it at its own dimension (`eval_var`): how a slot's value is
        read off `Doc.slot`'s handle.

        A Length for a length expression, an Angle for an angle, a
        bare float for a dimensionless one.

        NOT `evaluate(doc)`: that runs the RECIPE and answers
        geometry, this runs one expression's arithmetic and answers a
        number. Neither changes the document.

        A `count` expression does not evaluate here — counts are exact
        and promotion is explicit or nothing — so it raises EvalError
        (`count_expr_in_continuous_eval`) and `eval_count` is the
        door. The names are read against this document, by the edit
        door's lowering: `unlowered_name` (a name no variable holds at
        the dimension it is read at) and `var_kind_mismatch` (one held
        at another) are that lowering's refusals. Other refusals:
        `unresolved_var`, `non_finite_result`."""

    def eval_count(self, expr: Formula | Var) -> int:
        """This count expression's exact value (`eval_count`); a count
        `Var`'s, as its lone reader (`eval_var_count`).

        Exact integer arithmetic: an overflow raises EvalError
        (`count_overflow`) rather than wrapping, because a wrapped
        count is a fabricated one. A non-count expression raises
        `continuous_expr_in_count_eval` naming the dimension it
        actually has — a count is never inferred from a continuous
        value."""

    def save(self) -> str: ...
    def __len__(self) -> int: ...

def load(text: str) -> Doc:
    """Parse and validate a saved document: a save file holds the
    document's state, and the load answers it. Raises PersistError,
    typed."""

# --- the workspace store ----------------------------------------------
# Three vocabularies, kept apart on purpose. A document's ID answers
# WHICH PART and survives every edit (`Doc.id`, 32 hex digits). A
# `ContentPin` answers WHICH VERSION of it — the SHA-256 of the
# canonical semantic bytes, so it moves whenever the content does. A
# `DocRef` pairs them, and that pair is what a cross-document
# reference carries: editing the referenced document never silently
# retargets the reference: the store keeps every version it is given,
# so the old pin still resolves to the old version, and a pin it never
# held refuses.

class ContentPin:
    """Which VERSION a document is: the SHA-256 of its canonical
    semantic bytes.

    Compared and stored, not read into. Construct one from the
    canonical 64-hex-digit text (`ValueError` on anything else), or
    get one from `content_pin(doc)` / `Workspace.head(id)`."""

    def __init__(self, hex: str) -> None: ...
    @property
    def hex(self) -> str:
        """The canonical text form: exactly 64 lowercase hex digits."""

    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class DocRef:
    """A cross-document reference: which part, and which version of
    it.

    A VALUE — nothing here consults a store. Whether any store holds
    that version is `Workspace.resolve`'s question, and a `DocRef`
    that resolves nowhere is exactly what a stale reference is."""

    def __init__(self, id: str, pin: ContentPin) -> None:
        """Pair a 32-hex-digit identity with a pin. Raises ValueError
        if the id is not the canonical spelling."""

    @property
    def id(self) -> str:
        """The referenced document's identity, 32 lowercase hex
        digits."""

    @property
    def pin(self) -> ContentPin:
        """The pinned version."""

    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class HistoryNodeId:
    """A history node's name: the SHA-256 of the node's bytes.

    Compared and stored, not read into. Construct one from the
    canonical 64-hex-digit text (`ValueError` on anything else), or
    read one off a `HistoryNode` or a `History`."""

    def __init__(self, hex: str) -> None: ...
    @property
    def hex(self) -> str:
        """The canonical text form: exactly 64 lowercase hex digits."""

    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class HistoryNode:
    """One action's place in a document's history: the document, the
    node the action was taken from, and the version it reached. It
    holds no clock and no edits, and is named by the hash of its own
    bytes, so a document that returns to a version it held makes a
    new node, the parent differing."""

    @property
    def name(self) -> HistoryNodeId:
        """The node's own name."""

    @property
    def id(self) -> str:
        """The document, 32 lowercase hex digits."""

    @property
    def parent(self) -> Optional[HistoryNodeId]:
        """The node the action was taken from; `None` at a root."""

    @property
    def pin(self) -> ContentPin:
        """The version the action reached."""

    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class History:
    """A document's history as the store held it when
    `Workspace.history` read it: a tree of nodes, the node the head
    is, and the node files passed over. The nodes are a snapshot of
    that read; a node's state is read from the store when `state`
    asks, and is the same whenever it is read, being named by its
    hash."""

    @property
    def id(self) -> str:
        """The document, 32 lowercase hex digits."""

    def nodes(self) -> dict[HistoryNodeId, HistoryNode]:
        """Every node the store holds of the document, by name, in
        name order."""

    @property
    def at(self) -> Optional[HistoryNodeId]:
        """The node the document's head is: the one its cursor names,
        where that node is held and pins the head; else the node
        pinning the head with the smallest name. `None` where no held
        node pins the head (a head the store has never seen) or the
        document has no head. Where the head does not read
        (`head_refused`), the held node its cursor names, else
        `None`."""

    @property
    def head_refused(self) -> Optional[WorkspaceError]:
        """Why the document's head did not read; `None` where it read
        or there is no head. The nodes and their states read all the
        same."""

    @property
    def skipped(self) -> list[WorkspaceError]:
        """The refusal of each node file passed over, in name order: a
        file whose bytes do not hash to its name (`version_hash`), or
        that spells no node of this document (`io`). One bad file
        costs its node, not the history; an undo stops at the gap it
        leaves (`parent`)."""

    def parent(self, name: HistoryNodeId) -> Optional[HistoryNode]:
        """The node `name` was taken from, or `None` at a root.
        Raises KeyError for a name this history does not hold, and
        WorkspaceError (`io`, `path` the missing node's file) where
        the node names a parent the store holds no readable node
        under."""

    def children(self, name: HistoryNodeId) -> list[HistoryNode]:
        """The nodes taken from `name`, in name order: a node with
        two children is where the history branched. Raises KeyError
        for a name this history does not hold."""

    def state(self, name: HistoryNodeId) -> Doc:
        """The version node `name` reached, read from the store and
        loaded through the full door sequence `resolve` runs. Raises
        KeyError for a name this history does not hold, and
        WorkspaceError, typed: `io` where the store holds no such
        state, `version_hash` where the only file under its name is
        not that version, `load` for one that does not load."""

    def __len__(self) -> int: ...

class Workspace:
    """A folder's heads, its `*.pncad` save files, scanned into an
    identity -> path map, and the store beside them that keeps every
    version it is given: every head, and every version a head pins.
    A store can also be held in memory (`Workspace.in_memory()`).

    It reads a document's history (`history`) and writes none: no
    Python act writes history, only the viewer's session does, so a
    folder only scripts have written has empty histories.

    The write side is deliberately minimal: `create` and `resave` for
    the refactorings, `save_at` and `save_as_new_document` for the two
    acts a save is (ASSEMBLY-DESIGN A4), and no general mutation
    API. Each writes the document's version and every version it pins
    into the store before its head, and keeps the head it replaces."""

    def __init__(self, path: str) -> None:
        """Scan `path`, reading each `*.pncad` file's `id:` header
        line and never its body.

        Everything CLAIMING to be a document must scan clean: an
        unreadable header refuses the whole open, and two files
        claiming one id refuse naming both. Non-`.pncad` entries and
        subdirectories are ignored. Raises WorkspaceError, typed."""

    @staticmethod
    def in_memory() -> Workspace:
        """An empty store held in memory: nothing is read from or
        written to disk, and its files are spelled as bare names (its
        `root` is empty). Every door reads it as it reads a folder's
        store, and it can be a source (`from_=`) of a save into one."""

    @property
    def root(self) -> str:
        """The scanned directory; empty for an in-memory store."""

    def documents(self) -> dict[str, str]:
        """The scan, as identity -> file path. Ordered by id, off a
        path-sorted scan, so it does not depend on readdir order."""

    def resolve(self, reference: DocRef) -> Doc:
        """Load the version a `DocRef` pins, whatever the document's
        head — through the full door sequence `load` runs. A version
        is served for the document whose id the reference names: one
        the store keeps only as another document's is not held.

        A version the store does not hold raises WorkspaceError with
        `variant == "not_held"`, carrying `wanted`, and the head as
        `path` and `found` where the document has one. A reference is
        never silently retargeted."""

    def head(self, id: str) -> tuple[Doc, ContentPin]:
        """The document's head: the document its file holds, and the
        pin it hashes to — the version a reference would move onto,
        and the one a save names as the head it replaces
        (`replaces=`). Raises WorkspaceError, typed: `unknown_id`,
        or `load` / `pin` for a head that does not read."""

    def current_pin(self, id: str) -> ContentPin:
        """The pin of the document's head: `head(id)[1]`, for the save
        that names the head it replaces and wants nothing else.
        Raises WorkspaceError, typed, as `head`."""

    def history(self, id: str) -> History:
        """The document's history as the store holds it, read now:
        every node the store holds of it, and the node its head is.

        No Python act writes history — only the viewer's session
        does, a node per action — so a folder only scripts have
        written holds none, and its documents' histories are empty.

        The history never costs the head, nor the head the history: a
        head that does not read is `head_refused` on the answer, and
        the nodes read all the same. An id with no head whose every
        node file is passed over reads as an empty history with
        `skipped` saying why. Raises WorkspaceError, typed:
        `unknown_id` for an id with no head and no node file,
        `store_format`, and `io` where the nodes or the cursor cannot
        be read."""

    def create(
        self,
        doc: Doc,
        *,
        missing: Literal["refuse", "keep"],
        from_: Workspace | Sequence[Workspace] | None = None,
    ) -> str:
        """Write `doc` into the store as a new `{id}.pncad` and answer
        its path. An id the store already holds refuses
        (`duplicate_id`) and nothing is written.

        The store keeps the version and every version it pins, copying
        each one it does not hold from a store `from_` names (one
        `Workspace` or a sequence of them, in memory or a folder's). A
        pinned version neither holds refuses (`not_held`) and nothing
        is written. So an assembly is created after its parts, or with
        the store that holds them named: created first with none
        named, it refuses `not_held` for the first part it pins.

        `missing` is required, and says what to do about such a
        version: `"refuse"` writes nothing, and `"keep"` saves anyway.
        A pinned version nothing holds is then left not held, as it
        already was, so resolving it still refuses — `not_held` where
        the store has a head of that document, `unknown_id` where it
        holds nothing of it — and every version the store or a source
        holds is kept as before. Raises WorkspaceError, typed."""

    def resave(
        self,
        doc: Doc,
        *,
        replaces: ContentPin | Literal["overwrite"],
        missing: Literal["refuse", "keep"],
        from_: Workspace | Sequence[Workspace] | None = None,
    ) -> str:
        """Rewrite an EXISTING document's head with `doc`'s current
        state, keeping its path, and answer that path. Never creates:
        an unknown id refuses. The head replaced stays in the store,
        so references by id and by PIN stay valid.

        `replaces` is required: the pin of the head this save
        replaces (`current_pin(id)` when it was read), or
        `"overwrite"`. Another head there refuses (`head_moved`,
        `wanted` the head named, `found` the one there) and nothing is
        written.

        `missing` is required, as at `create`: where a pinned version
        is held nowhere, `"refuse"` writes nothing and `"keep"` saves
        anyway, leaving it not held. `from_` is as `create` reads it.
        Raises WorkspaceError, typed."""

    def save_at(
        self,
        doc: Doc,
        target: str,
        *,
        replaces: ContentPin | Literal["overwrite"],
        missing: Literal["refuse", "keep"],
        from_: Workspace | Sequence[Workspace] | None = None,
    ) -> str:
        """Save `doc` at `target`, a save file of this store, and
        answer its path — the ordinary "save at path", the FIRST of
        the two acts a save is (ASSEMBLY-DESIGN A4).

        THE IDENTITY IS KEPT. A save says which VERSION of a part is
        on disk, never which part it is, so saving a copy beside the
        original refuses (`save_would_duplicate_id`, with `first` the
        file that already claims the id and `second` the file this
        save would have written) and nothing is written. Without that
        refusal the directory would hold two files claiming one
        identity, and every later scan of it would refuse for every
        document in it. To write the content as a SECOND part, use
        `save_as_new_document`.

        A `target` that is the file of a DIFFERENT document refuses too
        (`save_would_replace_document`, with `id` the document that
        file holds and `path` the file): the write would delete that
        part from the store.

        Otherwise the scan says which act this is: at the id's own
        scanned path it is a resave of the head `replaces` names, as
        `resave` reads it; for an unclaimed id it is a create at the
        caller's name, which `create` cannot spell because it forces
        `{id}.pncad`, and which only `"overwrite"` names, there being
        no head.

        `target` names a file in THIS store: a bare file name, or a
        path whose parent is `root`, with the `.pncad` extension.
        Anything else refuses (`save_target_not_in_store`) — a
        different root is a different store, and copying a document
        between stores is not this door.

        `missing` is required, as at `create`: where a pinned version
        is held nowhere, `"refuse"` writes nothing and `"keep"` saves
        anyway, leaving it not held. `from_` is as `create` reads it.

        Raises WorkspaceError, typed."""

    def save_as_new_document(
        self,
        doc: Doc,
        target: str,
        *,
        missing: Literal["refuse", "keep"],
        from_: Workspace | Sequence[Workspace] | None = None,
    ) -> tuple[str, str]:
        """Save `doc` AS A NEW DOCUMENT — the same content under a
        fresh random identity, at `target` (a save file of this store,
        read as `save_at` reads it) — and answer
        `(new id, path)`. The SECOND of the two acts a save is
        (ASSEMBLY-DESIGN A4): an explicit fork.

        THE ORIGINAL IS UNTOUCHED, so every inbound `DocRef` pinning
        the old id still resolves to it. That is what a fork means,
        and it is why this act is spelled apart from `save_at` rather
        than being what a save at a second path silently does.

        The fork's CONTENT PIN equals the original's: the pin's
        preimage is `canonical_bytes`, the document's serde form with
        the `id` key removed, so the same content under a fresh
        identity is detectably the same version. The two save FILES
        differ, in the `id:` header line and the snapshot's own id.

        `doc` is not modified: its identity is the caller's value and
        the fresh one is answered here.

        `missing` is required, as at `create`: where a pinned version
        is held nowhere, `"refuse"` writes nothing and `"keep"` saves
        anyway, leaving it not held. `from_` is as `create` reads it.

        Raises WorkspaceError, typed."""

    def update_to_store(self, doc: Doc, id: str) -> list[DocEdit]:
        """The edits that move every reference to `id` onto the
        version the STORE currently holds — `update_references` with
        the pin computed from disk.

        WHEN THIS READS THE STORE: once, now. The pin is recomputed
        from the file at this call and the returned edits carry it as
        a literal. Nothing re-reads later, so a resave between this
        call and the caller's `apply` leaves the applied pin naming
        the older version — the edits are a snapshot, not a
        subscription. Nor does applying them check that the pin
        resolves: a pin is recipe data, and whether it resolves is
        evaluation's question.

        What it does NOT read is `doc` from the store: the document
        passed here is the caller's in-memory value and the edits are
        computed against ITS sites, so a document the store has never
        seen is legal and normal.

        Pure — nothing is applied, nothing is written. Raises
        WorkspaceError, typed; the elaboration's own refusal arrives
        under `variant == "update"`."""

    def __len__(self) -> int: ...

def random_document_id() -> str:
    """Mint a fresh random document identity from OS randomness — the
    interactive-authoring constructor, and the door `Doc()` uses.
    Raises IdentityError if the entropy source refuses; identity is
    never defaulted."""

def content_pin(doc: Doc) -> ContentPin:
    """The document's content pin: which VERSION it is. Raises
    PersistError, typed."""

def canonical_bytes(doc: Doc) -> bytes:
    """The document's canonical semantic bytes — what the pin is the
    SHA-256 of. The same document authored two ways serialises to the
    same bytes. Runs the shared validator first. Raises PersistError,
    typed."""

def header_document_id(text: str) -> str:
    """Read a save file's identity out of its header alone, without
    parsing the body — the store's scan door. Raises PersistError,
    typed."""

NOT_HELD_RECOURSE: Final[str]
"""The recourse sentence a `not_held` message ends on: bring the
version into the store, or accept a version it holds by the recorded
edit; pins never move silently."""

HEAD_MOVED_RECOURSE: Final[str]
"""The recourse sentence a `head_moved` message ends on: overwrite,
save as a new document, or reopen."""

# --- selectors --------------------------------------------------------
# The narrowing language. Patterns and
# predicates are VALUES built here and evaluated in Rust by
# `Evaluation.select` / `select_where`; nothing on this side reads
# geometry or name text. The builder verbs return NEW values (Rust's
# consuming builders, crossed as immutable ones).

class EntityKind:
    """Which entity kind a name denotes."""

    Body: Final[EntityKind]
    Face: Final[EntityKind]
    Edge: Final[EntityKind]
    Vertex: Final[EntityKind]

class SegTag:
    """Which role-segment variant a `SegPat` names — one tag per
    op-minted role, grouped by the op that mints it."""

    OutputBody: Final[SegTag]
    From: Final[SegTag]
    Cap: Final[SegTag]
    Lateral: Final[SegTag]
    RimEdge: Final[SegTag]
    LateralEdge: Final[SegTag]
    CapVertex: Final[SegTag]
    LoftWall: Final[SegTag]
    LoftSeam: Final[SegTag]
    LoftSectionEdge: Final[SegTag]
    LoftSectionVertex: Final[SegTag]
    AtStrut: Final[SegTag]
    Between: Final[SegTag]
    AtFacing: Final[SegTag]
    SubArc: Final[SegTag]
    SubArcJoint: Final[SegTag]
    Turn: Final[SegTag]
    Leg: Final[SegTag]
    LegJoint: Final[SegTag]
    Band: Final[SegTag]
    BandRim: Final[SegTag]
    Meridian: Final[SegTag]
    MeridianVertex: Final[SegTag]
    RevolveCap: Final[SegTag]
    Pole: Final[SegTag]
    AxisEdge: Final[SegTag]
    Seam: Final[SegTag]
    Crossing: Final[SegTag]
    EdgeCrossing: Final[SegTag]
    Merged: Final[SegTag]
    Fragment: Final[SegTag]
    SplitBody: Final[SegTag]
    SectionFace: Final[SegTag]
    SectionEdge: Final[SegTag]
    SplitFragment: Final[SegTag]
    CrossingVertex: Final[SegTag]
    OnToolVertex: Final[SegTag]
    BlendFace: Final[SegTag]
    CornerFace: Final[SegTag]
    TrimEdge: Final[SegTag]
    FootVertex: Final[SegTag]
    EndArc: Final[SegTag]
    Mitre: Final[SegTag]
    TurnFoot: Final[SegTag]
    BandFace: Final[SegTag]
    BandTrim: Final[SegTag]
    BandFoot: Final[SegTag]
    BandCross: Final[SegTag]
    BandCut: Final[SegTag]
    BandSection: Final[SegTag]
    BandSlit: Final[SegTag]
    Inner: Final[SegTag]
    Rim: Final[SegTag]
    HoleRim: Final[SegTag]
    Member: Final[SegTag]
    HostFoot: Final[SegTag]
    ConventionalVertex: Final[SegTag]
    OfPart: Final[SegTag]
    RimStrip: Final[SegTag]
    RimCrossing: Final[SegTag]
    WallEnd: Final[SegTag]

class OpGroup:
    """The op group a role segment belongs to (`SegPat.group`).

    `Shared` groups `OutputBody`; `From`, an entity carried in through
    a read (a union's or intersect's operand entities, a subtract's
    tools'); `ConventionalVertex`; and `OfPart`, a placed part's entity.
    What a subtract, a blend or a shell keeps of its body has the name
    that it had there. The tag names the shape, and which op carried it
    is the minting node's business. `Shell` groups the hollowing verb's cavity twins and rims
    (`Inner`, `Rim`, `HoleRim`, `RimStrip`, `RimCrossing`, `WallEnd`), and `Repetition` a family's `Member`.
    """

    Shared: Final[OpGroup]
    Extrude: Final[OpGroup]
    Revolve: Final[OpGroup]
    Boolean: Final[OpGroup]
    Split: Final[OpGroup]
    Fillet: Final[OpGroup]
    Repetition: Final[OpGroup]
    Shell: Final[OpGroup]

class CapEnd:
    """Which end of the sweep vector a cap face closes (`SegPat.side`)."""

    End: Final[CapEnd]
    Start: Final[CapEnd]

class MeridianEnd:
    """A revolve meridian end (`SegPat.side`)."""

    Start: Final[MeridianEnd]
    End: Final[MeridianEnd]
    Seam: Final[MeridianEnd]

class RimSupport:
    """Which support of a rim blend, by its ROLE in the carve
    (`SegPat.side`): `Host` is the planar support wherever the rim has
    one, `Mate` the other side."""

    Host: Final[RimSupport]
    Mate: Final[RimSupport]

class CurveKind:
    """Which curve variant an edge's certified carrier is — the EXACT
    atom `GeomPred.curve_kind` matches on."""

    Line: Final[CurveKind]
    Circle: Final[CurveKind]
    Ellipse: Final[CurveKind]
    Spiric: Final[CurveKind]
    Nurbs: Final[CurveKind]

class SurfaceKind:
    """Which surface variant a face is (`GeomPred.surface_kind`,
    `GeomPred.adjacent_kinds`)."""

    Plane: Final[SurfaceKind]
    Cylinder: Final[SurfaceKind]
    EllipticCylinder: Final[SurfaceKind]
    Cone: Final[SurfaceKind]
    Sphere: Final[SurfaceKind]
    Spheroid: Final[SurfaceKind]
    Torus: Final[SurfaceKind]
    Spindle: Final[SurfaceKind]
    Nurbs: Final[SurfaceKind]
    Approx: Final[SurfaceKind]

class Cmp:
    """The comparison `GeomPred.plane_distance` makes: the sign
    trilean, never a bare float equality. A candidate whose margin
    lands INSIDE the ε-band answers neither strict arm and refuses
    (`SelectRefusal`, `reason="in_band"`)."""

    Approx: Final[Cmp]
    Greater: Final[Cmp]
    Less: Final[Cmp]

class Lean:
    """How a face leans against `GeomPred.face_lean`'s pull, by the normal
    pointing out of the material. Every face it reads is exactly one:
    `With` the pull and nowhere against it (a drafted wall, the cap the
    pull is named by), `Against` it and nowhere with it (an undercut
    wall, the cap at the other end), `Parallel` to it (an undrafted
    wall), or `Both` in different parts (a rod lying across the pull)."""

    With: Final[Lean]
    Against: Final[Lean]
    Parallel: Final[Lean]
    Both: Final[Lean]

class EdgeTurn:
    """Which way an edge turns, by the angle its material fills there
    (`GeomPred.edge_turn`). `Convex` is less than a half turn (the
    outside of a box, the rim of a drilled hole), `Concave` more than one
    (the foot of a boss, the floor of a pocket), and `Smooth` a half turn:
    the two faces share a tangent plane and carry on past each other, as a
    fillet does into the wall beside it.

    The word is about the angle and not about contact: an edge where the
    material thins to nothing is `Convex`, though its faces are tangent
    there, and one where the gap thins to nothing is `Concave`."""

    Convex: Final[EdgeTurn]
    Smooth: Final[EdgeTurn]
    Concave: Final[EdgeTurn]

class SegPat:
    """A pattern over ONE role segment: which variant, which side,
    what its sub-name arguments look like."""

    @staticmethod
    def any() -> SegPat: ...
    @staticmethod
    def tag(tag: SegTag) -> SegPat: ...
    @staticmethod
    def group(group: OpGroup) -> SegPat: ...
    def side(self, side: CapEnd | MeridianEnd | RimSupport) -> SegPat: ...
    def of(self, args: list[NamePat]) -> SegPat:
        """Constrain the segment's sub-name arguments: the slotted
        ones as a PREFIX, then each pattern past them a DISTINCT member
        of the segment's set, in any order (a seam's sides, `Merged`
        constituents, an `EdgeCrossing`'s lines, a band's chain)."""

class NamePat:
    """A pattern over a whole stable name: entity kind, minting node,
    and the shape of the role path."""

    @staticmethod
    def any() -> NamePat: ...
    @staticmethod
    def of_kind(kind: EntityKind) -> NamePat: ...
    def node(self, node: NodeId) -> NamePat: ...
    def path(self, path: list[SegPat]) -> NamePat:
        """Constrain the role path, segment for segment. Which piece of
        a thing a name is may be left out: `[LoftWall]` matches every
        piece of a loft's wall, so one drawn side may answer with several
        names, and `[LoftWall, SubArc]` the pieces of the cut arcs alone.
        So may which stretch of a seam, or of a set of flush edges: `[Seam]`
        matches each of them.
        Not yet: a rim or a loft's seam cut where its crease turns is
        `[RimEdge, Fragment]`, which `[RimEdge]` misses
        (`work/refs/a-pattern-of-a-loft-edge-misses-its-pieces-where-it-turns.md`).
        A seam junction's lines, a set, come in any order."""

    def seg(self, seg: SegPat) -> NamePat:
        """Constrain the role path to ONE segment, or to the pieces of
        what that segment names."""

    def matches(self, name: str) -> bool:
        """Whether a materialized name matches. `name` is the opaque
        text a materializer answered with — the BINDING reads it (the
        one licensed reader), your code never does."""

class Selector:
    """A UNION of name patterns — the STRUCTURAL selector language,
    matched on name shape alone. Geometry is `select_where`'s second
    stage, never a pattern field."""

    @staticmethod
    def of(pat: NamePat) -> Selector: ...
    @staticmethod
    def any_of(pats: list[NamePat]) -> Selector:
        """The union of these patterns. An EMPTY selector matches
        nothing."""

    def or_(self, pat: NamePat) -> Selector:
        """The union with one more pattern — Rust's `.or`; the
        trailing underscore is the `inch` precedent (`or` is a Python
        keyword)."""

    def matches(self, name: str) -> bool: ...

class GeomPred:
    """One geometric atom; a `list[GeomPred]` is their CONJUNCTION.

    The atoms split EXACT/DECIDED and the split is typed, not
    flattened: the three kind atoms read the carrier's enum tag —
    total, cannot refuse — while `plane_distance` and `face_lean` are
    real length comparisons through the margin funnel, whose in-band
    candidates refuse as `SelectRefusal` rather than being silently included or
    dropped. `edge_turn` is neither: see it."""

    @staticmethod
    def curve_kind(kinds: CurveKind | list[CurveKind]) -> GeomPred:
        """EXACT: the edge's certified carrier is one of these kinds.
        A list is a SET (one predicate says "a line or an arc"); an
        empty list matches nothing."""

    @staticmethod
    def surface_kind(kinds: SurfaceKind | list[SurfaceKind]) -> GeomPred:
        """EXACT: the face's surface is one of these kinds."""

    @staticmethod
    def adjacent_kinds(
        a: SurfaceKind | list[SurfaceKind],
        b: SurfaceKind | list[SurfaceKind],
    ) -> GeomPred:
        """EXACT: the two faces across an EDGE have kinds drawn one
        from each set — UNORDERED, so `(Plane, Sphere)` matches a rim
        whichever side carries which."""

    @staticmethod
    def plane_distance(face: str, cmp: Cmp, value: Formula) -> GeomPred:
        """DECIDED: the entity's signed distance from the plane of one of
        the selected body's own planar faces, along its outward normal,
        against a stated length `Formula`. `face` is opaque name text
        (`Evaluation.all_faces` / `select`) naming a face of the body
        selected from, which keeps the rule equivariant: the face moves
        with the body. A face that is not planar refuses
        `not_a_plane` at `select_where`, one the body does not hold
        `face_unresolved`.

        The value is not a node slot, so its dimension is checked
        where the predicate is prepared: anything but a length is
        `SelectRefusal` (`not_a_length`) at `select_where`. Nor is
        there a document to read a name against, so a formula that
        writes one refuses here: `EvalError`, `unlowered_name`."""

    @staticmethod
    def face_lean(pull: str, leans: Lean | list[Lean]) -> GeomPred:
        """DECIDED: how the face leans against a pull direction is one of
        these leans. A list is a set, and an empty list matches nothing:
        `Lean.Parallel` is the walls still to draft,
        `[Lean.Against, Lean.Both]` every face that leans back anywhere
        (the undercuts, and the cap away from the pull), and
        `[Lean.With, Lean.Parallel]` all that a half drawn off along the
        pull releases.

        The pull is the way the planar face `pull` faces: its outward
        normal, so the rule moves with the body. `pull` is named as
        `plane_distance`'s `face` is, and refuses as it does. The
        opposite pull is asked for by the opposite `Lean`s.

        A face leans one way where one of its steepest lines moves more
        than ε sideways as it leans that way: on a planar wall, the sine
        of its lean times its longest such line. The whole face answers,
        never its surface past its edges. It refuses `SelectRefusal`
        wherever the answer could change whether the face is in the set:
        `in_band` between ε and K·ε, and on a face whose run is
        bounded too loosely to say, though its lean may not be in doubt;
        `lean_unread` on a spline or a spindle face. Putting `surface_kind` ahead of this atom
        leaves the faces of the other kinds out of the answer, so look at
        them by themselves."""

    @staticmethod
    def edge_turn(turns: EdgeTurn | list[EdgeTurn]) -> GeomPred:
        """KEPT: the edge turns one of these ways, by the angle its
        material fills there. A list is a set:
        `[EdgeTurn.Convex, EdgeTurn.Concave]` is the sharp edges.

        It reads what the kernel decided when it accepted the body, so it
        has no margin. It refuses `SelectRefusal`: `no_turn_asked` on an
        empty list, and `turn_unread` where the body keeps no answer to
        an edge. That is ordinary beside a spline face: a loft that wraps
        one outline onto another has such seams. The message names the
        first and counts the others. An atom earlier in the list that
        tells such edges from the rest, where there is one, leaves them
        unread and out of the answer, so look at them by themselves.
        Often there is none: the other seams of that loft have the same
        role and the same kinds, and do have an answer. Non-edge names
        never match."""


# Minting a revolve's role name: the four doors that ANSWER a name
# rather than selecting one. `select` answers names FROM an
# evaluation; a selection that is AUTHORED — `Node.fillet`'s frozen
# selection, `Node.shell`'s open list — is written before any
# evaluation of the minting node exists, so its names are spelled,
# and these spell them. The answer is the SAME text a materializer
# answers for that entity, byte for byte: one alphabet, minted on
# either side of the boundary. The text stays opaque — a caller
# composes by naming a ROLE, never by assembling the serialization.

def band(node: NodeId, piece: Piece) -> str:
    """The band face swept from the profile piece `piece` on the revolve
    at `node`: on a full revolve, the whole turn's one face.

    `piece` is a `Piece`, from `Doc.piece`: the step that drew a
    segment, by its minted id, and its role in that step's list — so
    the name stays the name of that piece whatever later moves the
    segment. The kind is fixed at the role's own — a face — which is
    the field a hand-written name gets wrong silently until emission
    refuses it."""

def band_rim(node: NodeId, piece: Piece) -> str:
    """The latitude rim at the vertex the profile piece `piece` starts
    at — the edge between the band of the piece ending there and the
    piece's own. An edge."""

def meridian_vertex(end: MeridianEnd, node: NodeId, piece: Piece) -> str:
    """The meridian vertex at `end`: the copy of the vertex the profile
    piece `piece` starts at, on a wedge cap plane (`MeridianEnd.Start`,
    `MeridianEnd.End`) on a partial revolve, or the surviving meridian
    vertex (`MeridianEnd.Seam`) on a full one. A vertex."""

def carried(node: NodeId, read: Var, inner: str) -> str:
    """The name an entity takes at `node`, an operation that gathers
    bodies (a union, an intersection, an assemble, or a cut for its
    tools): the name `inner` it had in the table of `read`, the read that
    `node` takes its body in through, wrapped. What a cut, a blend or a
    shell keeps of the body it changes keeps its name, unwrapped.

    `inner` is a name text like any other, and the kind is its own: it
    is the same entity, so the wrapper renames it without re-kinding
    it. Text that is not a name at all
    raises `ValueError`."""

# --- values -----------------------------------------------------------

class MassProperties:
    """Volume in m^3 and area in m^2 — dimensions outside D6's closed
    set, so they cross as canonical-unit floats. Each is the middle of
    an enclosure whose half-width is the pad beside it, and the true
    value is within the two up to floating-point rounding. The repr
    shows both: `volume=9.0 ± 0.0 m^3`."""

    @property
    def volume(self) -> float: ...
    @property
    def surface_area(self) -> float: ...
    @property
    def volume_pad(self) -> float: ...
    @property
    def area_pad(self) -> float: ...

class Settle:
    """What a measurement is asked: a sign, a relation against a volume
    bound, a containment, or a resolution. There is no default: every
    measurement door takes one. Frozen; build one with a constructor."""

    @staticmethod
    def sign() -> Settle:
        """The volume's sign: `verdict` is `"outer"` (positive) or
        `"void"` (negative). Recorded under
        `pncad_py::PyMeasureRead::Sign`."""
    @staticmethod
    def at_most(bound: float, tolerance: float) -> Settle:
        """The volume at most `bound` (m^3), within `tolerance` (m^3,
        zero or more): `verdict` is whether it holds. It holds where no
        move of the boundary's points by less than the run's tolerance
        takes the volume past `bound + tolerance`, and fails where every
        such move leaves it past. Where some would and some would not,
        the model does not determine it, and it raises (`measure_refusal
        == "undetermined"`) with the least tolerance it would hold with.
        There is no default tolerance. A negative one raises
        (`"negative_tolerance"`). Recorded under
        `pncad_py::PyMeasureRead::AtMost`."""
    @staticmethod
    def at_least(bound: float, tolerance: float) -> Settle:
        """The volume at least `bound` (m^3), within `tolerance` (m^3,
        zero or more): `at_most`'s mirror. Recorded under
        `pncad_py::PyMeasureRead::AtLeast`."""
    @staticmethod
    def contains(lo: float, hi: float) -> Settle:
        """The volume within `[lo, hi]` (m^3): `verdict` is whether it
        holds. Its two ends are its room, each held as `at_least`'s and
        `at_most`'s bound with no tolerance. Recorded under
        `pncad_py::PyMeasureRead::Contains`. A `lo` above `hi` names no volume and
        raises (`measure_refusal == "empty_contains"`)."""
    @staticmethod
    def resolution(length: Length) -> Settle:
        """The measured surface refined until its enclosure spans at
        most `length` of mean boundary displacement over the surface as
        a whole — the predicate of a caller that wants the number.
        Decides nothing and is recorded nowhere. A length finer than the
        tolerance raises (`measure_refusal ==
        "resolution_finer_than_eps"`)."""
    def within(self, budget: float) -> Question:
        """The question this predicate is asked as, spending at most
        `budget` readings of the measured surface to resolve it. A
        reading is every face's first round, and every measurement
        door here continues a quadrature the validity gate already ran
        (`Body.mass_properties`, `Body.validate_geometric_measured`,
        `StepImport.measure`), so the budget is spent past the rounds
        the gate ran: `within(1.0)` already refines. It refines where
        the enclosure is widest. There is no default. A budget under one
        reading raises (`measure_refusal == "budget"`)."""

class Question:
    """A measurement's question: its predicate and the budget its
    caller states with it, in readings of the measured surface
    (`Settle.within`). Every measurement door takes one. Frozen."""

    @property
    def settle(self) -> Settle: ...
    @property
    def budget(self) -> float: ...

class MassMeasurement:
    """What a measurement reached: the narrowest enclosure, why it
    stopped, and what a deciding predicate decided.

    `stop` is `"settled"` (a deciding predicate settled), `"met"` (the
    measured surface met the resolution), `"floor"` (refinement stopped
    paying short of the question), `"wall"` (the question's budget ran
    out) or `"band"` (no narrower enclosure would read the sign): `topo::Stop`'s variants, in order. `verdict` is the
    `SettleVerdict` a deciding predicate settled on, spelled as its words:
    `"outer"` or `"void"` for `Settle.sign()`, a bool for
    `Settle.at_most`, `Settle.at_least` or `Settle.contains`, and `None`
    otherwise."""

    @property
    def enclosure(self) -> MassProperties: ...
    @property
    def stop(self) -> Literal["settled", "met", "floor", "wall", "band"]: ...
    @property
    def verdict(self) -> Literal["outer", "void"] | bool | None: ...
    def met(self) -> MassProperties:
        """The enclosure as a number, where the measurement met its
        resolution (`stop == "met"`); `topo::MassMeasurement::met`.
        Otherwise raises `ValidationError` with `measure_refusal ==
        "unmet"` and `stop`, the stop the measurement reached instead,
        so a bracket that stopped short is never read as a number."""

class Body:
    """A solid body — an opaque handle with curated doors.

    A body also carries the DECLARED CONTACTS its producer minted for
    it, which is the second argument `validate_pseudomanifold` takes
    in Rust. It has no Python spelling and needs none: it is captured
    with the body rather than passed, because a record set belongs to
    one body and pairing it with another is the mistake the tier-3′
    contract exists to refuse."""

    def mass_properties(self, question: Question) -> MassMeasurement:
        """Volume and area enclosures of a FINISHED body under
        `question`, and why the measurement stopped.

        Both are sums over the body's solids: material or a wall that two
        solids share counts in both, and `run_checks` reports an overlap.
        The measure of the merged material is the union's.

        The measurement reads a body that passes tier 3, so this IS
        `validate_geometric_measured(question)`: the gate runs, and its
        own certified quadrature, continued under `question`, is the
        answer — one quadrature. A body tier 3 refuses raises
        `ValidationError` (`door == "validate_geometric"`, its findings
        as that door reports them) instead of being measured. A
        resolution the quadrature cannot reach is not a refusal: the
        `MassMeasurement`'s `stop` is `"floor"` or `"wall"`, and its
        enclosure is the bracket it reached.

        The question is a continuation: the gate already read the
        surface, so `budget` readings are spent past the gate's rounds,
        and `within(1.0)` already refines. A budget under one reading
        raises before the gate runs."""
    def validate(self) -> None: ...
    def validate_closed(self) -> None: ...
    def validate_geometric(self) -> None: ...
    def validate_geometric_measured(self, question: Question) -> MassMeasurement:
        """Tier 3 and a measurement under `question`, in ONE certified
        quadrature.

        Check 7 IS a certified quadrature, and a measurement after it
        would start another from round 0. This door keeps the
        certificate the gate decided the sign on and continues that
        quadrature under `question`. `mass_properties(question)` is this
        door.

        The question is a continuation: the gate already read the
        surface, so `budget` readings are spent past the gate's rounds,
        and `within(1.0)` already refines. A budget under one reading
        raises before the gate runs.

        A measurement that cannot be made raises `ValidationError` with
        `reason == "mass_properties_failed"` and `measure_refusal`
        naming which: `"face"`, `"ring_on_curved_face"`, `"corrupt"`,
        `"no_carrier_edge"`, `"no_outline"` (a face whose outline is a
        single vertex) or `"band"` (no enclosure),
        `"poisoned"` (the predicate's margin could not be read),
        `"resolution_finer_than_eps"`, `"budget"` (a budget under one
        reading), `"empty_contains"` (a `Settle.contains` whose `lo` is
        above its `hi`), `"negative_tolerance"`, `"undetermined"` (a
        claim that holds of some of the bodies within the run's tolerance
        of this one and fails of others) or `"undecided"`: a deciding
        predicate still undecided where the question can refine no
        further. The last two carry `volume`, the enclosure's ends
        `(lo, hi)` read outward. An undecided one adds `stop`, `"wall"`
        or `"floor"`; an undetermined one `change`, the most (m^3) that a
        move of the boundary's points by less than the run's tolerance
        changes the volume by (a bound from above, up to some 15% over
        on a spline face, and far more on one whose neighbouring weights
        are ten times apart); `tolerance`, the least the claim would hold with
        (`range`, `(lo, hi)`, for a `Settle.contains`), over the least at
        that change by at most an eighth of it, or by the width of
        `volume` where the budget ran out first; and `eps`, a run's
        tolerance (m) that would decide the claim as it stands, or
        `None`."""
    def validate_pseudomanifold(self) -> None:
        """Tier 3′, the ladder's fourth rung: tier 3's whole local
        battery PLUS the global coincidence census tier 3 defers,
        certified against this body's OWN declared contacts.

        Every coincidence the census finds must be backed by a
        declaration and every declaration must have a geometric
        witness — neither direction is blessed from discovery. So the
        verdict turns on which door minted the body, and that is the
        contract rather than a wrinkle: an instance of an assembly
        carries the records its document's census minted for the seats
        between copies and passes over them, while `product`, which
        gathers the same solids and records nothing, reports every seat
        as an unrecorded contact. With no
        declarations at all this is simply the strictest rung — the
        census still runs, and on a body with no coincidences it finds
        nothing.

        Raises `ValidationError` with `door` and `failure_count`, as
        the other three rungs do."""
    def tessellate(self, chordal: Length) -> Mesh:
        """Triangulate every face within `chordal` of the exact
        surface — the ladder's step 4.

        `chordal` is a DISTANCE (δ), and it is not the kernel's ε:
        δ says how coarsely a VIEW of the model may approximate it,
        ε says what the model IS. Two budgets see the same body, and
        no kernel state depends on δ.

        Nothing is pre-checked: a zero, negative or non-finite budget
        is the kernel's own `TessellateError`, raised here."""

class FaceCensus:
    """What one region contributes to the body, in faces, edges and
    vertices.

    Two of these ride every `StructureNormalization` — the counts the
    file states for the region, and the counts the mint left it with."""

    @property
    def faces(self) -> int: ...
    @property
    def edges(self) -> int: ...
    @property
    def vertices(self) -> int: ...
    def __eq__(self, other: object) -> bool: ...

class StructureNormalization:
    """One re-minted boundary graph, reported as data: the file's locus
    was adopted whole, but its tessellation is not representable, so
    the kernel cut the same surface its own way and says which.

    Volume and validity are exact either way; what changed is only the
    cut, and the two censuses are that change counted.

    `promoted_to` and `residual` are `surface_promotion`'s payload and
    `curve_promoted`'s (whose `face` is the curve's entity id), `kept`
    and `joined` are `one_record`'s (the surface record kept and the one
    its faces left), `singularity` is `chart_singularity_vertex`'s
    (`interior` or `inside_edge`), and `transform`
    and `moved_by` are `placement_snapped_to_identity`'s (the placement
    the import read as the identity, and the farthest a point of the
    session box moved, in metres) and `placement_read_as_stated`'s (the
    placement whose pair the file lists the other way round, and the
    farthest its two readings put a point apart; `moved_by` also `one_record`'s,
    the farthest a face on either of two records of one surface lies
    from the other's, `snapped`'s, how far the snap catalogue moved a
    point of a surface's faces (`relation` is which construction moved
    it: `coaxial`, `tangent` or `axis_normal`; `face` the surface
    record's entity id), `vertex_built`'s, how far the build moved a
    vertex from its printed point, whose `face` is then the
    `VERTEX_POINT`'s entity id, and `carrier_built`'s, how far apart the
    printed carrier and the built edge stand, whose `face` is the
    `EDGE_CURVE`'s: a bound on how far the printed one stands off the
    built, or a distance the built edge is proved to run off the printed,
    whichever is more, so it says no direction; the bound may overstate
    by up to the file's uncertainty, or the run's tolerance where that is
    more), each `None` on the other arms —
    present on every row, so a read never raises and a caller never has
    to branch on `kind` first. On `placement_snapped_to_identity` and
    `placement_read_as_stated`, `face` is the
    transformation's entity id, the row naming no face."""

    @property
    def face(self) -> int: ...
    @property
    def kind(self) -> str: ...
    @property
    def promoted_to(self) -> Optional[str]: ...
    @property
    def residual(self) -> Optional[float]: ...
    @property
    def kept(self) -> Optional[int]: ...
    @property
    def joined(self) -> Optional[int]: ...
    @property
    def singularity(self) -> Optional[str]: ...
    @property
    def relation(self) -> Optional[str]: ...
    @property
    def transform(self) -> Optional[int]: ...
    @property
    def moved_by(self) -> Optional[float]: ...
    @property
    def file_census(self) -> FaceCensus: ...
    @property
    def kernel_census(self) -> FaceCensus: ...

class CurvePromotion:
    """One promoted curve carrier: the file stated a NURBS carrier
    whose deviation from an analytic curve certified at the import's
    tolerance, so the edge adopted on the analytic carrier.

    It re-mints nothing, which is why it carries no census and why its
    key is a curve entity rather than a face."""

    @property
    def curve(self) -> int: ...
    @property
    def kind(self) -> str: ...
    @property
    def residual(self) -> float: ...

class PlacedInstance:
    """One materialized assembly instance — what the file said about
    one solid of the imported body.

    Every entity field names a real record in the file, or is `None`
    because the file states no assembly: a file with no assembly
    vocabulary still gets one row per solid, so a caller never has to
    ask whether the record exists. `placement` is `None` for the
    identity, which is what the file stating nothing means."""

    @property
    def index(self) -> int: ...
    @property
    def solid(self) -> int: ...
    @property
    def component(self) -> int: ...
    @property
    def occurrence(self) -> Optional[int]: ...
    @property
    def relationship(self) -> Optional[int]: ...
    @property
    def transform(self) -> Optional[int]: ...
    @property
    def within(self) -> list[HeldBy]:
        """The placements of the assemblies that hold this occurrence,
        the nearest first; empty where nothing holds it. Two copies of
        one sub-assembly hold the one `occurrence`, and differ here."""
    @property
    def placement(self) -> Optional[Frame]: ...
    @property
    def eps_in(self) -> float:
        """The input tolerance this solid was read at, in metres: the
        call's `eps_in`, or the uncertainty the solid's own part declares."""

class PassedOver:
    """One thing that a STEP file states and the import did not read.
    What is known to make the body returned wrong refuses instead."""

    @property
    def id(self) -> int:
        """The record passed over."""
    @property
    def keyword(self) -> str:
        """Its type, as the file spells it."""
    @property
    def representation(self) -> int | None:
        """The representation that holds it, for an item of one."""
    @property
    def why(self) -> str:
        """`restated` (a shape that was read, stated over again where it
        stands), `linked` (a tessellation that the file links to one),
        `no_material` (a curve, a point or an annotation),
        `not_the_parts_shape` (its representation is of something else),
        `unheld` (a surface or a face that no representation holds),
        `states_no_place` (the one use of a part, with no placement
        stated), `no_shape_read` (a use of a part that no shape read is
        known to be of: `body` is without it, or may have fewer copies of
        it than the file uses), `placed_more_often` (a use that more
        placements are linked to than it is uses: `body` has a copy for
        each), or `unknown` (a kind that
        the importer does not know, so it cannot say that `body` is
        right without it)."""

class HeldBy:
    """One placement of an assembly that holds an instance
    (`PlacedInstance.within`), as the file's own records of it."""

    @property
    def relationship(self) -> int: ...
    @property
    def transform(self) -> int: ...
    @property
    def occurrence(self) -> Optional[int]: ...

class ImportReport:
    """What a successful STEP import produced: the body, the gate's own
    certificate of it, and the record of what the adoption changed.

    `measure(settle)` measures the body through the certificate the
    import's at-rest gate decided the body's orientation invariant on —
    NOT a second computation: it continues the gate's rounds, where
    `report.body.mass_properties(settle)` runs the certified quadrature
    again from round 0. The import itself measures nothing: it has no
    purpose to state.

    The five lists are the adoption's own report, as data
    rather than prose: every boundary graph re-minted, every NURBS
    curve carrier adopted as an analytic one, one assembly row per
    solid — kept whether or not the file states an assembly — what the
    file states beside its shape that was not read, and what lies
    between two of its solids and is on no record."""

    @property
    def body(self) -> Body: ...
    def measure(self, question: Question) -> MassMeasurement:
        """The body measured under `question` through the gate's
        certificate. Raises as `Body.validate_geometric_measured`'s
        measurement does.

        The question is a continuation: the import's gate already read
        the surface, so `budget` readings are spent past its rounds, and
        `within(1.0)` already refines."""
    @property
    def eps_in(self) -> float: ...
    @property
    def normalizations(self) -> list[StructureNormalization]: ...
    @property
    def promotions(self) -> list[CurvePromotion]: ...
    @property
    def instances(self) -> list[PlacedInstance]: ...
    @property
    def passed_over(self) -> list[PassedOver]:
        """What the file states beside its shape that the import did not
        read, and why `body` was returned without it."""
    @property
    def findings(self) -> list[ValidationFinding]:
        """What the at-rest census found between two solids of `body` and
        did not record: an overlap, or a pair it could not read, with
        every touch between those two. Each says which two in its
        `solids`. Reported and never raised; empty where each meeting of
        two solids is recorded."""

class Mesh:
    """A tessellated body: one shared position buffer, and one
    triangle patch per face.

    Adjacent faces share position INDICES along their common
    boundary, so a closed body's mesh is watertight by construction —
    which is why a Python-side check of that contract compares
    indices and never coordinates.

    No arena key crosses. A patch's face, a boundary's edge and their
    vertex back-references are keys, so a patch is addressed by INDEX
    here and a boundary polyline is a run of position indices with
    nothing else in it.

    What the index is FOR, beside drawing, is `NodePick.patch_names`:
    it answers one stable name per patch, in patch order, so a viewer
    goes from the patch it drew to the name it can select with without
    the key ever leaving. `NodePick.boundary_names` is the edge twin,
    entry for entry with `boundaries`."""

    @property
    def positions(self) -> list[tuple[Length, Length, Length]]:
        """The shared position buffer, in the kernel's minting order:
        topology vertices, then per-edge chord points, then per-face
        interior grid points."""

    @property
    def chordal(self) -> Length:
        """δ, the chordal budget the mesh was tessellated at: what a
        refusal to write it names."""

    @property
    def triangles(self) -> list[tuple[int, int, int]]:
        """Every patch's triangles, concatenated in the fixed export
        order — the same walk the STL writers make, so these and an
        exported file agree facet for facet.

        Indices point into `positions`, and the winding is OUTWARD
        against each triangle's own face (counterclockwise seen from
        outside the material), already stated in the outward frame: do
        not re-apply a face sense on top of it. A divergence-theorem
        volume over these triangles is the body's where the mesh bounds
        a region; its sign alone does not say that it does: the STL
        writers ask it."""

    @property
    def patch_count(self) -> int: ...
    @property
    def triangle_count(self) -> int: ...
    def patch(self, index: int) -> list[tuple[int, int, int]]:
        """One face's triangles. Raises `IndexError` past the end."""

    @property
    def boundaries(self) -> list[list[int]]:
        """Every edge's chord polyline, as index runs into `positions`,
        in the kernel's edge order.

        The same alphabet `triangles` speaks: the surface is drawn from
        the triangles, the MODEL's edges from these — a wireframe or a
        hidden-line view. Each polyline runs in its edge's intrinsic
        direction and carries at least two indices; an edge that closes
        on itself repeats its vertex index at both ends, so a closed
        edge is `line[0] == line[-1]`, decided on indices and never on
        coordinates.

        They are answered whole rather than one at a time because
        there is no concatenated spelling to be separable from: a run
        of indices means nothing joined to the next edge's. A
        polyline's POSITION here is the handle
        `NodePick.boundary_names` inverts, entry for entry."""

    def to_stl_ascii(self, solid_name: Optional[str] = None) -> str:
        """The ASCII STL text, `solid <name>` first line.

        Written only where each solid's mesh bounds a region on the
        coordinates the file holds; otherwise raises `StlError`, naming
        δ and what failed. The name is validated, not sanitized: a character outside the
        printable ASCII the single-line grammar admits raises
        `StlError`. Omitted, it is the Rust default — the generic part
        name `AsciiOptions` carries, so the file this door writes with
        no arguments is the file a Rust caller gets with none."""

    def to_stl_binary(self, header: Optional[str] = None) -> bytes:
        """The binary STL bytes.

        Written only where each solid's mesh bounds a region on the
        coordinates the file holds; otherwise raises `StlError`, naming
        δ and what failed. `header` is the 80-byte header field's free text —
        conventionally the producer. A header that does not fit, or
        that would make the file sniff as ASCII STL, raises
        `StlError` rather than being truncated or written. Omitted, it
        is the Rust default — the producer text `BinaryOptions`
        carries, not 80 zero bytes."""

class Measurement:
    """A `Measure` node's evaluated quantity: the value with the F1
    dimension it was measured in. Values are canonical kernel units
    (metres, radians); `length` is the typed spelling for a Length."""

    @property
    def dimension(self) -> str: ...
    @property
    def value(self) -> float: ...
    @property
    def length(self) -> Optional[Length]: ...

class SideChange:
    """Where a face passes through another, and from which side to
    which: the box in space holding every point where a path of the
    first face can meet the second face's carrier, and that carrier's
    distance at the path's two ends, the first on its positive side and
    the second on its negative one, verified at `f64`."""

    @property
    def low(self) -> tuple[Length, Length, Length]:
        """The box's low corner."""
    @property
    def high(self) -> tuple[Length, Length, Length]:
        """The box's high corner."""
    @property
    def distances(self) -> tuple[Length, Length]:
        """How far the path's two ends stand from the second face's
        carrier, on its positive side and on its negative one."""

class ClearancePair:
    """Two face points and their distance: the pair a clearance verdict
    was decided on, verified at `f64`."""

    @property
    def a(self) -> tuple[Length, Length, Length]:
        """The point on the first seat's face."""
    @property
    def b(self) -> tuple[Length, Length, Length]:
        """The point on the second seat's face."""
    @property
    def distance(self) -> Length: ...

class Undercut:
    """A line along a claim's pull that leaves the body and enters it
    again, in the pull's direction, in the body's space."""

    @property
    def leaves(self) -> Optional[str]:
        """The name of the face it leaves by. None for a face with no
        name."""
    @property
    def enters(self) -> Optional[str]:
        """The name of the face it enters again by. None for a face with
        no name."""
    @property
    def start(self) -> tuple[Length, Length, Length]:
        """Where it leaves."""
    @property
    def end(self) -> tuple[Length, Length, Length]:
        """Where it enters again."""
    @property
    def gap(self) -> Length:
        """At least how far apart the two are. It is the overhang on this
        one line: the part may overhang by much more elsewhere."""
    @property
    def reach(self) -> Length:
        """A distance within which every other line along the pull leaves
        and enters again too."""

class ShortFace:
    """A face that leans by less than a claim asks, in the body's
    space."""

    @property
    def face(self) -> Optional[str]:
        """The face's name. None for a face with no name."""
    @property
    def at(self) -> tuple[Length, Length, Length]:
        """The point of it that leans the least, of those read."""
    @property
    def lean(self) -> Angle:
        """The angle it leans by there."""
    @property
    def behind(self) -> tuple[Length, Length]:
        """How far sideways it falls behind the asked angle: at least the
        first and at most the second."""
    @property
    def tall(self) -> tuple[Length, Length]:
        """How tall the part of it that falls behind is, along the pull:
        at least the first and at most the second."""

class Verdict:
    """An `Assertion` node's verdict — REPORT ONLY: reading it changes
    nothing about the document, and a violated assertion gates no
    build. Three states, kept three: `holds` is None where there is no
    verdict — a value claim the run's tolerance could not separate from
    its bound (`"Unevaluated"`), a clearance the engine refused
    (`"Refused"`), or a release or a least draft that was not decided
    (`"NotDecided"`). None of the three is a pass.

    A verdict has no truth value: `bool(verdict)`, and so `if verdict:`
    and `assert verdict`, raises TypeError. Read `holds`.

    A value claim carries `measured` and `bound`. A clearance claim
    carries neither, since no clearance value exists: it carries the
    `pair` that decided it when one did, and a refusal's class as
    `refusal`. A release that does not hold carries its `undercut`, and a
    least draft its `short` face. `reason` says why there is no verdict,
    with its recourse."""

    def __bool__(self) -> NoReturn: ...

    @property
    def status(self) -> str:
        """`"Holds"`, `"Violated"`, `"Unevaluated"`, `"Refused"` or
        `"NotDecided"`."""
    @property
    def holds(self) -> Optional[bool]: ...
    @property
    def measured(self) -> Optional[float]: ...
    @property
    def bound(self) -> Optional[float]: ...
    @property
    def reason(self) -> Optional[str]: ...
    @property
    def refusal(self) -> Optional[str]:
        """A refused clearance's class (`needs_certifying_lane`, ...)."""
    @property
    def pair(self) -> Optional[ClearancePair]:
        """The pair that decided a clearance: closer than its lower
        bound (`"Violated"`), or within its upper bound (`"Holds"`).
        None for a value claim, a refusal, a clearance decided over
        every pair at once, and one decided by the seats sharing
        material (`buried`)."""
    @property
    def buried(self) -> Optional[tuple[Length, Length, Length]]:
        """A point of one seat that lies in the other seat's material,
        when the seats sharing material decided a clearance: below its
        lower bound (`"Violated"`), or within its upper bound
        (`"Holds"`). None otherwise."""
    @property
    def side_change(self) -> Optional[SideChange]:
        """Where the body crosses itself, a face passing through
        another from one side of it to the other (`"Violated"`). None
        otherwise."""
    @property
    def undercut(self) -> Optional[Undercut]:
        """The line that shows a body does not release (`"Violated"`).
        None otherwise."""
    @property
    def short(self) -> Optional[ShortFace]:
        """The face that shows a least draft does not hold
        (`"Violated"`). None otherwise."""

class Value:
    """A node's successful value."""

    @property
    def kind(self) -> str: ...
    def body(self) -> Body: ...
    def bodies(self) -> list[Body]: ...
    def members(self) -> list[tuple[list[int], Value]]:
        """A family's members (D10 `[repetition]`), in index order: each
        member's index values, outermost first, and its value. Empty for
        a node evaluated once."""
    def split(self) -> tuple[Optional[Body], Optional[Body]]: ...
    def measure(self) -> Measurement: ...
    def assertion(self) -> Verdict: ...

class Pose:
    """A frame read off stored geometry: an origin plus the carrier's
    own reference directions, verbatim — what `Evaluation.face_frame`
    and `edge_frame` answer with.

    `origin` is the CARRIER's distinguished point (a plane's origin, a
    cylinder's axis point, a circle's centre), dimensioned; it need
    not lie inside the trimmed face. `axis` is the carrier's principal
    direction, dimensionless, and it is the CHART's direction — NOT
    corrected by the face's orientation sense, which rides beside it
    as `sense`. The outward normal is `sense * axis`, formed by the
    reader.

    `u_ref` is the in-frame reference direction where the carrier's
    convention fixes one and `None` where it fixes none: a line has no
    distinguished perpendicular, and the door refuses to invent one.
    `v_ref` is `axis x u_ref`, `None` exactly when `u_ref` is.

    No `==`: comparing coordinates is a tolerance question, and an
    exact-bit answer would be a decided predicate wearing an
    operator."""

    @property
    def origin(self) -> tuple[Length, Length, Length]: ...
    @property
    def axis(self) -> tuple[float, float, float]: ...
    @property
    def u_ref(self) -> Optional[tuple[float, float, float]]: ...
    @property
    def v_ref(self) -> Optional[tuple[float, float, float]]: ...
    @property
    def sense(self) -> bool:
        """The face's orientation sense: `True` when the outward
        normal is `+axis`, `False` when it is `-axis`.

        The second fact `axis` deliberately does not fold in — the
        outward normal is `sense * axis`, formed by the reader, a sign
        SELECTED from a stored bool rather than computed, so no
        tolerance enters. An edge has no orientation sense, so
        `edge_frame` answers `True` and the field says nothing about
        the edge."""

class Denotation:
    """What a name denotes, without the entities it denotes — what
    `Evaluation.denotation` answers with.

    A TIE is a naming success and a referencing failure: the name is
    well formed and several entities answer to it equally, so a frame
    door that reads THAT KIND refuses (`ReadbackError`,
    `variant == "ambiguous"`) rather than picking one. A door handed a
    name of a kind it does not read is not a door that has to pick
    one, and refuses `wrong_kind` first, tied or not — so a tie here
    predicts `ambiguous` only at the door for the name's own kind.
    `tied` is the fact to branch on;
    `candidates` is how many answer, which is `1` exactly when `tied`
    is `False`. It carries a COUNT and never the candidates — those
    are arena keys, which do not cross."""

    @property
    def tied(self) -> bool: ...
    @property
    def candidates(self) -> int: ...
    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class Resolution:
    """A stored name's standing in one evaluation — what
    `Evaluation.resolve` answers with, and the question every consumer
    that KEEPS names must ask on every run.

    Total and report-only. `status` is `resolved`, `failed` or
    `indeterminate`; the other attributes are always present and
    `None` where the state does not carry them, so `getattr` never
    raises and a caller never has to test `status` first.

    The three states are kept three because their REPAIRS differ.
    `resolved` needs none — `node`, `body` and `kind` say where and
    what. `failed` means the name does not denote here and will not
    come back on its own: the repair is an explicit rebind, and
    `offers` is what the kernel is willing to SUGGEST, never a
    substitution it has made. `indeterminate` means the NAME is fine
    and the RUN is not — the minting node failed, was poisoned, or
    never evaluated — so the repair is upstream and the name resolves
    again when that node does. Rebinding on an `indeterminate` is
    repairing the wrong end of the document, which is why it is not
    a `failed`.

    `variant` is WHICH arm, under the two states that have one:
    `vanished`, `ambiguous`, `read_gone` or `node_gone` on a failure;
    `target_failed`, `target_poisoned`, `target_members` or
    `target_not_evaluated` on an indeterminate; `None` when resolved. It is a second vocabulary
    rather than a finer `status` because the two answer different
    questions — `status` is what a caller must HANDLE, `variant` is
    what a caller offering a REPAIR reads. A tie is refined among
    `offers`; a stranded name is rebound onto a different feature; an
    indeterminate one is left alone until the node it names evaluates.

    `detail` is the kernel's own prose beside them, and it is prose:
    branch on `variant`, read `detail` to a human."""

    @property
    def status(self) -> str: ...
    @property
    def variant(self) -> Optional[str]: ...
    @property
    def node(self) -> Optional[NodeId]: ...
    @property
    def body(self) -> Optional[int]: ...
    @property
    def kind(self) -> Optional[EntityKind]: ...
    @property
    def detail(self) -> Optional[str]: ...
    @property
    def offers(self) -> Optional[list[str]]: ...

class Ray:
    """A ray to pick along: an origin and a direction, over `t >= 0`.

    `direction` need not be unit length, and no door here silently
    normalizes it. The hit parameter `t` is therefore in units of
    `|direction|`: every `t` from ONE ray is comparable with every
    other, and rescaling the direction rescales them all by the same
    factor.

    A non-finite component is legal input and fail-safe. A NaN in any
    component makes the ray poison: the kernel's slab test reads it as
    constraining no axis, so every box is a candidate and the pick
    answers the typed miss rather than silently skipping geometry. An
    infinite component is carried by the slab arithmetic like any
    other bound, which stays conservative."""

    def __init__(
        self,
        origin: tuple[Length, Length, Length],
        direction: tuple[float, float, float],
    ) -> None: ...
    @property
    def origin(self) -> tuple[Length, Length, Length]: ...
    @property
    def direction(self) -> tuple[float, float, float]: ...

class PickHit:
    """A successful face pick: the stable name, plus where and what was
    hit — what `Evaluation.pick_face` answers with.

    No arena key. The NAME is the reference a selection holds, and it
    is the same opaque text `all_faces` and `select` answer with — hand
    it to `Node.fillet` unread."""

    @property
    def name(self) -> str: ...
    @property
    def node(self) -> NodeId: ...
    @property
    def body(self) -> int: ...
    @property
    def t(self) -> float:
        """The ray parameter of the hit, in units of the ray's own
        `|direction|` — a bare float, not a distance, unless the ray
        was given a unit direction. `point` is the dimensioned answer.

        The parameter is of the ray you passed: an affine map carries a
        ray's parameter with it, so a hit found on a ray mapped into
        another frame is at the same `t` on the original."""

    @property
    def point(self) -> tuple[Length, Length, Length]:
        """The hit point, `origin + t * direction`."""

class NodePick:
    """A pick index whose `(node, body)` ↔ mesh pairing is TRUE BY
    CONSTRUCTION — and, through this surface, the only pick target
    there is.

    `build` fetches the body from the evaluation's own payload, through
    the same output-body indexing the name tables key by, then
    tessellates and indexes it in one call. There is no other
    constructor, so an index cannot assert a pairing it does not have —
    which is what stops a pick answering a plausible, confidently WRONG
    name for a face that is really a sibling node's.

    The tessellation rides along (`mesh`) so a viewer displays exactly
    what it picks against: one tessellation, one source of truth. Cache
    one per displayed `(node, body)` and drop it when the evaluation
    moves — a new `Evaluation` means new meshes, and an index built
    against the old one is stale."""

    @staticmethod
    def build(
        evaluation: Evaluation, node: NodeId, body: int, chordal: Length
    ) -> NodePick:
        """Tessellate and index output body `body` of `node` at the
        chordal budget `chordal`, against `evaluation`'s own payload.

        `chordal` is δ, a DISTANCE, and it is `Body.tessellate`'s
        budget verbatim: it says how coarsely a VIEW of the model may
        approximate it, never what the model IS. Picking against a
        coarse index picks against the coarse triangles, which is
        exactly right — they are the ones on screen.

        Raises `NodePickError`, typed: `not_a_body` for a node whose
        value never draws, `no_such_body` for an index this node's
        value does not have, the standing ladder for a node this
        evaluation has no value for, and the tessellator's own tags
        where tessellation refused."""

    @staticmethod
    def build_all(
        evaluation: Evaluation, node: NodeId, chordal: Length
    ) -> list[NodePick]:
        """Every output body of `node`, each tessellated and indexed —
        `build`'s enumerating form, and the one to reach for when
        offering a whole node to a pick.

        A caller cannot ask a node how many bodies it has, and the
        indices are not a dense range: a split with one empty half
        occupies index 1 and not index 0. Probing `build` at 0, 1, 2, …
        until it refuses is precisely the by-hand pairing this type
        exists to remove, so the enumeration is taken kernel-side.

        An EMPTY LIST is a legal answer, and it means something
        narrower than it looks: the node's value IS body-denoting but
        currently denotes none (an annihilated boolean, a split whose
        sides are both empty). A node whose value never draws raises
        `not_a_body` instead.

        Raises `NodePickError` as `build` does; the first body that
        refuses stops the whole enumeration, because a partial answer
        would be a partial picture."""

    @property
    def node(self) -> NodeId: ...
    @property
    def body(self) -> int: ...
    @property
    def mesh(self) -> Mesh:
        """The tessellation this index was built from — the mesh to
        display, so that what is drawn is what is picked."""

    def patch_names(self, evaluation: Evaluation) -> list[str | HitTestError]:
        """The stable name of every face patch of `mesh`, in patch
        order: entry `i` names the face `mesh.patch(i)` draws.

        This is the inversion a DISPLAY consumer needs. A patch's
        identity in the mesh is an arena key and the key does not
        cross, so a viewer can address a patch by index and cannot
        learn its name — until this door, where the index goes in and
        the name comes out.

        TOTAL, per patch, and each slot is `str` OR a `HitTestError`:
        an evaluated-but-unnamed face is a naming-emission bug surfaced
        in ITS OWN SLOT, because one such bug must not cost a consumer
        the names of every other patch it is drawing. Branch with
        `isinstance(entry, str)`; the exception in a slot is a value,
        not something raised.

        `evaluation` must be an evaluation OF the document this index
        was built from. One of another document RAISES `HitTestError`
        with variant `evaluation_of_another_document`, before a single
        name is read: node ids are minted per document, so a twin
        recipe's evaluation would answer every slot out of its own
        tables — other geometry's names, in patch order, with nothing
        marked. That is one thing wrong with the arguments, so it is
        raised rather than written into every slot. A LATER evaluation
        of the same document is admitted; a pairing is about identity,
        never about a version."""

    def boundary_names(self, evaluation: Evaluation) -> list[str | HitTestError]:
        """The stable name of every boundary polyline of `mesh`, in
        polyline order — `patch_names`' edge twin, same contract and
        same per-slot loud arm.

        The polylines themselves are not bound (their content beside
        indices is arena keys), so what this is FOR is a consumer that
        hit-tests against drawn edges by POSITION — a display
        coordinate valid for one tessellation — and reads the name out
        of here.

        It pairs the way `patch_names` does, raising `HitTestError`
        with variant `evaluation_of_another_document` for an
        evaluation of another document."""

class CancelToken:
    """The cooperative stop for a running evaluation — a handle onto
    ONE flag, shared with the run it was passed to.

    Cooperative between nodes and between a family's members: the
    kernel reads the flag between nodes (between levels on the parallel
    schedule) and before each member of a family, and never inside a
    kernel op, so `cancel()` does not abort a boolean already in
    flight — it stops the run before the next node or member starts.

    One-way, with no reset: a flag a canceled run observed cannot be
    un-observed, and a reusable token would let two runs disagree
    about what it meant. Mint one per launch, which is what
    `evaluate` does when no `cancel=` is passed."""

    def __init__(self) -> None: ...
    def cancel(self) -> None:
        """Request cancelation — any thread, any time, idempotent.

        Setting it BEFORE the run starts is legal and is the
        deterministic case: the evaluation checks the token before its
        first node, so a pre-canceled token yields a run with the full
        `order()`, no results at all, and `Evaluation.canceled` true."""

    @property
    def canceled(self) -> bool:
        """Whether cancelation has been requested on THIS token — a
        property of the token, never a claim that a run observed it.
        `Evaluation.canceled` is the run's own answer, and the two
        differ exactly when a run finished before the flag was set."""

class Evaluation:
    """The per-node result DAG.

    An evaluation is the (document, evaluation) PAIR captured at
    `evaluate`, and it is immutable. The document's product is a pure
    function of that pair, so it is gathered ONCE per evaluation and
    shared by every door that wants one — `run_checks`, `product`,
    `product_named`. Asking several questions of one
    evaluation costs one gather; asking them of a fresh `evaluate`
    each time costs one apiece.

    A run that stopped, canceled (`canceled`) or out of its member
    budget (`exhausted`), says so of itself, and `order` and the counts
    answer of it. A method that asks about one node answers as in a
    whole run where that node had settled, and raises `EvaluationError`
    with `reason="node_not_evaluated"`, naming it, where it had not;
    `succeeded` answers False there, and `resolve` indeterminate.
    `product`, `product_named` and `subject_body` ask about the one node
    that holds the body. `run_checks` reads the whole document, so it
    raises the same, naming the first node the run did not reach.
    `run_checks` and `coincidences` raise `ChecksError` with `variant="canceled"` of a
    canceled run.
    """

    def value(self, node: NodeId) -> Value: ...
    def reading(self, value: Var | Formula) -> Measurement:
        """A scalar's value in this evaluation, measured values bound:
        a variable — a measure's output, or a definition over outputs —
        or a formula over them. The one reader of
        an observed value outside an assertion.

        A measure under it that did not land raises as `value` of that
        measure does (`EvaluationError`); an evaluation over the bound
        values that refuses raises `ExprError`."""

    def coincidences(self, node: NodeId) -> list[Coincidence]:
        """The coincidences `node` decided from values (D10), in
        decision order, a `⊔`'s census's rows between its members among
        them, each with what the coincidence door decided about it. A
        family answers its members' rows, whatever they yield. A node
        that did not build raises as `value` does. The door replays on
        the token the run was evaluated with (`evaluate`'s `cancel=`):
        once that token is canceled, whether before the run finished or
        after, it raises `ChecksError` with `variant == "canceled"`, as
        `run_checks` does."""

    def succeeded(self, node: NodeId) -> bool: ...
    def unfinished(self, node: NodeId) -> bool:
        """Whether `node` is an outline that is only unfinished and that
        nothing reads: a profile or a path whose steps all follow one
        another, can each be drawn, and have not made a loop, or a path,
        yet. It has no value (`value` raises, and `succeeded` answers
        `False`). Whether its sides cross is asked once it closes. A
        profile with no loops is one as well,
        though it has a value, the empty region. Once a node reads it,
        it answers `False`, and the reader refuses."""
    def order(self) -> list[NodeId]:
        """The evaluation order: every node the evaluation ran or would
        run, the world (`Doc.world`) among them."""
    def all_edges(self, node: NodeId | Var) -> list[str]:
        """Every edge name of `node`'s output, as of THIS evaluation —
        the strings `Node.fillet` selects with. A MATERIALIZER: store
        what it answers, because a recipe holds no live selection.

        A node with no value (one that failed, say) answers an empty
        list and raises nothing, as every materializer does; `value`
        raises that node's refusal. A node that a run stopped before,
        canceled or out of its member budget, is not known to have none:
        every materializer raises EvaluationError, reason
        `node_not_evaluated`, for it.

        Each string is an OPAQUE identifier. Its internal structure is
        not API — it may change without notice — so the supported
        operations are equality, ordering, storage, and handing it back
        to `Node.fillet`. Narrowing the set is a SELECTOR's job:
        `select` and `select_where`, which answer in this same
        alphabet.
        """

    def all_faces(self, node: NodeId | Var) -> list[str]:
        """Every face name of `node`'s output, on `all_edges`' contract:
        empty, and nothing raised, for a node with no value."""

    def all_vertices(self, node: NodeId | Var) -> list[str]:
        """Every vertex name of `node`'s output, on `all_edges`'
        contract: empty, and nothing raised, for a node with no value."""

    def all_bodies(self, node: NodeId | Var) -> list[str]:
        """Every body name `node`'s evaluation carries, on `all_edges`'
        contract: empty, and nothing raised, for a node with no value."""

    def select(self, node: NodeId | Var | IndexedRead, selector: Selector) -> list[str]:
        """Every name of `node`'s output matching `selector`'s
        role-path shape, as of THIS evaluation — a materializer with
        `all_edges`' exact contract (canonical order, the caller
        stores it, frozen thereafter), answering in the same opaque
        alphabet `Node.fillet` reads. Empty when nothing matches.

        An instance marks each name of its copy, so a pattern asked there
        is put under an `OfPart` segment. One that matches nothing for
        want of it raises `SelectRefusal` (`reason="unmarked"`). Where the
        body has names of the document's own too (past a cut, at a union,
        an assembly or a split's half), a pattern without the segment
        answers for those alone, and leaves the copy's out.

        A selection reads one body. One member of a family is read as
        `xs[i]`, each index a count the document holds (a count, or a
        free count), and answers
        that member's own names, the ones a selection of `xs[i]`
        holds; no member at those counts raises `SelectRefusal`
        (`reason="no_member"`). A family
        read whole raises `SelectRefusal` (`reason="family"`): select
        from `xs[i]`."""

    def select_where(
        self,
        node: NodeId | Var | IndexedRead,
        selector: Selector,
        geom: list[GeomPred],
    ) -> list[str]:
        """`select`, then filter the survivors by GEOMETRY: each is
        resolved to its entity in THIS evaluation and tested against
        the CONJUNCTION `geom`. An empty `geom` is exactly `select`;
        run twice and concatenate for a union. It reads `node` as
        `select` does: one member `xs[i]` by its own names, and a
        family read whole refuses.

        Raises `SelectRefusal`, typed, where the Rust door refuses:
        exact atoms are total, but a decided atom's in-band margin, a
        tied name whose candidates disagree, an unreadable candidate, or
        a face whose lean nothing bounds refuse rather than silently
        including or dropping anything."""
    def face_frame(self, node: NodeId | Var | IndexedRead, name: str) -> Pose:
        """Where the named face SITS — its carrier's frame, as of THIS
        evaluation. The forward twin of the materializers: they hand
        out names, this asks one where it is, and `name` is one of
        their opaque texts handed back unread. One member of a family,
        `xs[i]` at counts the document holds, is asked by the member's
        own name, as `select(xs[i], ...)` answers it.

        The answer is the CARRIER's frame copied out of stored
        geometry — a definitional re-read, no measurement and no pad —
        and never a verdict: whether a face is planar, or where it
        sits relative to something else, is `select_where`'s decided
        half.

        Raises `ReadbackError`, typed: `no_such_name` for a stale
        selection, `wrong_kind` for an edge or vertex name (tied or
        not — the kind is asked before the tie), `ambiguous` for a tie
        among FACES (ask `denotation` first), `no_canonical_frame` for
        a NURBS carrier, and the node ladder for a node this
        evaluation did not produce."""

    def edge_frame(self, node: NodeId | Var, name: str) -> Pose:
        """Where the named edge sits — `face_frame`'s sibling, same
        contract. A straight edge answers with `u_ref is None`: a line
        has a direction and no distinguished perpendicular, and the
        door says so rather than inventing one. Raises
        `ReadbackError`, with `no_carrier` for an edge still carrying
        null-edge scaffolding."""

    def vertex_position(
        self, node: NodeId | Var, name: str
    ) -> tuple[Length, Length, Length]:
        """Where the named vertex sits — its stored position,
        dimensioned. Raises `ReadbackError` as `face_frame` does."""

    def face_carrier_kind(self, node: NodeId | Var, name: str) -> SurfaceKind:
        """What KIND of surface carries the named face — the stored
        carrier tag, copied out.

        A tag READ, not a predicate: `SurfaceKind.Plane` comes back
        because the body records a plane there, and "is this face
        planar" is a comparison the caller makes against the answer.
        No tolerance enters. It is the door `face_frame` cannot be — a
        NURBS carrier has no canonical frame and refuses there, and
        its kind is still readable here — and it is how a caller
        checks a face before reading a plane off it (`PoseDef.plane`,
        `GeomPred.plane_distance`).

        Raises `ReadbackError` as `face_frame` does, with
        `wrong_kind` for an edge or vertex name."""

    def denotation(self, node: NodeId | Var | IndexedRead, name: str) -> Denotation:
        """How this name resolves — uniquely, or as a tie, in `node` or
        one member of a family, `xs[i]`, by its own name. The
        referencing question, answered without exposing what it
        resolves to, and the door to ask BEFORE a frame: a frame door
        for the name's OWN kind refuses a tie rather than picking a
        candidate, and this says whether one is coming. A door for
        another kind refuses `wrong_kind` before it looks at the tie,
        so this answer does not predict that one. Raises
        `ReadbackError` for `no_such_name` and the node ladder."""

    def resolve(self, at: NodeId | Var, name: str) -> Resolution:
        """Does this STORED name still denote, in THIS evaluation? —
        the question every consumer that keeps names must ask on every
        run, and the one Python's whole store-then-reuse story runs on.

        Answers a `Resolution`: "this name is gone" is a verdict, not an
        error. The three states carry three different repairs — see
        `Resolution`.

        IN ONE READ, as every name door is: `at` is a `Var` — an
        output, `Doc.output(split, port)` for a split's half — or a
        node, read at its one body output (a name tells apart only what
        its variable holds). A `Var` the document no longer holds answers
        `failed` / `read_gone` (re-site the reference); a node it no
        longer holds answers `node_gone` for a name it minted and raises
        `SelectRefusal` `node_not_held` otherwise; a `Var` that is no body
        output raises `SelectRefusal` `read_not_an_output`; a node with
        several body outputs is a `ValueError`.

        The other raise is the boundary one every name-taking door
        shares: text that is not a name at all is a `ValueError`. A
        well-formed name that denotes nothing is the `failed` verdict,
        which is the point of the door."""

    def pick_face(
        self, targets: list[NodePick], ray: Ray
    ) -> Optional[PickHit]:
        """What is under this ray — the nearest face hit across
        `targets`, resolved to a stable name, as of THIS evaluation.

        The fourth door onto a name, and it answers in the same opaque
        alphabet the other three speak: `PickHit.name` is a text
        `Node.fillet` takes unread, exactly as `select`'s answers are.

        `targets` are `NodePick`s, built by `NodePick.build` or
        `NodePick.build_all`. There is no other spelling of a pick
        target here, and that is deliberate: a target whose
        `(node, body)` is not the pair its mesh was tessellated from
        answers a plausible, confidently WRONG name rather than an
        error, and a `NodePick` cannot be built that way.

        A MISS is `None`, and it is typed: the ray hitting no offered
        triangle is not a failure, and a failure is never flattened
        into it. A tie is not broken: faces the run's band does not
        order (a ray down a cube's shared edge) raise `ambiguous` naming
        every one of them.

        Raises `HitTestError`, typed: the pairing refusal
        (`evaluation_of_another_document`) for a target built from an
        evaluation of another document, which is checked before any
        target's standing because a twin recipe mints the same node
        ids; then the standing ladder for a target whose node this
        evaluation has no value for; then the loud `unnamed` bug arm
        if the winning face inverts to no name."""

    @property
    def recomputed(self) -> int:
        """How many nodes ran their op. With no `prior=` that is every
        node that ran; with one it is the changed cone.

        `recomputed + reused` is the nodes that RAN OR WERE REUSED —
        the live node count only when nothing refused. A POISONED node
        (one that never ran because an ancestor failed) is counted by
        neither, so on a refusal path the sum undershoots
        `len(order())` by exactly the number of poisonings. A node that
        ran and FAILED counts here: it ran."""
    @property
    def reused(self) -> int:
        """How many nodes came from `evaluate`'s `prior=` memo without
        re-running their op. Zero when no prior was passed.

        A reused `InstantiatePart` node did not ask the resolver — see
        `evaluate`'s `prior=` on what that means for the seam's
        availability refusals."""
    @property
    def part_evaluations(self) -> int:
        """How many REFERENCED documents this run crossed the seam to
        evaluate — `resolver=`'s sharing evidence. N instances of one
        part count 1; a part that instantiates a part counts here too.
        Zero without a resolver: nothing crosses. Zero, too, when every
        instance was a memo hit: a reused node never asks."""
    def needed_work_factor(self, node: Optional[NodeId] = None) -> int:
        """The least `evaluate(work_factor=)` at which every answer this
        run holds would have been given, 1 for almost every document.
        The document records no factor, so this is what to open it at
        again.

        It is of answers alone: a node that refused adds nothing, and
        `EvaluationError.capped` says whether a larger factor may answer
        it. So it depends on the run's own factor, since a larger one may
        answer more, and on a `prior`, whose answers this run keeps
        whatever factor they were made at.

        With `node` it is that node's own, and none of what the node
        reads. While the node has a value it depends on neither. An
        instance's is what its part's whole run needed, since the
        instance holds that run's findings too, so it depends on what the
        part's run answered. A node with no value raises
        `EvaluationError`, as `value` does.

        Below the need some answer is refused, and that refusal may name
        no factor: its `capped` is `None` where the search had stopped
        narrowing in its last round."""
    @property
    def canceled(self) -> bool:
        """Whether this run was CANCELED. The kernel's other stop,
        running out of member budget, crosses as `exhausted`.

        True means `evaluate`'s `cancel=` token was observed set at a
        yield point. `order()` is still the FULL deterministic order —
        order is data, not schedule — while only the nodes the run
        finished have results: every other answers False
        from `succeeded` and raises `node_not_evaluated` from `value`, and
        so does every method that reads the whole document (see
        `Evaluation`). A canceled run is a PARTIAL ANSWER, never a
        failed one; no node in it is marked failed by the cancelation.

        False with no `cancel=` passed is not a claim worth doubting:
        `evaluate` mints a fresh token nobody can reach, so a run
        without one cannot be canceled."""
    @property
    def exhausted(self) -> Optional[tuple[NodeId, int, int]]:
        """Where this run ran out of its member budget, `None` where it
        did not: `(at, held, budget)` — the family whose listing crossed
        the budget, the listing steps the families before it were
        charged, and the budget (`evaluate`'s `member_budget=`).

        Such a run is a PARTIAL ANSWER as a canceled one is: the results
        hold every node before `at`, and `at` and every node after it
        raise `node_not_evaluated` from `value`. Unlike a cancel, the
        same document at the same budget runs out at the same family
        again; the recourse is a larger `member_budget=` or a smaller
        count."""
    def step_string(
        self,
        node: NodeId,
        product_name: Optional[str] = None,
        timestamp: Optional[str] = None,
        author: Optional[str] = None,
        organization: Optional[str] = None,
        originating_system: Optional[str] = None,
        uncertainty: Optional[Length] = None,
    ) -> str:
        """The single body `node` denotes as a STEP (AP214 Part 21)
        exchange-file string.

        One keyword per `StepOptions` field; each omitted keyword is
        the Rust default, so the Python door carries the whole options
        record and narrows nothing. `uncertainty` is the exported
        `UNCERTAINTY_MEASURE_WITH_UNIT` length — omitted, the writer
        reads the run's ambient tolerance, which is the ε the body was
        built under. An explicit one that is not finite and strictly
        positive is an `ExportError`; the rule is the writer's and is
        quoted from it, not restated. The body is finished already (a
        value holds a finished body), so the door gates nothing of its
        own; one whose frame cannot be composed into its space raises
        `ExportError` tagged `compose_refused`."""

def evaluate(
    doc: Doc,
    *,
    resolver: Optional[Workspace] = None,
    prior: Optional[Evaluation] = None,
    cancel: Optional[CancelToken] = None,
    member_budget: Optional[int] = None,
    work_factor: Optional[int] = None,
) -> Evaluation:
    """Evaluate a document. Total over documents: what a node refuses is
    on the result, and only an argument that is none of its values raises.

    `resolver` is the DOCUMENT SEAM: what an `InstantiatePart` node
    reaches the document it pins through. A `Workspace` IS a resolver,
    so the store is passed as itself. `None` — the default — is a
    kernel-only evaluation, in which every instantiate node refuses
    typed (`EvaluationError`, `kind == "part_no_resolver"`) rather
    than pretending a part is empty.

    `prior` is the MEMO: a node whose content and naming keys match
    its result in `prior` reuses that value instead of re-running its
    op, so only the changed cone costs anything. `Evaluation.reused`
    and `Evaluation.recomputed` count it.

    The memo is PER DOCUMENT and node-id-keyed: the lookup finds
    `prior`'s result for the SAME node id and then certifies it by
    content. An evaluation of a different document is a legal prior
    that reuses nothing — not because the ids miss, but because the
    memo REFUSES it: an evaluation carries the id of the document it
    was run on, and a prior of another document is dropped whole
    before the schedule is built. Ids alone would not decide it, since
    two documents built from one recipe carry the same ids for the
    same nodes. The run stays total — every node recomputed — and says
    so: `Evaluation.reused` is 0. Pass the prior evaluation of THIS
    document.

    A MEMO HIT IS SERVED WITHOUT RE-RUNNING THE SEAM'S GATES. A reused
    `InstantiatePart` node never asks the resolver, so the availability
    refusals — `part_not_held`, `part_unresolved`,
    `part_no_resolver` — are raised only for nodes that actually
    re-resolve. What is served is what the document's own `DocRef`
    PINS, certified by content key: never a different part, and not
    re-checked against the store. So re-evaluating WITH a prior against
    a store that lacks a pinned version succeeds, serving the pinned
    body, where the same call without the prior refuses
    `part_not_held`. "A pin the store does not hold refuses, and is
    never silently retargeted" holds for evaluations that cross the
    seam; a run that never asks does not re-assert it. Pass no prior when the question
    is whether the document still resolves against the store as it
    stands.

    A prior evaluated under another `resolver=` is read like any other:
    a version cannot change, so a reused part is the content its pin
    names whichever store answered it first.

    `cancel` is the COOPERATIVE STOP: a `CancelToken` the caller keeps
    a handle on, checked between nodes and a family's members, so a run
    already under way can be abandoned. Omitted, this door mints a
    fresh token nobody holds
    — which is what it did before the keyword existed, and is why an
    evaluation without one is never canceled. A canceled run is a
    PARTIAL ANSWER and not a raise: it returns normally with
    `Evaluation.canceled` true, the full `order()`, and results for
    the nodes that had settled.

    `member_budget` is the run's MEMBER BUDGET: the listing steps every
    family of the run may take together, one per index value bound
    while a family's members are listed, charged in the schedule's
    order before anything is built. `None` is the kernel's one
    default. A run that runs out is a partial answer too:
    `Evaluation.exhausted` names where, and the results hold every
    node before it.

    `work_factor` is what the run lets each of the kernel's questions
    spend: a whole number, at least 1 (`None` is 1), times every cap it
    reaches. A search that refines its answer has a cap, and a node that
    reached one refuses with `EvaluationError.capped` set, saying which
    cap, how far the search got and the factor in force. A larger factor
    may answer it, and never changes an answer: it decides whether a node
    has a value, not which. So `prior` may be a run at any factor. What
    it answered is kept, and what it refused is asked again under this
    run's factor. The document does not record the factor, so a saved
    document that needed 4 needs it stated again:
    `Evaluation.needed_work_factor` says what a run needed. An operation
    that the factor reaches says so (`Node.shell`). A whole number out of
    range, `0` and `-1` among them, raises `ValueError`, and anything
    that is no whole number raises `TypeError`, `True` included.

    THE GIL IS RELEASED for the kernel run, which is what makes the
    token reachable rather than decorative: the flag is set by another
    Python thread while this one is inside the evaluation, and a
    thread that cannot run cannot set it. `doc` is borrowed for the
    whole call, so a concurrent MUTATION of the same document —
    `Doc.insert`, `Doc.apply`, any door needing it mutably — raises
    `RuntimeError("Already borrowed")` rather than editing a recipe
    out from under a running evaluation."""

# --- the assembly vocabulary ------------------------------------------
# Two part documents in a store, instances of them in a third, mates
# saying how the instances meet, and the at-rest check that reports
# whether the result is valid at rest. Authoring is
# `Node.instantiate_part` + `Doc.place` + `Mate` + `Doc.constrain` +
# `Placed`; reading is `solve_document`, `product` and `run_checks`;
# refactoring is `split` / `inline` / `flatten`.
#
# A copy is made by a PLACEMENT — a `Place` over shapes, or an
# instance, which is its part's world, moved — and placed by its
# BUNDLE: the constraints it holds, each addressed by a `MateRef`,
# never a node. A constraint is a `Mate`, two poses of one kind
# equated — `on` read off the copy's geometry, `to` a pose of the
# space the placement places into (its `target`), read off geometry
# there — or a `MateValue` setting one freedom the mates leave, which
# names no mate and charts on the target space's axes. Every bundle pins
# its copy, and is written whole: a bundle that leaves a freedom
# unwritten refuses (`mate_unpinned`). A copy placed into the world is
# in the product; one placed into another space (`Doc.new_space`, a
# construction's own) is not, and nothing outside that space is
# compared with it (`Doc.space`). `SolvedPoses.pose` is a placement's
# pose in its target space; `SolvedPoses.placement` its world pose.

class MateSide:
    """Which pose of a mate a diagnostic is about: `On`, the copy's,
    or `To`, the pose it is equated with."""

    On: Final[MateSide]
    To: Final[MateSide]

class Mate:
    """A mate: two poses of one kind equated. A mate places and declares
    no contact: where the copies it places touch is the at-rest
    census's to record. A mate is a constraint of the placement that
    holds it (`Doc.constrain`, `Doc.place(shapes, constraints)`), never
    a node.

    `on` is a pose read off the copied shapes' geometry — a `PoseDef`
    over one of the placement's shapes, or over the instance itself — or,
    for a datum, the datum's own frame, plainly or as a `RoleRead` of
    its `"xy"` plane, `"z"` axis or `"origin"`. `to` is a pose of the
    space the copy joins (a `PoseDef`, a pose variable, or a `RoleRead`
    of a frame there, a datum's among them): a mate reads only what is
    placed or built there, never the world's frame. The kind is the primitive: plane to
    plane rests, axis to axis is coaxial, frame to frame coincides,
    point to point is a ball, direction to direction is parallel. A
    mate holds no number: what it leaves free is set by a `MateValue`,
    and a standoff is a slide of the target plane along its own normal.

    `sense=` is the contact's `MateSense`, held by a plane, an axis, a
    pivot or a direction mate and by no other: `MateSense.Opposed` for two faces
    resting against each other, `MateSense.Same` for two laid flush, or two
    axes or directions running one way. It has no default: a plane, axis,
    pivot or direction mate written without one, or a point, flag or
    frame mate written with one, refuses `mate_unoriented`. A flag or a
    frame turned over is a flip (`PoseDef.flip`) on its side. A side of a sensed mate that reads
    its plane, axis, pivot or direction reversed by an odd count of flips
    refuses `mate_reversed`, naming the sense to write: the mate holds the sense.

    `orient=` is the mate's `Orientation`: where the copy's axes lie
    along the target space's, held beside the sense, so written only
    with one (`ValueError` otherwise). Unwritten (`None`), the gestures
    `Doc.constrain` and `Doc.place_mated` write the one nearest where the
    copy stands, turned toward the mated direction; every other door
    (`Doc.place`, `Placed.of`, `DocEdit.add_constraint`) reads no
    geometry and writes the identity.

    Where it is added, the door refuses an `on` that does not read the
    copy (`mate_not_on_the_copy`) and poses of two kinds
    (`mate_kinds_differ`). A pose that does not evaluate — a face gone, a
    curved face read as a plane — is the placement's own refusal where
    it evaluates (`mate_side_unevaluated`)."""

    def __init__(
        self,
        on: _PoseRead,
        to: _PoseRead,
        *,
        sense: Optional[MateSense] = None,
        orient: Optional[Orientation] = None,
    ) -> None: ...
    @property
    def on(self) -> PoseDef | RoleRead:
        """The copy's pose, as written: a `RoleRead` where it reads
        through a role."""
    @property
    def to(self) -> PoseDef | RoleRead:
        """The pose the copy's is equated with: a `RoleRead` where it
        reads through a role."""
    @property
    def sense(self) -> Optional[MateSense]:
        """The sense, as written: `None` where none is."""
    @property
    def orient(self) -> Optional[Orientation]:
        """The orientation, as written: `None` where none is."""
    def __eq__(self, other: object) -> bool:
        """BIT-exact: the same poses, the same sense and the same
        orientation, each unwritten or written alike."""

class MateSense:
    """A mate's sense: `Same`, the copy's plane, axis, pivot or direction
    the target's way, or `Opposed`, against it — two faces resting on each
    other are a plane mate `Opposed`."""

    Same: Final[MateSense]
    Opposed: Final[MateSense]

_SignedAxis = Literal["+x", "-x", "+y", "-y", "+z", "-z"]

class Orientation:
    """An orientation: one of the 24 ways the copy's axes lie along the
    target space's, by where its `x` and its `z` lie —
    `Orientation("+x", "-z")` puts the copy's `x` along the target's
    `+x` and its `z` along `-z` (its `y` is `z × x`). A mate fixing a
    direction carries one; the value chart's least turn carries where
    it puts the copy's mated direction onto the mated direction, and
    the spin is what is left. Raises ValueError for two axes of one
    letter or a word that is no signed axis."""

    def __init__(self, x: _SignedAxis, z: _SignedAxis) -> None: ...
    @staticmethod
    def identity() -> Orientation:
        """The copy's axes along the target's own."""
    @property
    def x(self) -> _SignedAxis: ...
    @property
    def y(self) -> _SignedAxis: ...
    @property
    def z(self) -> _SignedAxis: ...
    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class Coord:
    """Which freedom a value sets: `Coord.slide("x")`, `"y"` or `"z"`,
    a slide along the chart's axis; `Coord.slide()`, along the mated
    direction itself or a flag's line; `Coord.slide_along(read)`, along a direction read
    off a body in the target space; `Coord.spin()`, the spin about the
    target's own direction beside a mate fixing one; or `Coord.spin("x")`,
    `"y"` or `"z"` or `Coord.spin_about(read)`, a link of a chain of
    turns about the target space's axis or a read axis where none is
    fixed. The copy stands where its mates and spins seat it plus the
    sum of its slides, each its value along its direction.

    Beside a mate fixing a direction, the chart is the target space's
    own axes carried by the least turn from where the mate's
    `Orientation` puts the copy's mated direction onto the mated one,
    and the spin is the turn left about it. A plane mate leaves two
    slides and the spin, an axis mate one slide and the spin, a
    direction mate the three slides and the spin: where the copy's
    mated direction lies on one of its axes, the slide the least turn
    carries onto the mated direction is the one a plane fixes and an
    axis leaves. A point mate leaves its rotation, a chain of spins
    about the target space's axes through the mated point; a pivot mate
    the spin about its axis, `Coord.spin()`; a flag mate one slide along
    its line, `Coord.slide()`, positive the way the target's own line
    runs, with the face on its left as seen from outside, whichever side
    is flipped; a frame mate nothing. A bundle with no mate leaves the three slides and a chain
    of spins about the target space's axes, in the order written."""

    @staticmethod
    def slide(axis: Optional[Literal["x", "y", "z"]] = None) -> Coord:
        """Along the mated direction, or a flag mate's line, with no
        `axis`; along the chart's `axis` with one. Raises ValueError for any other axis word."""
    @staticmethod
    def slide_along(along: _PoseRead) -> Coord:
        """Along a `Direction`, or an `Axis` for its direction, read off
        a body in the target space."""
    @staticmethod
    def spin_about(about: _PoseRead) -> Coord:
        """A chain link about an `Axis` read off a body in the target
        space, about its line."""
    @staticmethod
    def spin(axis: Optional[Literal["x", "y", "z"]] = None) -> Coord:
        """The spin about the target's own direction with no `axis`, a chain
        link about `axis` with one. Raises ValueError for any other
        axis word."""
    @property
    def variant(
        self,
    ) -> Literal[
        "slide_x",
        "slide_y",
        "slide_z",
        "slide",
        "slide_along",
        "spin",
        "spin_x",
        "spin_y",
        "spin_z",
        "spin_about",
    ]: ...
    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class MateValue:
    """A value: one freedom the bundle's mates leave, set to a number —
    a `Length` for a slide, an `Angle` for a spin (a lone `0` is the
    constant zero). A value names no mate: the mates of its bundle
    together leave its freedom.

    Beside a mate fixing a direction it is charted on the target
    space's own axes carried by the least turn from where the mate's
    orientation puts the copy's mated direction onto the mated one, the
    spin the turn left about the target's own direction. The copy stands
    where its mates and spins seat it plus the sum of its slides, each
    its value along its direction (`Coord`). Zero says the copy's own
    coordinates agree with the target space's, up to the orientation,
    as far as the mates allow.

    A bundle is written whole (`Doc.place`, `Doc.set_constraints`,
    `Placed`); the door refuses a freedom the mates do not leave, or
    one written twice (`mate_overconstrained`), a slide beside a ball
    and a direction (`mate_no_chart`), and a bundle that leaves a
    freedom unwritten (`mate_unpinned`). Raises ValueError where `by`
    is of another dimension."""

    def __init__(self, coord: Coord, by: _SlotArg) -> None: ...
    @property
    def coord(self) -> Coord: ...
    @property
    def by(self) -> Formula:
        """The number, as written."""
    def __eq__(self, other: object) -> bool:
        """Bit-exact."""

class Placed:
    """A placement's bundle, as its author wrote it — the one
    constructor of a bundle: its mates, then the values written, then
    the constant `0` on each freedom the mates leave that no value
    names (a slide along each axis the mates leave and the spin about
    the target's own direction, or, where no direction is fixed, the chain's
    missing turns about `x`, `y` and `z` until it turns three times).
    It reads no geometry and writes no number its author did not, so a
    quarter turn written `Formula.turn_over(4)` is one.

    `Placed.identity()` is the identity bundle, which an instance and a
    `Doc.place` with no constraints are written;
    `Placed.unmated(values)` a bundle with no mate; `Placed.of(doc,
    mates, values)` one with mates, the freedoms they leave read off
    their kinds in `doc`'s recipe, nothing evaluated. A `Placed` is
    passed where a bundle is (`Doc.place`, `Doc.set_constraints`), or
    read as its entries (`bundle()`)."""

    @staticmethod
    def identity() -> Placed: ...
    @staticmethod
    def unmated(values: Sequence[MateValue]) -> Placed: ...
    @staticmethod
    def of(doc: Doc, mates: Sequence[Mate], values: Sequence[MateValue]) -> Placed: ...
    @property
    def mates(self) -> list[Mate]: ...
    @property
    def values(self) -> list[MateValue]:
        """The author's values in the order written, then the constant
        `0` on each freedom left unnamed."""
    def bundle(self) -> list[Mate | MateValue]:
        """Each mate, then each value."""
    def __eq__(self, other: object) -> bool:
        """Bit-exact: the same mates and values, in order."""

OVERCONSTRAINED_RECOURSE: Final[str]
"""The recourse an over-constrained bundle's refusal ends on: delete
one of the named constraints, and where two copies also meet, assert
it."""

UNPINNED_RECOURSE: Final[str]
"""The recourse a bundle with no mate that leaves a freedom unwritten
refuses with (`mate_unpinned`): write every freedom as a value."""

class ConstraintId:
    """A constraint's id: minted by the edit that adds it to a
    placement, never reused and never positional. Opaque — read off a
    `MateRef` and handed back, compared, ordered and hashed, never
    built."""

    def __eq__(self, other: object) -> bool: ...
    def __lt__(self, other: ConstraintId) -> bool: ...
    def __le__(self, other: ConstraintId) -> bool: ...
    def __gt__(self, other: ConstraintId) -> bool: ...
    def __ge__(self, other: ConstraintId) -> bool: ...
    def __hash__(self) -> int: ...

class MateRef:
    """A constraint's address: the placement that holds it and the id
    minted with it. What every fault about one mate names, what
    `Doc.constrain` answers and `DocEdit.remove_constraint` takes.
    Hashable, and ordered by placement, then id."""

    def __init__(self, placement: NodeId, constraint: ConstraintId) -> None: ...
    @property
    def placement(self) -> NodeId:
        """The placement holding the constraint."""
    @property
    def constraint(self) -> ConstraintId:
        """The constraint's id."""
    def __eq__(self, other: object) -> bool: ...
    def __lt__(self, other: MateRef) -> bool: ...
    def __le__(self, other: MateRef) -> bool: ...
    def __gt__(self, other: MateRef) -> bool: ...
    def __ge__(self, other: MateRef) -> bool: ...
    def __hash__(self) -> int: ...

class MateFault:
    """Why the solve refused for one placement — a VALUE, because the
    solve is total and records a refusal per placement rather than
    failing the document. `str(fault)` is the kernel's own prose.

    Every attribute is present on every arm and `None` where the arm
    does not carry it, so `getattr` never raises and a caller need not
    branch on `variant` first.

    `cause` is the refusal the fault CARRIES, typed: on
    `mate_side_unevaluated`, the `EvaluationError` the pose's own
    evaluation raises, which `str(fault)` points at (`error` is its
    kind). A raised `MateError` carries the same as its `__cause__`.

    Every field that names a mate answers its address, a `MateRef`.
    A bundle's two faults name the placement and its constraints:
    `mate_overconstrained` carries `placement`, `constraints` (each an
    equation of which the rest of the bundle already fixes) and `free`
    (how many of the copy's six freedoms the bundle leaves), and, where
    one mate says what those constraints say together, its `finer_kind`
    and the `finer_order` they are taken in (`Doc.finer_mate` writes it);
    `mate_unpinned` carries `placement` and `free`.
    `mate_not_on_the_copy` names the `mate` whose
    `on` does not read its copy; `mate_kinds_differ` the `mate` and its
    `on_kind` and `to_kind`; `mate_side_unevaluated` the `mate`, the
    `side` and the pose's own `error`. `mate_no_chart` names the value
    as `value_ref`, and `why` (`slide_turns_a_ball`,
    `slides_do_not_span` where the written slides do not span what the
    mate leaves, `read_slides_do_not_span` where slides along a
    direction read off a body do not, or `no_carried_axis` for
    `Coord.slide("x")` beside a flag mate, which leaves
    `Coord.slide()`). `mate_backwards` names the `mate`, the orientation it
    was written with (`orient`) and the one to `write`; `mate_unoriented`
    the `mate` and its `on_kind`, a plane, axis, pivot or direction mate
    written without a sense or a point, flag or frame mate written with one;
    `mate_reversed` the `mate`, the `side` reading its plane, axis, pivot
    or direction reversed by an odd count of flips, and the `sense` to
    write."""

    @property
    def variant(self) -> str: ...
    @property
    def mate(self) -> Optional[MateRef]: ...
    @property
    def side(self) -> Optional[MateSide]: ...
    @property
    def error(self) -> Optional[str]: ...
    @property
    def cause(self) -> Optional[EvaluationError]: ...
    @property
    def instance(self) -> Optional[NodeId]:
        """The instance whose part a lever's reach was asked of."""
    @property
    def shape(self) -> Optional[NodeId]:
        """The node whose copied body a lever's reach was asked of."""
    @property
    def placement(self) -> Optional[NodeId]: ...
    @property
    def constraints(self) -> Optional[list[MateRef]]: ...

    @property
    def free(self) -> Optional[int]:
        """How many of the copy's six freedoms an over-constrained
        bundle leaves (`mate_overconstrained`)."""

    @property
    def finer_kind(self) -> Optional[str]:
        """The kind of the one mate that says what `constraints` say
        together, where their poses cross: `"flag"` for two planes."""

    @property
    def finer_order(self) -> Optional[list[MateRef]]:
        """The mates that one says, the one held whole first and each
        after it read for what those before leave open."""

    @property
    def on_kind(self) -> Optional[str]: ...
    @property
    def to_kind(self) -> Optional[str]: ...
    @property
    def value_ref(self) -> Optional[MateRef]: ...
    @property
    def why(
        self,
    ) -> Optional[
        Literal[
            "slide_turns_a_ball",
            "slides_do_not_span",
            "read_slides_do_not_span",
            "no_carried_axis",
        ]
    ]: ...
    @property
    def slides(self) -> Optional[list[str]]:
        """The slides to write, by their axes' words, where the slides
        written do not span what the mate leaves (`slides_do_not_span`):
        `["y", "z"]` beside a plane mate fixing `x`."""
    @property
    def orient(self) -> Optional[Orientation]: ...
    @property
    def write(self) -> Optional[Orientation]: ...
    @property
    def sense(self) -> Optional[MateSense]:
        """The sense to write, where a side of the mate reads its plane,
        axis or direction reversed (`mate_reversed`)."""
    @property
    def var(self) -> Optional[Var]:
        """The variable a reversed side reads (`mate_reversed`), the one
        to read unflipped. A handle off the refusal: its `kind` is not
        read, `None`."""
    @property
    def what(self) -> Optional[str]:
        """What a lever's unbounded face is, in its own words."""
    @property
    def expected_document(self) -> Optional[str]:
        """The document whose placement was asked for, as `Doc.id`
        answers it — compare the two directly rather than reading
        them out of the message."""

    @property
    def found_document(self) -> Optional[str]:
        """The document the solve is OF."""

    @property
    def inner_variant(self) -> Optional[str]:
        """The nested refusal's own word: the lever refusal's
        (`part_unresolved`, `face_unbounded`, `face_pending`,
        `malformed_body`, `no_extent`, `no_finite_bound`, with the
        instance it is about as `instance` or the copied shape as
        `shape`, or `out_of_range`, `below_zero_band` and
        `past_rounding_reach`, about the pair's lever rather than one
        body, with neither). `None` on an
        arm with no nested refusal."""


class SolvedPoses:
    """The document's solved poses: each placement's pose in its
    space, and the per-placement refusals.

    Where `solve_document`'s run ran out of its member budget, every
    door here raises EvaluationError, reason `node_not_evaluated`, for a
    placement the run did not reach: neither its pose nor its fault is
    known. Every other placement answers as in a whole run."""

    def fault(self, placement: NodeId) -> Optional[MateFault]:
        """The placement's recorded fault. Recorded against the
        placement whose bundle it is about, and against every placement
        pinned to it that consequently has no pose — and no further.

        Its words speak each node from the document as it was SOLVED:
        the fault is the solve's, recorded over that version, so a
        label set on the document afterwards does not reach it. Solve
        again to speak the current labels."""

    def pose(self, placement: NodeId) -> Optional[Frame]:
        """The placement's solved pose in its target space: where its
        copy sits in that space's coordinates — the world's for a copy
        placed into the world. `None` for a node that is no placement, or one
        whose bundle refused."""

    def placement(self, doc: Doc, placement: NodeId) -> Frame:
        """The placement's WORLD pose, at the document's own
        parameters: its pose in its target space, for a copy placed
        into the world. A copy pinned to the world at a
        pose returns that pose, to the rounding of the values its pin is
        computed in.

        `doc` must be the document this solve is OF. Passing another
        would compose this document's poses onto that one's
        placements, which is a pose of neither, so the door refuses
        first: a `SolvedPoses` carries the id of the document
        `solve_document` solved, and a mismatch raises MateError with
        tag `mate_poses_of_another_document` before any frame is
        read. Raises MateError when the bundle did not solve, and
        EvaluationError — kind `space_mismatch` — when the copy is
        placed into a space other than the world, and so has no world
        pose.

        A MateError's words are the solve's fault, spoken from the
        document as it was solved; an EvaluationError's are read off
        `doc`, and spoken from it."""

def solve_document(
    doc: Doc,
    *,
    resolver: Optional[Workspace] = None,
    member_budget: Optional[int] = None,
) -> SolvedPoses:
    """Solve the document's bundles: each placement's constraints
    folded into the coset they pin its copy to.

    TOTAL — this never raises. A refusing bundle must not fail an
    unrelated one, so refusals are read back through
    `SolvedPoses.fault`.

    A bundle folds where its placement evaluates: each mate's poses
    are read off the evaluated geometry, and a parallelism verdict is
    levered over the mated bodies' own extent. So `resolver` is the
    document seam `evaluate(doc, resolver=)` crosses: without one, a
    placement over a part's instance refuses in the resolver's own
    voice (`part_no_resolver`) rather than reading nothing.

    `member_budget` is `evaluate`'s, and so is its default. A document
    past it is solved as far as the run got, and a placement the run did
    not reach raises when the `SolvedPoses` is asked for it; the recourse
    is a larger `member_budget=` or a smaller count."""

def relative_freedom_components(doc: Doc) -> list[list[NodeId]]:
    """The relative-freedom partition: the recipe's components over
    its reads, each in document order. A constraint couples its copy
    to its target because the placement holding it reads the target,
    and two copies pinned against the world share the world."""

class Maintenance:
    """One act of automatic maintenance an accepted edit performed:
    a reference a delete stranded, or an anonymous variable it removed.

    It rides the accepted edit rather than being an edit of its own —
    deterministic from the edit, so a replay reproduces it and undo
    restores it exactly. What the record adds is VISIBILITY: a stranded
    name is said at the delete rather than at the next evaluation.

    A `strand` names a node that survived the edit carrying a name
    whose referent the edit removed — its minting node, under a
    delete, or the profile step it named a piece of, under
    `DocEdit.set_program`. The name is not a DAG edge, so the edit is
    legal; the name now resolves to nothing, and `DocEdit.rebind` from
    the spelling `name` carries is the repair.

    A `stranded_appearance` is the same loss one carrier over: the
    document's appearance store still holds an attachment under a name
    whose minting node the delete removed. It carries no `node`,
    because the store carries it and no node does; the attachment is
    left exactly where it was, since the report never repairs.

    A `stranded_selection` is the same loss in a selection: a selection
    that survived the edit names `name`, whose referent the edit took.
    `node` is the selection's first reader, which refuses at evaluation
    until `DocEdit.rebind` with `body=` the selection's body repairs it.

    A `stranded_read` names, on `node`, a node whose operand reads an
    output the delete removed with its operation: the delete is legal,
    and the node refuses `unresolved_read` at evaluation until the
    operand is re-pointed (`DocEdit.set_members` for a list) or the
    delete undone.

    A `stranded_axis` names, on `node`, a revolve whose line runs along
    a piece the edit dropped, or whose profile it deleted: the line is
    never pointed at another piece, and the node refuses `axis_piece` at
    evaluation until `DocEdit.set_param(node, "axis_line", ...)` writes
    another line.

    A `stranded_strut` names, on `node`, a loft whose match ends a strut
    on a piece the edit took: it dropped the piece's step, deleted its
    profile, or kept the step and left it drawing no such piece. There is
    one for each strut end. The end is never pointed at another piece, and
    the node refuses `loft_strut` at evaluation until
    `DocEdit.set_loft_sections` writes the match again.

    A `stranded_space` names, on `node`, a node an edit left reading
    two spaces — a re-target of a placement that moved a body it reads
    into another space. The edit is legal, and the node refuses
    `space_mismatch` at evaluation until an edit puts its reads back in
    one space.

    A `product_outside_world` says an edit moved the body the product
    slot reads out of the world (a re-target of its copy). The edit is
    legal, and the product refuses `product_outside_world` until an
    edit puts the body back in the world or the slot reads another.

    A `value_dropped` names, on `node`, a placement whose bundle an edit
    wrote whole (`add_constraint`, `remove_constraint`) without one of
    its values: a freedom the new mates fix, or a turn its chain already
    makes. The variable it read stays; the copy no longer reads it.

    A `value_remeasured` names, on `node`, a placement whose number a
    gesture (`Doc.constrain`) read through a chart it changed, and so
    wrote instead the number its freedom reads where the copy stands.
    The variable it read stays; the copy no longer reads it.

    A `bound_dropped` names, on `node`, an assertion whose bound shape
    an edit wrote (`DocEdit.set_bound_shape`) without an end of its band
    that read a named variable or a node's output: the shape holds no
    such end, so the end's formula went. The variables it read stay."""

    @property
    def variant(self) -> str:
        """`strand`, `stranded_read`, `stranded_axis`, `stranded_strut`,
        `stranded_selection`, `stranded_space`, `product_outside_world`, `stranded_appearance`,
        `value_dropped`, `value_remeasured`, `anonymous_var_removed`,
        `yield_removed` or `bound_dropped`."""

    @property
    def node(self) -> Optional[NodeId]: ...
    @property
    def name(self) -> Optional[str]: ...

# --- the gather and the at-rest check's findings ----------------------

def product(doc: Doc, evaluation: Evaluation) -> Body:
    """The document's PRODUCT: the body its product slot reads
    (`Doc.set_product`), a `⊔`'s copies side by side in its members'
    order.

    What a document IS — and for an assembly the only useful reading.
    A pure function of the slot and the evaluation; nothing is in it
    that `Doc.set_product` did not name.

    `evaluation` must be an evaluation OF `doc`, and the door checks
    it: an evaluation carries the id of the document it was run on,
    and a foreign one raises ProductError with tag
    `evaluation_of_another_document` before the slot is read. Node ids
    alone could not decide this — they are minted by a per-document
    counter, so two documents built from one recipe carry the same ids
    for the same nodes and a gather over the wrong one would succeed,
    in full, about other geometry. Raises ProductError, typed:
    `empty_product` for a slot reading nothing, `stranded_product`
    naming the read whose body is gone, `product_outside_world` the
    read an edit moved out of the world, a failed or poisoned
    operation, a graft or validity refusal. Raises EvaluationError,
    reason `node_not_evaluated`, where a run that stopped had not settled
    the operation the slot reads."""

def product_named(doc: Doc, evaluation: Evaluation) -> tuple[Body, list[str]]:
    """The product with the stable names its entities answer to —
    same gather, one more field. The names are the product's own
    alphabet, so "the third post's top cap" is one name rather than a
    coordinate. Raises as `product` does."""

class AtRestEvidence:
    """Why the at-rest check could not look: one `AtRest` finding,
    loud, unquietable, and refusing at no severity, read off
    `CheckEvidence.at_rest`. `str(evidence)` is the library's own
    sentence, which carries its own recourse."""

    @property
    def variant(self) -> str:
        """Why, as a stable word: `no_lane` (a pair the census had no
        lane for or left undecided, or a touch it could not clear),
        `malformed` (the gathered body fails a check of its own
        structure or geometry), `added_undecided` (whether material that
        an operation added to one piece reaches another was not decided;
        the sentence names both faces), `inside_arrival` (a touch or overlap
        inside one arrival that nothing backs), `not_gathered` (a `⊔`
        the product does not read whose operands did not gather),
        `cap_reached` (a node of a part refused at a cap, so what the part
        would report off it is not known: a larger `work_factor=` may
        answer) or `carried` (a part's own, with its route). A
        `cap_reached` always arrives inside a `carried`."""

    @property
    def inner_variant(self) -> Optional[str]:
        """The validator finding's word on `no_lane`, `malformed` and
        `inside_arrival` (`ValidationError`'s vocabulary), the gather
        refusal's on `not_gathered` (`ProductError`'s); `None` on
        `added_undecided`, `cap_reached` and `carried`."""

    @property
    def capped(self) -> Optional[ReachedCap]:
        """The cap that was reached, on `cap_reached` alone: what
        `EvaluationError.capped` is for the node in the part's own run."""

    @property
    def carried(self) -> Optional[CarriedAtRestFinding]:
        """The part's own evidence and its route, on `carried` alone."""

    def __eq__(self, other: object) -> bool: ...

class CarriedInterference:
    """An overlap a document BELOW this one reported between two of its
    own copies, with the route this document reached it by: an `AtRest`
    finding's `CheckEvidence.carried_interference`, reported and never
    raised, quiet or loud as the part's own assertions judged it.

    The finding is the part's: its copies are variables of `of`, which
    this document does not hold, so their `Var` handles carry no kind."""

    @property
    def census(self) -> Var:
        """The body of `of` whose census found it, by its read there: a
        `⊔`'s output, in whatever space it is, or what the product slot
        reads. A variable of `of`, not of this document."""
    @property
    def finding(self) -> InterferenceFinding: ...
    @property
    def through(self) -> NodeId: ...
    @property
    def pin(self) -> ContentPin:
        """Which version of `of` found it: two pins are two findings."""
    @property
    def of(self) -> str: ...
    @property
    def via(self) -> list[NodeId]: ...

class QuietingRef:
    """One reference of a `Quieting`'s measure, as the measure reads it:
    the entity `name` names in the body `read` reads, read as that cell
    or as the pose `pose` read off it; or, with no `name`, the variable
    `read` itself (the plane a split cuts with, or a body counted, whose
    `member` is the one counted of a family). Equal where all four are."""

    @property
    def read(self) -> Var:
        """The variable read: the body the entity is selected in, or the
        variable the measure reads as it is."""

    @property
    def member(self) -> tuple[int, ...]:
        """Which one member of the family `read` holds a `solids` counts,
        by its index values; empty for the body `read` holds whole, and
        for any other reference."""

    @property
    def name(self) -> Optional[str]:
        """The entity's name in that body's table, as opaque text; `None`
        for a variable read as it is."""

    @property
    def pose(self) -> Optional[str]:
        """The kind of the pose read off the cell, `axis` or `point`;
        `None` for the cell itself."""

    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class Quieting:
    """The assertion that would quiet a finding, in the document the
    checks ran over: `measure(references) = 0`, a `gap` or a `distance`
    over an unproven coincidence's two cells as that measure reads them,
    or `solids(body) = bound` over a body in more pieces than the document
    states. The kernel mints it only where the rule that decides which
    holding assertion quiets the finding takes it, so the finding is quiet
    once `Doc.assert_quieting` has authored it. `str()` is the claim in words.
    Equal where the claim and the document are."""

    @property
    def measure(self) -> str:
        """The measure related to `bound`: `gap`, `distance` or
        `solids`."""

    @property
    def bound(self) -> int:
        """What the measure equals: a `solids`' count, and 0 for a `gap`
        or a `distance`."""

    @property
    def references(self) -> tuple[QuietingRef, ...]:
        """The measure's references, in its order: a `gap`'s outer then
        inner, a `distance`'s two, or a `solids`' one body."""

    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class Recount:
    """The new number of an assertion that counts a body and fails:
    `solids(body) = was`, to say `now`. `Doc.recount` writes it, and the
    assertion holds and quiets the finding. `str()` is the change in
    words. Equal where the change and the document are."""

    @property
    def assertion(self) -> NodeId:
        """The assertion whose number it changes."""

    @property
    def was(self) -> int:
        """The number the assertion says, which fails."""

    @property
    def now(self) -> int:
        """The number of pieces found, which it is to say."""

    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class CarriedCoincidence:
    """A coincidence a document BELOW this one leaves unproven, with the
    route it arrived by: an `unproven_coincidence` finding's
    `CheckEvidence.carried_coincidence`, as the part's own door judged it
    over the part's own document, quiet only by the part's assertions.
    Each part row is reported once."""

    @property
    def finding(self) -> CheckFinding:
        """The part's own finding, its ids and its words the part's."""

    @property
    def through(self) -> NodeId: ...
    @property
    def pin(self) -> ContentPin:
        """Which version of `of` found it: two pins are two findings."""
    @property
    def of(self) -> str: ...
    @property
    def via(self) -> list[NodeId]: ...

class CarriedAtRestFinding:
    """What a document BELOW this one could not look at, with
    the route it arrived by: `AtRestEvidence.carried`, loud and never
    refusing. Each part row is reported once."""

    @property
    def census(self) -> Var:
        """The body of `of` whose census found it, by its read there: a
        `⊔`'s output, in whatever space it is, or what the product slot
        reads; on `cap_reached`, the refused node's output. A variable of
        `of`, not of this document."""
    @property
    def finding(self) -> AtRestEvidence:
        """The part's own evidence, said as the part holds its nodes."""

    @property
    def through(self) -> NodeId: ...
    @property
    def pin(self) -> ContentPin:
        """Which version of `of` found it: two pins are two findings."""
    @property
    def of(self) -> str: ...
    @property
    def via(self) -> list[NodeId]: ...

class FaceSite:
    """A face of a copy, as the copy's own name table spells it: the
    name a selection of the copy reads."""

    @property
    def copy(self) -> Var:
        """The copy: its placement's output variable."""

    @property
    def member(self) -> int:
        """Which member of the placement's value the copy is (0 for a
        placement of one body)."""

    @property
    def face(self) -> str:
        """The face's name, as opaque text."""

class InterferenceFinding:
    """An overlap of two copies' material at rest: an `AtRest` finding's
    `CheckEvidence.interference`, reported and never raised.

    One finding per connected overlap, named by the faces of both
    copies that bound it. It is quiet only under a holding assertion
    that reads a `gap` directly over an opposed pair of the two copies'
    faces, admits only negative values (`<= b` or `= b`, `b`
    negative), whose two faces bound the overlap, and between whose
    carriers the overlap lies. Every other overlap is loud.

    One finding more is of an operation that adds material to one piece of
    its operand and so overlaps another (`added`): both copies are the
    operation's own output, and it is never quiet."""

    @property
    def a(self) -> Var:
        """The copy earlier in gather order: its placement's output
        variable."""

    @property
    def a_member(self) -> int: ...
    @property
    def b(self) -> Var:
        """The other copy."""

    @property
    def b_member(self) -> int: ...
    @property
    def added(self) -> bool:
        """Whether the overlap is of material that an operation added to
        one piece of its operand. No assertion quiets such a finding, so
        `quiet_by` and `quieting` are `None`: move one piece clear, or make
        what the operation adds smaller."""
    @property
    def faces(self) -> Optional[list[FaceSite]]:
        """The bounding faces, or `None` when the kernel could not
        bound the overlap. Where `added`, two: a face the operation made
        that bounds the material it added, then one of the other piece."""

    @property
    def unlocalized(self) -> Optional[str]:
        """Why the overlap has no site — `refused`,
        `empty`, `unnamed`, `containment` or `lane` — or `None`. An unlocalized overlap is
        loud and nothing quiets it."""

    @property
    def quiet_by(self) -> Optional[NodeId]:
        """The assertion that quiets it, or `None` when it is loud."""

    @property
    def quiet_at(self) -> list[tuple[Var, int]]:
        """The member of `quiet_by`'s family that quiets it, each index
        and its value; empty for an assertion evaluated once."""

    @property
    def loud(self) -> bool: ...
    @property
    def quieting(self) -> tuple[FaceSite, FaceSite] | None:
        """The two faces a `gap` that would quiet it is written over,
        outer then inner, as the quieting rule itself answers: a holding
        `gap(outer, inner)` related to a negative bound by `<=` or `=`
        quiets it, and the bound is the author's. `None` where no
        assertion could quiet it, which refuses at no severity."""
    @property
    def quieting_references(self) -> tuple[QuietingRef, QuietingRef] | None:
        """The two references an author writes that `gap` over, outer
        then inner, each a selection of one name in its copy's read: a
        family member's face by the name its member wraps, so the
        assertion reaches the family's index and each member reads its
        own face. `None` exactly where `quieting` is."""

# --- the recorded refactorings ----------------------------------------
# Both are PURE: they hand back the new document VALUES plus the
# ordinary recorded edits that produce them, and mutate nothing. That
# is what makes them atomic at the caller's single step. Persisting a
# result is the store's write side.

class InterfaceCrossing:
    """One mate that crossed a split's cut: its two ends landed on
    opposite sides.

    `outer` stayed in the remainder; `inner` moved into the part and
    is spelled in the PART's own names, unwrapped, because that is
    what the part's product answers to.

    Both are FACE names. A crossing is written out of the two heads of
    a mate and each head names a face, so the kind is fixed by the
    record's type and neither getter can answer anything else.

    Those two are the whole of it: a crossing carries no
    provenance, and the kernel's `InterfaceCrossing::Mate` says why."""

    @property
    def variant(self) -> str:
        """`mate` — a crossing is whatever KIND of edge crossed, and
        mates are the only kind that can."""

    @property
    def outer(self) -> str:
        """The remainder-side reference, as name text — a FACE name."""

    @property
    def inner(self) -> str:
        """The part-side reference, as name text, in the part's own
        names — a FACE name."""

class InterfaceRecord:
    """The interface record of an instantiate seam: the mates that
    crossed the cut when the referenced document was split out.
    Empty for a directly-authored instance."""

    @property
    def crossings(self) -> list[InterfaceCrossing]: ...
    def __len__(self) -> int: ...

class SplitOutcome:
    """What a split produced: the two document VALUES and the recorded
    edits that make each. Nothing is persisted and nothing is
    mutated."""

    @property
    def remainder(self) -> Doc:
        """The original with the cut nodes replaced by ONE instance of
        the new part."""

    @property
    def part(self) -> Doc:
        """The new part document, carrying the cut nodes."""

    @property
    def remainder_edits(self) -> list[DocEdit]: ...
    @property
    def part_edits(self) -> list[DocEdit]: ...
    @property
    def instance(self) -> NodeId:
        """The instantiate node left behind in the remainder."""

    @property
    def node_map(self) -> list[tuple[NodeId, NodeId]]:
        """Cut node -> its id in the part document, as pairs in the part's own order."""
    @property
    def step_map(self) -> dict[StepId, StepId]:
        """Cut profile step id -> the id the part minted for it."""
    @property
    def section_map(self) -> dict[SectionId, SectionId]:
        """Each carried loft section's id -> the id the other document minted for it."""
    @property
    def strut_map(self) -> dict[StrutId, StrutId]:
        """The same for each strut of a carried loft's match."""

def split(
    doc: Doc, cut: list[NodeId], part_id: str, *, resolver: Optional[Workspace] = None
) -> SplitOutcome:
    """Cut a closed node set out into a NEW document, leaving one
    instance of it behind.

    `part_id` is the new document's identity, supplied by the caller
    (`random_document_id()` for interactive authoring): identity is
    never defaulted, and a fresh one is what lets both documents live
    in one store.

    The cut must be ancestor- and consumer-closed, and takes whole
    placements: a placement's constraints are its own, so a cut
    placement whose bundle reads a kept copy severs that read
    (`severed_edge`). A part delivers only its world: the cut's world
    placements are the part's, and the remainder holds ONE instance of
    the part stood where its world stands (the kernel's `stand`, the
    identity bundle, which reads nothing of the part), so its copy
    stands where the cut's world did. A remainder read of the cut
    crosses only where the instance's copy carries what it reads,
    re-pointed to a pick of that copy, the product slot's read among
    them; any other is severed (`severed_edge`,
    `remainder_read_uncarried`, `product_read_severed`), as is a named
    source or pick the remainder keeps that cannot be defined afresh over
    the instance's copy (`named_read_uncarried`), and a name reaching
    material the part's world does not hold once
    (`name_outside_part_world`). Pure —
    `doc` is untouched. Raises SplitError, typed, naming the offending
    edge, constraint, parameter or name.

    `resolver` is the document seam the split evaluates `doc` through,
    to decide which of the cut's copies are the world's: it answers the
    parts the document's instances reference.

    A kept constraint whose pose reads a cut copy's geometry reads it
    in the instance: its pose is re-written over the instance's copy.
    A cut holding no body refuses (`no_material`), and a cut naming the
    world `cuts_the_world`."""

class InlineOutcome:
    """What an inline produced: the spliced document value and the
    recorded edits that make it."""

    @property
    def doc(self) -> Doc: ...
    @property
    def edits(self) -> list[DocEdit]: ...
    @property
    def node_map(self) -> list[tuple[NodeId, NodeId]]:
        """Part node -> its id in the spliced document, in the spliced document's order."""
    @property
    def step_map(self) -> dict[StepId, StepId]:
        """Part profile step id -> the id the host minted for it."""
    @property
    def section_map(self) -> dict[SectionId, SectionId]:
        """Each carried loft section's id -> the id the other document minted for it."""
    @property
    def strut_map(self) -> dict[StrutId, StrutId]:
        """The same for each strut of a carried loft's match."""
    @property
    def placement(self) -> NodeId:
        """The placement standing where the instance stood: the part's
        world copied into `space` and placed under the instance's
        bundle, its output the instance's."""
    @property
    def space(self) -> Var:
        """The new space the part's recipe was copied into."""

def inline(doc: Doc, instance: NodeId, resolver: Workspace) -> InlineOutcome:
    """Splice a referenced document back in, replacing the instantiate
    node with the part's own nodes — `split`'s inverse.

    `resolver` crosses the document seam AT THIS CALL, under the full
    pin gate: a reference whose pinned version the store does not
    hold refuses `part_not_held`, never silently splices another
    version. Pure — `doc` is untouched. Raises InlineError,
    typed.

    One rule (A4): the part's recipe is copied verbatim into a new
    space (`Doc.new_space()`, the outcome's `space`), and a placement
    of the part's product body is put where the instance stood, under
    the instance's own bundle (the outcome's `placement`), so nothing
    moves and a variable the bundle reads keeps driving it. A part with
    no product refuses `unplaceable_part` (`node` the instance). A host
    node that read the instance reads the placement's copy, and a pick
    of the instance's copy a pick of the placement's.
    `flatten` folds the placement away where its bundle is the
    identity."""

class FlattenOutcome:
    """What a flatten produced: the document value and the recorded
    edits that make it."""

    @property
    def doc(self) -> Doc: ...
    @property
    def edits(self) -> list[DocEdit]: ...

def flatten(doc: Doc, placement: NodeId) -> FlattenOutcome:
    """Flatten an identity placement out of a `new_space()` into its
    target — what `inline` leaves, folded away: each placement taking a
    source from the space is re-targeted into the placement's target,
    each read of the copy reads the shape it copies, the copy's name
    moves to that shape, and the placement and the space are deleted.
    Pure — `doc` is untouched. Raises FlattenError, typed."""

# --- the pin-update door ----------------------------------------------

class PinSites:
    """One pin of one id, and the instantiate nodes that name it."""

    @property
    def pin(self) -> ContentPin: ...
    @property
    def nodes(self) -> list[NodeId]:
        """The referencing nodes, in document order. Non-empty by
        construction."""

class PinMultiplicity:
    """One referenced document id carrying more than one pin, with the
    sites holding each."""

    @property
    def id(self) -> str: ...
    @property
    def pins(self) -> list[PinSites]:
        """Its pins, ascending. At least two by construction — a
        single-pin id is not a multiplicity and is not reported."""

def mixed_pins(doc: Doc) -> list[PinMultiplicity]:
    """The mixed-pin LINT: every referenced id whose pin multiplicity
    exceeds one.

    REPORTS, never gates. Nothing calls this from `apply`, `load` or
    evaluation — a document in mixed-pin state is valid at all three
    and stays that way, because a staged migration IS this state. A
    clean document returns an empty list, which is the whole
    difference between "checked and fine" and "not checked".

    Reads the DOCUMENT and no store. Deterministic: ids ascending,
    pins ascending within an id, nodes in document order."""

def update_references(doc: Doc, id: str, new_pin: ContentPin) -> list[DocEdit]:
    """The edits that move EVERY reference to `id` onto `new_pin`, in
    document order, one per site whose pin actually moves.

    PURE, AND IT READS NO STORE. `doc` is untouched, nothing is
    applied, and `new_pin` is taken as given — whether it names
    content anything holds is not asked here and cannot be, because
    this layer has no store. Where that pin came from and how stale it
    is stays the caller's fact; `Workspace.update_to_store` is the
    door that computes one from disk, and it says exactly when it
    reads.

    Each edit moves one site and reads no other edit's result, so the
    edits apply in any order, and any subset leaves an authorable
    mixed-pin state (`mixed_pins` reads it). A site already pinning
    `new_pin` contributes NO edit, so "update everywhere" stays usable
    from the staged state where some sites already moved.

    Raises UpdateError, typed: `no_such_reference` when no live node
    instantiates the id, `already_pinned` when every site already
    names it. Separate arms because the recourses differ."""

# --- the advisory checks (DISCIPLINES-DESIGN DS6) ----------------------
# `run_checks` REPORTS and `enforce_checks` is the one refusing path,
# on what the CALLER set to Severity.Error. Nothing else in this module
# runs a check: `evaluate` does not, `Doc.apply` does not, `load` does
# not. A document with findings still draws, measures and exports.

class CheckKind:
    """A check's honesty label: `Certified` = the finding is a theorem
    about the evaluated geometry, `Heuristic` = a labeled judgment that
    can be wrong in both directions. A default level and a promise
    about language, never a cap on what a caller may refuse on."""

    Certified: Final[CheckKind]
    Heuristic: Final[CheckKind]

class CheckId:
    """Which check fired — the registry's closed set. `Connectedness`
    finds the operation that leaves a `⊔`'s arrival or the product in more
    separate pieces than the document states; `UnprovenCoincidence`
    reports each coincidence a node decided from values that the
    coincidence door does not prove structural (it may still hold
    structurally by an argument the door does not yet make), an at-rest
    contact between two operands of a `⊔` included; `AtRest` reports,
    at each `⊔`, each overlap of two arrivals' material and each pair
    its census could not look at; `Unused` reports what the person made
    and nothing uses: an operation none of whose outputs is used, and a
    named variable nothing uses, at the tip of each dead chain."""

    Connectedness: Final[CheckId]
    UnprovenCoincidence: Final[CheckId]
    AtRest: Final[CheckId]
    Unused: Final[CheckId]

    @property
    def kind(self) -> CheckKind:
        """This check's honesty label, read from the kernel's own
        table rather than restated — so it cannot disagree with the
        label the check ships under."""

class Severity:
    """A check's knob. `Off` does not run it (and says so in
    `ChecksReport.skipped`); `Warn` and `Error` produce IDENTICAL
    findings and differ only at `enforce_checks`, which refuses on the
    `Error` ones. No position ever changes an evaluated body."""

    Off: Final[Severity]
    Warn: Final[Severity]
    Error: Final[Severity]

class Advisory:
    """The knob of a resident that may not refuse — `Severity` minus
    `Error`.

    DS6 lets a check offer `error` only if it ships a per-finding
    acknowledgment record with a staleness direction. The
    unproven-coincidence and unused residents ship none for every
    finding, and the connectedness count reports by design, so their
    refusing position is not merely discouraged, it is
    UNSPELLABLE."""

    Off: Final[Advisory]
    Warn: Final[Advisory]

class ChecksConfig:
    """Per-run check configuration: a plain argument to the door, no
    ambient state, nothing persisted. A knob not given is the kernel's
    `ChecksConfig::default()`'s.

    A body meant to be in several pieces is said in the document, by the
    assertion `solids(x) = n` the finding carries
    (`CheckEvidence.quieting`), never per run.

    Three of the knobs are `Advisory` rather than `Severity`, which is
    DS6 made static: `connectedness`, `unproven_coincidence` and
    `unused` cannot be set to `Severity.Error`. `at_rest` is
    a `Severity`, because an assertion quiets every interference the
    kernel can bound; at `Error`, `enforce_checks` refuses a loud
    interference and nothing else the check reports."""

    def __init__(
        self,
        connectedness: Optional[Advisory] = None,
        unproven_coincidence: Optional[Advisory] = None,
        at_rest: Optional[Severity] = None,
        unused: Optional[Advisory] = None,
    ) -> None: ...
    @property
    def connectedness(self) -> Advisory: ...
    @property
    def unproven_coincidence(self) -> Advisory: ...
    @property
    def at_rest(self) -> Severity: ...
    @property
    def unused(self) -> Advisory: ...

    def severity(self, check: CheckId) -> Severity:
        """This configuration's severity for `check` — the widening an
        `Advisory` goes through, so a caller reads one vocabulary."""

    def __eq__(self, other: object) -> bool: ...

class CheckEvidence:
    """What one finding found. `variant` is the branchable tag and the
    payload rides as attributes, `None` where the arm does not carry
    one — read `err.actual` without branching first.

    `connectedness` (`actual`, `expected`, and how the document would say
    the count is meant: `quieting`, `recount`, `failing_count`) — an operation
    built more separate pieces than its inputs state, compared exactly,
    with no epsilon anywhere in it.
    `not_at_rest` (`reason`, `inner_variant`) — the body does not pass
    validation, so its pieces are not counted; `reason` and `inner_variant` are the validator's first finding,
    in `ValidationError`'s vocabulary.

    `unused` (no payload) — the finding's subject is used by nothing:
    not the product, not an assertion, and nothing reads it.

    `unproven_coincidence` (`relation`, `site`, `reason`, the row as
    `coincidence`, and `restated`) — a node decided a coincidence of
    its cells from values and the coincidence door does not prove it
    structural. `carried_coincidence` (the part's finding as
    `carried_coincidence`) — a part leaves a coincidence of its own
    unproven, as its own door judged it over its own document, quiet
    only by its own assertions; the finding shows at the instance it
    came through. `reason` says what separates the constructions, or why
    a cell's could not be read. `restated` lists a union's fold-step
    rows decided at a member vertex this row names, reported with it.
    A `profile_junction` row's `relation` is `tangent` or `cusp`
    between two carriers and `same_oriented` on one. A report, never a
    refusal.

    The at-rest check's three: `interference` (the overlap as
    `interference`) — two arrivals of one `⊔` whose material overlaps,
    quiet or loud; `carried_interference` (the part's row as
    `carried_interference`) — an overlap a part reported between two of
    its own arrivals, as the part judged it; `at_rest` (`at_rest_variant`,
    `reason`, `inner_variant`, the evidence whole as `at_rest`) — what
    the check could not look at, loud and refusing at no severity."""

    @property
    def variant(self) -> str: ...
    @property
    def actual(self) -> Optional[int]: ...
    @property
    def expected(self) -> Optional[int]: ...
    @property
    def reason(self) -> Optional[str]: ...
    @property
    def inner_variant(self) -> Optional[str]: ...
    @property
    def at_rest_variant(self) -> Optional[str]: ...
    @property
    def relation(self) -> Optional[str]: ...
    @property
    def site(self) -> Optional[str]: ...
    @property
    def coincidence(self) -> Optional[Coincidence]: ...
    @property
    def restated(self) -> Optional[list[Coincidence]]: ...
    @property
    def quieting(self) -> Optional[Quieting]:
        """The assertion that would quiet the finding, on
        `unproven_coincidence` and `connectedness`, for
        `Doc.assert_quieting` to author. `None` on a `connectedness` whose
        body a failing assertion counts already (`recount`,
        `failing_count`), and where no assertion could say it: then the
        finding names the edit alone and `enforce_checks` refuses it at no
        severity."""

    @property
    def recount(self) -> Optional[Recount]:
        """The new number of the assertion that counts this body and
        fails, on `connectedness` alone, for `Doc.recount` to write: one
        body has one count. `None` where no assertion of it fails, or where
        no one number rights the one that does (`failing_count`)."""

    @property
    def failing_count(self) -> Optional[NodeId]:
        """The assertion that counts this body and fails, on
        `connectedness` alone: the one `recount` changes, or the one to
        change by hand where its number is computed or named, it is no
        equality, another fails beside it, or it counts members that come
        out in different numbers and need a count each. `None` where none
        fails."""

    @property
    def interference(self) -> Optional[InterferenceFinding]: ...
    @property
    def carried_interference(self) -> Optional[CarriedInterference]: ...
    @property
    def carried_coincidence(self) -> Optional[CarriedCoincidence]: ...
    @property
    def at_rest(self) -> Optional[AtRestEvidence]: ...
    def __eq__(self, other: object) -> bool: ...

class Coincidence:
    """One coincidence a node decided from values (D10), with what the
    coincidence door decided about it.

    `cells` are two, or for a `meet` the two or more that share one
    point, sorted, each a pair: an entity is `(read, name)`, the `Var` the
    deciding node took it in through, whose table names it, and the
    name there (the opaque text the materializers answer with); the
    plane a split cuts with is `(read, None)`; and a profile's own piece
    is `(profile, piece)`, the profile's `NodeId`. `relation` is
    `same_oriented`, `same_opposite`, `on_carrier`, `common_foot`,
    `tangent`, `cusp`, `surface_tangent`, `rim_junction`, `coaxial`,
    `same_radius`, `axes_meet`, `co_ruled` or `meet`; `site` is
    `plane_ladder`, `carrier_ladder`, `tangent_witness`, `rim_junction`,
    `coaxial_sphere`, `sphere_on_torus_axis`,
    `coaxial_cylinder_torus`, `coaxial_tori`, `crossing_cylinders`, `split_on`,
    `battery_turn`, `battery_joint`, `battery_support_axis`,
    `profile_junction`, `vertex_fusion`, `minted_edges_meet`, `carrier_join`,
    `census_at_rest`, `smooth_join`, `arc_on_face` or `line_on_face`. A `profile_junction` row is `tangent` or `cusp`
    between two carriers and `same_oriented` where its two pieces
    continue one carrier; a `tangent_witness` row is `surface_tangent`,
    claiming nothing of the materials, and a `rim_junction` row is
    `rim_junction`, two faces that end on one rim joined there smoothly,
    with no touch claimed along it. `rung` is the door's rung that
    proved it structural (`same_construction`, `carrier_verdict` or
    `margin_identity`), or `None`, and then `residual` says what separates
    the two constructions and what the replay with every variable a
    symbol made of the row. `origin` is `None` for the node's own
    operation, `("judged", p, q)` for a union's or an intersect's
    judgement of its members at places `p < q` (its order-free rows),
    and `("fold", k)` for the fold step folding in the member at `k`."""

    @property
    def cells(self) -> list[tuple[Var | NodeId, Optional[str]]]: ...
    @property
    def origin(
        self,
    ) -> tuple[Literal["judged"], int, int] | tuple[Literal["fold"], int] | None: ...
    @property
    def relation(self) -> str: ...
    @property
    def site(self) -> str: ...
    @property
    def rung(self) -> Optional[str]: ...
    @property
    def residual(self) -> Optional[str]: ...

class CheckFinding:
    """One finding of one check on one subject: a body an operation
    builds, attributed as `(body, member)` — the earliest operation
    that leaves a body in more pieces than the document states — a node
    of the document (`node` alone) — the node that decided an unproven
    coincidence, or the instance a part's finding came through — two
    copies the at-rest census found touching with no mate between them
    (`copies`), or the body a census at rest was taken over (`census`: a
    `⊔`'s output, or the body the product slot reads), which each
    `AtRest` finding of this document's own is about, or a named variable
    nothing uses (`var`). Whichever it is not answers `None`.

    A REPORT about geometry, not a verdict on the program: holding one
    changes nothing. `subject_body` resolves the attribution back to
    the body it names; `str()` renders it the way the library renders
    a finding, recourse included, each placement spoken (kind, label and
    tag) from the document the checks ran over — the one the
    evaluation is of. `repr()` keeps the full id. Two findings are
    equal when they are the same finding over the same document;
    labels are not compared."""

    @property
    def check(self) -> CheckId: ...
    @property
    def body(self) -> Var | None:
        """The variable that holds the body a `Connectedness` finding is
        about: `node`'s output, one of a split's two. `None` for any other
        subject."""
    @property
    def member(self) -> tuple[int, ...] | None:
        """Which member of the family `body` holds, by its index values;
        empty where it holds one body. `None` for any other subject."""
    @property
    def node(self) -> NodeId | None:
        """The node the finding is about: the operation whose body is in
        pieces, the one that decided a coincidence, or the instance a
        part's finding came through. `None` for any other subject."""
    @property
    def census(self) -> Var | None:
        """The body a census at rest was taken over, by the read it is
        (a `⊔`'s output, or the body the product slot reads); `None` for
        any other subject."""
    @property
    def copies(self) -> tuple[tuple[Var, int], tuple[Var, int]] | None:
        """The two copies the finding is about, earlier in gather order
        first, each as its placement's output and its member there (as
        `InterferenceFinding.a` spells one); `None` for any other
        subject."""
    @property
    def var(self) -> Var | None:
        """The variable an `Unused` finding is about, spoken by its name;
        `None` for any other subject."""
    @property
    def evidence(self) -> CheckEvidence: ...
    @property
    def quiet(self) -> NodeId | None:
        """The assertion that quiets it, or `None` when it is loud. A
        quiet finding is listed, naming its assertion, so "checked and
        intended" stays distinct from "not checked"; `enforce_checks`
        never refuses it. A part's carried finding names the part's own
        assertion, an id in the part's document (`CarriedInterference.of`,
        `CarriedCoincidence.of`)."""
    @property
    def headline(self) -> str:
        """What a person acts on, in one line: what was found, of which
        cells or bodies, and what to do. `str()` is the whole, with what
        it stands on (the deciding margin, an overlap's bounding faces, a
        refusal's cause)."""
    def __eq__(self, other: object) -> bool: ...

class ChecksReport:
    """One run's report: the findings, and the checks that did not run.

    `skipped` is why this is a report and not a list — "checked and
    fine" and "not checked" are different answers, and an empty
    `findings` read without `skipped` confuses them. `len(report)`
    counts findings. `str()` speaks each placement from the document the
    checks ran over, the one the evaluation is of: a label set after
    `evaluate` shows on the next evaluation's report, not this one's.
    Two reports are equal when they hold the same findings and skips
    over the same document; labels are not compared."""

    @property
    def findings(self) -> list[CheckFinding]:
        """Deterministic order: each resident's own pass in the order it
        reads its subjects, residents in registry order. NOT one global
        sort."""

    @property
    def skipped(self) -> list[CheckId]:
        """The checks the caller set `Off`."""

    def __len__(self) -> int: ...
    def __eq__(self, other: object) -> bool: ...

def run_checks(
    doc: Doc, evaluation: Evaluation, config: Optional[ChecksConfig] = None
) -> ChecksReport:
    """Run every configured check over an evaluated document and
    REPORT.

    Never gates. Nothing here refuses on a finding, nothing
    re-evaluates, and neither `doc` nor `evaluation` changes — the
    evaluation is read. Acting on a finding is the caller's move, and
    `enforce_checks` is the only door that turns one into a refusal.

    `evaluation` must be an evaluation OF `doc` that ran to completion:
    the bodies counted are each `⊔`'s arrivals and the product, so one
    that failed or was poisoned refuses `placement_without_value` rather
    than leaving it out of the report.

    Raises ChecksError, typed, when the checks could not RUN. A check
    that ran and disagreed is a finding, never an exception."""

def enforce_checks(
    report: ChecksReport, config: Optional[ChecksConfig] = None
) -> None:
    """The registry's ONE refusing path: raise iff `report` carries a
    finding whose check `config` sets to `Severity.Error`.

    Consumes a FINISHED report — evaluates nothing, checks nothing
    further, changes nothing. The caller chooses where to gate, and
    this is the door that lets them. Under the default configuration
    it can never refuse: no resident defaults to `Error`. A finding an
    assertion quiets never refuses, nor does one the at-rest check
    could not look at. A program that gates does so because it SAID so.

    Raises CheckRefusal, carrying `findings` — every refusing finding
    in report order."""

def subject_body(
    evaluation: Evaluation, body: Var, member: Optional[Sequence[int]] = None
) -> Optional[Body]:
    """The body a finding's attribution names: what `body` holds in this
    evaluation, or the member `member` of the family it holds, by its
    index values.

    `None` where `body` is no operation's output, its operation has no
    value, or it holds no body there: `member` is empty or absent for one
    body, and names one member of a family. Raises EvaluationError,
    reason `node_not_evaluated`, where a run that stopped had not settled
    the operation.

    The body carries the declarations its producer minted for it, the
    same ones `Value.body` captures — so a subject reached through an
    attribution has the SAME tier-3′ verdict as the same body reached
    through its value, and a declared boolean's own certified seam is
    not reported here as an unrecorded contact."""

def import_step(
    file: Union[bytes, str], *, eps_in: Optional[Length] = None
) -> ImportReport:
    """Parse a STEP file with the kernel's importer and adopt its
    solid, answering the whole report: `.body`, the gate's own
    `.enclosure` of it, and what the adoption changed.

    Read a file from disk as bytes (`Path.read_bytes`), since a STEP file
    need not be UTF-8. A `str` is for text already in hand, such as
    `Evaluation.step_string` answers.

    Reading `.enclosure` measures the import once — the gate already
    ran that quadrature. Raises StepImportError, typed.

    `eps_in` overrides the file's declared
    `UNCERTAINTY_MEASURE_WITH_UNIT` as the import's input tolerance —
    the reading end of the ε `Evaluation.step_string` writes as
    `uncertainty`. Omitted, the file's own declaration is read; an
    explicit one that is not finite and strictly positive is a
    `StepImportError` with `variant == "invalid_eps_override"`."""

__build_info__: Final[dict[str, Any]]
