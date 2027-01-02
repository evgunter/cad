"""The Python-side census of the façade's curated surface, as a TEST.

The Rust façade has one of these already:
`scripts/gates/facade-carries-every-root-export.sh` makes the document
layer's growth fail LOUDLY at the façade — every `editor-core` root
export is carried by a `pub use` list, and a name the façade does not
carry is interior, reached by its module path. Python had no
equivalent. `tests/test_stubs.py` compares the `.pyi` against the
compiled module name for name, which catches stub DRIFT and nothing
else: a door curated into the Rust façade and never spelled in Python
is invisible to it. Doors accumulated that way — the assembly gate,
the advisory checks, picking, the expression read side, the
workspace/content-pin family — and nothing noticed.

This is the mechanism. Every name the façade's curated lists introduce
is either bound in Python or listed below with the family it belongs
to, and a name that is neither fails here, naming itself.

STDLIB ONLY, AND NO COMPILED MODULE. Every input is source TEXT — the
façade `.rs` files this file names and `pncad.pyi` — so this runs wherever
`python3` runs, in the same degraded environment `run-python-tests.sh`
exists for (that box has no pip and no ensurepip). It deliberately
does NOT import `pncad`: `test_stubs.py` already pins the stub to the
module, so the stub is a faithful stand-in for the module, and reading
it instead means the census is runnable even when nothing has been
built.

THE SIDES IT COMPARES
---------------------
The Rust side is the `pub use` lists in `crates/pncad/src/document.rs`,
`select.rs`, `prelude.rs` and `analysis.rs` — the files that ARE the
curated surface a Python caller is measured against. `analysis.rs`
joined them at LIB-MC: it was outside this alphabet in BOTH directions
while it curated the whole E1/E2 analysis lane and E11.1's advisory
estimator, which is how three of one family's four chartered doors and
a whole lane went unreported. Its certified half answers at the
certified scalar, which this binding never evaluates at, and nothing in
a `pub use` list says so, so those names arrive looking exactly like the
`f64` ones beside them and are dispositioned by hand in `NOT_BOUND`
— stated here because a blind spot nobody wrote down is an unverified
claim. They are read with the Rust guard's own technique: comments
stripped first, then the leaf name of every `pub use` item, so prose
naming a type is not read as an export. `prelude.rs` re-exports through
`crate::document` and `crate::select`, so a prelude entry has an origin
in the same census and nothing is double-counted; the geometry crates
(`geom_core`, `profile`, `sweep`, `topo`, `mesh`, `stl`, `step_export`,
`step_import`, `quantity`) enter through the prelude — plus the three
`topo::readback` names `select.rs` lifts — and that is the whole point:
the prelude is what a `use pncad::prelude::*` consumer gets, so it is
the surface Python is measured against.

The Python side is the top-level names `pncad.pyi` declares, plus the
`Class.member` spellings it declares, extracted with `ast`.

THE MAPPING RULE, STATED HONESTLY
---------------------------------
Name-for-name equality does not work in either direction. Python spells
much of this surface as METHODS — `Node.fillet` for the kernel's
`fillet_edges`, `Evaluation.select` for the free `select`, `Doc.apply`
for `apply` — and renames where a Python keyword or convention demands
it (`IN` is `inch`; `RecipeNodeId` is `NodeId`). So a curated name is
accounted for in exactly one of four ways:

1. `pncad.pyi` declares a top-level name spelled identically —
   `Doc`, `Node`, `Selector`, `SegTag`, `circle`, `Pose`. This is
   where MOST curated names land, and NO COUNT IS WRITTEN DOWN: the
   number moves whenever either side grows, and one written here
   would be a stale claim rather than a checked one. The count this
   bullet used to carry had been caught stale once and corrected once
   (it read "sixty-two" while standing at 111, and was rewritten to "a
   hundred and twenty-four"), which is the argument: a prose count is
   checked only when someone happens to look. What stops a scanner
   passing vacuously is the FLOORS
   asserted in `test_the_census_is_not_vacuous`, and those are
   assertions rather than prose.

   **A NAME MATCH ACCOUNTS MEMBERS, NOT THE TYPE** (Ev, 2026-09-09, on
   `datum-crosses-name-for-name-as-two-types` (closed with LIB: `docs/doc-ledger/lib-leaves-the-tracker.md`)). Where the
   curated name resolves to a `pub enum` or `pub struct`, the match
   accounts only the members the Python namesake actually SPELLS — an
   arm as a class attribute of the same name (`SurfaceKind.Plane`) or
   as a snake-cased method, property or static constructor
   (`Node::Extrude` -> `Node.extrude`); a struct's bare-`pub` field as
   a same-named attribute. Every other member owes a row of its own,
   in `MEMBERS_BOUND_AS` or `MEMBERS_NOT_BOUND`, and a member with
   neither a spelling nor a row fails here naming itself.

   The reason is that rule 1 is exactly as strong as the coincidence
   that the two sides picked the same word: two types can share a
   spelling and differ, and an arm of one is then invisible behind the
   match. `Node::Union` and `DocEdit::SetMembers` sat behind two names
   this file accounts whole, and only a hand-kept roster in
   `tests/test_north_star.py` could see them. The member rule demands a
   row for each on the day the name matches.

   WHAT IT STILL CANNOT SEE, because a rule with an unstated blind
   spot is an unverified claim:

   - a member whose snake-cased name COINCIDENTALLY matches an
     unrelated attribute of the namesake is accounted, and nothing
     here asks whether the two are about the same thing. Four of
     `editor_core::Evaluation`'s ten fields are accounted that way,
     against a Python `Evaluation` that is a different type;
   - a member reachable only through a type ALIAS or an associated
     type, and a member whose type is a generic parameter — the
     resolver's blind spots (b) and (d), which it states at
     `payload_identifiers` and `sweep`;
   - the resolver is CRATE-aware and not MODULE-aware (its blind spot
     (h)), so two types with one name inside one crate are one
     declaration here, and the first in path order supplies both
     member lists;
   - a TUPLE struct's fields have no names, so there is nothing for a
     namesake to spell and nothing to owe a row.
2. A convention derives its Python spelling and the stub declares it.
   For a curated name: an all-caps constant crosses lower-cased (`MM`
   is `mm`). For a member: an arm of a matched enum crosses as a tag
   word on its namesake's `variant` attribute (`EditError::UnknownNode`
   is `EditError.variant == "unknown_node"`), the word minted by an
   exhaustive match in `crates/pncad-py/src/tags.rs`. A convention
   accounts nothing the stub does not declare, so a name or arm whose
   derived spelling is absent is unaccounted and fails here. An
   explicit row below takes precedence over a convention, and an enum
   in `VARIANT_IS_NOT_THE_ARM` is skipped by the tag-word convention,
   so each of its arms owes a row.
3. `BOUND_AS` maps it to the Python spelling that answers the same
   question, and THAT SPELLING IS VERIFIED to exist in the stub — a
   mapping naming a spelling the stub does not declare fails. Without
   that check the roster would be decorative: any curated name could be
   waved off by writing a plausible method name beside it.
4. `NOT_BOUND` lists it with the family it belongs to.

What `BOUND_AS` claims: a Python caller can do the thing the curated
Rust name does, at that spelling. What it does NOT claim: the same
signature, the same receiver, or the same layer. Python's surface is
document-layer-first, so the kernel's direct body operations arrive as
recipe-node constructors (`union`, `intersect` and `subtract` are
`Node.union`, `Node.intersect` and `Node.subtract`), and a mapping is a pointer to the
door, not an assertion that the two are interchangeable. Semantics are
not checked at all: nothing here verifies that Python's `Frame` is the
`Frame` the façade curates. That is `ty`'s and the corpus tests' job.

BOTH DIRECTIONS DECAY, exactly as the Rust guard's do. An entry in
either roster that is no longer a curated façade name is stale, and so
is a `NOT_BOUND` entry Python has since started binding, or a
`BOUND_AS` entry whose curated name Python now spells identically. So
is a `BOUND_AS` or `MEMBERS_BOUND_AS` row that says exactly what a
convention derives: the rosters hold only what a convention cannot
produce. A roster that only ever grows is a roster nobody is reading.

THE SURFACE-DEBT ID SPACE, WHICH THIS CENSUS OWNS
-------------------------------------------------
Every `gap:` entry names exactly ONE id, in the first position after
the colon: `gap: <ID> <free prose>`. Two id spaces meet there, and the
rule between them is the point of this section.

`docs/guide/north-star-audit.md` asks a SCENE question — can a user
reproduce this model? — so its `G##` ids are anchored to tour stops
and its stop tallies only mean something because every id is anchored
that way. This census asks a SURFACE question: can a user reach this
door? Debt no tour scene exercises therefore has no `G##` id, and
minting one would make the audit's tallies measure two different
things at once.

So: **where an audit gap id exists the census CITES it; where none
does, the census's family tag IS the id and the census owns it**
(`FAMILIES`, below). Both halves are checked mechanically —
`test_every_gap_entry_names_a_defined_id` reads the audit page's own
gap tables and fails on a citation the page does not define, and on a
family tag `FAMILIES` does not charter. LIB's log's "LIB
residual register" (recoverable by `docs/doc-ledger/lib-leaves-the-tracker.md`), category B, points here for the enumeration
rather than carrying one in prose.

WHAT THIS DOES NOT CLAIM
------------------------
- Not that each `NOT_BOUND` entry is individually argued. They are
  argued BY FAMILY, in that constant's docstring.
- Not that the `gap:` families are decisions. They are OWED WORK, and
  each entry names the id that owns it.
- Not that a cited id is the RIGHT owner. The cross-doc check asks
  only whether the pointer RESOLVES — that `G18` is a gap the audit
  page defines, that `B-PICKING` is a family this file charters. Which
  id owns which door is a judgement made by hand, at the entry.
- Not that the audit page's ids are all readable from here. The
  extraction reads TABLE ROWS whose first cell is `G` + digits, in the
  two sections that define ids; a gap the page names only in prose (the
  closed list's `G2's loft half` row, the `G1`/`G10` residue
  cross-references) is invisible to it. That is the intended reading:
  an id worth citing is one a reader can look UP.
- Not that the curated surface is all of `pncad`. `crate::workspace`,
  `crate::authoring`, `crate::guide`, `crate::export`, `crate::profile`
  and `crate::tolerance` are outside the census; the Rust guard reads
  all ten façade files, this one reads the four that curate the
  document layer, the common surface and the analysis lane. `workspace::Workspace`,
  `random_document_id` and `update_to_store` are therefore NOT counted
  here — the audit page's `test_the_named_gaps_are_still_gaps` is what
  watches those, and it is where all three landing is recorded
  (`update_to_store` is a `Workspace` METHOD, so what watches it is
  `tests/test_assembly_author.py`, which walks the door).
- Not that a bound name is bound WELL. Coverage, not quality.
"""

import ast
import functools
import importlib.util
import re
import unittest
import unittest.mock
from pathlib import Path

REPO = Path(__file__).resolve().parents[3]
FACADE = REPO / "crates" / "pncad" / "src"
FACADE_FILES = ("document.rs", "select.rs", "prelude.rs", "analysis.rs")
STUB = REPO / "crates" / "pncad-py" / "pncad.pyi"
AUDIT = REPO / "docs" / "guide" / "north-star-audit.md"


# --- the Rust side ----------------------------------------------------


def code_without_comments(src):
    """`src` with `//` comments cut, tracking string literals.

    A transliteration of the Rust guard's function of the same name,
    and for the same reason: the façade files argue at length about
    types they deliberately do NOT export, and a scan that read prose
    would count `MeshPick` as carried because a comment says it is not.
    """
    out = []
    for line in src.splitlines():
        in_str = False
        cut = len(line)
        i = 0
        while i < len(line):
            ch = line[i]
            if ch == "\\" and in_str:
                i += 1
            elif ch == '"':
                in_str = not in_str
            elif ch == "/" and not in_str and line[i + 1 : i + 2] == "/":
                cut = i
                break
            i += 1
        out.append(line[:cut])
    return "\n".join(out)


def pub_use_names(src):
    """Every name a `pub use` statement of `src` introduces.

    No root restriction, unlike the Rust guard's `pub_use_names`: that
    one asks "which of `editor_core`'s names does this file carry",
    while this one asks "what can a consumer of these three modules
    name", and the answer includes the geometry crates the prelude
    lifts. The leaf of each path item is the name it introduces
    (`editor_core::ident::DocumentId` introduces `DocumentId`); a
    braced group introduces each of its items.
    """
    code = code_without_comments(src)
    names = set()
    rest = code
    while True:
        at = rest.find("pub use ")
        if at < 0:
            break
        rest = rest[at + len("pub use ") :]
        end = rest.find(";")
        if end < 0:
            break
        stmt = rest[:end].strip()
        rest = rest[end + 1 :]
        open_, close = stmt.find("{"), stmt.rfind("}")
        if 0 <= open_ < close:
            items = stmt[open_ + 1 : close]
        else:
            items = stmt.rsplit("::", 1)[-1]
        for item in items.split(","):
            item = item.strip()
            if item:
                names.add(item.rsplit("::", 1)[-1])
    return names


def curated_names():
    """The façade's curated surface, as the three lists spell it."""
    names = set()
    for stem in FACADE_FILES:
        names |= pub_use_names((FACADE / stem).read_text())
    return names


# --- the Python side --------------------------------------------------


def stub_surface():
    """`(top_level, members)` from `pncad.pyi`.

    `top_level` is what `test_stubs.py`'s `stub_names` collects, on the
    same rule (underscore names are the stub's private spelling
    machinery). `members` is every `Class.attribute` the stub declares
    — methods, properties and annotated attributes alike — which is the
    alphabet `BOUND_AS` spells its right-hand sides in.
    """
    tree = ast.parse(STUB.read_text())
    top, members = set(), set()
    for node in tree.body:
        if isinstance(node, (ast.ClassDef, ast.FunctionDef, ast.AsyncFunctionDef)):
            top.add(node.name)
        elif isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name):
            top.add(node.target.id)
        elif isinstance(node, ast.Assign):
            for target in node.targets:
                if isinstance(target, ast.Name):
                    top.add(target.id)
        if isinstance(node, ast.ClassDef):
            for item in node.body:
                if isinstance(item, (ast.FunctionDef, ast.AsyncFunctionDef)):
                    members.add(f"{node.name}.{item.name}")
                elif isinstance(item, ast.AnnAssign) and isinstance(
                    item.target, ast.Name
                ):
                    members.add(f"{node.name}.{item.target.id}")
                elif isinstance(item, ast.Assign):
                    for target in item.targets:
                        if isinstance(target, ast.Name):
                            members.add(f"{node.name}.{target.id}")
    top = {n for n in top if not n.startswith("_") or n == "__build_info__"}
    return top, members


def stub_attributes():
    """The `Class.attribute` spellings of `stub_surface`'s alphabet that
    are NOT callable — a `@property` or an annotated attribute.

    Same parse, one question further in: whether a spelling is
    something a caller READS off a value or something it CALLS. Rule 1
    reads the two alike and `ARMS_SPELLED_BY_A_PROPERTY` is where the
    difference is dispositioned, so the difference has to be visible
    somewhere, and this is the only reader that can see it.
    """
    tree = ast.parse(STUB.read_text())
    out = set()
    for node in tree.body:
        if not isinstance(node, ast.ClassDef):
            continue
        for item in node.body:
            if isinstance(item, (ast.FunctionDef, ast.AsyncFunctionDef)):
                if any(
                    isinstance(d, ast.Name) and d.id == "property"
                    for d in item.decorator_list
                ):
                    out.add(f"{node.name}.{item.name}")
            elif isinstance(item, ast.AnnAssign) and isinstance(
                item.target, ast.Name
            ):
                out.add(f"{node.name}.{item.target.id}")
            elif isinstance(item, ast.Assign):
                for target in item.targets:
                    if isinstance(target, ast.Name):
                        out.add(f"{node.name}.{target.id}")
    return out


# --- the curated declarations, through the sweep's resolver ------------

#: The payload-rung sweep, which is the resolver this file SHARES rather
#: than re-implements. It already answers the two questions the member
#: rule needs — which crates the façade's path closure reaches, and which
#: `pub enum`/`pub struct` each curated name resolves to — and it answers
#: them crate-aware, which a spelling comparison cannot. Re-deriving that
#: here is the defect that script exists to close: the pattern was prose,
#: three runs re-implemented it, and no two agreed on a number.
SWEEP = REPO / "scripts" / "payload-rung-sweep.py"


@functools.cache
def resolver():
    """`scripts/payload-rung-sweep.py`, loaded as a module.

    By PATH rather than by `import`, because the file is a script with a
    hyphen in its name and is not an importable module — and because the
    path is the honest statement of what is shared. Nothing runs at import:
    the script's work is behind `main`, so this costs a parse.

    STDLIB ONLY still holds, and so does NO COMPILED MODULE. What arrives
    is more Rust SOURCE TEXT — the same reading, over the façade's whole
    path-dependency closure instead of its own curated files.
    """
    spec = importlib.util.spec_from_file_location("payload_rung_sweep", SWEEP)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


_LEADING_SNAKE = re.compile(r"(.)([A-Z][a-z]+)")
_INNER_SNAKE = re.compile(r"([a-z0-9])([A-Z])")


def snake_case(name):
    """`FaceFrame` -> `face_frame`: the shift a Rust arm makes to become a
    Python constructor, property or method."""
    return _INNER_SNAKE.sub(r"\1_\2", _LEADING_SNAKE.sub(r"\1_\2", name)).lower()


@functools.cache
def curated_declarations():
    """`{name: (declaration, [member, ...])}` for the names rule 1 matches.

    A curated name enters only if `pncad.pyi` declares it top-level — a
    name in `BOUND_AS` or `NOT_BOUND` is argued WHOLE, with its reason at
    its entry, and the member rule is about what a name match accounts for.
    The resolution is the sweep's (`resolve_curated`): the declaration the
    `pub use` chain that exports the name leads to.
    """
    sweep = resolver()
    crates = sweep.dependency_set(REPO)
    index = sweep.declarations(REPO, crates)
    lists = tuple(stem.removesuffix(".rs") for stem in FACADE_FILES)
    top, _ = stub_surface()
    found = {}
    for name, where in sweep.resolve_curated(REPO, lists, crates, index).items():
        if name not in top:
            continue
        decls = [d for stem in sorted(where) for d in where[stem]]
        if not decls:
            continue
        members = sweep.declared_members(decls[0])
        if members:
            found[name] = (decls[0], members)
    return found


def unspelled_members(spelled):
    """`[(type, member), ...]` — every member of a matched declaration the
    Python namesake does not spell, in declaration order."""
    out = []
    for name, (_decl, members) in sorted(curated_declarations().items()):
        for member in members:
            if f"{name}.{member}" in spelled:
                continue
            if f"{name}.{snake_case(member)}" in spelled:
                continue
            out.append((name, member))
    return out


def arms_spelled_by_a_property(spelled, attributes):
    """`{Type::Arm: Type.attribute}` — every ARM rule 1 accounts for
    because the namesake declares an ATTRIBUTE of the arm's
    snake-cased name.

    The other two ways rule 1 accounts an arm say what they are: a
    class attribute spelled exactly like the arm is that arm as a
    constant, and a snake-cased CALLABLE is its constructor. A
    snake-cased attribute is neither by construction — it is how a
    FIELD getter is spelled too, and the field a getter answers can
    share the arm's word by accident.
    """
    out = {}
    for name, (decl, members) in sorted(curated_declarations().items()):
        if decl.kind != "enum":
            continue
        for member in members:
            if f"{name}.{member}" in spelled:
                continue
            spelling = f"{name}.{snake_case(member)}"
            if spelling in attributes:
                out[f"{name}::{member}"] = spelling
    return out


# --- the conventions, derived rather than listed ------------------------

#: The attribute a matched enum's Python namesake carries its arm on as a
#: tag word. Each word is minted by an exhaustive match in
#: `crates/pncad-py/src/tags.rs`, so a kernel arm added without one stops
#: the bindings compiling.
TAG_ATTRIBUTE = "variant"

#: Matched enums whose namesake's `variant` is NOT the arm's tag word, so
#: the tag-word convention skips them and each arm owes its own row.
VARIANT_IS_NOT_THE_ARM = {
    "Resolution": "its `variant` is the failure's own arm; the verdict's "
    "three arms are `status`",
}


def conventional_name_bindings(curated, top):
    """`{NAME: spelling}` — every curated name not spelled identically
    that a convention binds: an all-caps constant the stub declares
    lower-cased at top level (`MM` -> `mm`)."""
    return {
        name: name.lower()
        for name in curated
        if name not in top and name.isupper() and name.lower() in top
    }


def conventional_member_bindings(spelled):
    """`{Type::Arm: Type.variant}` — every arm of a matched enum that the
    namesake does not spell, where the namesake declares the tag
    attribute the arm crosses as."""
    declarations = curated_declarations()
    return {
        f"{name}::{member}": f"{name}.{TAG_ATTRIBUTE}"
        for name, member in unspelled_members(spelled)
        if declarations[name][0].kind == "enum"
        and name not in VARIANT_IS_NOT_THE_ARM
        and f"{name}.{TAG_ATTRIBUTE}" in spelled
    }


def stale_exclusions(exclusions, spelled):
    """Names in `exclusions` the tag-word convention would not apply to
    anyway: no matched enum, or a namesake with no `variant`."""
    declarations = curated_declarations()
    return sorted(
        name
        for name in exclusions
        if name not in declarations
        or declarations[name][0].kind != "enum"
        or f"{name}.{TAG_ATTRIBUTE}" not in spelled
    )


def unaccounted_names(curated, top):
    """Curated names neither spelled identically, nor bound by a
    convention, nor listed in a roster."""
    conventional = conventional_name_bindings(curated, top)
    return sorted(
        n
        for n in curated
        if n not in top
        and n not in conventional
        and n not in BOUND_AS
        and n not in NOT_BOUND
    )


def unaccounted_members(spelled):
    """`Type::Member` keys neither spelled by the namesake, nor bound by
    a convention, nor listed in a member roster."""
    conventional = conventional_member_bindings(spelled)
    return sorted(
        key
        for key in (f"{name}::{member}" for name, member in unspelled_members(spelled))
        if key not in conventional
        and key not in MEMBERS_BOUND_AS
        and key not in MEMBERS_NOT_BOUND
    )


def redundant_rows(table, conventional):
    """Rows of a bound-as roster that say exactly what a convention
    already derives."""
    return sorted(
        f"{key} -> {spelling}"
        for key, spelling in table.items()
        if conventional.get(key) == spelling
    )


# --- the audit page's gap ids -----------------------------------------

#: The `## `-level sections of `docs/guide/north-star-audit.md` that
#: DEFINE gap ids, one row per gap. Scoping the read to these two is
#: what keeps a row of the audit's scene table — whose first cell is a
#: row NUMBER, and whose fourth cell CITES a gap — from being read as
#: a definition of one.
GAP_SECTIONS = ("\n## The gap list\n", "\n## Closed gaps\n")


def markdown_section(page, heading):
    """A `## ` section's body: after the heading, up to the next one.

    The Rust guards that parse this same page
    (`crates/pncad/tests/all.rs::the_north_star_audit_has_a_row_for_
    every_tour_stop` and its tally sibling) carry a function of this
    name and this rule; this is it in Python, so the two read the page
    the same way. `\\n## ` needs the trailing space, so a `### `
    subheading stays INSIDE its section.
    """
    at = page.find(heading)
    if at < 0:
        raise AssertionError(f"the audit page has no `{heading.strip()}` heading")
    rest = page[at + len(heading) :]
    end = rest.find("\n## ")
    return rest if end < 0 else rest[:end]


def table_cells(line):
    """One Markdown row's cells, or `None` for a non-row.

    The Rust guards' rule again: a line that does not start with `|`
    is not a row, and the `|---|` separator is not one either.
    """
    t = line.strip()
    if not t.startswith("|"):
        return None
    cells = [c.strip() for c in t.strip("|").split("|")]
    if all(c and set(c) <= set("-:") for c in cells):
        return None
    return cells


def audit_gap_ids():
    """Every gap id `docs/guide/north-star-audit.md` DEFINES.

    A definition is a row of one of the two id-defining sections whose
    FIRST cell is `G` + digits — the shape the Rust tally guard uses to
    tell a gap row from the prose and headers around it. The open list
    and the closed list are read alike: a closed gap keeps its id, and
    an entry citing one (`G1`'s Formula residue, `G2`'s tube node) is
    citing a row that is still there to be read.

    What this cannot see is stated in the module docstring: a gap named
    only in prose, and the closed list's `G2's loft half` row, whose
    first cell is not a bare id.
    """
    page = AUDIT.read_text()
    ids = set()
    for heading in GAP_SECTIONS:
        for line in markdown_section(page, heading).splitlines():
            cells = table_cells(line)
            if not cells:
                continue
            first = cells[0]
            if first.startswith("G") and first[1:].isdigit():
                ids.add(first)
    return ids


# --- the rosters ------------------------------------------------------

#: Curated names Python binds under a DIFFERENT spelling. Each value is
#: verified to exist in the stub, so an entry cannot wave a name away
#: with a method that is not there. A row saying exactly what a
#: convention derives is redundant, and `test_the_rosters_decay` fails it.
#:
#: Four spelling shifts account for all of it:
#:
#: - **A free function became a method on the value it takes.** The
#:   kernel's `validate*` / `mass_properties` are `Body`'s; the
#:   selector and materializer doors are `Evaluation`'s, which is the
#:   evaluation they answer "as of"; `apply` and `save` are `Doc`'s;
#:   `tessellate` is `Body`'s, beside them.
#: - **A writer into a sink became a door that answers the bytes.**
#:   `write_ascii` and `write_binary` take a Rust `Write`, which is not
#:   a value Python holds; `Mesh.to_stl_ascii` answers the text and
#:   `Mesh.to_stl_binary` the bytes, and Python writes the file. Their
#:   two option structs are keyword arguments, listed under
#:   `different-shape` with `StepOptions`.
#: - **A kernel body operation became a recipe-node constructor.**
#:   Python speaks the document layer (the stub says so in its first
#:   paragraph), so `extrude`, `revolve`, `loft_body`, `fillet_edges`
#:   and `transform_rigid` arrive as `Node.*`, and the three Boolean
#:   verbs plus their `_with` siblings arrive as `Node.union`,
#:   `Node.intersect` and `Node.subtract`.
#: - **A type became the door that reads it.** `geom_core::UnitVec3` —
#:   the witness that makes a direction unit; not a curated façade
#:   name, since it is reached through the re-exported `geom_core`
#:   crate — crosses as the plain triple a pose's axis answers; its
#:   constructor's refusals (`UnitVec3Error`, there too) cross the way
#:   every other typed refusal does, as tags on `EvaluationError.kind`.
#:   Four tags carry them, and all four are Python-visible:
#:   `degenerate_direction` for a zero-length direction,
#:   `non_finite_direction` for one whose length overflows the norm or
#:   is not a number, `underflowed_direction` for one whose components
#:   are too small for their squares to be represented — a direction
#:   with no measurable length — and `escalated`, whose `predicate`
#:   payload reads `eval_direction_norm` for the directions the
#:   evaluation layer owns.
#:   `NodeValue` IS `Value` and
#:   `ValuePayload`'s discriminant is `Value.kind`; `NodeErrorKind`'s
#:   tag is `EvaluationError.kind`;
#:   `DocumentId` is the 32 hex digits `Doc.id` answers.
#: - **A rename.** `RecipeNodeId` is `NodeId` (the stub says what it is
#:   NOT: an arena key). A unit constant crosses lower-cased, which is
#:   derived (`conventional_name_bindings`) and owes no row; the two
#:   whose symbols are not Python identifiers shift further and are
#:   rows: `IN` is `inch` because `in` is a keyword, and `PI` is
#:   `pi_rad` because its symbol `pi rad` is two words. The stub
#:   comments on both at the declaration.
BOUND_AS = {
    # The two free functions that write a pose as a turn and then a move:
    # Python spells each as a constructor of the `Frame` it makes.
    "rotate_then_translate": "Frame.rotate_then_translate",
    "rotate_by_turns_then_translate": "Frame.rotate_by_turns_then_translate",
    # The pose module's authoring door: a pose defined at the seat that
    # reads it, as Python's `PoseDef` constructors write it (D10).
    "pose": "PoseDef",
    # How far a screw goes, by its turns or by its length: the motion's
    # constructor takes one of the two by keyword.
    "ScrewExtent": "SweepMotion.screw",
    # An interference finding's copies and site, flattened: a copy is
    # its placement's variable beside its member index, and the overlap
    # is the bounding faces or, where the kernel could not bound it, the
    # tag saying why.
    "CopyRef": ("InterferenceFinding.a", "InterferenceFinding.a_member"),
    "Overlap": ("InterferenceFinding.faces", "InterferenceFinding.unlocalized"),
    "Unlocalized": "InterferenceFinding.unlocalized",
    # What a finding's assertion recourse determines. An interference's
    # pair of faces is a tuple of the finding's own `FaceSite`s; a
    # coincidence's claim is `Quieting`, authored as one action by
    # `Doc.assert_quieting`.
    "OpposedPair": "InterferenceFinding.quieting",
    # Which one a loud finding carries: `CheckEvidence.quieting`,
    # `CheckEvidence.recount` or `InterferenceFinding.quieting`, each `None` where it carries
    # none.
    "CarriedAssertion": (
        "CheckEvidence.quieting",
        "CheckEvidence.recount",
        "InterferenceFinding.quieting",
    ),
    # How the document would say a count of pieces is meant: one
    # attribute per arm, each `None` where it is another.
    "PiecesAnswer": (
        "CheckEvidence.quieting",
        "CheckEvidence.recount",
        "CheckEvidence.failing_count",
    ),
    # The measure builder records one action and answers what it
    # recorded: Python's `Doc.measure` is the builder and takes the
    # outcome up in place, answering its `Measured`.
    "measure": "Doc.measure",
    "MeasureOutcome": "Doc.measure",
    # A measure of two entities asked with no node of its own: Python
    # writes the measure and reads its output, and the number is the
    # same one, since the two ask the kernel by one door.
    "entity_measure": ("Doc.measure", "Evaluation.reading"),
    # A measured value outside an assertion is read through
    # `Evaluation.reading`, which raises the refusal rather than
    # answering it.
    "ObservedRefusal": "Evaluation.reading",
    # The run's member budget's one default is what `evaluate`'s
    # `member_budget=None` runs under.
    "DEFAULT_MEMBER_BUDGET": "evaluate",
    # What a run lets a question spend: Python states its factor, as
    # `evaluate`'s `work_factor=`. The cap a refused node reached is one
    # value, `EvaluationError.capped`.
    "WorkAllowance": "evaluate",
    "Capped": "ReachedCap",
    # What an answer needed of that, as the factor to state.
    "WorkNeed": "Evaluation.needed_work_factor",
    # How a run a door ran stopped: a Python evaluation records its own
    # as `Evaluation.canceled` / `Evaluation.exhausted`, and a door that
    # refuses as stopped crosses it as its refusal's `"stopped"` (or
    # `"canceled"`) variant word, its budget in the message.
    "Stopped": ("Evaluation.canceled", "Evaluation.exhausted"),
    # The coincidence door's row and its verdict (D10) cross as ONE
    # value, `Coincidence`: its cells as `(node, name)` pairs, the
    # door's proof as `rung` (`None` unproven) beside `residual`.
    "NamedCoincidence": "Coincidence",
    "NamedCell": "Coincidence.cells",
    "Proof": "Coincidence.rung",
    "Rung": "Coincidence.rung",
    "Residual": "Coincidence.residual",
    # Which of the node's decisions a row is crosses as a tuple tag.
    "RowOrigin": "Coincidence.origin",
    # The verify door's two-plane verdict crosses as the row's word:
    # `same_oriented` / `same_opposite` on `Coincidence.relation`.
    "CarrierRelation": "Coincidence.relation",
    "Unreplayed": "Coincidence.residual",
    # A finding's subject crosses as its three attributes, each `None`
    # for the arm it is not: `body` and `member`, or `node`.
    "FindingSubject": "CheckFinding.node",
    # The door's module: its one question, asked of a node, is
    # `Evaluation.coincidences`.
    "coincide": "Evaluation.coincidences",
    # A variable's identity is Python's `Var`, the handle `Doc.var`
    # and `Doc.vars` answer.
    "VarId": "Var",
    # A variable's kind crosses as the word `Var.kind` answers.
    "VarKind": "Var.kind",
    # The authored node is what Python's `Node` holds: every
    # constructor builds one, and the edit door lowers it.
    "AuthoredNode": "Node",
    # A name a formula reads that the document does not answer: Python
    # meets it as the `EvalError` the lowering raises (`Doc.eval`,
    # `Doc.eval_count`, `GeomPred.offset`), `unlowered_name`
    # or `var_kind_mismatch`.
    "NameFault": "EvalError.variant",
    # The lowering's refusal outside an edit (`Doc::lowered`): a name,
    # as `NameFault` rides it, or a fresh-table read, which a formula
    # Python builds cannot make and which rides the same `EvalError`
    # (`fresh_unheld`, `fresh_kind`).
    "LowerFault": "EvalError.variant",
    "FreshFault": "EvalError.variant",
    "AssertionVerdict": "Verdict",
    # An assertion's claim is chosen by its constructor: a value against
    # a bound is `Node.assertion`, a clearance within its bounds
    # `Node.clearance`, whose bounds are its keyword arguments.
    "Claim": "Node.clearance",
    "ClearanceBounds": "Node.clearance",
    # Which end of the band a clearance's bound slot holds is spelled
    # into the slot's word (`clearance_low`, `clearance_high`), the
    # word `EditError.slot` answers in and `DocEdit.set_param` takes.
    "BoundEnd": "EditError.slot",
    # How a claim bounds crosses as the word `DocEdit.set_bound_shape`
    # takes, and why a node cannot take one as the carrier's second word.
    "BoundShape": "DocEdit.set_bound_shape",
    "BoundShapeFault": "EditError.inner_variant",
    # A clearance verdict reads through the one `Verdict`: its state,
    # its refusal's class (with the sentence on `reason`), and the pair
    # that decided it, whose two points and distance are a
    # `ClearancePair`.
    "ClearanceReport": "Verdict",
    "ClearanceVerdict": "Verdict.status",
    "ClearanceRefusal": "Verdict.refusal",
    "Witness": "Verdict.pair",
    "GeometryWitness": "ClearancePair",
    # What decided it is a pair on `Verdict.pair`, or a point of one
    # seat in the other's material on `Verdict.buried`.
    "Evidence": "Verdict.buried",
    "BuriedWitness": "Verdict.buried",
    # A crossing told by a change of side reads on `Verdict.side_change`.
    "SideChangeWitness": "Verdict.side_change",
    # A claim about a mould reads through the one `Verdict` too: its state,
    # why it was not decided on `reason`, and the evidence against it, whose
    # faces are names (`Undercut.leaves`, `ShortFace.face`).
    "ReleaseVerdict": "Verdict.status",
    "DraftVerdict": "Verdict.status",
    "ReleaseUndercut": "Verdict.undercut",
    "DraftShort": "Verdict.short",
    "ReleaseUnproven": "Verdict.reason",
    "ClaimedFace": "ShortFace.face",
    # Why a least draft asks nothing: the refusal's second word.
    "LeastDraftRefusal": "EvaluationError.inner_kind",
    "DocumentId": "Doc.id",
    "IN": "inch",
    # THE SECOND SAME-SPELLED PAIR was here, and this roster is where
    # it ends up now that the collision is gone. `pncad.pyi` published
    # a `DimensionError` class that was the QUANTITY boundary's
    # operator check — `1 * m + 1 * rad`, with `op`/`left`/`right` —
    # while the curated name is `editor_core`'s document-layer refusal,
    # a different type answering a different question; rule 1 matched
    # them on spelling alone.
    # The quantity refusal now crosses under its own Rust name
    # (`QuantityOpMismatch`), so no Python class shares this spelling
    # and rule 1 has nothing to match — the name is argued whole, here.
    #
    # Its ten arms cross at SIX doors under four class names, each
    # class named for the DOOR and each carrying this type's own tag
    # beside it. The roster, with the attribute each door spells the
    # tag as, is on `ErrorClass::DIMENSION_DOORS` in
    # `crates/pncad-py/src/errors.rs` — ONE statement of the count,
    # because this comment and three others each carried their own and
    # they disagreed. One attribute is named in the row below because a
    # row takes one; it is not the only spelling, and the roster says
    # which are which.
    #
    # WHAT THIS ROW COST THE CENSUS, stated rather than filed as
    # bookkeeping: it replaced TEN member rows
    # (`DimensionError::Mismatch` and its nine siblings) with one
    # whole-name row. That was mechanically forced — the member rule
    # only reaches a curated name the stub declares top-level, and
    # `pncad.pyi` declares no `DimensionError` any more — but the
    # effect is real. Before, a new arm on the kernel type showed up
    # here as an unaccounted member; now it does not. What pins the
    # arms instead is `crate::tags::expr_dimension_error_tag`'s own
    # exhaustive match — a new arm stops the BUILD. The census sees
    # LESS than it did; that match is why that is survivable, not why
    # it did not happen.
    "DimensionError": "ParseError.kind",
    "NodeErrorKind": "EvaluationError.kind",
    # `NodeErrorKind`'s class, which is exactly what that tag is: the
    # map reads the word off the class, so the fieldless mirror asks
    # the Python caller no new question.
    "NodeErrorClass": "EvaluationError.kind",
    # What stood a body past the session box, on `NodeErrorKind`'s
    # `PastSessionBox`: one class per kind (`past_session_box_placement`,
    # `_profile_frame`, `_lift`, `_reflection`, `_computing_frame`), the
    # `PartFault` row's flattening one level in.
    "StoodBy": "EvaluationError.kind",
    "NodeValue": "Value",
    # The gather's refusal class, flattened to the tag its carrier
    # already publishes — the `NodeErrorKind` row's shape exactly.
    # `product_error_tag` mints one name per `ProductError` arm and
    # `ProductError.variant` answers it, so the fieldless mirror asks
    # the Python caller no new question; what it buys is a Rust
    # consumer matching the class of a refusal that is neither `Clone`
    # nor `PartialEq`.
    "ProductErrorKind": "ProductError.variant",
    # The placement vocabulary of D10: the pose door's refusal raises
    # from `SolvedPoses.placement`; a constraint of a placement is a
    # `(MateRef, Mate | MateValue)` row of `Doc.bundle` — which of the
    # two is the kind.
    "PoseRefusal": "SolvedPoses.placement",
    "Constraint": "Doc.bundle",
    "ConstraintKind": "Doc.bundle",
    # An instance's value: its copies' bodies are `Value.bodies`.
    "UnevaluatedReason": "Verdict.reason",
    "PI": "pi_rad",
    # `DistributionField` names WHICH offset of a distribution a fault
    # is about, and it crosses as that word on the fault rather than as
    # a class: a three-member closed set naming struct fields is what a
    # caller compares against, and a class would add an import for no
    # question it answers. The `NodeErrorKind` row's shape — a curated
    # enum flattened onto an exception attribute — one level in, on an
    # exception that already carries `variant`.
    "DistributionField": "DistributionFault.field",
    # The document seam, and the two enums that say why it did not
    # open. `Workspace` IS a `PartResolver` (the document layer's own
    # impl) and is passed as itself to `evaluate(doc, resolver=...)`;
    # `PartFault`'s arms and the `ResolveFault` classification inside
    # them cross as `EvaluationError.kind` tags — `part_no_resolver`,
    # `part_not_held`, `part_epsilon_seam`, `part_unresolved`,
    # `part_product_failed`, `part_product_poisoned`,
    # `part_product_failure_unrecorded`, `part_product`,
    # `part_reference_cycle`, `part_depth_exceeded`, `part_not_entered` —
    # the same flattening `NodeErrorKind` gets above. They left the
    # `gap` roster at LIB-G18a, when the resolver parameter made them
    # reachable: the tags existed before it, and `part_no_resolver` was
    # the only one an evaluation could produce. The refusal a failed
    # node a part's product reads, or a poisoned one's failed
    # ancestor, CARRIES crosses as the exception's `__cause__`, an
    # `EvaluationError` of its own.
    "PartFault": "EvaluationError.kind",
    "PartResolver": "Workspace",
    # The read-back doors, which hang off the evaluation because a
    # name is only meaningful against the run that minted it — so the
    # free functions arrive as `Evaluation` methods, beside the
    # materializers that answer the names they take. `Pose`,
    # `Denotation` and `ReadbackError` are spelled identically and are
    # accounted by rule 1, not here. They left the `gap` roster at
    # LIB-B-READBACK, which closed the family that chartered them.
    "denotation": "Evaluation.denotation",
    "edge_frame": "Evaluation.edge_frame",
    "face_frame": "Evaluation.face_frame",
    "vertex_position": "Evaluation.vertex_position",
    # The FIFTH read-back door, and the one that is not a frame.
    # `face_carrier_kind` answers a face's stored `SurfaceKind` tag
    # through the same node ladder the three above walk — a VALUE the
    # way a `Pose` is, and the one "is this face planar" is a
    # comparison of. It is where `face_frame` declines: a NURBS
    # carrier has no canonical frame and refuses there, and its kind
    # is still readable here. It left the `gap` roster at
    # LIB-B-FACE-FRAME, which closed the family that chartered it.
    #
    # `SurfaceKind` itself is spelled identically and is accounted by
    # rule 1; it already crossed INTO the kernel for
    # `GeomPred.surface_kind`, and this door is the first to cross it
    # back out.
    "face_carrier_kind": "Evaluation.face_carrier_kind",
    # PICKING, the fourth door onto a name. `pick_face` is a free
    # function taking the evaluation, so it arrives as an `Evaluation`
    # method beside the three read-back doors above — the same shift,
    # for the same reason. `Ray`, `PickHit`, `NodePick`,
    # `NodePickError` and `HitTestError` are spelled identically and
    # are accounted by rule 1, not here. All seven left the `gap`
    # roster at LIB-B-PICKING, which closed the family.
    #
    # `PickTarget` is the entry that carries the argument, and it is
    # NOT a narrowing. Rust's `pick_face` takes a slice of them;
    # Python's takes a list of `NodePick`s and makes each target
    # itself — because CUR3 recorded `MeshPick` DECIDED absent from the
    # façade, and `PickTarget`'s raw mint (`PickTarget::new`) is behind
    # `editor-core`'s `test-support` feature, so through `pncad` a raw
    # target has no constructor in EITHER language. The
    # value that plays the target's role is the `NodePick`, whose
    # pairing cannot be mis-asserted. By the carrier-projection rule a
    # payload's category follows what its CARRIER does at the crossing, the
    # carrier here is the door's `targets` argument, and that argument
    # crosses holding `NodePick`s.
    "PickTarget": "NodePick",
    "pick_face": "Evaluation.pick_face",
    # `MeshPickError` is `NodePickError::Index`'s payload, and it
    # crosses by the same rule. This carrier's arm has a word of its
    # own: `mesh_index` says which door's invariant
    # broke, and a caller branching on the standing ladder needs it to
    # stay put. So the payload's discriminant arrives BESIDE the
    # carrier's rather than in place of it, at `index_variant`, `None`
    # on every other arm.
    #
    # One value today (`position_out_of_range`), and the attribute
    # exists for what the type does NOT have yet: the match that mints
    # it is exhaustive, so a second indexing invariant stops the
    # bindings compiling instead of joining the first under one word.
    # Python has no class for the payload and needs none, but its
    # three numbers cross beside the discriminant — `patch`,
    # `triangle` and `index` on the same exception, `None` on every
    # other arm. They describe a mesh that violates its own invariant,
    # which is a bug report and not something to branch on; a bug
    # report is assembled from numbers, and the payload's type is not
    # raisable, so this door is the only crossing they get.
    "MeshPickError": "NodePickError.index_variant",
    # `UnnamedEntity` is the kernel's per-slot refusal at
    # `NodePick.patch_names` / `boundary_names` — a name lookup's, and
    # its own type because that lane holds nothing else — and the
    # payload of `HitTestError::Unnamed`. It crosses by the carrier
    # rule at ONE spelling: the slot value is the `unnamed` arm of
    # `HitTestError`, built through the kernel's own `From`, so a
    # caller reads the same class, tag, `node`, `kind` and `body` in a
    # slot as at a raise.
    "UnnamedEntity": "HitTestError",
    # `NameLookupError` is those two doors' refusal of the WHOLE call —
    # the pairing, or the node's standing — and it crosses as the same
    # class at the same words (`crate::tags::name_lookup_error_tag`):
    # Python has one exception for a name that could not be read off
    # a pick, and the message is the lookup's own, which names no hit
    # test.
    "NameLookupError": "HitTestError",
    # `NodeStanding` is the payload every door that needs a node's
    # value refuses with. It crosses by the carrier rule at every
    # door that carries it, as that door's tag word (`node_failed`,
    # `target_poisoned`, ...) plus the `node` and `through` attributes
    # beside it; the hit test's spelling is the one named here.
    "NodeStanding": "HitTestError.variant",
    # `StepImportError::RecognitionAmbiguous`'s `kind` field — which
    # analytic kind's stage-1 estimator declined on a face that could
    # not import without promotion. It crosses by the carrier rule at
    # `MeshPickError`'s spelling and for that entry's reason: the
    # carrier's arm HAS a word of its own, `recognition_ambiguous`,
    # which names the condition and which a caller branching on the
    # import ladder needs to stay put. So the payload's discriminant
    # arrives BESIDE it rather than in place of it, `None` on every
    # other arm.
    #
    # One word per promotable kind, and the kinds lead different places:
    # `plane` declining is a flatness question at the file's tolerance,
    # `cylinder` declining is an ill-conditioned axis and wants more
    # of the patch. The match that mints them is exhaustive, so a new
    # promotable kind stops the bindings compiling instead of joining
    # one of these.
    #
    # No Python test row: firing the arm needs a file with a
    # multi-bound curved face on an ill-conditioned NURBS surface,
    # which is a `step-import` fixture and not something an authoring
    # door reaches. Both words are pinned in Rust, where the refusal
    # constructs.
    "PromotedKind": "StepImportError.promoted_kind",
    # THE SUCCESS HALF OF THE SAME DOOR, which crosses as a VALUE and
    # so puts the carrier rule to work in the other direction.
    #
    # `StepImport` is what `import_step` answers. Its `Solid` arm is
    # the whole of what Python's door can adopt, so the carrier crosses
    # AS that arm — `ImportReport`, a frozen value with `body`,
    # `measure`, `eps_in` and the five lists of its report — rather than as
    # a two-arm sum with a `variant` a Python caller could never see
    # the other value of. The `Wireframe` arm is not dropped: it is
    # already this door's typed refusal (`StepImportError.variant ==
    # "wireframe"`), because a wireframe is not a body and this door
    # adopts bodies.
    #
    # THE MEASUREMENT, because a shape claim is a claim. Before this
    # the door answered a bare `Body` and the arm's other five fields
    # had no Python spelling at all; the natural journey — import a
    # file, ask what it encloses — ran the certified quadrature TWICE
    # over one body at one band, once inside the import gate and once
    # in `Body.mass_properties`. `measure` continues the gate's own
    # certificate, so that journey now measures once, and
    # `test_document.py` pins the two BIT for bit rather than within a
    # tolerance: the claim is that they are the same computation, and
    # an almost-equality would pass for two different ones that agreed.
    "StepImport": "ImportReport",
    # What a shell opens: the faces cross inside `Opening`, which refuses
    # none of them, and the closed arm is `None`.
    "OpenFaces": "Opening.faces",
    "ShellOpen": "Node.shell",
    # The record vocabulary the `Solid` arm names —
    # `StructureNormalization`, `CurvePromotion`, `PlacedInstance` with
    # its `HeldBy`, `PassedOver`, and the `FaceCensus` pair a normalization
    # maps between — is NOT mapped here and needs no entry: each crosses as a
    # frozen row class Python spells identically, so all are accounted for by
    # rule 1. What a row projects is its own fields, which is the
    # census's voice for a value the caller READS, where a refusal's
    # payload gets a word on the exception. Only the two discriminants
    # below need a mapping, because a Python caller holds a word rather
    # than the enum.
    #
    # `StructureNormalization::kind`, by the carrier rule and at the
    # value side's spelling: the carrier projects every field as an
    # attribute, so its discriminant is one of those fields — a word at
    # `kind`, with the one arm's payload beside it at `promoted_to`
    # (which analytic kind certified, `PromotedKind`'s own words)
    # and `residual`, `None` on the other four arms. The word does NOT
    # fold the kind in: a caller reading "a patch was promoted" reads
    # `surface_promotion` whichever kind it was, and branches on the
    # second attribute if it cares. Five words from an exhaustive
    # match, so a sixth normalization stops the bindings compiling.
    "NormalizationKind": "StructureNormalization.kind",
    # `NormalizationKind::ChartSingularityVertex`'s payload, at the same
    # spelling one attribute over: where the file put the pole or apex
    # import made a vertex, as `singularity` beside the `kind` word
    # (`interior`, `inside_edge`; `None` on every
    # other arm), the way `promoted_to` carries `surface_promotion`'s.
    "SingularityFound": "StructureNormalization.singularity",
    # `NormalizationKind::Snapped`'s payload, at the same spelling: which
    # catalogue construction moved the surface, as `relation` beside the
    # `kind` word (`coaxial`, `tangent`, `axis_normal`; `None` on every
    # other arm).
    "SnapRelation": "StructureNormalization.relation",
    # `PassedOver::why`, the same rule: why a record that the import did
    # not read changes nothing in the shape returned.
    "PassedOverWhy": "PassedOver.why",
    # `CurvePromotion::kind`, the same rule one row over. Two words
    # (`circle`, `line` — the degree-1 follow-up, #388) and a map
    # rather than a literal because the recognizer's remaining named
    # exclusions — ellipse, helix, open arcs — each land here when
    # their follow-up does.
    "PromotedCurveKind": "CurvePromotion.kind",
    # `ReadbackError::NoCanonicalFrame`'s payload, at the same rule: the
    # kind of the carrier that stores no frame, as text ("nurbs
    # surface") at the exception's `carrier`, `None` on every other arm.
    "CarrierKind": "ReadbackError.carrier",
    # THE OP FAMILIES' REFUSALS, at the same spelling and under the
    # same rule, applied at the carrier that holds the most of them.
    # `EvaluationError.kind` says WHICH DOOR refused (`revolve`,
    # `tube`, `boolean`, `fillet`); each of these is the kernel
    # refusal that door raised, and its arm now crosses as
    # `inner_kind` beside the carrier's word rather than in place of
    # it — `MeshPickError`'s reading, one carrier over, for a carrier
    # whose word every caller branching on the op ladder already
    # holds.
    #
    # THE MEASUREMENT, because a category is a claim. Each of these
    # was `different-shape` or `behind-a-door`, and both dispositions
    # were true when written: the arms differed only in PROSE, so
    # there was no Python shape to point at. There is one now, and it
    # is a word per arm — twenty-two for `RevolveError`, forty-two for
    # `BooleanError`, twenty-three for `ShellError` — minted by an
    # exhaustive match, so a kernel arm added without a word stops the
    # bindings compiling. What still has no Python spelling is the
    # arm's FIELDS, and that is the payload question, tracked
    # separately: a mapping here claims the discriminant crosses, and
    # nothing more.
    #
    # `ShellError`, `SkinError`, `ParamAttachError` and the kernel's
    # `topo::splitting::SplitError` cross the same way and are NOT
    # rows here: none of them is a leaf name of the curated
    # lists this census reads (they arrive through the whole-crate
    # re-exports), so this file never accounted for them and does not
    # start now.
    "BandError": "EvaluationError.inner_kind",
    # `NamingError::SharedRim`'s typed discriminant, which crosses the
    # way `BandError` does: `naming_error_tag` delegates to
    # `rim_share_tag`, so the two ways a rim fails to be unique are two
    # `inner_kind` words and not one sentence a caller has to parse.
    "RimShare": "EvaluationError.inner_kind",
    # The shapes the missing-rule and precision-limit naming refusals
    # carry, crossing as `RimShare` does: `naming_error_tag` delegates
    # to one tag function per shape enum.
    "DisagreeShape": "EvaluationError.inner_kind",
    "JoinShape": "EvaluationError.inner_kind",
    "SeamVertexShape": "EvaluationError.inner_kind",
    "CrossingSensesShape": "EvaluationError.inner_kind",
    "SeamSidesShape": "EvaluationError.inner_kind",
    "UnionNameShape": "EvaluationError.inner_kind",
    "WayShape": "EvaluationError.inner_kind",
    "BlendError": "EvaluationError.inner_kind",
    "BooleanError": "EvaluationError.inner_kind",
    "ExtrudeError": "EvaluationError.inner_kind",
    "LoftError": "EvaluationError.inner_kind",
    "ProfileError": "EvaluationError.inner_kind",
    "RevolveError": "EvaluationError.inner_kind",
    "TransformError": "EvaluationError.inner_kind",
    "TubeError": "EvaluationError.inner_kind",
    # `NamingError` and `ProgramRefusal` are new to the curated lists
    # and arrive already bound. Both were `NOT_CARRIED` at the façade
    # under "the curated face is a different shape", and the reading
    # did not hold: neither has a curated door of its own, both are
    # payloads of curated refusals (`NodeErrorKind::Naming`,
    # `EditError::ProfileProgramRefused`), and a consumer could match
    # either arm and not name what it caught. Carried, and their arms
    # cross at the two carriers' second words.
    "NamingError": "EvaluationError.inner_kind",
    "ProgramRefusal": "EditError.inner_variant",
    # A profile drawn on a frame, tracing faces: Python writes it with
    # `Node.drawn_profile(frame, faces, outline)`, the crossing as
    # `TraceTarget.on_trace(face, passage, nth)` and the heading along
    # the trace as `Chain.along_trace(sense)`. A trace step's refusal
    # crosses as the `trace` class, its fault at the inner kind.
    "DrawnOn": "Node.drawn_profile",
    "TraceCrossing": "TraceTarget.on_trace",
    "TracePassage": "TraceTarget.on_trace",
    "TraceSense": "Chain.along_trace",
    "TraceRefusal": "EvaluationError.inner_kind",
    "TraceStepFault": "EvaluationError.inner_kind",
    # A loop of the face that a profile is drawn on: Python writes none,
    # and reads why one refused as the `face_loop` class, its fault at the
    # inner kind.
    "FaceLoopRefusal": "EvaluationError.inner_kind",
    "FaceLoopFault": "EvaluationError.inner_kind",
    # Resolving a program refuses where its evaluation does: Python
    # resolves no program apart from a document's evaluation, and its
    # arms cross there as `expr`, `trace` and `face_loop`.
    "ProgramResolveFault": "EvaluationError.kind",
    # `StepIdFault` is what `EditError::StepIdsRefused` carries, and
    # its arms cross at the carrier's second word.
    "StepIdFault": "EditError.inner_variant",
    # `Pose2Fault` is what `EditError::AxisLine` carries, and its arms
    # cross at the carrier's second word.
    "Pose2Fault": "EditError.inner_variant",
    # `SectionIdFault` is what `EditError::SectionIdsRefused` carries,
    # and its arms cross at the carrier's second word.
    "SectionIdFault": "EditError.inner_variant",
    # `StrutIdFault` is the same for `EditError::StrutIdsRefused`.
    "StrutIdFault": "EditError.inner_variant",
    # `LoftFault` is what `EditError::LoftShape` carries, and its arms
    # cross at the carrier's second word.
    "LoftFault": "EditError.inner_variant",
    # `PathFault` is what `ProgramRefusal::NotAPath` carries: the
    # refusal crosses as `not_a_path` at the carrier's second word, and
    # which fault it was on its own attribute (`loop_count`, `complete_loop`, ...).
    "PathFault": "EditError.path_fault",
    # `StraySeat` is what `ProgramRefusal::StrayIndexRead` carries: the
    # refusal crosses as `stray_index_read` at the carrier's second
    # word, and which seat read the index in the message.
    "StraySeat": "EditError.inner_variant",
    # Which primitive a measure is, without its references: Python reads
    # it as the primitive's verb word.
    "MeasureVerb": "MeasurePrimitive.verb",
    # A measure between two references, the verbs but the count of
    # solids: Python reads it as the primitive's verb word too.
    "PairMeasure": "MeasurePrimitive.verb",
    # What a primitive reads, two references or one body: Python reads
    # it as the primitive's references, as they were passed.
    "MeasureReads": "MeasurePrimitive.refs",
    # `SelectionFault` is what `EditError::SelectionShape` carries, and
    # its arms cross at the carrier's second word.
    "SelectionFault": "EditError.inner_variant",
    # The authored-step doors. `StepHandleRefusal` crosses as its own
    # class under the door's name, its arms at `variant`; `keep_grid`
    # is the lowering `DocEdit.set_program` runs on its `keep` dicts;
    # a profile piece's locator is `Piece` and its role `Role`, the
    # `Piece` arm alone, because a kernel-built section's piece is
    # never spelled from Python.
    "StepHandleRefusal": "StepHandleError",
    "keep_grid": "DocEdit.set_program",
    "ProfileEdgeRef": "Piece",
    "PieceRole": "Role",
    # The line of a revolve: the piece it runs along, and the axis and
    # the moves of the other form, whose numbers cross as the revolve's
    # `axis_slide_x`, `axis_slide_y` and `axis_spin` slots.
    "DrawnPiece": "Pose2Def.piece",
    "SketchAxis": "Pose2Def.axis",
    "LineMove": "EditError.slot",
    # A number of a line's or a point's definition, named at the seat
    # that reads it: a line's by the moves above, a point's by the words
    # of its coordinate (`center_x`).
    "Pose2Number": "EditError.slot",
    # Which of a step's points an address names, the same way.
    "PointArg": "EditError.slot",
    # What `EditError::PointElsewhere` says of a point read in two
    # profiles' coordinates.
    "PointElsewhere": "EditError.variant",
    # `MetaVersionError` is the same row one arm over, and it arrives
    # by the same reading failing. It was `NOT_CARRIED` under "the
    # curated face is a different shape", qualified: it is a nested
    # REFUSAL rather than a leaf value, and the arm holding it carried
    # no inner word to name it by, so naming it was the per-arm-tag
    # question. That question is answered — every carrier that
    # projects a word now projects its arm's word beside it — and
    # `EditError::MetaUnversioned` answers WHICH of the three ways a
    # stored metadata value breaks the D7 producer convention
    # (`not_a_map`, `missing_version`, `version_not_int`) rather than
    # only that it did.
    #
    # THE MEASUREMENT: there is no Python door that mints a
    # `SetAppearanceMeta`, so no Python row can provoke this arm and
    # the reach is a Rust construction pin — `src/tests.rs`'s
    # `every_edit_arm_projects_the_payload_it_carries`, which the
    # carriage moves from 57 of 58 arms to 58 of 58, because the arm
    # it could not build was the one whose third field this façade did
    # not carry.
    "MetaVersionError": "EditError.inner_variant",
    # THE PERSISTENCE DOOR'S PAYLOAD, under the same rule at the
    # carrier that wraps the most refusals of other layers.
    # `PersistError.variant` says WHICH stage refused; three of these
    # are what that stage was refusing ABOUT, and they now cross
    # rather than staying in the message.
    #
    # THE MEASUREMENT, because a category is a claim. All three were
    # `different-shape`, and that reading was true when written: the
    # persistence door carried one attribute, so there was no Python
    # shape to point at. There is one now. `SnapshotError`'s arms and
    # the profile door's `ProgramRefusal` (whose own mapping is the edit
    # door's) mint a word apiece from an exhaustive match,
    # so a kernel arm added without one stops the bindings compiling,
    # and the word rides `inner_variant` beside
    # the stage's own. `NonFiniteSite` is the one that does NOT cross
    # as a word: it is a RECURSIVE descriptor (an edit's index
    # wrapping the site inside that edit's payload), so it crosses as
    # the kernel's own prose for where the float sits — one sentence
    # on `site`, not a field per rung.
    #
    # What still has no Python spelling is the arms' FIELDS: a
    # snapshot refusal's node ids and counts are the snapshot door's
    # surface, not the persistence door's. A mapping here claims the
    # discriminant crosses, and nothing more.
    "SnapshotError": "PersistError.inner_variant",
    "NonFiniteSite": "PersistError.site",
    # THE STL DOOR'S TWO OPTION REFUSALS. Both were `different-shape`
    # under "their refusals ride `StlError.variant`", and the reading
    # was true when written: only the tag crossed, so the arms had no
    # Python shape. They have one now — the character the
    # `solid <name>` grammar does not admit, and the header's byte
    # length — projected from the same exhaustive match as the
    # writers' own arms, so an arm added to either enum stops the
    # bindings compiling.
    "SolidNameError": "StlError.character",
    "BinaryHeaderError": "StlError.len",
    # THE STL DOOR'S READ of whether each solid's mesh bounds a region:
    # both writers run it first and raise its refusal as `StlError`,
    # its δ on `chordal` and what failed on `variant` (an exhaustive
    # match, so an arm added stops the bindings compiling) with that
    # arm's fields beside it.
    "Unbounded": "StlError.chordal",
    "BoundaryFailure": "StlError.variant",
    # THE TWO-TOLERANCE ESCALATION PAYLOAD, curated at the prelude
    # because THIRTEEN prelude refusals carry it and a Rust caller
    # holding an `Escalated` arm could not name what it held.
    #
    # THE MEASUREMENT, and it MOVED. This entry was `INTERIOR` by the
    # carrier rule, on the count that not one of the thirteen
    # projected the escalation's own shape — each crossing as a single
    # tag plus the kernel's prose, with no bound exception carrying a
    # margin, an enclosure bound or a band. `FrameError` now does: the
    # frame constructors' degenerate arm carries `Option<Indeterminate>`
    # and projects it as `margin` / `margin_low` / `margin_high`,
    # `zero` / `escalate` and `predicate`. `FrameError` is not one of
    # the thirteen — it is a `geom_core` refusal the frame
    # constructors return, not a prelude-curated one — so that count
    # is unchanged; what has changed is the sentence about bound
    # exceptions, and this row moves with it.
    #
    # `MarginDiag` — the payload's own field type — is a curated name
    # too, on the same list and for the same crossing: its own row is
    # below, `different-shape`, because its discriminant arrives as
    # which of these attributes is set rather than as a word.
    "Indeterminate": "FrameError.margin",
    # THE LEVER REFUSAL, curated at `pncad::document` beside the
    # `MateFault` arm that carries it (`mate_unleverable`), and its
    # discriminant is the word that arm publishes: why one mated
    # part's reach was not in hand (`part_unresolved`, `face_unbounded`,
    # `face_pending`, `malformed_body`, `no_extent`, `no_finite_bound`), or why the
    # lever the two form is out of the format's range (`out_of_range`),
    # under the band's zero threshold (`below_zero_band`), or past the
    # run's rounding reach under every orientation
    # (`past_rounding_reach`). The
    # instance a part's refusal is about crosses as
    # `MateFault.instance`, a copied shape's as `MateFault.shape`, and
    # a face that cannot be bounded names its kind in `MateFault.what`
    # — `SurfaceKind`'s own name for it.
    "LeverRefusal": "MateFault.inner_variant",
    # THE VALUE VOCABULARY: which freedom a value sets is a `Coord`, a
    # slide's axis the word `Coord.slide` takes; why one has no chart
    # crosses as `MateFault.why`.
    "TargetAxis": "Coord.slide",
    "NoChartWhy": "MateFault.why",
    # The slides a span refusal names to write cross as their axes'
    # words.
    "SlideAxes": "MateFault.slides",
    # An orientation's axes are the words `Orientation` takes.
    "SignedAxis": "Orientation",
    # A mate as a gesture takes it, its orientation unwritten where
    # `Mate(on, to)` is given no `orient=`: `Mate` is it.
    "Mating": "Mate",
    # What a plane, axis or direction mate holds beside its poses, its
    # sense and its orientation, are `Mate`'s own `sense=` and
    # `orient=`.
    "Sensed": "Mate.sense",
    # A gesture's sense with the orientation written beside it, where
    # one is: `Mate`'s own `sense=` and `orient=`, an orientation
    # refused where no sense is written.
    "SenseWritten": "Mate.sense",
    # A body's own frame at a corner it has, as a pose to read; a frame
    # it cannot read raises `EditError` under the pin refusal's own
    # word.
    "corner_frame": "Doc.corner_frame",
    # The one mate that says what several say: written by the door, and
    # named by an overconstrained bundle's refusal, by its kind and the
    # order its mates are taken in.
    "finer_mate": "Doc.finer_mate",
    "FinerOrder": "MateFault.finer_kind",
    "Paired": "NoFinerMate.which",
    # A reversed side: its flips are said, and the side and the sense to
    # write are read off the fault.
    "Reversal": "MateFault.sense",
    "RefusedFlips": "MateFault.sense",
    # THE "PLACE PART" GESTURE: the identity bundle — `Doc.place` with
    # no constraints.
    "stand": "Doc.place",
    # A straight extrude's slide: `Node.extrude` with no `slide`.
    "straight": "Node.extrude",
    # A profile drawn on a face, one recorded action answering the
    # profile: `OnFace`'s orientation, spin, slides and traced faces are
    # its keyword arguments, and the outcome is the document it leaves
    # and the id it answers.
    "draw_on_face": "Doc.draw_on_face",
    "DrawnOnFace": "Doc.draw_on_face",
    "OnFace": "Doc.draw_on_face",
    # A takeover, one recorded action answering the names it moved.
    "take_over": "Doc.take_over",
    "TakeOverOutcome": "Doc.take_over",
    "TakenOver": "Doc.take_over",
    "Moved": "Doc.take_over",
    "Answered": "Doc.take_over",
    "Taken": "Doc.take_over",
    # A loft's later section: `Node.loft`'s `then` entries, a profile
    # and its `StationMove`s.
    "LoftSection": "Node.loft",
    # A strut of a match: a `LoftMatch.struts` entry, its ends and the id
    # it keeps.
    "LoftStrut": "LoftMatch.struts",
    "PinRefusal": "EditError.variant",
    # THE TIER-3′ CENSUS VOCABULARY, at the one door on this surface
    # whose discriminant crosses in a SEQUENCE.
    #
    # THE MEASUREMENT, because both entries were `INTERIOR` and both
    # arguments were true when written. The validate doors crossed
    # their failures as joined `Display` prose with a `door` and a
    # `failure_count` and no per-arm tag whatsoever, so which
    # coincidence the census found was not a thing Python could read
    # at all — the finding reached a caller only inside that text,
    # through the kernel's own rendering. Those rows also said what
    # would flip them: "a validate projection with per-arm tags — and
    # both would move together". That door exists now, and they do.
    #
    # `ValidationError.findings` is a list of `ValidationFinding`s, one
    # per failure, `len(findings) == failure_count`. `CensusContact` is
    # `UnrecordedContact`'s payload and its arm is `contact_kind`;
    # `CensusSubject` is what `CensusUnsupported` and
    # `CensusLaneUnsupported` are ABOUT and its arm is `subject_kind`,
    # with `entity_kind` beside it for the carrier that did not read and
    # `pair_kinds` for the two cells of the pair it was read for.
    # Each is minted by an exhaustive match in `src/tags.rs`, so a
    # kernel arm added without a word stops the bindings compiling.
    #
    # THE SEQUENCE IS THE EXCEPTION AND IS ARGUED AS ONE. Every other
    # mapping on this list is a scalar attribute because every other
    # refusal reports ONE fault; `validate*` is the one door that
    # reports many at once, which `failure_count` has said since it was
    # bound. `ValidationFinding`'s docstring, `pncad.pyi` and the
    # README all state that at the door, so it does not read as a
    # second convention.
    #
    # What still has no Python spelling is the arm's FIELDS — which
    # vertex, which face — and that is the payload question rather
    # than this one: no arena key crosses to a surface that holds
    # names.
    #
    # EVERY payload DISCRIMINANT of this door now crosses, and the
    # four entries here are that rule rather than a pair. The two
    # below joined the two above under the ruling that generalised
    # them: a discriminant a caller can act on crosses as an attribute
    # of its own, named per type, `None` on every other arm — one word
    # per concept, never one word meaning different things under
    # different `variant`s. `StaleDeclaration` is
    # `stale_contact_declaration`'s and says WHICH record lost its
    # witness, which is which record to withdraw; `RingContact` is
    # `ring_meets_outer`'s and says HOW the ring meets the outer loop,
    # which is where the ring has to move. Neither payload's FIELDS
    # cross — both are arena keys — so the projection stops at the
    # discriminant, as it does at the two above.
    #
    # THE MEASUREMENT for the second pair. Both were `INTERIOR` with
    # the argument that the ruling had named two types and these were
    # not them. `ValidationFinding.stale_kind` and
    # `.ring_contact_kind` are those two rows moved: each is minted by
    # an exhaustive match in `src/tags.rs` beside the other two, so a
    # kernel arm added to either enum stops the bindings compiling.
    # No Python scene reaches either arm — a stale record needs a
    # declaration parted from its witness and no door hands one out, a
    # ring on its outer loop needs raw Euler surgery — so the words
    # are pinned per arm in `src/tests.rs` and named as unreachable in
    # `tests/test_validate.py`. Crossing them is still the move: the
    # attribute is the contract, and a caller reads it the day a door
    # produces one.
    "CensusContact": "ValidationFinding.contact_kind",
    "CrossingSideVerdict": "ValidationFinding.crossing_side",
    "CensusSubject": "ValidationFinding.subject_kind",
    "RingContact": "ValidationFinding.ring_contact_kind",
    # `ring_meets_ring`'s, the same words for the same shapes between
    # two rings of one face.
    "RingPairContact": "ValidationFinding.ring_contact_kind",
    "StaleDeclaration": "ValidationFinding.stale_kind",
    # NAME RESOLUTION across re-evaluation, the verdict a stored name
    # gets on the next run. `Resolution` is spelled identically and is
    # accounted by rule 1; these two are the family's shape entries,
    # and both left the `gap` roster at LIB-B-RESOLVE, which closed it.
    #
    # `resolve` is a free function taking the run, so it arrives as an
    # `Evaluation` method beside the read-back and picking doors above
    # — the same shift, for the same reason.
    #
    # `RunCtx` is the entry that carries the argument. Rust's is a
    # `(doc, eval)` PAIR because neither half answers alone: the
    # evaluation holds the name tables, and the document decides
    # whether a stored name's minting node is still in the recipe at
    # all. Python's `Evaluation` IS that pair — it captures the
    # document at `evaluate`, beside the `VarEnv` it already captured
    # for `select_where`, and for the identical reason stated there:
    # the answer must be as of the document the evaluation is OF, and
    # threading a doc back in per query would let the two drift (the
    # sharper form of that hazard here, since Python's `Doc` is
    # mutable and `accept` swaps it under the handle). The
    # carrier-projection rule reads out as it did for `PickTarget`: a
    # payload's category follows what its CARRIER does at the crossing,
    # the carrier is the door's run argument, and that argument crosses
    # as the `Evaluation`.
    "RunCtx": "Evaluation",
    "resolve": "Evaluation.resolve",
    # A reference read at a node the document no longer holds: the
    # verdict `Evaluation.resolve` answers when its `at` names one.
    "stranded_at": "Evaluation.resolve",
    "resolve_underway": "Evaluation.resolve",
    # The product of a run that stopped: the bound door is handed either.
    "product_underway": "product",
    # The verdict's three PAYLOADS, curated so the arms cross. The
    # carrier-projection rule places them: `Resolution` projects a
    # discriminant (`resolution_status_tag`), so its payloads project
    # theirs, on a carrier that is a VALUE rather than a refusal.
    #
    # The two enums are one attribute between them, and the merge is
    # deliberate rather than a shortcut: `Resolution.variant` is
    # WHICH arm, and which vocabulary it is drawn from is already said
    # by `status`. `vanished` / `ambiguous` / `read_gone` / `node_gone` under a
    # failure, `target_failed` / `target_poisoned` /
    # `target_not_evaluated` under an indeterminate, `None` when
    # resolved. Two attributes would have made a caller read `status`
    # first to know which one to look at, which is exactly the shape
    # this file's every-attribute-always-present rule exists to avoid.
    "ResolveError": "Resolution.variant",
    "ResolveIndeterminate": "Resolution.variant",
    # `ReadGone`'s deleted-or-foreign word is the sentence's, as the
    # recipe-edit reference inside `node_gone` is: `detail` says it, and
    # the repair (re-site the reference) does not branch on it.
    "ReadEdit": "Resolution.detail",
    # A resolve the door refuses — a read with no table, a gone node
    # handle — crosses as the select door's own refusal, by `reason`.
    "ResolveRefusal": "SelectRefusal.reason",
    # `ResolutionFailure` is the struct that pairs one of those arms
    # with the repair candidates, and `offers` is what it ADDS — the
    # error half is `variant` plus `detail` above. So it crosses at the
    # attribute that is its own contribution, on the reading that a
    # mapping points at the door rather than asserting a shape.
    "ResolutionFailure": "Resolution.offers",
    # The expression surface, which hangs off the DOCUMENT for the
    # read-back doors' reason one layer over: all three free
    # functions take a per-document table — `parse_formula` the declared
    # DIMENSIONS, the two evaluators the bound VALUES — so all three
    # arrive as `Doc` methods and the table is never threaded in
    # separately, where it could drift from the document it describes.
    # `Formula`, `ParseError` and `EvalError` are spelled identically and
    # are accounted by rule 1, not here.
    #
    # `unparse` is the odd one: it is the text door OUTWARD and takes
    # only the expression, so it is a property of the `Formula` rather
    # than a document method — which is exactly the carrier-projection
    # reading, the receiver following what the door actually needs.
    #
    # They left the `gap` roster at LIB-B-EXPR-READ, which closed
    # B-EXPR-READ; the four G1-cited ones left as ordinary decay, and
    # G1 stays open on its authoring half.
    "eval": "Doc.eval",
    "eval_count": "Doc.eval_count",
    # A slot's variable evaluated: Python hands `Doc.eval` the handle
    # `Doc.slot` answers, which reads as its lone reader.
    "eval_var": "Doc.eval",
    "eval_var_count": "Doc.eval_count",
    "parse_formula": "Doc.parse_formula",
    "unparse": "Formula.text",
    # The display formatter, on the receiver the carrier-projection
    # rule picks — the same reading that put `unparse` on `Formula` two
    # entries up, applied to a door whose Rust signature does NOT
    # name its carrier. `fmt_length` takes canonical metres as a bare
    # `f64` because Rust reaches this module from BELOW, where the
    # newtype is already unwrapped; Python has no such caller, and
    # what a Python consumer holds is a `Length` precisely so that a
    # length and an angle cannot be interchanged. Binding the free
    # functions as free functions would hand that interchange back —
    # `fmt_length((90 * deg).radians, mm)` type-checks and prints
    # plausible nonsense — so the door lands where the value it needs
    # already lives, and `Length.format(deg)` is refused the way
    # every other dimension confusion at this boundary is.
    #
    # `FmtQuantityError` is spelled identically in the stub and is
    # accounted by rule 1, not here.
    #
    # They left the `gap` roster at LIB-B-FORMAT, which closed
    # B-FORMAT.
    "fmt_angle": "Angle.format",
    "fmt_length": "Length.format",
    # The four different-shape entries LIB-G18b left behind after
    # binding the rest of the assembly vocabulary name-for-name.
    #
    # `NodeMap` is a type ALIAS for a map, and Python spells the two
    # maps that ride it as ordered PAIR LISTS
    # (`SplitOutcome.node_map`, `InlineOutcome.node_map`) — a
    # `dict[NodeId, NodeId]` would need `NodeId` hashable-and-ordered
    # as a key type for no gain, since both are read in order and
    # never looked up by one id.
    #
    # `InputFault` (DM5): the rule
    # is stated once on the node and rendered by three doors, and the
    # two a Python caller can reach are edit doors, so it crosses as
    # `EditError.variant` — `repeated_designation` and
    # `selection_not_canonical`.
    # The third renderer is the load validator's `SnapshotError`, which
    # this façade does not carry at all.
    # The edit door's PAYLOAD, projected at LIB-DOORS-1. `SlotId` is
    # `EditError.slot`, one stable word per named slot — the
    # measurement is that a caller who could read WHICH edit refused
    # could not read which SLOT it refused at, and six arms carry one.
    # `AttrKind` is `EditError.kind` at the two appearance arms;
    # `ExprPath` is `EditError.path`, whose two halves ride the `node`
    # and `slot` attributes that already name them, so the address
    # crosses whole across three attributes rather than as a fourth
    # type. All three were `NOT_CARRIED` at the façade under "the
    # curated face is a different shape", and for `AttrKind` and
    # `ExprPath` the reading did not hold: they are `EditError`
    # payloads with no curated door of their own, which is the payload
    # rule `ProgramRefusal` and `NamingError` moved under.
    "AttrKind": "EditError.kind",
    "ExprPath": "EditError.path",
    "SlotId": "EditError.slot",
    "InputFault": "EditError.variant",
    "NodeMap": "SplitOutcome.node_map",
    "StepMap": "SplitOutcome.step_map",
    "SectionMap": "SplitOutcome.section_map",
    "StrutMap": "SplitOutcome.strut_map",
    # A profile's pieces cross as opaque text, one per canonical
    # segment, which is what the role-name doors take.
    "ProfilePieces": "Doc.pieces",
    "ProductReadFault": "EditError.inner_variant",
    "Pick": "PickRead",
    "RecipeNodeId": "NodeId",
    "ResolveFault": "EvaluationError.kind",
    "ValuePayload": "Value.kind",
    # An index's declaration (D10 `[repetition]`) is a `VarDecl` arm,
    # and a member's index values cross as plain lists beside the
    # member they place.
    "Index": "VarDecl.index",
    "MemberAt": "Value.members",
    # Why an index is refused as declared crosses at the carrier's
    # second word (`count_not_count`, `after_no_index`, `after_taken`).
    "IndexFault": "EditError.inner_variant",
    # Why a binder's yields are refused crosses at the carrier's second
    # word (`not_a_binder`, `yield_is_index`, `yield_twice`,
    # `yield_elsewhere`).
    "YieldsFault": "EditError.inner_variant",
    # Where an index stands in its binder: the binder's first index, or
    # the index it follows (`VarDecl.index`'s `within`).
    "IndexSeat": "VarDecl.index",
    # Why a source is refused as declared crosses at the carrier's second
    # word (`unresolved`, `written_in_place`, `kind`, `index_not_count`).
    "SourceFault": "EditError.inner_variant",
    # Why the identities stated for a text's characters were refused
    # crosses there too (`count`, `not_this_texts`, `repeated`).
    "TextIdFault": "EditError.inner_variant",
    # Why a family's members could not be listed: the evaluator turns
    # it into its node refusal (`MemberCountFault::node_error`), so it
    # crosses as the tags `index_count` / `index_count_out_of_range`.
    "MemberCountFault": "EvaluationError.kind",
    "all_bodies": "Evaluation.all_bodies",
    "all_edges": "Evaluation.all_edges",
    "all_faces": "Evaluation.all_faces",
    "all_vertices": "Evaluation.all_vertices",
    "apply": "Doc.apply",
    # A part whose reach is not in hand faults the mate; Python reads
    # it as `MateFault`'s `mate_unleverable` variant, with the lever
    # refusal's own word as `inner_variant` (its row is in NOT_BOUND's
    # `different-shape` family, beside the other inner refusals).
    "ReachRefusal": "MateFault",
    "extrude": "Node.extrude",
    "chamfer_edges": "Node.chamfer",
    "tube_along_arc": "Node.tube",
    "tube_along_arc_hollow": "Node.hollow_tube",
    "fillet_edges": "Node.fillet",
    "intersect": "Node.intersect",
    "loft_body": "Node.loft",
    "mass_properties": "Body.mass_properties",
    # Why a measurement stopped crosses as `MassMeasurement.stop`'s
    # word, and what a deciding predicate decided as its `verdict`'s.
    "Stop": "MassMeasurement.stop",
    "SettleVerdict": "MassMeasurement.verdict",
    # What an undetermined claim would hold at crosses on the refusal:
    # `ValidationError.tolerance` or `.range`.
    "HoldsAt": "Body.validate_geometric_measured",
    # A sign's verdict: `"outer"` or `"void"`, the same words.
    "ShellRole": "MassMeasurement.verdict",
    # `MassMeasurement::met`'s refusal: Python raises `ValidationError`
    # with `measure_refusal == "unmet"` and the `stop`.
    "Unmet": "MassMeasurement.met",
    # What a measurement may spend crosses as `Settle.within`'s float, a
    # multiple of the surface's reading: `Budget::readings` is the one
    # public form, so Python spells the multiple and not the type.
    "Budget": "Settle.within",
    # The façade's lattice-backed loop door and the document layer's
    # node constructor answer the same question — a closed outline from
    # a coordinate table — one rung apart, which is the mapping rule's
    # ordinary case (`extrude` -> `Node.extrude`). Python has no
    # loops-in-hand seat to spell the Rust door at: `Node.polygon`
    # names a frame and mints a node, and the refusals it can raise are
    # the same PATHS refusals, tagged (`polygon_too_few_vertices`,
    # `junction_turn_within_tolerance`).
    "polygon": "Node.polygon",
    "revolve": "Node.revolve",
    "save": "Doc.save",
    "select": "Evaluation.select",
    "select_where": "Evaluation.select_where",
    # A member read, `row[i]`, at the same two doors; a family read
    # whole refuses at them (`SelectRefusal.reason` `family`).
    "select_member": "Evaluation.select",
    "select_where_member": "Evaluation.select_where",
    "one_body": "Evaluation.select",
    "step_string": "Evaluation.step_string",
    "subtract": "Node.subtract",
    "tessellate": "Body.tessellate",
    "transform_rigid": "Doc.place",
    "union": "Node.union",
    "validate": "Body.validate",
    "validate_closed": "Body.validate_closed",
    "validate_geometric": "Body.validate_geometric",
    # The fourth rung takes a SECOND argument in Rust, and it crosses
    # by being captured rather than passed: a `Body` carries the
    # declared contacts its producer minted for it, so the Python door
    # is a bare method like the three above it. `ContactRecords` stays
    # `INTERIOR` for the reason it always was — nothing hands one out
    # — and now for a second: there is no Python constructor, so a
    # door taking one would be uncallable, and a door taking ANOTHER
    # body's records would spell exactly the mis-pairing tier 3′
    # exists to refuse.
    "validate_pseudomanifold": "Body.validate_pseudomanifold",
    # The writers' door runs behind both writers' doors.
    "read_bounds": "Mesh.to_stl_binary",
    "write_ascii": "Mesh.to_stl_ascii",
    "write_binary": "Mesh.to_stl_binary",
    # --- the analysis lane's free mass doors, which cross as METHODS
    # ON THE BOX. The kernel keeps the free spelling for the driver,
    # which prices intervals that are deliberately NOT the analyzed
    # ones; a Python caller has no compile step that would catch one
    # parameter's distribution paired with another's box, so the door
    # that cannot be mispaired is the only one bound
    # (`src/py/analysis.rs` argues it at length, from
    # `AnalyzedBox::axis_tail_mass`'s own comment).
    "box_mass": "AnalyzedBox.box_mass",
    "tail_mass": "AnalyzedBox.tail_mass",
    # The two payloads the analysis surface carries UNCONDITIONALLY,
    # and it says why at the site: they are what `NodeErrorKind`'s
    # `ParamBox` and `Seed` arms hold, and those arms exist whatever
    # scalar the door that fills them answers at.
    # They cross exactly as their carrier does — flattened to the tag
    # `EvaluationError.kind` answers, the `NodeErrorKind` row's shape
    # one level in. An `f64` evaluation cannot produce either today:
    # the LANE decides.
    "ParamBoxError": "EvaluationError.kind",
    "SeedError": "EvaluationError.kind",
    # `ParamBoxError::AxisUnbound`'s reason, crossing inside that tag
    # (`axis_unrepresentable` or `axis_needs_session`).
    "SpanRefusal": "EvaluationError.kind",
    # --- the certified range's doors and the two enums its answer
    # reads as words. The search itself, its field, its seed and its
    # answer types cross name for name (`src/py/range.rs`).
    #
    # `admit` and `Step` are the kernel module's own short names, which
    # only read beside `range::`; Python has no such prefix, so the
    # door says what it admits and a step's outcome is the word
    # `RangeSearch.step` returns.
    "admit": "admit_range",
    "Step": "RangeSearch.step",
    # The search's budget crosses as `RangeSearch`'s two keywords,
    # `max_depth` and `max_replays`, with the leaf dials the kernel's
    # defaults; `max_depth`'s default is `RangeBudget::for_seed`.
    "RangeBudget": "RangeSearch",
    # Why a side is undecided crosses as the word on `NotDecided.reason`,
    # with `replays` and `width` its two payloads.
    "Unproven": "NotDecided.reason",
    # The schedule's one constant is a fact about the search's cost, read
    # in the module docs; nothing a caller passes or reads names it.
    "STALL_LEVELS": "RangeSearch",
    # How a side ends: `SideEnd::Seed` is `reached_seed_end`, and
    # `SideEnd::Different` is the `ProvenDifferent` on `different`. A
    # side that has not ended has neither, which is `end() == None`.
    "SideEnd": "RangeSide.reached_seed_end",
    # What a proven difference is, as the word on `kind`; the node a
    # standing change names rides on `ProvenDifferent.node`.
    "DifferenceKind": "ProvenDifferent.kind",
}

# The family tags a NOT_BOUND entry may carry. A `gap:` entry names the
# id that owns it after the colon and is OWED WORK; the other two are
# the surface being a different shape in Python, not a debt.
SHAPE = "different-shape"
INTERIOR = "behind-a-door"
GAP = "gap"

#: The surface-debt ids this census OWNS, each with its charter.
#:
#: These are the families no audit gap id reaches, because no tour
#: scene exercises them — the census's own founding finding, and the
#: reason the module docstring's id-space section splits the two
#: spaces the way it does. Where the audit page DOES define an id, an
#: entry cites that instead and nothing is minted here: `G2` (the
#: out-of-plane sweep), `G18` (the
#: whole Python assembly series, whose row enumerates `assemble`,
#: `solve_document`, `product`, `split` and `inline` by name), and
#: `G1` for the Formula-in-a-profile-step residue its row records.
#:
#: **The spelling.** `B-` is the register category these entries used
#: to point at in prose — the "LIB residual register", category B,
#: spelled `docs/LIB-LOG.md` when these entries were written and now
#: kept in LIB's log (recoverable by `docs/doc-ledger/lib-leaves-the-tracker.md`) — and that register points HERE for
#: its enumeration, so the lineage stays legible in the id itself and
#: a reader arriving from either document lands in the same place.
#: Upper case with a hyphen makes an id unmistakable for an audit
#: `G##`, for a Python identifier, or for the prose that follows it;
#: no whitespace, so `gap: <ID> <prose>` parses by splitting once.
#:
#: **What a charter is.** One line: the door that is missing, and what
#: a unit closing it would have to DELIVER. Not a plan, not a
#: schedule, and not a claim that the unit is small — sizing is the
#: brief's job, not the census's. What the charter buys is that a
#: dispatcher reading an id knows what closing it means, which is
#: exactly what "register B" as a prose paragraph did not give them.
#:
#: **How a family CLOSES.** When the unit that owns an id binds its
#: doors, every `gap:` entry citing that id moves off the roster —
#: into `BOUND_AS`, or off it entirely where Python now spells the
#: name identically — and the charter goes with them. It has to:
#: [`TestBindingCensus.test_every_gap_entry_names_a_defined_id`] fails
#: on a `FAMILIES` key no entry cites, because a charter nobody is
#: working from is a decoration, and this file's whole argument is
#: that a roster which only grows is a roster nobody reads. So a
#: closed family leaves NO stub here, and the guard keeps passing in
#: both directions. What records the closure is the ENTRIES, each
#: carrying the unit that moved it — `B-READBACK` closed at
#: LIB-B-READBACK, the first family to close, and the four verbs it
#: chartered say so where they now sit in `BOUND_AS`.
FAMILIES: dict[str, str] = {
    # THE MAP WAS EMPTY ONCE, and it could be again: every family the
    # LIB residual register's category B enumerated is closed
    # (B-READBACK, B-CHECKS, B-CANCEL, B-FACE-FRAME, B-PART,
    # B-NOTATION, B-DISTRIBUTIONS, B-MEASURES), and none of the
    # families below comes from that register either.
    #
    # THE FIRST IS A MEMBER-RULE FINDING: a member of a curated type
    # Python spells identically, so the name match accounted it and no
    # roster here could report it until members were counted. The
    # rule's other two findings closed at LIB-GAPS-1, which bound
    # `Mesh.boundaries` among others.
    # `test_every_gap_entry_names_a_defined_id` reads this map in both
    # directions: no entry may cite a key that is not here, and no key
    # here may go uncited.
    "B-DOC-EDITS": (
        "the three `DocEdit` arms no Python constructor builds — an "
        "expression at a path, and the two witness edits. Closing it "
        "needs a curated payload for the witness pair and a prose "
        "rendering for the path refusal, then one constructor per arm "
        "and one test row per tag each can raise."
    ),
    # THE SECOND ARRIVED WITH THE DOOR ITSELF. `mc::sample_offsets`
    # was added on the Rust side because a tour cell needed to LOOK at
    # a sample rather than read a summary over all of them
    # (`work/pydoor/mc-lanes-draws-are-not-reproducible-from-outside-the-crate`);
    # nothing forced the binding at the same time, because the cell
    # that motivated it is a Rust one. A Python consumer is therefore
    # exactly where every consumer was before the door existed: able
    # to ask `monte_carlo` for the mean and not for a member of the
    # population it is a mean of.
    # THE THIRD ARRIVED WITH ITS DOOR TOO, one layer down. The edge
    # side of the carrier-kind read reached the façade with
    # TOPO's `edge-carrier-kind-has-no-readback-door`
    # (`topo::readback::edge_carrier_kind`, the `query` flattening and
    # the `names::interrogate` twin), and the binding did not move with
    # it: `crates/pncad-py/*` is LIB's ground, and what a Python caller
    # can ask an edge for is still its FRAME, while a face answers for
    # its kind. `work/pydoor/python-evaluation-has-no-edge-carrier-kind-twin`
    # carries the finding.
    "B-EDGE-KIND": (
        "the edge twin of `Evaluation.face_carrier_kind` — "
        "`select::edge_carrier_kind`, the named edge's stored "
        "`CurveKind` tag. Closing it needs the kernel-to-Python "
        "direction of the `CurveKind` mirror (the twin of "
        "`surface_kind`; `to_kernel` already exists for the selector's "
        "comparand), the method beside `face_carrier_kind` with the "
        "same `wrong_kind` refusal, a `pncad.pyi` entry and one Python "
        "row asking a box edge for `Line` and a face name for the "
        "refusal."
    ),
    # The door came for the viewer, which draws what a hovered entity
    # gives a mate; a script asks the same of an entity it holds. The
    # finding is in
    # `work/pydoor/python-evaluation-has-no-edge-carrier-kind-twin`.
    "B-ENTITY-POSE": (
        "the plane, axis, point or direction a pose reads off a named "
        "entity — `select::entity_pose`, `None` where it gives none, and "
        "`select::entity_pose_beside` of a face with an entity beside it. "
        "Closing it needs a kernel-to-Python direction of `PoseValue`, "
        "the method beside `Evaluation.face_frame` with the same "
        "refusals, a `pncad.pyi` entry and one Python row asking a "
        "ring's face for its axis and a box's for none."
    ),
    # The finding is in
    # `work/pydoor/python-evaluation-has-no-edge-carrier-kind-twin`.
    "B-BOUNDARY-CORNERS": (
        "the ends of the edges round a named face, or of a named edge — "
        "`select::boundary_corners` and the `BoundaryEdge` it answers "
        "with. Closing it needs a method beside `Evaluation.face_frame`, "
        "a Python shape for the edge, a `pncad.pyi` entry and one Python "
        "row asking a box's face for its four corners."
    ),
    # The door came for the viewer, which asks it before it brings two
    # sides level. The finding is in
    # `work/pydoor/python-evaluation-has-no-edge-carrier-kind-twin`.
    "B-FACES-SHARE-AREA": (
        "whether two named faces would share area once the body of the "
        "first is moved — `select::faces_share_area`, `None` where the "
        "two do not lie on one carrier or nothing decides it. Closing it "
        "needs a method beside `Evaluation.face_frame` that takes the "
        "motion as a `Frame`, a `pncad.pyi` entry and one Python row asking a "
        "box over a plate, on it and beside it."
    ),
    # THE FOURTH ARRIVED WITH THE VARIABLE TABLE (INTENT-VARS-1 PR 2):
    # a document's variables are keyed by a minted id with the name a
    # label beside it, and the Rust surface names that id, its kind and
    # its definition. Python still addresses a variable by its name,
    # which the table keeps unique, so every door answers; what Python
    # cannot hold is the IDENTITY a rename will keep, and that is the
    # unit's PR 3 (readers read ids, the `Var` handle of spec row 13).
    "B-FACE-LOOP": (
        "a profile drawn on a face may hold that face's outline or one of its "
        "holes, and no Python door writes such a loop "
        "(work/pydoor/a-faces-loop-has-no-python-spelling.md). Its refusals "
        "cross, as `inner_kind`."
    ),
    "B-VAR-ID": (
        "a variable's minted identity in Python — `VarId`, its `VarKind`, "
        "its `VarDef`, the `Var` entry and the `VarRef` a door takes. "
        "Closing it needs a `Var` handle a rename keeps (INTENT-VARS-1 "
        "spec §4 row 13), the read doors that answer one, and the edit "
        "constructors taking either a handle or a name."
    ),
    # THE UNOBSERVABLE-VALUE REPORT arrived with INTENT stage 3 C: the
    # numbers an evaluation shows move nothing (a pose move inside its
    # pose's own symmetry, a spin value about a line its copy is round
    # about), reported rather than refused. The Rust façade carries it;
    # the binding did not move with it.
    "B-UNOBSERVABLE": (
        "the unobservable-value report — `unobservable(doc, evaluation)` "
        "and its rows, `Unobservable`. Closing it needs a module door "
        "answering one value per row, its arm as a word (`pose_move`, "
        "`value`) with the pose variable and its number as `Var`s or "
        "the value as a `MateRef`, a `pncad.pyi` entry, and one Python "
        "row reading a spin value on a round pin."
    ),
    "B-MC-DRAWS": (
        "the MC lane's per-sample draws — `mc::sample_offsets`, which "
        "hands out one member of the population `monte_carlo` "
        "summarizes. Closing it needs the offsets crossing as "
        "`dict[str, float]` keyed by parameter name (`McConfig` and "
        "`analyzed_box` are bound already), and one Python row doing "
        "what `m10_6_mc_draws.rs` does on the Rust side: rebuild the "
        "run's four summaries out of the draws and hold them to the "
        "report's."
    ),
    # THE FOURTH ARRIVED WITH ITS DOOR, the same way B-EDGE-KIND did.
    # `ProfileProgram::profile_edges_of` (DM8) landed on the Rust
    # side with EDIT's `authored-step-to-canonical-segment-map-has-no-home`;
    # its refusal reached the façade with it and the binding did not
    # move, because `crates/pncad-py/*` is LIB's ground. A Python
    # caller can author a profile program and cannot ask which profile
    # edges one of its steps became.
    # `work/pydoor/python-has-no-step-to-profile-edge-door` carries the
    # finding.
    "B-STEP-SEGMENTS": (
        "the authored-step to profile-edge map — "
        "`ProfileProgram::profile_edges_of`, which answers which "
        "`ProfileEdgeRef`s one step of a loop program became. Closing "
        "it needs the record the door reads to be reachable from "
        "Python first (the replay/canonical structure record is not on "
        "`ProfileValue` at all today, so this waits on the Rust-side "
        "siting), then the method with its typed refusal, a `pncad.pyi` "
        "entry, and one Python row asking a reversed loop for a step's "
        "edges and naming the wall each addresses."
    ),
    # THE FIFTH ARRIVED WITH ITS DOOR TOO, and it is the one whose
    # PYTHON half is the measurement. EDIT's
    # `recorded-program-arguments-carry-no-notation` landed the kernel
    # side: a recorded path program is bare `f64`s, so
    # `LoopProgram::from_recorded_with_notation` is where a caller says
    # what each argument was written in. The measurement that opened it
    # is a Python one — a polygon vertex reads back `25 mm` and the same
    # vertex authored through the paths vocabulary reads back `0.025 m`
    # — and the binding did not move with the door because
    # `crates/pncad-py/*` is LIB's ground.
    # `work/pydoor/path-legs-erase-the-authored-notation-one-layer-down`
    # carries the finding and unparks on the kernel door.
    "B-PATH-NOTATION": (
        "the notation a Python path leg was authored in — "
        "`RecordedNotation`, which `from_recorded_with_notation` reads "
        "to mint each literal in the unit its author wrote. Closing it "
        "needs the path builder to record a `(step, StepArg)` entry "
        "for every typed quantity it lowers to a `Point2<f64>` "
        "(`py/path.rs`), `loop_program` to hand the notation to the "
        "lifting door instead of dropping it, and one Python row "
        "asserting that a leg authored `25 * mm` reads back `mm` off "
        "the document slot — the disagreement with `Node.polygon` that "
        "opened the family, inverted."
    ),
    # THE SIXTH ARRIVED WITH ITS DOOR. `MaintenanceNet` (DM7's
    # net-over-an-action rule) landed in `editor-core` with EMIT's
    # `the-viewer-drops-every-dm7-rename-report`; a Python caller reads
    # a cascade's net off the document the walk ended at — by hand,
    # since nothing bound folds the rows. `crates/pncad-py/*` is
    # LIB's ground; `work/pydoor/python-has-no-maintenance-net-door`
    # carries the finding.
    "B-READS": (
        "what a node reads and what reads it — `Doc::operand_reads` "
        "(each read a node's operand seats make, as `OperandRead`) and "
        "`Doc::read_index` (the whole document's reads and read-by, as "
        "`ReadIndex`), which the viewer's Properties draw as links. "
        "Python has no node-payload reader, so it cannot compose either "
        "caller-side; nor what a placement copies (`Doc::copy_index`), "
        "which the viewer names it by. Closing it needs a "
        "`Doc.reads(node)` / `Doc.read_by(node)` door, a read of what a "
        "placement copies, `pncad.pyi` entries, and one Python "
        "row asserting the inverse law on a corpus document "
        "(work/pydoor/python-cannot-ask-what-a-node-reads-or-what-reads-it.md)."
    ),
    "B-MAINT-NET": (
        "the net of a sequence of accepted edits' maintenance rows — "
        "`MaintenanceNet`, pushed one applied edit at a time and "
        "finished against the end document. Closing it needs a Python "
        "door that folds each `Doc.apply` result with the document it "
        "produced, a `pncad.pyi` entry on `Maintenance` for it, and one "
        "Python row asserting the net of a cascade whose rows cancel."
    ),
    # A node failure's site arrived with its door (VGEOM's
    # `a-node-failure-carries-its-site-as-stable-names`): where a
    # refusal stands, in its operands' names, and which of a combine's
    # runs refused. The Python `EvaluationError` carries neither;
    # `work/vgeom/python-binds-no-node-failure-site` carries the finding.
    "B-SITE": (
        "`NodeErrorKind::site` and `Site::at` on `EvaluationError`: the "
        "cited entities, each a stable name with its operand's read and "
        "place or said unnamed with why, and the judged pair or box "
        "read's member. Closing it needs a Python shape for a site entry "
        "and one test row per `NotNamed` reason."
    ),
    # A node's failure as one value arrived with the viewer's callout
    # (work/ux/a-failure-reads-in-kernel-vocabulary.md, first unit), and
    # the Python door was left reading the whole message.
    "B-FAILURE": (
        "`NodeError::failure` on `EvaluationError`: the decision's "
        "headline and account told in the units the author wrote, and "
        "its levers in the Python door's own spelling (a parameter to "
        "change and the bound that passes, `.cusp()` for a declared "
        "cusp). Closing it needs a Python shape for the value and one "
        "test row per `FailureLever` arm."
    ),
    "B-TEXT": (
        "a text and a font as Python writes and reads them: "
        "`VarDecl.text`, `VarDecl.font`, the font that ships, and what a "
        "held variable of either kind answers. It is the third PR of "
        "`work/newverbs/"
        "a-sketch-holds-text-in-a-font-that-the-document-carries.md`, "
        "with the sketch's entry that draws one."
    ),
}

#: Curated names with no Python spelling at all, by family.
#:
#: **`different-shape` — the curated face is a different shape in
#: Python, and binding the name would ADD ceremony rather than reach.**
#:
#: - *Values that cross as builtins.* `Point2`/`Point3`/`Vec2`/`Vec3`
#:   are `tuple[float, ...]` throughout the stub (`Ray.direction`,
#:   `Pose.axis`), `Real` is `float`, `Mat3`
#:   and `Affine3` never cross at all, and the `crate::authoring`
#:   constructors that exist so a Rust literal needs no `from_f64`
#:   (`p2`, `p3`, `v2`, `v3`, `real`) have nothing to construct.
#:   `Tol`/`Tolerance` cross as the `float` epsilon
#:   `DocEdit.set_tolerance` takes and `Doc.epsilon` reads.
#: - *Names, which are opaque text.* `StableName` is `str` by the
#:   ordinal-28 contract the stub restates on every materializer: the
#:   supported operations are equality, ordering, storage and handing
#:   it back. `RolePath` and `RoleSeg` are the INSIDE of that text,
#:   which nothing user-side may read (`Selector` and `NamePat`, both
#:   bound, are how a name is classified without reading one);
#:   `EdgeKey`/`FaceKey`/`LoopKey`/`VertexKey` are the arena keys the
#:   whole curation exists to keep unnameable in Python, and they
#:   reached the census only because the prelude lifts `topo`
#:   wholesale. `LoopKey` joined its three siblings on the Rust list
#:   because a validation refusal names all four and a Rust caller
#:   could spell three of them; nothing about that reaches Python,
#:   which holds names and never keys.
#: - *Selector plumbing the audit already ruled on.* `TagPat` and
#:   `Side` are Rust constructor plumbing covered by `SegPat.tag` /
#:   `SegPat.group` / `SegPat.side`, and `CurveKindSet`,
#:   `SurfaceKindSet`, `LeanSet` and `EdgeTurnSet` cross as
#:   `kind | list[kind]` arguments to `GeomPred.curve_kind`,
#:   `GeomPred.surface_kind`, `GeomPred.face_lean` and
#:   `GeomPred.edge_turn`. That is the "deliberately NOT bound,
#:   stated" clause of the audit's G13 row, restated here so the
#:   census does not re-open it.
#: - *Refusal payloads flattened to a tag.* Python's exceptions carry
#:   their refusal as ATTRIBUTES, but the arm is a `variant`/`kind`
#:   string rather than a bound payload class, so the Rust arm types
#:   have no Python name:
#:   `EvaluationError` for `NodeError`,
#:   `BooleanError`, `TransformError` and the sweep/loft/fillet/
#:   revolve refusals; `PathError` for `ProfileError` and
#:   `RecordedProgramError`; `ValidationError.door` for
#:   `MassPropsError`; `ExportError` for `StepExportError`;
#:   `SelectRefusal` for `DeclareError` and, where a selection wraps
#:   one, `InterrogateError`; `ReadbackError.variant` for
#:   `InterrogateError` at the read-back doors themselves, where the
#:   kernel's own `ReadbackError` arms arrive under their own tags
#:   rather than a wrapper's — one Rust type, two Python classes,
#:   because the two doors refuse different CALLS;
#:   `EvaluationError.kind` for `ResolveFailure`, whose classified
#:   fault IS the `part_*` tag (`ResolveFault` and `PartFault` are in
#:   `BOUND_AS` at that spelling) and whose `message` is the
#:   exception's message — the resolver's own diagnosis, prose because
#:   that is what it is.
#: - *An option struct that became keyword arguments.* **Every kernel
#:   options struct that reaches a Python door is held to its door
#:   field by field by the crate's own `surface_census`** — one
#:   destructure with no `..` per struct, plus a roster that
#:   dispositions every field as a keyword or as a written refusal to
#:   bind one — so no entry here can go back to naming a subset while
#:   the record grows, and the reasons below are summaries of that
#:   roster rather than a second copy of it.
#:
#:   `StepOptions` is `Evaluation.step_string`'s six keywords, one per
#:   field and each defaulting to the Rust default; `AsciiOptions` and
#:   `BinaryOptions` are `Mesh.to_stl_ascii`'s `solid_name=` and
#:   `Mesh.to_stl_binary`'s `header=`, and their two VALIDATED
#:   newtypes cross as the `str` those arguments take — `SolidName`
#:   and `BinaryHeader` protect an invariant, not a vocabulary, and
#:   the invariant is checked at the call rather than at a
#:   constructor Python would otherwise have to name. Their refusals
#:   ride `StlError` under `solid_name_*` / `binary_header_*` tags,
#:   with their arms' payloads projected beside the tag, which is why
#:   `SolidNameError` and `BinaryHeaderError` are in `BOUND_AS` and
#:   not in the flattened-payload bullet above. All three of those
#:   arguments are OPTIONAL in the `None`-means-the-Rust-default
#:   sense, not the empty-string sense: the door forwards
#:   `AsciiOptions::default()`'s name and `BinaryOptions::default()`'s
#:   producer text rather than re-spelling either.
#:
#:   `ImportOptions` is `import_step`'s `eps_in=` — the reading end of
#:   the ε `step_string` writes as `uncertainty=`.
#:
#:   `EvalOptions` is `evaluate`'s `resolver=`, bound at LIB-G18a —
#:   which is also when its memo residue left the `gap` roster, and
#:   note the memo was never a field of it (`prior` is `evaluate`'s
#:   own second argument, bound as `prior=`) — and its
#:   `member_budget=`, the run's member budget, whose running out is
#:   `Evaluation.exhausted`; and its `allowance`, bound as
#:   `work_factor=`, whose running out is `EvaluationError.capped`. Its other fields are stated rather than
#:   waved, each with its reason in the Rust roster: `epoch` is minted
#:   per run and is not a caller's choice; `parallel` and
#:   `boolean_sweep` are runtime switches the kernel documents as
#:   ANSWER-PRESERVING and test-facing (`parallel` exists so D9's
#:   determinism cross-check can compare both schedules in one run,
#:   `boolean_sweep`'s two paths are bit-identical by the BVH
#:   differential suite's own pin), so no ANSWER is unreachable
#:   through them. The last two are unreachable for a different
#:   argument each, and neither is "f64 cannot do it":
#:
#:   `param_box` (E6) IS reachable at `f64` and from Python — the MC
#:   lane evaluates under a box and `monte_carlo` is its door — but
#:   only the DEGENERATE form, the point sample `AxisScalar for f64`
#:   admits. What `evaluate` cannot ask for is a box with WIDTH, which
#:   needs a scalar carrying a bracket. `seed` (E4) is its twin with no
#:   degenerate form at all: a tangent needs a scalar that carries one,
#:   and `f64` does not.
#:
#:   Both gain spellings alongside an evaluation door that can
#:   carry a box with width; no row schedules one, and
#:   `surface_census.rs` is where each reason is written and decayed. A
#:   PERFORMANCE door — "evaluate this in parallel" — would be a new
#:   unit and a new entry, not this one.
#: - *Recourse sentences.* `CONTACT_RECOURSE` and
#:   `REGENERATE_RECOURSE` are the prose a Rust refusal cites;
#:   Python's refusals carry theirs in the exception's message.
#:
#:   `UNDER_RECOURSE` left this bullet at LIB-G18b and is bound
#:   top-level, on `NOT_HELD_RECOURSE`'s precedent: an assembly
#:   author's most-hit refusal is an under-determined mate, and a test
#:   that wants to say "the refusal ends on its recourse" must not do it
#:   by re-typing the sentence. `OVERCONSTRAINED_RECOURSE` is bound for
#:   the same reason and completes the set: the three typed refusals an
#:   assembly author meets — under-determined, over-constrained, and
#:   pinned to a version the store no longer holds — each end on a named
#:   sentence. `UNPINNED_RECOURSE` is the under-determined refusal's
#:   sentence for a bundle with no mate, bound with them.
#: - *Structures Python's authoring surface replaces with its own.*
#:   `Applied` and `EditRecord` are `apply`'s pair, and `Doc.apply`
#:   mutates in place and answers `Optional[NodeId]`, so there is no
#:   pair to name. `PartialPath` is the Rust lattice's one type where
#:   Python has one CLASS PER STATE (`PathOpen`, `PathPoint`,
#:   `PathDirectedPoint`, …), which is §L4's typestate translation.
#:   `LineTarget` and `OntoTarget`
#:   are absorbed into the verbs that take them, and
#:   `bulge_from_center`/`bulge_from_via` into the
#:   `Center`/`Via` spec modes that are bound. `Dimension` is what
#:   `FreeVar.length`/`angle`/`count`/`scalar` choose between;
#:   `ProfileDoc` is the alias `Node.profile` builds from loops;
#:   `SplitSide` is the position in `Value.split`'s tuple.
#:
#:   **`SlotId` left this bullet at LIB-DOORS-1** and is in `BOUND_AS`
#:   below. Its sentence stayed true and stopped being the whole
#:   answer: Python still ADDRESSES a slot through a door that names
#:   it, and it now READS one off a refusal — `EditError.slot`, a
#:   stable word per slot. Addressing and reading are two questions,
#:   and a roster that compares names has to answer the second.
#: - *A write sink Python does not need.* `write_step` takes a Rust
#:   `Write`; `Evaluation.step_string` answers the text and Python
#:   writes it. (`write_ascii`/`write_binary` are not here either, and
#:   for the same reason — they are in `BOUND_AS`, as the two `Mesh`
#:   doors that answer the bytes. The sink was never what was
#:   missing.)
#:
#: **`behind-a-door` — kernel machinery a bound door uses and never
#: hands to Python.** The operation results and their geometry
#: (`Extruded`, `Extrusion`, `Revolved`, `Revolution`, `Lofted`,
#: `Filleted`, `AtRestBody`, `BooleanBody`, `BooleanResult`, `BooleanResultKind`,
#: `Operand`, `Curve3`, `Surface`, `EdgeDescription`, `CurveSelector`, `Structural`):
#: the document layer consumes them and Python receives a `Value`. The
#: profile ladder's rungs (`Profile`, `ProfileLoop`,
#: `ValidatedLoop`, `ValidatedProfile`, `SegmentKind`,
#: `FilletLegShape`, `validated`) and the recorded program the node
#: stores (`ProfileProgram`, `LoopEntry`, `LoopProgram`,
#: `ProgramStep`, `ProgramTarget`, `ProgramArcData`, `StepArg`): the PATHS lattice
#: hands `Node.profile` a `ClosedLoop` and the program is built inside
#: Rust, so no Python value is ever one of these. The naming table and
#: its provenance payloads (`NameTable`, `SeatingRefusal`,
#: `DuplicateName`, `EntityNamed`, `KindMismatch`, `ShortTie`,
#: `ProfileEdgeRef`, `ProfileVertexRef`, `RegionRef`, `edge_name`,
#: `face_name` —
#: key-to-name inversions with no key to invert), the declared-contact
#: interior (`ContactPair`, `ContactRefusal`,
#: `ContactRecords` — `ContactRecords` is behind
#: `Body.validate_pseudomanifold`, which takes
#: one in Rust and captures it here rather than asking a caller for a
#: value they cannot build), the fillet's coincidence band
#: (`Band`, `BandError`, built from the run's epsilon), and
#: `ContentBits` — a TRAIT, and Python has no way to spell one.
#:
#: **`gap` — genuinely unbound doors, and each is OWED WORK.** This is
#: the family that makes the census worth having: these are not
#: decisions, they are debt, and the id after the colon says what owns
#: each. Two of the ids are the audit page's, cited (`G1`, `G2`); the
#: rest are `FAMILIES` keys
#: this census owns, because the audit's SCENE-driven list does not
#: reach a door no tour scene exercises — which is exactly why those
#: accumulated unnoticed and why this census exists.
#:
#: **No count of the families is written here, and that is a
#: correction.** The sentence used to carry one, it was stale, and it
#: was stale in BOTH halves at once — "two … the other seven" while
#: nine families were cited. Worse, it went stale twice inside one
#: afternoon: LIB-B-EXPR-READ re-cut it to "one … the other eight",
#: and LIB-B-PICKING closing in the same window made that wrong
#: before either landed. A number that two concurrent units can
#: falsify is not a measurement, it is a merge conflict with a
#: plausible face. What is checked always is
#: [`TestBindingCensus.test_every_gap_entry_names_a_defined_id`],
#: which fails on a charter nobody cites and on a citation nothing
#: defines, and says nothing about how many there are — the module
#: docstring's own argument against prose counts, arriving a second
#: time at the paragraph that describes the rosters rather than at
#: the one that describes the mapping rule.
#:
#: - **G2 — the out-of-plane sweep.** `sweep_body`. The family used
#:   to hold five names; the tube half closed at LIB-TUBE (see the
#:   paragraph below), and a sweep along a planar chain of lines and
#:   arcs is `Node.path` and `Node.sweep`. `sweep_body` is what is
#:   left: the kernel's sweep along a NURBS spine, which a document
#:   path cannot carry, because a path is planar and holds no
#:   interpolated or 3-D leg.
#: **G2's TUBE half is CLOSED** (LIB-TUBE). It held
#: `tube_along_arc`, `tube_along_arc_hollow`, `TubeError` and
#: `TubeWindow`, and its own row said what would close it: a
#: `Node::Tube` that does not exist, behind a schema break. That
#: break is not a thing any more (#1553 demolished the version
#: machinery); both node kinds landed as additive vocabulary —
#: `Node::Tube` and `Node::HollowTube` per the #1205 split ruling —
#: and the four names moved to the
#: dispositions their revolve twins already carry: the two kernel
#: doors to `BOUND_AS` (`Node.tube` and `Node.hollow_tube` are the
#: Python spellings of the questions they answer, one door each),
#: `TubeError` to `INTERIOR` beside `RevolveError`, since its
#: refusals cross as the `tube` error tag rather than as a type, and
#: `TubeWindow` to a TOP-LEVEL python name — it is the one of the
#: four a caller must be able to spell, because a window is an
#: argument and `full()` is a choice, not an omission.
#: **G18 is CLOSED and no longer a `gap` id here** (LIB-G18b). It
#: held six families and 38 names: the pin-update door
#: (`update_references`, `UpdateError`, `mixed_pins`,
#: `PinMultiplicity`, `PinSites`), the at-rest gate (`assemble`,
#: `Assembly`, `AssemblyError`, `AtRestFinding`), mates and the solve
#: (`Alignment`, `MateFrame`, `MatePrimitive`, `MateSide`,
#: `AxisSense`, `SolvedPoses`, `Subgroup`, `MateFault`,
#: `Maintenance`, `reading_edges`,
#: `relative_freedom_components`, `solve_document`), instantiated parts,
#: split and inline (`split`, `inline`, `SplitOutcome`,
#: `InlineOutcome`, `SplitError`, `InlineError`, `NodeMap`,
#: `InterfaceRecord`, `InterfaceCrossing`) and the product
#: (`product`, `product_named`, `ProductError`).
#:
#: Most are top-level names in `pncad.pyi`; the rest are in
#: `BOUND_AS` and the comment there says why each has a different
#: Python shape. NOTE the collision the mapping rule kept honest:
#: top-level `split` is the document REFACTORING, and `Node.split` is
#: the geometry verb — two different doors that a looser rule would
#: have matched to each other, which is exactly how this family stayed
#: invisible for as long as it did.
#:
#: **B-CHECKS is CLOSED and no longer a `gap` id here**
#: (LIB-B-CHECKS). It held thirteen names, the largest census-owned
#: family: `run_checks`, `enforce_checks`, `subject_body`,
#: `ChecksReport`, `ChecksConfig`, `ChecksError`, `CheckFinding`,
#: `CheckEvidence`, `CheckId`, `CheckKind`, `CheckRefusal`,
#: `Severity` and `Advisory`. All thirteen are top-level names in
#: `pncad.pyi` and none needed `BOUND_AS` — the report/gate split
#: crossed with the same shape it has in Rust, a value out of
#: `run_checks` and a typed refusal out of `enforce_checks`, and the
#: two knob TYPES crossed as two types because their difference is
#: DS6's waiver rule (`Advisory` is `Severity` minus `Error`, so a
#: resident shipping no acknowledgment record cannot be set to refuse
#: — unspellable in Python as in Rust).
#:
#: The closing measured one thing worth recording: the charter named
#: "the connectedness check" as the family's resident, and by the
#: time it was closed the registry had TWO — the product-separation
#: resident shipped 2026-08-29, and it is the one that carries the
#: `Advisory` knob. A charter is written when a family is named, not
#: when it is closed, and this is what that gap looks like in
#: practice: the id and the door list stayed right, the resident
#: count did not.
#: **B-PICKING is CLOSED and no longer a `gap` id here**
#: (LIB-B-PICKING). It held seven names — `pick_face`, `PickTarget`,
#: `PickHit`, `NodePick`, `NodePickError`, `HitTestError` and `Ray` —
#: and the fourth door onto a name now answers in Python in the same
#: opaque-text alphabet `Evaluation.select` speaks: a `PickHit.name`
#: goes to `Node.fillet` unread.
#:
#: The closing measured one thing worth recording, and it is a
#: SECOND-ORDER effect of a curation decision rather than anything the
#: charter foresaw. CUR3 kept `MeshPick` and `MeshPickError` interior,
#: which makes a raw `PickTarget` unconstructible through the façade —
#: the argument is in `crates/pncad/src/select.rs`, and it is about
#: CONSTRUCTION. Two consequences fall out of it downstream. The first
#: is good and was intended: with no raw target to assemble, the door
#: that cannot be mis-paired is not merely preferred but the only one,
#: so the Python signature takes `NodePick`s and the
#: confidently-wrong-name lane (#1098) has no spelling here at all.
#: The second was not foreseen: `NodePickError::Index` CARRIES a
#: `MeshPickError`, so a refusal whose payload type was unnameable
#: crossed as one tag plus prose, where every other arm of that enum
#: is matchable. That was not a relitigation of CUR3 and the closing
#: did not treat it as one — the construction argument is about a
#: `MeshPick`, and a refusal is received rather than built. The
#: payload alone is curated now and its discriminant crosses at
#: `NodePickError.index_variant` (`BOUND_AS`, above), which is where
#: the reasoning for the split spelling lives. Its three numbers
#: crossed later, as `patch`, `triangle` and `index` on the same
#: exception: the closing left them in the prose, and the standing
#: rule is that an arm's payload is attributes.
#: **B-RESOLVE is CLOSED and no longer a `gap` id here**
#: (LIB-B-RESOLVE). It held three names — `resolve`, `Resolution` and
#: `RunCtx` — and the question a consumer that STORES names must ask
#: on every run is now askable in the language whose whole selection
#: story is store-then-reuse: `Evaluation.resolve(at, name)` answers a
#: three-state verdict for any name `select`, `all_faces` or a
#: `PickHit` handed back on an earlier run.
#:
#: What the closing measured was a LIMIT, and it was the family's own
#: version of a shape this roster recorded three times: the verdict's
#: three arms crossed and their PAYLOAD types did not, so a Python
#: caller learned THAT a name failed and read prose about which. The
#: closing did not relitigate it and the curation since has: the three
#: payload types are carried, and `Resolution.variant` is the
#: discriminant beside `status` (`BOUND_AS`, above). What stays absent
#: is the ladder's telemetry underneath them — the diagnosis, the
#: tombstone and the tie witness — which no consumer on either side of
#: the boundary reads.
#:
#: Two things the binding gained that the charter did not name.
#: `RunCtx` is a PAIR in Rust and Python's `Evaluation` became that
#: pair — it now captures the document at `evaluate` beside the
#: `VarEnv` it already captured, so a caller cannot ask an
#: evaluation about a document it is not of. And the door is
#: EVALUATION-WIDE where `denotation` is node-scoped: `resolve`
#: answers which node carries a name, so it resolves names
#: `denotation` refuses `no_such_name` for at the node a caller
#: happened to ask.
#: **B-FACE-FRAME is CLOSED and no longer a `gap` id here**
#: (LIB-B-FACE-FRAME). It cited exactly ONE name on this roster —
#: `face_carrier_kind`, now `Evaluation.face_carrier_kind` in
#: `BOUND_AS` — and its charter named THREE doors. The gap between
#: those two numbers is a BLIND SPOT of this census rather than an
#: accounting error, and it is worth writing down at the closure
#: because nothing here would ever have reported it.
#:
#: `Pose.sense` is a FIELD of a curated type. This file's alphabet is
#: top-level names plus the `Class.member` spellings `BOUND_AS` points
#: AT, so a curated type Python spells identically is accounted WHOLE,
#: by rule 1, and a field it fails to project is invisible. That is
#: the same blind spot `py/select.rs`'s growth tripwire records for
#: enum VARIANTS ("the tripwire sees the KERNEL enum and this file's
#: mirror, not `pncad.pyi`", issue #1309), one level out: this census
#: compares NAMES, and a name's insides are nobody's roster. `sense`
#: was real missing surface — the read-back carried the bool and
#: Python could not read it, so the outward normal was unformable.
#:
#: What it binds: `Doc.draw_on_face(body, face, outline, ...)` — a
#: body, an opaque face name, and the chart's orientation, spin and
#: slides — beside `Evaluation.face_carrier_kind` and `Pose.sense`.
#: The positive form is `tests/test_face_frame.py`, where the three
#: meet: the sketch's normal is `sense * axis`, its axes are the
#: nearest orientation's turned by the spin about that normal, and the
#: face whose kind reads `Torus` is the face the sketch refuses.
#: **B-NOTATION is CLOSED and no longer a `gap` id here**
#: (LIB-B-NOTATION), and it is the first family whose roster was
#: HONEST about its own entries: it cited two names, `WrittenLength`
#: and `WrittenAngle`, the family needed exactly those two bound, and
#: both now leave the roster under rule 1. What it could not see was
#: everything ELSE closing them required, which is B-FACE-FRAME's
#: lesson arriving on a family that had no accounting error at all.
#:
#: The measurement first, because the charter's claim was executed
#: rather than repeated: `FreeVar.length(25 * mm)` saved
#: `"display_unit": "m"`. The `mm` erases at the `Length` door,
#: because a Python `Length` wraps `quantity::Length` and is canonical
#: metres and nothing else — and it CANNOT be taught the unit, since
#: it carries the arithmetic `quantity::written` refuses to define a
#: notation for. So the notation crosses as the second type, which is
#: what these two entries always named.
#:
#: `Doc.params` is a METHOD of a curated type. `Doc` is curated and
#: the stub declares a top-level `Doc`, so rule 1 accounts it WHOLE —
#: and Python had NO door that answered a document parameter back, not
#: the map and not one by name. `Doc.eval` answers a parameter
#: reference's number with the dimension and the notation both erased,
#: so a document could remember `mm` and no caller could ask. Binding
#: the authoring half alone would have shipped a memory nothing could
#: read except by saving to text and parsing the JSON by hand.
#:
#: `LengthUnit.__eq__` is a MISSING DUNDER, one level further in than
#: a method and invisible to BOTH rosters here: `test_stubs.py` checks
#: stub-declared operators against the compiled class, so an operator
#: neither side declares is unreportable. The unit classes carried no
#: comparison at all, so `mm == mm` was true only by identity, and a
#: unit read back off a value compared unequal to the constant it was
#: written in. A read door for a notation is unusable without it.
#:
#: What closing it bound: `WrittenLength` / `WrittenAngle`,
#: `FreeVar.written_length` / `written_angle`, `FreeVar.unit`,
#: `Doc.params`, and equality and hashing on `LengthUnit` /
#: `AngleUnit`. `Expr::written_length` needed nothing THERE:
#: `Doc.parse_expr("25 mm")` already reached `literal_with_unit` and
#: `Expr.text` read the notation back. It was bound all the same —
#: `Expr.written_length`, beside `literal`, `written_angle` and
#: `count` — because a node SLOT took an `Expr` and a caller
#: authoring one through the typed doors had no string to parse. The
#: positive form is `tests/test_notation.py`. (The closing notes in
#: this block keep the names of their day: INTENT-LITERALS PR B renamed
#: the authored `Expr` class `Formula`, `Doc.parse_expr`
#: `Doc.parse_formula`, and `DocParam`, `DocParamValue` and `ParamName`
#: `FreeVar`, `FreeValue` and `VarName`.)
#: **B-EXPR-READ is CLOSED and no longer a `gap` id here**
#: (LIB-B-EXPR-READ). It held three names — `eval`, `eval_count` and
#: `EvalError` — and closing it moved NINE, because the three could
#: not be reached without the four the roster filed under `G1`
#: (`Expr`, `ParseError`, `parse_expr`, `unparse`) plus the
#: environment (`VarEnv`) and the second refusal class. That is the
#: measurement the closing paid for and the one worth keeping: **the
#: entries an id owns are not always the entries a unit must move.**
#: A read door needs the value it reads, and the census had split
#: this family across two ids on WHICH HALF THE AUDIT REACHED rather
#: than on what a unit would have to build — a split the module
#: docstring predicted ("not that a cited id is the RIGHT owner") and
#: this is the first case that executed it.
#:
#: `Formula`, `ParseError` and `EvalError` are top-level names in
#: `pncad.pyi`; `parse_formula`, `eval` and `eval_count` are `BOUND_AS`
#: `Doc` methods and `unparse` is `Formula.text`; `VarEnv` is
#: `INTERIOR`, corrected from a `gap` it should never have been (see
#: its entry). The positive form is `tests/test_expressions.py`.
#:
#: **G1 stays open**, and the part of its row this unit touched is
#: unchanged in what it measures: "a profile step whose argument is
#: an EXPRESSION rather than a literal" — the door still blocking
#: `plate_param` from scratch, and the one
#: `GeomPred.offset`'s comparand waits on. What changed is
#: that THAT residue is now a SIGNATURE rather than a missing name,
#: so this census cannot see it and does not pretend to;
#: `tests/test_north_star.py` executes a `Formula` against the arc and
#: parameter doors that refuse it, which is the shape every other
#: signature gap on that page is watched in. G1 keeps a citation
#: here regardless, on a different residue of the same row:
#: `ArrivesTangent`, the seam's declared tangent joint.
#:
#: **B-VALIDATE4 is CLOSED and no longer a `gap` id here**
#: (LIB-B-VALIDATE4). It held ONE name, `validate_pseudomanifold`,
#: and closing it moved exactly that one — B-FORMAT's cheap case
#: rather than B-EXPR-READ's expensive one, and the audit-reach check
#: that separates them came back negative again: the door needs a
#: body and a `ContactRecords`, Python has had `Body` since §L4, and
#: no other id owned an entry this unit had to build.
#:
#: **What was NOT already crossing is the second argument, and how it
#: crosses is the family's whole content.** `ContactRecords` has no
#: Python constructor and never will — it is minted by the ops that
#: certify geometry — so a `validate_pseudomanifold(contacts)` door
#: would be a door nobody can call, and one taking ANOTHER body's
#: records would spell precisely the mis-pairing F1 refuses. The
#: records are therefore CAPTURED: a `Body` carries the declarations
#: its producer minted for it, and the Python door is a bare method
#: like the three rungs below it. That is #1668's carrier-projection
#: rule (`fmt_length` landing on the `Length` it needs) at a door
#: whose Rust signature takes two things, and #1664's pairing
#: argument (`RunCtx` becoming `Evaluation`) at a door that would
#: otherwise let a caller ask one body about another's intent.
#: `ContactRecords` accordingly stays `INTERIOR` — the same
#: disposition, now with a second reason under it.
#:
#: **The capture reads a body's records where the kernel does.** A
#: value's carry holds them (`Carry::contacts`): what `instantiate`
#: carried in (D-1), or a boolean's own;
#: `editor_core::product::sources_of` reads them there, and
#: `Value.body` / `Value.bodies` read them alike so a body read off a
#: value and the same body read by the gather cannot disagree about
#: what was declared over it. An instance of an assembly is the second source (the
#: records its document's census minted, carried across the seam),
#: and `product` is deliberately the third case: it gathers and
#: declares NOTHING, so its body is plain. Those two are
#: the same geometry through two doors, and the suite pins that they
#: answer differently — which is the only way to show from Python
#: that the capture is load-bearing rather than decorative.
#:
#: **One thing the closing measured, and it is a defect the other
#: three rungs could not reach.** Only tier 3′ produces the census
#: arms, and the kernel words three of them out of `Debug` — so the
#: first honest call of this door PANICKED inside the crate's own
#: "never a `Debug` dump" assertion. Filed, not fixed
#: (`work/lib/tier-3-prime-findings-render-through-debug.md`); the
#: raise takes a narrow, single-caller exemption that says why, and
#: the text is pinned so the kernel fix goes red.
#: **G16 is CLOSED and no longer a `gap` id here** (LIB-G16). It held
#: `chamfer_edges` and `Chamfered`, and its own row said what would
#: close it: "the day `Node::Chamfer` lands, binding it is the
#: mechanical LIB-PYBUNDLE shape". `Node::Chamfer` landed at schema
#: v16, `Node.chamfer` binds it, and the two names moved to the
#: dispositions their fillet twins already carry — the kernel verb to
#: `BOUND_AS` (`Node.chamfer` is the Python spelling of the question
#: `chamfer_edges` answers) and the record to `INTERIOR`, where
#: `Filleted` already sits. `BlendKind` joins them as `INTERIOR`:
#: which blend a shared refusal came from IS visible in Python, as the
#: error `kind` tag (`fillet`/`chamfer` and the three
#: `*_selection_*` tags), so the discriminant crosses — just not as a
#: type.
#: **B-CANCEL is CLOSED and no longer a `gap` id here**
#: (LIB-B-CANCEL) — the last of the queued mechanical sweep, and the
#: one whose accounting says the most about what a charter can and
#: cannot see. It held ONE name, `CancelToken`, and
#: closing it moved that one; by the B-FORMAT arithmetic that is the
#: cheap case. It was not, and the reason is the family's own shape.
#:
#: **A door's ARGUMENT crossing is not the same as its ANSWER
#: crossing, and this charter counted only the first.** B-FORMAT was
#: cheap because `fmt_length`'s arguments already had Python
#: spellings; B-CANCEL's argument is a token nobody had to build
#: either — `CancelToken` is an `Arc<AtomicBool>` with two methods.
#: What was missing was the OTHER end: a canceled run answers by
#: being a PARTIAL `Evaluation`, and Python could not ask an
#: `Evaluation` whether it completed. So the family bound its one
#: chartered name and then had to bind the answer that name makes
#: reachable — `Evaluation.canceled` — before the door meant
#: anything. **A charter that names the ARGUMENT of a missing door
#: undercounts by whatever the door ANSWERS with**, which is the
#: general form of the thing B-EXPR-READ found by splitting on
#: audit reach and B-FORMAT found by not needing to.
#:
#: Rust has since split the answer into two types, `Evaluation` and
#: `Underway`; Python keeps the one class, which says of itself that it
#: stopped (`different-shape`: see `Underway`'s entry).
#:
#: The audit-reach check ran first, as it now does on every family,
#: and came back NEGATIVE in the strongest available form:
#: `docs/guide/north-star-audit.md` does not contain the string
#: "cancel" at all. No tour scene interrupts an evaluation, so no
#: audit gap id reaches this door and nothing was filed under another
#: id to reclaim — the census's founding finding in its purest case,
#: and the reason this family was census-owned rather than cited.
#:
#: The positive form is `tests/test_cancellation.py`. Its oracle is
#: the kernel's own contract on a canceled run — full `order()`, the
#: completed prefix, checked between nodes and a family's members —
#: read back through the doors
#: that report it, with the DETERMINISTIC arm (a token canceled
#: before the run starts, so the check before the first node fires)
#: as the pin, and the interruption of a run already under way
#: measured rather than threshold-guarded. What that arm needed was
#: not a kernel change: it was releasing the GIL across the kernel
#: call, because a Python thread that cannot run cannot set a flag.
#: **B-FORMAT is CLOSED and no longer a `gap` id here**
#: (LIB-B-FORMAT). It held three names — `fmt_length`, `fmt_angle`
#: and `FmtQuantityError` — and closing it moved exactly those three,
#: which is worth recording only because the family before it did not:
#: B-EXPR-READ chartered three and moved nine. The difference is not
#: luck, it is that this family's pins were ALREADY BOUND.
#: `fmt_length` needs a canonical value and a `LengthUnit`; Python has
#: had `Length` and the seven unit constants since §L4, so there was
#: nothing to build first and no entry filed under another id to
#: reclaim. A family is cheap when its arguments already cross, and
#: that is the only general thing the two closings say together.
#:
#: `FmtQuantityError` is a top-level name in `pncad.pyi` and needed no
#: `BOUND_AS`; `fmt_length` and `fmt_angle` are `BOUND_AS` METHODS on
#: the quantity they format, for the reason recorded at their entry —
#: the receiver is what makes `Length.format(deg)` unspellable. The
#: positive form is `tests/test_quantities.py`, whose oracle is the
#: EXPRESSION PARSER: `Doc.parse_formula(x.format(u))` evaluates back to
#: `x`'s exact bits, which is the formatter's own headline pin
#: checked against the door it names — something the Rust side cannot
#: do, since `quantity` sits below `editor-core` and its fixture has
#: to transliterate the parser's literal rule by hand.
NOT_BOUND = {
    # --- different-shape ------------------------------------------
    # An operation's output signature: Python reads an output by its
    # port's index (`Doc.output(node, port)`), not by the port record;
    # a signature refusal crosses as `PersistError.inner_variant`
    # `output_signature` and its sentence.
    "OutputFault": SHAPE,
    # A split's half: Python reads a half by its port
    # (`Doc.output(split, 0 | 1)`), and that read is the half's own name
    # table, so the half is never a separate argument.
    "SplitHalf": SHAPE,
    # What each end of a clearance holds as its shape changes: the
    # reshape `DocEdit.set_bound_shape` runs behind its door, whose
    # outcome Python reads back as the claim's bounds.
    "ReshapedEnd": INTERIOR,
    # How a node reads the line it turns about, held by
    # `EditError::AxisLine` to choose the way through its sentence gives;
    # the message says it.
    "LineReader": INTERIOR,
    # The proof a mesh passed the STL writers' door: the read runs behind
    # `Mesh.to_stl_ascii` and `Mesh.to_stl_binary`, so Python never holds
    # one.
    "Bounds": INTERIOR,
    # A selection's definition and its two refusals' faults: Python
    # authors a selection through the node that reads it (`Node.fillet`
    # takes the names) and repairs one through `DocEdit.rebind` with
    # `body=`; an edit door's shape refusal crosses as
    # `EditError.inner_variant` (the row in `BOUND_AS`), and a load's as
    # `PersistError.inner_variant` `selection_shape` / `selection_body`
    # and its sentence. How many names a kind holds is the slot's: a
    # `name_count` fault crosses its count at `EditError.count`.
    "Select": SHAPE,
    "SelectionCount": SHAPE,
    "SelectionBodyFault": SHAPE,
    # A saved loft's section ids no door would write: a load's refusal,
    # crossing as `PersistError.inner_variant` `section_ids` and its
    # sentence (which carries the regenerate recourse for a file from
    # before sections were minted); no Python door writes a save's ids.
    "SectionIdBreak": SHAPE,
    # The same for the ids of its match's struts.
    "StrutIdBreak": SHAPE,
    "OutputPort": SHAPE,
    "PortKind": SHAPE,
    # An operand's address and what it admits: Python names a refused
    # operand by the words `EditError.slot`, `.index` and `.expected`
    # carry, and writes one as a `NodeId` or a `Var` argument.
    "SlotKind": SHAPE,
    "OperandSlot": SHAPE,
    # A slot's dimension as its document answers it: Python reads it off
    # a refusal, as `EditError.expected` beside `.found`.
    "SlotDimension": SHAPE,
    # A union's or an intersect's members argument: Python writes it as
    # a sequence of operands or as one family read (`Node.union`'s
    # `members`), and the kernel's two arms are those two shapes.
    "Bodies": SHAPE,
    # One entry of a spelled list: a read, or a splice `…xs less xs[k]`
    # of a yield. Python spells a list's entries as operands, a family
    # whole as `Node.union(xs)`, and a splice as `xs.less(k)`
    # (`SplicedRead`).
    "Spell": SHAPE,
    # Why a list cannot leave a member out: `EvaluationError.kind` says
    # `member_left_out`, and the message says which of the two it is.
    "LeftOutFault": SHAPE,
    # A read at a body seat: Python writes a plain one as a `NodeId` or
    # a `Var` and an indexed one as `op[i]` (`IndexedRead`).
    "BodyRead": SHAPE,
    # A read at any seat, whole, which the slot door writes: Python hands
    # `DocEdit.set_param` what the node's constructor takes there, a
    # `RoleRead` or `op[i]` where it reads a part.
    "SeatRead": SHAPE,
    # The kernel's operator choice: Python picks the node instead —
    # `Node.union`, `Node.intersect`, `Node.subtract` — so there is no
    # operator value to pass.
    "BooleanOp": SHAPE,
    # What the slot door writes: Python hands `DocEdit.set_param` a
    # formula, a value or a read, and the slot's word says which the
    # kernel lowers it to.
    "SlotValue": SHAPE,
    # A pose value's subgroup, its family, and the trait that answers
    # it, which the mate solve folds and the bundle rule meets: Python
    # holds no pose value to ask it of, and an over-constrained
    # bundle's refusal crosses as the count of freedoms it leaves
    # (`MateFault.free`).
    "Subgroup": SHAPE,
    "SubgroupFamily": SHAPE,
    "PoseSymmetry": SHAPE,
    # The free-or-defined half of `VarDef`, which a declaration writes:
    # Python declares through `VarDecl`.
    "WrittenDef": SHAPE,
    # An entry of an edit's fresh table: Python writes a formula's
    # quantities at the slot and mints no table, and a variable two
    # slots share is a `Var` it names first (`DocEdit.rename_var`).
    "FreshEntry": SHAPE,
    "Uncarried": SHAPE,
    "NamedUncarried": SHAPE,
    "Affine3": SHAPE,
    "Applied": SHAPE,
    "Axis3": SHAPE,
    "AsciiOptions": SHAPE,
    "BinaryHeader": SHAPE,
    "BinaryOptions": SHAPE,
    "BlendRefusal": SHAPE,
    "CONTACT_RECOURSE": SHAPE,
    "CurveKindSet": SHAPE,
    "Dimension": SHAPE,
    # The sealed trait over the slot forms (`Formula`, `Expr`): a
    # type-level fact with no value to hold, and the reason a fault's
    # `why` (`Unlowered`) rides `EvalError.variant` rather than a class.
    "Slot": SHAPE,
    "Unlowered": SHAPE,
    # The one tree both forms share, and its leaf sets: Rust's generic
    # spelling of what Python holds as two classes, `Formula` and `Expr`.
    "AuthoredLeaf": SHAPE,
    "ExprTree": SHAPE,
    "LeafSet": SHAPE,
    # What a formula's leaves hold, which Rust names so a reader can
    # say it: a Python caller reads a lone one's value and unit off
    # `Formula.literal_value` and `Formula.text`, and builds a constant
    # with `Formula.ratio`.
    "Quantity": SHAPE,
    "Ratio": SHAPE,
    "StoredLeaf": SHAPE,
    # How a sentence names a node. Python reads a node's sentence inside
    # the error a door raises, already spoken; its machine spelling is
    # `NodeId`'s and `StepId`'s repr, which prints the full id
    # (`FullId`); and its kind word is `Doc.node_kind`, the snake_case
    # vocabulary `src/node_kind.rs` keeps apart from the chrome's noun.
    # A spoken name is the same: its sentence rides inside the error,
    # and its machine spelling is the opaque name text. The speaker a
    # refusal holding bare ids is said by is the binding's own business:
    # each door's message is spoken from the evaluated document, and a
    # `MateFault` an edit door refused carries the nodes it kept.
    "FullId": SHAPE,
    # The pair an id is: Python reads it whole through the same repr,
    # and orders nothing by it.
    "MintId": SHAPE,
    # The words a button says each of an overlap's faces by, told apart: a
    # window's labels. Python reads the faces themselves, each by its copy
    # and its name (`InterferenceFinding.faces`).
    "faces_apart": SHAPE,
    "HeldNodes": SHAPE,
    "held_by": SHAPE,
    # Whose ids a name is in, from the node it was read at, and what a
    # sentence keeps to go on saying it: the speaker's own reading, which
    # every spoken message has made already.
    "held_within": SHAPE,
    "SiteSpeaker": SHAPE,
    # The name tables a speaker says names within: the binding speaks
    # each door's message itself, so the table it scopes by is its own.
    "NameTables": SHAPE,
    "Said": SHAPE,
    "Say": SHAPE,
    "Speaker": SHAPE,
    "spoken_by": SHAPE,
    "spoken_within": SHAPE,
    "SpokenName": SHAPE,
    "SpokenNode": SHAPE,
    # A variable as a refusal speaks it: its name, or its tag where it
    # has none. Python reads a refusal's variable as the name its
    # message and payload carry.
    "SpokenVar": SHAPE,
    # A space as a refusal speaks it: the world, its name, or the node
    # whose space it is. Python reads a refusal's spaces in its message.
    "SpokenSpace": SHAPE,
    # A sentence as a value: its words and mentions, and the pieces a
    # door writes it from. Python reads a
    # refusal's sentence as the message text, each mention spelled; a
    # mention's node rides as the payload's `NodeId`.
    "Mention": SHAPE,
    "Mentioned": SHAPE,
    # A thing a sentence says only by its tag (an absent node, an
    # unnamed space, a carry's read): Python reads it in the message
    # text, spelled by its tag.
    "ByTag": SHAPE,
    "Put": SHAPE,
    "Run": SHAPE,
    "SaidName": SHAPE,
    "SaidNode": SHAPE,
    "SaidVar": SHAPE,
    "Sentence": SHAPE,
    # A sentence's told run: Python reads it in the message text, told
    # in metres and radians as every refusal's text is.
    "ToldText": SHAPE,
    # A report as lines of sentences: Python takes its text.
    "Lines": SHAPE,
    "say": SHAPE,
    "sentence": SHAPE,
    "display_said": SHAPE,
    # A load refusal said by the document the file spells: Python's
    # `load` raises `PersistError`, whose message and payload carry the
    # refusal, its nodes riding the payload as `NodeId`s.
    "load_refusal_said": SHAPE,
    "node_text": SHAPE,
    "var_text": SHAPE,
    "CharId": f"{GAP}: B-TEXT the identity of one character of a text",
    "File": f"{GAP}: B-TEXT a font file that a document holds",
    "FileHash": f"{GAP}: B-TEXT the name of a font file",
    "Font": f"{GAP}: B-TEXT a font: its file and its reader",
    "ReaderId": f"{GAP}: B-TEXT the version of the font reader",
    "Text": f"{GAP}: B-TEXT a string and the identities of its characters",
    "TextDecl": f"{GAP}: B-TEXT a text as an edit writes it",
    "VarDef": f"{GAP}: B-VAR-ID a variable's minted identity",
    "VarRef": f"{GAP}: B-VAR-ID a variable's minted identity",
    "node_kind_noun": SHAPE,
    # A direction refusal before it is spelled as a node error: which
    # vector the kernel's direction door refused and what it said. It
    # crosses as the node error it spells, a tag on
    # `EvaluationError.kind` — the same flattening the `UnitVec3`
    # bullet's `UnitVec3Error` records, one level in.
    "DirectionRefusal": SHAPE,
    # A path sweep's refusal (`NodeErrorKind::PathSweep`'s payload): a
    # cusp, a corner, or the kernel's chain sweep refusing. It crosses as
    # the node error it is carried in, the tag `path_sweep` on
    # `EvaluationError.kind` with its arm on `inner_kind`, the leg or
    # corner it names on `EvaluationError.place` (`PathPlace`), and its
    # prose the failure's own `str()`.
    "PathSweepRefusal": SHAPE,
    # A screw sweep's refusal (`NodeErrorKind::ScrewSweep`'s payload): the
    # kernel's, and the piece of the section each segment it names is. It
    # crosses as a path sweep's does, the tag `screw_sweep` and its arm on
    # `inner_kind`, the pieces in its prose.
    "ScrewSweepRefusal": SHAPE,
    # `NodeErrorKind::LoftStrut`'s and `Skin`'s payloads: the fault crosses
    # as `EvaluationError.inner_kind`, and which section, strut and piece in
    # the failure's own `str()`.
    "StrutFault": SHAPE,
    "SkinSection": SHAPE,
    # `SnapshotError::InputList`'s payload: which of a node's own list
    # or designation rules a file broke. It crosses as its carrier does,
    # `PersistError.inner_variant == "input_list"` with the sentence in
    # the message; the snapshot refusal's payload is the snapshot door's
    # surface, as the `SnapshotError` row above says.
    "ListFault": SHAPE,
    # `EditError::UnknownVar`'s second field: WHICH of the two
    # carry-forward doors was refused. It is `DirectionRefusal`'s row
    # one carrier over, and flattened for a reason of its own: a Python
    # caller holds the edit it just submitted, so `set_var_value`
    # versus `set_var_unit` is answered by the call site together
    # with the `unknown_var` tag. The field exists so the
    # RUST sentence can name the door rather than say "a carry-forward
    # edit" and leave a reader to work out which.
    "CarryForwardDoor": SHAPE,
    # `FreeVar::with_display_unit`'s `Err`: which of the two reasons a
    # notation cannot be written. It is flattened because no Python
    # door answers in it — the binding's notation edit goes through
    # `Doc.apply`, where the kernel has already mapped these two to
    # `var_count_has_no_unit` and `var_unit_mismatch`, and
    # those are the words a caller branches on.
    "DisplayUnitRefusal": SHAPE,
    # `FreeVar::with_distribution`'s `Err`, flattened for
    # `DisplayUnitRefusal`'s reason: no Python door answers in it. The
    # binding's annotation edit goes through `Doc.apply`, where the
    # kernel has already mapped these to
    # `var_count_has_no_distribution` and to the distribution
    # fault's own tags, and those are the words a caller branches on.
    "DistributionRefusal": SHAPE,
    # `FreeVar::first_non_finite`'s answer: WHICH float of a
    # continuous parameter is not a number — the nominal, or the
    # offset `DistributionField` names. It is `DistributionRefusal`'s
    # row one concept over and flattened for its reason: no Python
    # door answers in it. Both refusals that carry it cross as their
    # own tags (`non_finite_var`, `PersistError.site`'s
    # sentence), and those are the words a caller branches on.
    "DocParamField": SHAPE,
    "EdgeKey": SHAPE,
    "EditRecord": SHAPE,
    # Python's document keeps no edit log and a save file holds none,
    # so the replay door has no Python shape to bind.
    "apply_replayed": SHAPE,
    # A stranded name's carrier: Python reads which store holds the name
    # off the `Maintenance` row's own variant (`Strand` is a payload's,
    # `StrandedSelection` a selection's, `StrandedAppearance` the
    # appearance store's), so the carrier is never a separate value.
    "NameCarrier": SHAPE,
    "Site": f"{GAP}: B-SITE where a node failure stands, and which combine run refused",
    "SiteEntry": f"{GAP}: B-SITE one entity a node failure cites",
    "SiteName": f"{GAP}: B-SITE a cited entity's stable name, or why it has none",
    "SiteOperand": f"{GAP}: B-SITE the operand a cited entity lies in",
    "NotNamed": f"{GAP}: B-SITE why a cited entity has no name",
    "NaryAt": f"{GAP}: B-SITE which of a combine's runs refused, by member places",
    "SiteOn": f"{GAP}: B-SITE the body a cited entity lies in",
    "Failure": f"{GAP}: B-FAILURE a node's failure as one value",
    "DECLARE_A_CUSP": f"{GAP}: B-FAILURE the words of the act a cusp failure offers",
    "FailureLever": f"{GAP}: B-FAILURE what a failure offers to change, resolved to the document",
    "WrittenUnits": f"{GAP}: B-FAILURE the units a failure is told in, as its author wrote them",
    "failure_notation": f"{GAP}: B-FAILURE the unit rule that chooses them",
    "OperandRead": f"{GAP}: B-READS one read a node's operand seat makes, and the node it reaches",
    "ReadIndex": f"{GAP}: B-READS the whole document's reads and read-by, built in one walk",
    "Copied": f"{GAP}: B-READS the operation output, or the piece, a placement copies",
    "CopyOf": f"{GAP}: B-READS a placement by what it copies, and which of its copies it is",
    "CopyIndex": f"{GAP}: B-READS every placement by what it copies",
    "SpaceOf": f"{GAP}: B-READS what stands in a space, and which of those that read alike it is",
    "SpaceIndex": f"{GAP}: B-READS every space by what stands in it",
    "MaintenanceNet": f"{GAP}: B-MAINT-NET the net of a sequence of edits' maintenance rows",
    "Recording": f"{GAP}: B-MAINT-NET the net of a sequence of edits' maintenance rows",
    "Recorded": f"{GAP}: B-MAINT-NET the net of a sequence of edits' maintenance rows",
    "EvalOptions": SHAPE,
    # The run that stopped, and its words. Rust hands back one of two
    # types, and Python one class: `Evaluation.canceled` and
    # `Evaluation.exhausted` are `Halted`'s two arms, and a method that
    # reads a node the run owes raises `node_not_evaluated`, which is
    # `Owed`'s arm for a run that stopped and, with a standing's own,
    # `NotStanding`'s. The other arms are of a run that goes on, which
    # `evaluate_seen` keeps in a `RunWatch` and Python never holds:
    # `evaluate` answers at the run's end, and every answer is there.
    "evaluate_seen": SHAPE,
    "RunWatch": SHAPE,
    # Runs that overlap, and are served from one another's results: what a
    # window does between edits. Python hands `evaluate` the run before as
    # `prior=`, and waits for each.
    "evaluate_kept": SHAPE,
    "KeptResults": SHAPE,
    "RunOf": SHAPE,
    "Underway": SHAPE,
    "Halted": SHAPE,
    "Owed": SHAPE,
    "NotStanding": SHAPE,
    # What `evaluate`'s `prior=` takes: here, an `Evaluation` of either
    # kind.
    "PriorRun": SHAPE,
    "EdgeTurnSet": SHAPE,
    "FaceKey": SHAPE,
    "ImportOptions": SHAPE,
    "InterrogateError": SHAPE,
    "LeanSet": SHAPE,
    "LeanUnread": SHAPE,
    "OffsetIs": SHAPE,
    "OffsetUnread": SHAPE,
    "LineTarget": SHAPE,
    # The fourth arena key, joining the three above it in the same
    # bullet and for their reason: a validation refusal names a ring
    # beside its face, and Python holds neither.
    "LoopKey": SHAPE,
    # The two type-erased sums OVER those keys — "any entity" and "any
    # geometry", the form a refusal reports a site in. Same family as
    # the keys themselves and for exactly their reason: a Python
    # caller holds opaque NAME text and never a key, so a sum over
    # keys has nothing to project either. What the sums' arms say
    # DOES reach Python, at the one door where the arm is the answer
    # rather than the site: `ValidationFinding.entity_kind` is which
    # KIND of carrier a census refusal's entity subject is. It projects
    # the discriminant and not the key, which is why this row
    # does not move: the sum is still a sum over things Python cannot
    # hold.
    "EntityId": SHAPE,
    "GeomRef": SHAPE,
    "Mat3": SHAPE,
    "MassPropsError": SHAPE,
    # A volume and an area at one scalar, the type of the two sums that a
    # `MassProperties` holds (`MassProperties::closed` in
    # `MEMBERS_NOT_BOUND`): Python reads their report.
    "Mass": SHAPE,
    # A certificate's bracket, which a Python caller never holds: the
    # certificate crosses only as the door that measures through it.
    "VolumeEnclosure": SHAPE,
    # WHAT THE CLASSIFIER SAW, curated at the prelude beside the
    # `Indeterminate` that holds it — and a discriminant that crosses
    # as WHICH ATTRIBUTE IS SET rather than as a word.
    #
    # THE MEASUREMENT. The frame constructors' degenerate arm carries
    # an `Option<Indeterminate>` and the binding forks on this type's
    # three arms to publish it: `margin` for a value,
    # `margin_low`/`margin_high` for an enclosure, and neither for a
    # poisoned margin, in every case beside the band's `zero` and
    # `escalate`. So all three arms reach a Python caller and each is
    # distinguishable from the other two — which is what makes the
    # carriage a carriage — but the shape they arrive in is the
    # attribute set of the refusal, not a tag on it. A `margin_diag`
    # word beside them would publish one fact twice, the
    # `frame_error_tag` rule at the arm one rung up.
    "MarginDiag": SHAPE,
    # The same three arms, named as the margin's kind with no number
    # (`MarginDiag::kind`): the attribute set above IS that kind in
    # Python, so it crosses the same way and is not a second word.
    "MarginKind": SHAPE,
    # The attribution walk's verdict, and the door that answers it.
    # Same family as `RolePath`/`RoleSeg` and for their reason: it
    # reads the INSIDE of a name, which nothing user-side may read.
    "NameOrigin": SHAPE,
    # The handle a role segment holds its argument name by — sharing
    # plus an order cache, both of them facts about how the kernel
    # STORES a name rather than about what a name is. Same family as
    # `RolePath`/`RoleSeg` and for their reason: it is the inside of a
    # name, and a Python caller holds a name as opaque TEXT. Anything
    # it appears in reaches Python as the name it wraps.
    "NameRef": SHAPE,
    # Why a name's text did not read: crosses as the `ValueError` a
    # name's text refuses with, its words and place in the message.
    "NameTextError": SHAPE,
    "NodeError": SHAPE,
    # What stands for a node that built, a value or a family
    # (`Evaluation::stand`): Python reads a node through
    # `Evaluation.value`, which answers a value or a family's bodies and
    # members, never as a result shape of its own.
    "Stand": SHAPE,
    # A family of members, which is no one value (`Stand::Family`),
    # and the family of bodies a port of it yields, one place per member
    # (`FamilyResult::bodies`): Python reads a family through a variable's
    # bodies and members, never as a result shape of its own.
    "FamilyResult": SHAPE,
    "FamilyBodies": SHAPE,
    "FamilyPlace": SHAPE,
    # The display-unit CODE a `FreeVar` carries. A one-byte index into
    # the unit table has no Python spelling and should not get one: a
    # notation reaches Python as its SYMBOL, which is what
    # `FreeVar.__repr__` prints.
    "UnitSym": SHAPE,
    "PartialPath": SHAPE,
    # The fillet refusal envelope's entry types. A Python caller reads
    # the same content off `PathError.corners` — one `(x, y, reason)`
    # row per refusing corner, the reason its stable tag — so the Rust
    # enums have no Python spelling of their own.
    #
    # `NoCornerReason` is new to the curated lists and joins them
    # rather than arriving as a gap, because its two arms are already
    # IN those rows: `corner_reason_tag` matches the no-tangent-circle
    # arm one level in, so a corner refuses as `offset_carriers_
    # disjoint` or `no_corner_side_candidate` and never as the arm
    # name alone. It is curated at the prelude for the pair it closes
    # there — the fillet constructor's no-corner reason beside the
    # lattice door's `PathNoCornerReason`, which was carried on its
    # own — and its Python half was never the gap.
    "CornerReason": SHAPE,
    "CornerRefusal": SHAPE,
    "CornerWindow": SHAPE,
    "NoCornerReason": SHAPE,
    "PathNoCornerReason": SHAPE,
    "Point2": SHAPE,
    "Point3": SHAPE,
    "ProfileDoc": SHAPE,
    "REGENERATE_RECOURSE": SHAPE,
    # A refusal's rendering machinery: Python reads a refusal through
    # `str()`, and the stripped sentence is what a Rust carrier renders
    # inside its own. The phrase is read in that text.
    "Labelled": SHAPE,
    "LabelledBy": SHAPE,
    "Labels": SHAPE,
    "PASS_A_RESOLVER": SHAPE,
    # The one recourse of a run out of its member budget: read in the
    # message of every refusal that states it (`Evaluation.exhausted`'s
    # runs, and each door's `stopped` arm).
    "RAISE_THE_MEMBER_BUDGET": SHAPE,
    "Recourse": SHAPE,
    "Staged": SHAPE,
    "Real": SHAPE,
    "RecordedNotation": f"{GAP}: B-PATH-NOTATION the notation a recorded path leg was authored in",
    "RecordedProgramError": SHAPE,
    "ResolveFailure": SHAPE,
    "RevolveAxis": SHAPE,
    "RolePath": SHAPE,
    "RoleSeg": SHAPE,
    "RunLine": SHAPE,
    # The names their readings are decided under.
    "AssertionRead": SHAPE,
    "SelectionRead": SHAPE,
    # A crossing's sense: a field of a `RoleSeg`, the inside of a name,
    # for `RoleSeg`'s reason.
    "Sense": SHAPE,
    # Which way a loft's edge turns at the vertex that ends it: a role
    # segment's payload, read as the segment's kind (`SegTag.Turn`).
    "EdgeTurnTo": SHAPE,
    "Side": SHAPE,
    # Where a name door reads a table: a node at its one output or a
    # read, which Python spells as the `NodeId | Var` argument itself.
    "At": SHAPE,
    "SolidName": SHAPE,
    "SplitSide": SHAPE,
    "StableName": SHAPE,
    "StepExportError": SHAPE,
    "StepOptions": SHAPE,
    "SurfaceKindSet": SHAPE,
    "TurnUnread": SHAPE,
    "TagPat": SHAPE,
    # `arc_onto`'s target trait, absorbed into the verb as
    # `LineTarget` is.
    "OntoTarget": SHAPE,
    "Tol": SHAPE,
    "Tolerance": SHAPE,
    "Vec2": SHAPE,
    "Vec3": SHAPE,
    "VertexKey": SHAPE,
    "attribute": SHAPE,
    # A name's leaf role in words. Python holds a name as its opaque
    # text, and the words ride inside every sentence that names one —
    # each door's refusal, spoken from the document it evaluated — so
    # no value of the renderer's crosses.
    "LeafRole": SHAPE,
    "leaf_role": SHAPE,
    "role_leaf": SHAPE,
    # A resolve refusal said about a reference its sentence already
    # names (a node's slot, a pane's "this face"). Python's resolve
    # door has no such sentence: it raises the bare refusal, which says
    # the name once, in full.
    "AboutReference": SHAPE,
    # What an edit took from a name it stranded. A maintenance row's
    # message says it, and the row's `name` is the name it took it
    # from.
    "Took": SHAPE,
    "bulge_from_center": SHAPE,
    "bulge_from_via": SHAPE,
    # A cone-delete is composed caller-side in Python: the bound door
    # is `Doc.apply` over one `DocEdit.delete_node` at a time, and the
    # order this answers is what a chrome needs to state a cost before
    # the click.
    "cascade_delete_order": SHAPE,
    # The loop refusal a pick foretells before the write that answers it
    # exists: the viewer's Draw on pick of a face, whose chart is read at
    # the commit. Python has the write in hand and asks the door itself,
    # `Doc.apply`, which refuses the same loop in the same words.
    "reading_refusal": INTERIOR,
    "p2": SHAPE,
    "p3": SHAPE,
    # The kernel query seat (`topo::query`): its doors answer over a
    # `Body` and arena keys — the vocabulary the curation keeps
    # unnameable in Python (see `EdgeKey`/`FaceKey` above). The Python
    # spelling of the same questions is the document door:
    # `Evaluation.select_where` with `GeomPred.curve_kind` /
    # `GeomPred.surface_kind` / `GeomPred.adjacent_kinds`, and the
    # `Evaluation.all_edges`/`all_faces` materializers.
    "query": SHAPE,
    # The kernel's coincidence record (`topo::coincidence`): rows keyed
    # by arena keys, which Python does not name. Its two words cross as
    # `Coincidence.relation` and `Coincidence.site`, read off the
    # document's named rows.
    "coincidence": SHAPE,
    "real": SHAPE,
    # The loops-only resolution door the sketch frame created: a caller
    # with loops in hand and no document — a form previewing what it is
    # about to author — asks it rather than inventing a plane node. No
    # Python door has that shape: `Node.profile` always has a document
    # to name a frame in, so there is nothing here Python cannot say.
    "resolve_loops": INTERIOR,
    # Its twin for loops as WRITTEN, each argument lowered into a
    # scratch document's variables — the viewer's sketch preview, for
    # the same reason, and its fault.
    "resolve_written_loops": INTERIOR,
    "WrittenLoopFault": INTERIOR,
    # What a failed profile wrote, kept beside its refusal
    # (`Evaluation::written`): the loops the viewer draws in the
    # failed profile's place, and the places on them its refusal
    # names. A drawing's input; Python reads the refusal itself
    # (`NodeError`), whose words name the same places.
    "WrittenLoop": INTERIOR,
    "WrittenLoops": INTERIOR,
    "WrittenPlace": INTERIOR,
    # What `resolve_loops` answers: the kernel's loops beside the map
    # from each kernel loop and step to the written one. The map is also
    # what the step-edges door reads its records through, so it, its
    # per-loop entry and its constructor's refusal are that door's gap.
    "ResolvedProgram": INTERIOR,
    "WrittenAt": f"{GAP}: B-STEP-SEGMENTS the map from kernel to written "
    "steps that door reads its records through",
    "LoopWrittenAt": f"{GAP}: B-STEP-SEGMENTS one kernel loop's entry in that map",
    "WrittenAtFault": f"{GAP}: B-STEP-SEGMENTS the refusal of a map built by hand",
    # The face's chart read before anything is drawn there, and the
    # orientation it writes nearest the face with why none reads: the
    # viewer's trace preview, for the same reason. A chart seats only a
    # profile's frame (`face_chart_unseated` anywhere else), and
    # `Doc.draw_on_face` writes it, with the nearest orientation where
    # `orient=None`; a face that reads no orientation is the chart's own
    # refusal at `evaluate`.
    "chart_on_face": INTERIOR,
    "nearest_to_face": INTERIOR,
    "FaceUnread": INTERIOR,
    # Where an extrude's far end stands from its profile, which the
    # viewer draws a leaning extrude's line along: Python reads the body.
    "extrude_translation": INTERIOR,
    # Whether one key of a family covers another: a list's entry in Python
    # is written by its keys, and what it lists is read off the body.
    "key_covers": INTERIOR,
    "v2": SHAPE,
    "v3": SHAPE,
    "write_step": SHAPE,
    # --- behind-a-door --------------------------------------------
    "Band": INTERIOR,
    # The macro a Rust program declares its own decisions with, to hand a
    # deciding door. Each door Python calls declares the one it asks
    # (`Settle`'s constructors: `pncad_py::PyMeasureRead`).
    "decisions": INTERIOR,
    "BlendKind": INTERIOR,
    # The blend refusal's payload vocabulary, curated at LIB-CUR4 so a
    # prelude-carried `BlendError` is matchable THROUGH the prelude.
    # `INTERIOR` by the rule the CUR4 cases settle: **a payload's
    # category follows what its CARRIER does at the crossing.**
    # `BlendError` projects no arms at all —
    # `node_error_tag` reads the VERB, so the whole refusal arrives as
    # one `fillet`/`chamfer` tag plus the kernel's `Display` prose — so
    # there is no tag to split, none to pin, and nothing for a Python
    # caller to branch on. Not a `gap:` either: the debt is the blend
    # door being unprojected, which is #1479's row and not a missing
    # binding for these types. `BlendDecision` (`Escalated`'s decision)
    # joined them on the same terms, and so did `Breach`
    # (`BodyNotIntact`'s cause).
    "BlendDecision": INTERIOR,
    "BlendSite": INTERIOR,
    "Breach": INTERIOR,
    # The boolean doors' operand type: the evaluator finishes each
    # operand at the boolean seat, so Python hands it no body to finish.
    # The import report holds the imported one and measures through it
    # (`ImportReport.measure`), never handing it out apart from the report.
    "AtRestBody": INTERIOR,
    "BooleanBody": INTERIOR,
    "BooleanResult": INTERIOR,
    "BooleanResultKind": INTERIOR,
    "BooleanValue": INTERIOR,
    # A path node's value, its chain and each leg's piece: Python reads
    # the body that a sweep along it, or around with it, makes.
    "PathValue": INTERIOR,
    # The instantiation seam's bookkeeping. `Route` is what a carried
    # row says it came by, which Python reads as `of` and `via` without
    # holding the type. `CarriedFindings` is the evaluation VALUE
    # channel's bundle, behind `Product` and `NodeValue`, both interior,
    # and `CarriedCoincidenceRows` the unproven rows in it, which a
    # report's door judges and Python reads only as judged.
    "CarriedFindings": INTERIOR,
    "CarriedCoincidenceRows": INTERIOR,
    # The part's document a carried row is of: Python reads it as the
    # document a carried finding is spoken over (`CarriedCoincidence.finding`).
    "PinnedDoc": INTERIOR,
    "Route": INTERIOR,
    # One hop of a `Route`: the instance and the document holding it.
    "RouteHop": INTERIOR,
    # The answers of `Doc::expr_reach` and `Doc::member_envs` (D10
    # `[repetition]`), the reads a reader that evaluates an expression
    # itself makes. Python evaluates through `evaluate`, which makes both
    # reads inside: the members they list cross as `Value.members` (each
    # member's index values beside its value), two unrelated indices as
    # the `two_binders` tag, and a member's `env` is a `VarEnv`,
    # itself behind a door.
    "Reached": INTERIOR,
    "MemberEnv": INTERIOR,
    "KeptMember": INTERIOR,
    # A document's binders read once (D10 `[repetition]`), the memo a
    # pass that spells many list entries reads (`Binders::spell`): no
    # value a Python caller holds.
    "Binders": INTERIOR,
    "Chamfered": INTERIOR,
    "ContactRecords": INTERIOR,
    # What a contact record cites (D1 (ii)): its `ContactRecords`
    # carrier is interior, so the citation rides behind the same door.
    # `CitedInput` names the inputs a `NodeValue`'s and a `Product`'s
    # records cite, both interior.
    "Backing": INTERIOR,
    "Cited": INTERIOR,
    "Cites": INTERIOR,
    "CitedInput": INTERIOR,
    # The contact vocabulary's fourth quarter, curated beside the
    # three that were already here. `INTERIOR` by the carrier rule,
    # measured one rung DOWN from where its carrier now crosses: it is
    # `CensusContact::ConformalPatch`'s and `FaceFaceTangent`'s payload,
    # and `CensusContact` itself reaches Python as
    # `ValidationFinding.contact_kind` — `conformal_patch` or
    # `face_face_tangent`, the word — while what that arm CARRIES stays
    # behind it. The finding is a contact pair, and projecting it
    # would be projecting a payload's payload; the discriminant is what
    # a curated list owes and it crosses. `ContactPair` — this type's
    # field — sits at `INTERIOR` beside it, which is the sibling test
    # the `CensusContact` entry names. `GlueClass` is `ContactPair`'s class, behind the same
    # door.
    "ContactFinding": INTERIOR,
    "ContactRefusal": INTERIOR,
    # `ContactRefusal::NotCertifiable`'s reaches (PR 7124): the same
    # payload, behind the same door.
    "ContactReach": INTERIOR,
    # THE PROFILE REFUSALS' PAYLOAD VOCABULARY, curated at the prelude
    # so a prelude-carried `ProfileError`, `CornerReason` or
    # `PathError` is matchable THROUGH the prelude rather than only
    # nameable one module hop away.
    #
    # `INTERIOR` by the carrier rule, and the measurement is that both
    # carriers cross as words with their FIELDS left behind.
    # `ProfileError` reaches Python at `EvaluationError.inner_kind` —
    # `non_simple`, `escalated`, one word per arm — so which contact
    # two segments made, which stage escalated and which segment it
    # was are in the kernel's prose and nowhere else. `PathError`
    # reaches it with a `corners` list, and that list carries the
    # corner's point and its reason word: the anchor arm flattens to
    # `anchor_outside_trimmed_extent`, so the side and its carrier
    # kind — and with the carrier kind, whether the setback beside it
    # is a distance or an arc length — do not cross either.
    #
    # Not a `gap:`, for the reason the blend four are not: the debt is
    # a door projecting its arms' FIELDS, which is
    # `work/bind/a-python-path-error-carries-no-step-for-a-deferred-refusal.md`'s
    # (it names the `path` door), and not a missing
    # binding for these five types. `ArcCheck` is the sixth, on the
    # same footing: `InconsistentArc`'s payload, crossing as the word
    # `inconsistent_arc` with its check left behind. `Gate`,
    # `EscalatedAt` and `ArcRead` are the same footing: the escalation
    # arms' gate and site, and the read-back arms' read, crossing as
    # the arm's word with the field left behind.
    "ArcCheck": INTERIOR,
    "ArcRead": INTERIOR,
    "ContactKind": INTERIOR,
    "EscalatedAt": INTERIOR,
    "EscalationSite": INTERIOR,
    "Gate": INTERIOR,
    "FilletLeg": INTERIOR,
    "FilletLegCarrier": INTERIOR,
    "SegmentRef": INTERIOR,
    # `PathNoCornerReason::TurnWithinTolerance`'s and the junction and
    # seam turn refusals' payload, and its lever kind: Python carries
    # those refusals by tag and sentence (`no_corner_for_fillet`,
    # `junction_turn_within_tolerance`, `seam_turn_within_tolerance`),
    # so their payload does not cross either.
    "LeveredTurn": INTERIOR,
    "TurnLever": INTERIOR,
    # `PathError::DepartureOffDirection`'s, on the same footing: it
    # crosses as `departure_off_direction` and its sentence, whose way
    # out says what bound the direction.
    "DirectionBoundBy": INTERIOR,
    "ContentBits": INTERIOR,
    # `BlendError::ConvexitySignFlip`'s payload, and part of the
    # run-out's odd edge (`OddEdge`).
    "Convexity": INTERIOR,
    "Curve3": INTERIOR,
    "ContactPair": INTERIOR,
    "GlueClass": INTERIOR,
    "DuplicateName": INTERIOR,
    "EntityNamed": INTERIOR,
    "KindMismatch": INTERIOR,
    "SeatingRefusal": INTERIOR,
    "ShortTie": INTERIOR,
    # What an edge's locus IS, read back off a certified carrier.
    # Python holds an opaque `Body` handle and no door on it answers a
    # description, so nothing here is a thing Python can read.
    #
    # `MappedCurve` — the `Scaffold` arm's payload — is not a curated
    # name and so not an entry here; the argument for stopping at that
    # rung is written where this type is carried, in `prelude.rs`
    # group 4, and it is an argument about the ARM rather than about
    # the crossing: the scaffolding door is fenced to construction and
    # tier 3 refuses it at rest.
    "EdgeDescription": INTERIOR,
    # `EdgeDescription::Intersection`'s selector and its structural form:
    # read back off a description, which no door hands to Python.
    "CurveSelector": INTERIOR,
    "Structural": INTERIOR,
    "Extruded": INTERIOR,
    # `Extruded::walls` / `Revolved::bands` elements — one swept wall
    # per run of profile pieces. Behind the same door as their carriers:
    # Python speaks the document layer and reads a wall by its NAME.
    "SideWall": INTERIOR,
    "BandWall": INTERIOR,
    # `Revolved::cavities` elements and their key (`CavityOrigin`, also
    # `RevolveError::VoidInsertion`'s subject): behind the same door as
    # `Revolved`. A refusal crosses as its tag, and the document layer
    # answers a body, not its shells.
    "Cavity": INTERIOR,
    "CavityOrigin": INTERIOR,
    # The run a swept wall's role segment holds. Python never builds a
    # name from parts: a run wall's name is the opaque text `select`
    # answers, and the one-piece run is what `band(node, piece)` spells.
    "PieceRun": SHAPE,
    # The mark an instance puts on a part's name, which only builds a name
    # from parts: Python asks `select` with an `OfPart` pattern instead.
    "PlacedPart": SHAPE,
    # What one section gives a loft wall: a part of `RoleSeg::LoftWall`.
    "LoftRim": SHAPE,
    # What a wrapped loft's strut faces as, and where a part between two
    # struts ends: parts of `RoleSeg::AtFacing` and `RoleSeg::Between`.
    "LoftFacing": SHAPE,
    "PartEnd": SHAPE,
    # The pick index's memo across pictures (PERF-5): a cache handle
    # the viewer's index worker owns, threaded through
    # `NodePick::build_with`. Python reaches the pick vocabulary through
    # `NodePick`/`pick_face`, which answer the same either way; what
    # the memo changes is the cost, not the answer.
    "PickMemo": INTERIOR,
    "Extrusion": INTERIOR,
    "FilletLegShape": INTERIOR,
    "Filleted": INTERIOR,
    "Lofted": INTERIOR,
    # `Lofted::one_wall_junctions`' reason: behind the same door as
    # `Lofted`, a record of the loft's descriptions no door hands to
    # Python.
    "OneWall": INTERIOR,
    # The element of `Lofted::seam_edges`, behind the same door.
    "Seam": INTERIOR,
    "LoopProgram": INTERIOR,
    "LoopEntry": INTERIOR,
    # One argument of a loop, and the walk that lists them: Python
    # addresses an argument by its slot's word and never holds a program.
    "ArgRow": INTERIOR,
    "SlotPayload": INTERIOR,
    # A loop of the face a profile is drawn on, and which one a refusal
    # says it is. No Python door writes one yet
    # (`work/pydoor/a-faces-loop-has-no-python-spelling.md`).
    "FaceLoop": f"{GAP}: B-FACE-LOOP the outline or a hole of the face a profile is drawn on",
    "FaceLoopKind": f"{GAP}: B-FACE-LOOP which of the two a refusal is about",
    # A11's member vocabulary, and the structural answer it gives.
    # `member_of` is the admission rule an authoring door gates on:
    # which instance a mate head names, and which pattern copy of it.
    # A Python caller reaches that answer through the door it was
    # going to call anyway — every mate door refuses a head outside
    # the vocabulary with `MateFault::DanglingHead`, which is bound and
    # dispatchable. What needs the PREDICATE rather than the refusal is
    # an interactive picker, which must refuse before it proposes; that
    # is the Rust caller this door was made public for.
    #
    # So `Member` is behind a door in the plainest sense — nothing in
    # Python hands one out, and no bound door takes one. Read this
    # entry beside a Python picker if one is ever written: that is the
    # neighbouring door whose opening would make this disposition stop
    # being honest, as `Evaluation.canceled` opened a canceled run's.
    "Member": INTERIOR,
    # One placing node on a `Member`'s chain: interior with it.
    "Placing": INTERIOR,
    # What `rotate_then_translate` refuses its axis with, and the
    # only thing `EditError::PlacementAxis` converts from — a type so
    # that no other node refusal can reach a caller wearing the axis's
    # words. Python never holds one: the constructor raises EditError
    # with variant `placement_axis` and the axis's own prose, which is
    # the whole of what the type carries.
    "AxisRefusal": INTERIOR,
    # What those two doors refuse, by what is at fault: the axis raises
    # EditError `placement_axis`, a number that is not finite raises
    # FrameError `non_finite`. Python never holds the enum that parts them.
    "PlacementRefusal": INTERIOR,
    # The wrapper `MateFault::PlacerRefused` and
    # `EditError::PlacementAxis` carry an evaluation refusal in, so the
    # document layer's two error enums can hold one unaltered. Python
    # never holds the wrapper: both doors project the refusal as the
    # SAME tag word a node failure crosses with — `MateFault.error`
    # and `EvaluationError.kind` are one vocabulary — and the prose is
    # the fault's own `str()`. Nothing in Python hands one out and no
    # bound door takes one.
    "NodeRefusal": INTERIOR,
    # The wrapper `PartFault::PartProduct` and `ChecksError::Product`
    # carry a gather refusal in, so those `Clone` types can hold one
    # whole. Python never holds it: the part fault crosses as its node
    # failure's tag word and prose, the checks refusal as
    # `product_unavailable` and the refusal's prose.
    "ProductRefusal": INTERIOR,
    # The one generic both wrappers above are spellings of; Python holds
    # neither, so it holds no instance of this either.
    "Refusal": INTERIOR,
    # The kernel's reading of the refusals a failure carries, level by
    # level, with the document each level's node is in. Python reads the
    # same chain in its own shape: each level is an `EvaluationError`
    # that is the `__cause__` of the level above, and its `document` is
    # the part's `DocRef`, or `None` for the evaluated document's own.
    "CarriedChain": SHAPE,
    "CarriedLevel": SHAPE,
    "CarriedIn": SHAPE,
    # DI3's pairing payload: the two document ids behind a refused
    # pair — a prior the memo dropped (`Evaluation.prior_refused` on
    # the Rust side), a gather handed the wrong evaluation, a solve
    # handed the wrong document. Nothing in Python hands one out. The
    # ERRORING doors project their arm as a tag word
    # (`evaluation_of_another_document` on the gather, the checks, the
    # name-level edit door and the pick index's three doors;
    # `mate_poses_of_another_document` on the solve), which is what a
    # Python caller branches on; the memo's arm is not an error at all, and the fact
    # it records reaches Python where it always did, as
    # `Evaluation.reused` being 0 with every node recomputed. Not a
    # `gap:`: the debt, if there is one, is the `evaluate` door's
    # PROSE about a foreign prior, which `pncad.pyi`'s own paragraph
    # owns, not a missing binding for this payload.
    "Mispaired": INTERIOR,
    # Why the memo took nothing from a prior: another document's
    # (`Mispaired`, above), or a run under other options an op reads
    # and no key hashes. The `evaluate` door here fixes those options,
    # so only the first arm is reachable from Python, and it reaches
    # Python as `Mispaired`'s does.
    "PriorRefusal": INTERIOR,
    # A body value and the frame it computed in (D10 `[placement.frame]`):
    # Python reads a value's body as its `Body` handle, so the frame is
    # never a value there; `in_space` and its argument (`Composing`) are
    # the composing door export and the viewer's picture call, which
    # Python reaches through `export_step`.
    "Framed": INTERIOR,
    # What a body value holds, a finished body or the box scalars' sweep
    # leaf (the switch at `topo::AtRestPolicy::leaf`): Python reads it as
    # the `Body` it derefs to, never as the enum.
    "Held": INTERIOR,
    # What an evaluation holds for one pinned version, checked against
    # the pin (`Evaluation::held_version`): the viewer session's Save
    # copies a version the folder lacks from it. Python's write doors
    # take the caller's sources and hold no session evaluation, so no
    # Python caller has a question it answers.
    "HeldVersion": INTERIOR,
    "in_space": INTERIOR,
    "Composing": INTERIOR,
    # What an evaluation built, counted (debug builds only): a row's
    # instrument, as `EvalOptions.parallel`'s schedule is.
    "EvalCounters": INTERIOR,
    # A second computing frame (`EvalOptions::computing_twist`): a test
    # row's instrument, which only a test build of the façade exports
    # (`pncad`'s `test-support`). The shipped façade has neither the
    # option nor this type; the entry stands because this census reads
    # `pub use` text and no `cfg`.
    "ComputingTwist": INTERIOR,
    "NameTable": INTERIOR,
    "Operand": INTERIOR,
    # `BooleanError::CurvedPairUnsupported`'s SITE: which door refused
    # the pair (the operand gate, or the crossings path's
    # interior-loop guard). Carried in Rust so a
    # consumer matching that variant can name the field's type;
    # interior here because Python never holds one. The refusal crosses
    # as its tag word plus prose, and the guard's prose is its own
    # sentence, so a Python caller reads the site in the message.
    "PairRefusalSite": INTERIOR,
    # `PairRefusalSite::ScrewStand`'s payload, how a screw's wall stands to
    # the face: carried and interior as the site is, and each has its own
    # clause in the message.
    "ScrewMeets": INTERIOR,
    # `BooleanError::EdgeCarrierUnsupported`'s SITE: which lane met the
    # spiric or spline edge (the sweep's planar or curved crossing arm,
    # the join's germ frame or ring run). Carried in Rust so a consumer
    # matching that variant can name the field's type; interior here
    # because Python never holds one. The refusal crosses as its tag
    # word plus prose, and each site's clause is its own, so a Python
    # caller reads the site in the message.
    "EdgeCarrierSite": INTERIOR,
    # `BooleanError::CoincidentShell`'s orientation: why the settled
    # coincidence pairs did not certify a shell lying on the other
    # operand. Carried in Rust so a consumer matching that variant can
    # name the field's type; interior here because Python never holds
    # one. The refusal crosses as `coincident_shell` plus prose, and the
    # prose names the shortfall.
    "ShellOrientation": INTERIOR,
    # The rigid-motion WITNESS — a frame's origin and right-handed
    # orthonormal triple, minted where its axes were decided or by a
    # construction that keeps it rigid. A Python `Frame` wraps one and
    # reads its columns out, and the type crosses under no name of its
    # own. A placement's motion is minted or decided at `evaluate`; what
    # crosses there is its refusal (`motion`), as `FrameError.variant` is
    # the refusal of a frame's axes that span no plane.
    "RigidMotion": INTERIOR,
    # The evaluation environment, and the entry that had been on the
    # WRONG side of the line: it was listed as a `G1` gap on the
    # reasoning that "`select_where` takes one, so a caller who cannot
    # spell the type cannot call the door" — which is the RUST door's
    # shape. Python's `select_where` never took one; `Evaluation`
    # captures the environment at `evaluate` so the answer is as of
    # the same document the evaluation is of. LIB-B-EXPR-READ put a
    # second door on that footing rather than changing it: `Doc.eval`
    # builds the environment from the document it is a method on. Two
    # doors, both of them holding one internally, neither handing it
    # to Python — which is what `behind-a-door` means.
    "VarEnv": INTERIOR,
    "Profile": INTERIOR,
    # What an `AuthoredStep` is made of: the value-erased shape of a
    # step. Python holds the handle whole and never takes it apart.
    "ArcShape": INTERIOR,
    "StepShape": INTERIOR,
    "TargetShape": INTERIOR,
    # The same shape's readings: a Python caller meets their answer as a
    # failure's `trace` word, never the shape itself.
    "PenRun": INTERIOR,
    "PenStep": INTERIOR,
    "pen_run": INTERIOR,
    "shape_of_recorded": INTERIOR,
    "step_kernel": INTERIOR,
    "SectionCircle": INTERIOR,
    "ProfileLoop": INTERIOR,
    # The loop the lattice constructed, carrying that provenance into
    # validation. Python holds a `ClosedLoop` whole and validates
    # through the document, never taking the loop out.
    "ConstructedLoop": INTERIOR,
    "ProfileProgram": INTERIOR,
    "ProfileVertexRef": INTERIOR,
    # Which region of a profile a cap's name says it closes: provenance
    # inside a name, as `ProfileVertexRef` is.
    "RegionRef": INTERIOR,
    # Test doors behind `pncad`'s `test-support` feature: a cap's role
    # and region, for a suite that spells a name without evaluating. The
    # wheel is never built with it.
    "cap_role": INTERIOR,
    "swept_region": INTERIOR,
    "ProgramArcData": INTERIOR,
    "ProgramDirectedTarget": INTERIOR,
    "ProgramDirection": INTERIOR,
    "ProgramStep": INTERIOR,
    "ProgramTarget": INTERIOR,
    "Revolution": INTERIOR,
    "Revolved": INTERIOR,
    # `Revolved::kind` — the ratified case split, curated at the
    # prelude because the two arms are two disjoint sets of handles
    # and a Rust caller reading the wedge caps off a partial revolve
    # has to branch. `INTERIOR` by the carrier rule and by the
    # plainest measurement of it in this file: the carrier does not
    # cross AT ALL. Python speaks the document layer, so a revolve is
    # a `Node.revolve` whose answer is a body — no `Revolved` value
    # reaches Python, and `pncad-py` names neither type anywhere.
    #
    # Not a `gap:` either: what a Python caller wants out of those
    # handles is the FACES, and it asks for those by name through
    # `Evaluation.select` rather than by key. A key bundle has nothing
    # to project to a surface that holds names and never keys.
    "RevolvedKind": INTERIOR,
    # `BlendError::UnbuiltEnd`'s payload, whose tag the blend's own tag
    # reads one level in (`unbuilt_end_seam`, …), and the run-out's odd
    # edge inside it.
    "UnbuiltEnd": INTERIOR,
    "OddEdge": INTERIOR,
    # `BlendError::UnbuiltRun`'s reason, which the blend's tag
    # (`unbuilt_run`) already names at the Python seam.
    "UnbuiltRun": INTERIOR,
    # `BlendError::WedgeUnsettled`'s payload, which the blend's tag
    # (`wedge_unsettled`) already names at the Python seam.
    "UnsettledWedge": INTERIOR,
    # `BlendError::Size`'s payload, which the blend's tag (`size`)
    # already names at the Python seam.
    "BlendSizeRefusal": INTERIOR,
    # The blend's definite refusals' margin (reading, band, predicate
    # and the `Sign` it decided), and the payloads of
    # `SpineUnsupported`/`ChamferArmUnsupported` and `KnifeEdge`: each
    # rides inside a `BlendError`, whose tag already names it at the
    # Python seam.
    "ClassifiedMargin": INTERIOR,
    "Sign": INTERIOR,
    "PairMiss": INTERIOR,
    "KnifeRefusal": INTERIOR,
    # `BlendError::Ungrown`'s payload, which the blend's tag already names at
    # the Python seam: `ungrown` for a blend that does not exist, and
    # `growth_undecided` for one the kernel could not tell of.
    "Ungrown": INTERIOR,
    "UngrownWhy": INTERIOR,
    "GrowthEnd": INTERIOR,
    # Where a blend link's faces meet, an edge or a line contact: the
    # payload of `BlendSite::Link` and of the knife, ball, arm and repeat
    # refusals, each riding inside a `BlendError` whose tag names it, and
    # the kernel request's key. Python's blend request names edges by
    # name, and a contact's request through the document is DOCTAIL's
    # `the-document-has-no-request-for-a-line-contact-blend`.
    "Meet": INTERIOR,
    # `BlendError::ContactUnbuilt`'s payload, which the blend's tag
    # (`contact_unbuilt`) already names at the Python seam.
    "ContactUnbuilt": INTERIOR,
    # `BlendSite::Link`'s crescent: which of a line contact's two void
    # crescents a refusal is at, inside the `BlendError` its tag names.
    "Crescent": INTERIOR,
    # `FaceClearanceUncertified`'s fit and its room, and the levers
    # `BlendError::story` answers: interior as every blend payload is,
    # since `BlendError` projects no arm into Python.
    "ClearanceFit": INTERIOR,
    "Room": INTERIOR,
    "BlendLever": INTERIOR,
    "SegmentKind": INTERIOR,
    "StepArg": INTERIOR,
    "StepSegmentsError": f"{GAP}: B-STEP-SEGMENTS the refusal of the door "
    "that says which profile edges an authored step became",
    "CanonicalSegment": f"{GAP}: B-STEP-SEGMENTS the canonical position that "
    "door answers in",
    "Surface": INTERIOR,
    "ValidatedLoop": INTERIOR,
    "ValidatedProfile": INTERIOR,
    "edge_name": INTERIOR,
    "face_name": INTERIOR,
    # A member's own table, and an entity between it and the family's:
    # the doors `Evaluation.select(row[i], ...)` reads through, and the
    # viewer's turn of a pick on a drawn member into `row[i]` and the
    # member's own name. A Python author selects from `row[i]` and is
    # answered in the member's own names directly.
    "member_table": INTERIOR,
    "member_entity": INTERIOR,
    "family_entity": INTERIOR,
    # The predicate; `Member` above carries the argument for both.
    "member_of": INTERIOR,
    # The same walk with the name it reached at the member's instance:
    # what the viewer's mate tool reads a picked face's pose by.
    "member_reading": INTERIOR,
    # The strip a member walk reads its head's face by: a Python author
    # reads a face through the `PoseDef` that names it.
    "head_face": INTERIOR,
    # A stored mate side's head — the body its selection is read in and
    # its face name — what the member walk starts from; a Python author
    # reads a side through the mate it belongs to.
    "head_of": INTERIOR,
    # A frame read off a body's corner over an evaluation the caller
    # holds (`Doc.corner_frame` evaluates its own), and a frame moved by
    # stated turns and slides, which Python spells through the
    # `PoseDef` doors it is made of (`PoseDef.spin` and `PoseDef.slide`
    # by a `Formula`, `Formula.turn_over(4)` a quarter turn).
    "corner_frame_in": INTERIOR,
    "moved_frame": INTERIOR,
    # The target axes a row's other slides run along, read off picked
    # directions by a gesture holding an evaluation: Python names them
    # itself (`Node.linear_pattern(..., across=["x", "z"])`).
    "slides_across": INTERIOR,
    # Which pose two reads make, over their kinds: a Python author cuts
    # one by the other (`PoseDef.cut`), and the edit door refuses a pair
    # that makes none.
    "finer_pose": INTERIOR,
    "FrameMove": INTERIOR,
    # A pose variable's evaluated value, read by the mates and the
    # splits that consume it: a Python caller reads where a face sits
    # off the geometry (`Evaluation.face_frame`, `Pose`), never a pose
    # variable's value.
    "PoseValue": INTERIOR,
    # The kernel's extrusion side and sketch plane, curated for the
    # kernel-level `extrude` and `validated`: a document profile is
    # 2-D and its extrude goes up its own z, so no Python door takes
    # either.
    "ExtrudeSide": INTERIOR,
    "SketchPlane": INTERIOR,
    "validated": INTERIOR,
    # The edit door's one dimension check, public so a GUI draft can
    # ask it before it writes (FORMS, PR 6390). A Python caller writes
    # through the door itself, which refuses a wrong-dimension formula
    # in the same words.
    "slot_admits": INTERIOR,
    # **The MC lane's reduction, which `monte_carlo` has already
    # applied by the time anything crosses.** `summarize` is public so
    # that a Rust consumer holding its OWN replay of the lane's draws
    # can reduce it with the function the report was reduced with — the
    # tour's two density cells check their replay against a `McReport`
    # bit for bit, and a transcription of the reduction would make that
    # a comparison of two spellings. Python cannot pose that question:
    # producing a replay needs `sample_offsets`, which is itself
    # `gap: B-MC-DRAWS` below, and the four numbers a Python caller
    # wants are already fields of the `McMeasure` rows `monte_carlo`
    # hands back. So there is nothing here a Python caller cannot say —
    # not a debt, a door they arrive behind. If B-MC-DRAWS is ever
    # answered this moves with it, because a caller replaying draws in
    # Python would then need exactly this reduction to compare.
    "summarize": INTERIOR,
    # **The document a range search replays**, and the door that
    # derives it: the input with the field's variable widened to the
    # seed and every other spread cleared. The search derives it for
    # itself, and the two things a caller reads off it are on the
    # answer — `CertifiedRange.nominal` and `CertifiedRange.pinned`,
    # the spreads the derivation cleared.
    "DerivedRange": INTERIOR,
    "derive": INTERIOR,
    # **The gathered-product doors, one family, and they are what the
    # binding CALLS.** `Product` is the document's product with
    # everything the gather knows about it, `product_recorded` is the
    # gather that builds one, `Subject` is what the check registry runs
    # over, and `run_checks_on` is the door that takes a product a
    # caller already holds.
    #
    # A Python `Evaluation` is the immutable (document, evaluation)
    # pair captured at `evaluate`, and a product is a pure function of
    # that pair and the run's tolerance — so the evaluation gathers
    # ONCE and memoizes, and every bound door that wants a product
    # (`run_checks`, `product`, `product_named`) reads that one gather
    # through exactly these names
    # (`crates/pncad-py/src/product_memo.rs`). They are `INTERIOR`
    # because the memo removes the question a Python caller would have
    # held a `Product` to ask: there is nothing to hand between doors,
    # so there is nothing to name.
    "Product": INTERIOR,
    # One of a product's at-rest decisions, interior with its `Product`:
    # Python reads them as the unproven-coincidence lint's findings.
    "AtRestRow": INTERIOR,
    "Subject": INTERIOR,
    "product_recorded": INTERIOR,
    # A `⊔` the product slot does not read, gathered by itself, interior
    # with its `Product` (`Product::assembles`): Python's `run_checks`
    # reads each one's census under `CheckId.AtRest`, and a refusal is
    # an `AtRestEvidence.variant == "not_gathered"` finding.
    "AssembleGather": INTERIOR,
    "assemble_gathers": INTERIOR,
    "Pieces": INTERIOR,
    # What a body value carries from its source (records, findings,
    # pieces, door census): Python reads a value's records through
    # `Value.body` and its pieces as the bodies it holds, and the
    # census through `run_checks`.
    "Carry": INTERIOR,
    # How a value's body's records cite at that value: `Carry`'s own
    # field, interior with it.
    "Citing": INTERIOR,
    "run_checks_on": INTERIOR,
    # The registry with the coincidence door split off to run at rest,
    # for a frame that redraws on every edit: Python's `run_checks` is
    # synchronous and answers the door's verdict whole, so there is no
    # job to hold and no pending check to settle.
    "run_checks_at_rest_on": INTERIOR,
    "DoorJob": INTERIOR,
    "DoorFindings": INTERIOR,
    # `Doc::unused`'s answer: Python reads the same tips as the `unused`
    # check's findings, through `run_checks`.
    "Unused": INTERIOR,
    # The gather's debug-only witness: how many products this thread
    # has gathered, for a consumer asserting it gathers once per
    # operation. Not a question about a document at all.
    #
    # The binding is now such a consumer — one gather per evaluation,
    # whatever a caller asks — and it asserts it on this counter, from
    # RUST: `crate::tests::product_memo_rows` drives the very functions
    # the four doors call, on the default build path where every
    # code-tier run executes them. Binding a read for the python suite
    # instead would put a profile-dependent number on the public
    # surface (the counter leaves with the `debug-assertions` stanza at
    # publish), for a question no user of the library has.
    #
    # `cfg(debug_assertions)` gates the counter, the increment and this
    # reader alike — which is NOT the same as "absent from a release
    # build" in this workspace, whose `[profile.release]` keeps
    # `debug-assertions` on until publish. Every binary this repo
    # produces carries it; cargo's own release defaults are what strip
    # it. Either way it is not a Python door.
    "gathers_on_this_thread": INTERIOR,
    # --- gap: G2, the out-of-plane sweep ----------------------------
    # A sweep along a planar chain of lines and arcs is bound
    # (`Node.path`, `Node.sweep`). `sweep_body` sweeps along a NURBS
    # spine, and a document path is planar with no interpolated or 3-D
    # leg (LIBRARY-DESIGN §L7 LQ3(a)), so no node carries its spine.
    "sweep_body": f"{GAP}: G2 sweep along a NURBS spine, which no document path carries",
    # --- gap: the MC lane's draws ---------------------------------
    # UNLIKE the entry above, this one is not blocked on anything:
    # `mc::sample_offsets` exists, succeeds, and returns a map a
    # `dict[str, float]` says exactly. It is here because the demo
    # that needed it is a Rust tour cell, so nothing has yet asked
    # Python the question the door answers. `monte_carlo` IS bound, so
    # what a Python caller can currently get is the summary and not a
    # member of the population it summarizes.
    "sample_offsets": f"{GAP}: B-MC-DRAWS one sample's draws, behind `monte_carlo`'s summary",
    "unobservable": f"{GAP}: B-UNOBSERVABLE the report of numbers that move nothing",
    "Unobservable": f"{GAP}: B-UNOBSERVABLE one row of that report",
    # --- gap: parameter distributions and the analysis lane -------
    # --- the measurement authoring vocabulary, closed --------------
    # `SitedRef` is bound where a reference is AUTHORED — `Node.mate`
    # takes each of its two sides as a node and a name, and
    # `Node.measure` takes a LIST of the same pair, because a mate has
    # exactly two sides and a measure's arity is its reference list.
    # The type itself is therefore never handed across, and a class
    # wrapping the two halves would add ceremony and no reach: a name
    # is opaque text by the ordinal-28 contract and a read site is a
    # node id. This row was a `gap:` until LIB-B-MEASURES, on the
    # reading that the measure half would hand one over; it does not,
    # and this is the same sentence the entry already carried, now
    # true of both doors.
    "SitedRef": SHAPE,
    # `SitedFace` is the same two halves with the name's KIND fixed by
    # the type, and it is not handed across for `SitedRef`'s reason —
    # `PoseDef.plane` takes a node and a name, so the pair never
    # crosses as a value.
    "SitedFace": SHAPE,
    # `FaceName` is the type that makes a name's kind a compile-time
    # fact, and `NotAFaceName` is what its one constructor refuses
    # with. A Python caller holds names as opaque text (the ordinal-28
    # contract) and reads a face through a `PoseDef`, so neither type
    # crosses: a plane read off a name that is no face refuses where
    # its placement evaluates (`mate_side_unevaluated`, its `error` the
    # selection's own word).
    "FaceName": SHAPE,
    "NotAFaceName": SHAPE,
    # `VarNameFault` is what `VarName::new` refuses with, and
    # `VarNameReason` the lexer's finding inside it. A Python caller
    # holds a name as text until `VarName(text)`, which is where the
    # binding calls the constructor and publishes the refusal as
    # `EditError.variant == "param_name_not_an_identifier"`; neither
    # type crosses, for `NotAFaceName`'s reason.
    "VarNameFault": SHAPE,
    "VarNameReason": SHAPE,
    # `Label` is a node's label as a validated text, and `LabelFault`
    # what `Label::new` refuses with. A Python caller holds a label as
    # `str`: `Doc.label` answers one, and `DocEdit.set_label` and
    # `label=` at insert call the constructor at the boundary and
    # publish its refusal as `EditError.variant` (`label_blank`,
    # `label_line_break`, `label_control_character`,
    # `label_direction_control`); neither type
    # crosses, for `NotAFaceName`'s reason.
    "Label": SHAPE,
    "LabelFault": SHAPE,
    # A table of threads crosses as `ThreadTable`, its rows as tuples and
    # its names as `str`, and a size as `VarDecl.thread_size` and
    # `Doc.thread_size`. A formula writes a size's length as text
    # (`screw.pitch`), and the constructors' refusals are
    # `EditError.variant`.
    "ThreadName": SHAPE,
    "ThreadRow": SHAPE,
    "ThreadLength": SHAPE,
    "ThreadLengths": SHAPE,
    "NoThread": SHAPE,
    "ThreadTableFault": SHAPE,
    # What one leaf of a formula reads; a Python formula is read back as
    # its text (`Doc.unparse`).
    "VarRead": SHAPE,
    "SizeDef": SHAPE,
    # B-FACE-FRAME IS GONE FROM THIS ROSTER, closed at
    # LIB-B-FACE-FRAME, and the id left `FAMILIES` with it. It cited
    # exactly ONE name here — `face_carrier_kind` — which is now in
    # `BOUND_AS` as `Evaluation.face_carrier_kind`. The family's other
    # two charter names were never rows and could not be; the closure
    # paragraph in this constant's docstring says why, because that
    # gap between a three-door charter and a one-row roster is the
    # measurement worth keeping.
    # B-NOTATION IS GONE FROM THIS ROSTER, closed at LIB-B-NOTATION,
    # and the id left `FAMILIES` with it. It cited TWO names here —
    # `WrittenLength` and `WrittenAngle` — and both leave the roster
    # ENTIRELY rather than moving to `BOUND_AS`: `pncad.pyi` declares
    # both at the same spelling, so rule 1 accounts them. The closure
    # paragraph in this constant's docstring records what a roster
    # honest about its own two entries still could not see.
    # B-DISTRIBUTIONS IS GONE FROM THIS ROSTER, closed at
    # LIB-B-DISTRIBUTIONS, and the id left `FAMILIES` with it. It cited
    # THREE names and they left three different ways, which is the
    # rule demonstrated on one family: `Distribution` and
    # `DistributionFault` are top-level in `pncad.pyi` at those exact
    # spellings, so rule 1 accounts them and they leave the roster
    # entirely; `DistributionField` is in `BOUND_AS` as
    # `DistributionFault.field`, because a three-member set naming
    # struct fields crosses as the word on the fault rather than as a
    # class.
    #
    # THE CHARTER'S OTHER HALF COULD NOT BE A ROW HERE, AND NOW IS.
    # It named the three analysis doors — the analyzed box, tail mass,
    # leaf mass — and every one of them is curated in
    # `crates/pncad/src/analysis.rs`, which was not one of the files
    # this census read: `analyzed_box`, `tail_mass`, `box_mass`,
    # `AnalysisPolicy`, `AnalyzedBox`, `AnalyzedParam`,
    # `MeasureUnavailable`, `OffsetInterval`, `DEFAULT_QUANTILE_MASS`
    # and `sample_offset` were invisible to this file in BOTH
    # directions, so unbound they flipped no row and bound they flipped
    # none either. That was the B-FACE-FRAME gap between a charter and
    # a roster in its widest form: three of the charter's four things
    # outside the alphabet. LIB-MC closed the blind spot by adding the
    # file to `FACADE_FILES`, and all ten of those names are accounted
    # now — seven by rule 1, `tail_mass` and `box_mass` in `BOUND_AS`
    # as methods on the box, `OffsetInterval` in `NOT_BOUND` — with
    # forty certified-half names arriving beside them.
    #
    # THE SPLIT, MEASURED, because a reader of the roster cannot see it
    # either: `crates/pncad/src/analysis.rs` carries one scalar-free
    # `pub use` list and five for the certified half. All three
    # chartered doors are on the scalar-free list, so the family
    # closes without the certified scalar; the certified half is the E6
    # driver with its `ParamBox`, the E4/E5 stackup, `assertion_at` and
    # the E10 reporting layer, none of which this family chartered. The
    # positive form is `tests/test_distributions.py`.
    # B-MEASURES IS GONE FROM THIS ROSTER, closed at LIB-B-MEASURES,
    # and the id left `FAMILIES` with it — which emptied that map, the
    # last census-owned charter closing. Of its names, `MeasurePrimitive`
    # and `AssertionRelation` are declared top-level in `pncad.pyi` at
    # the same spelling (rule 1), and `SitedRef` is `SHAPE`, argued at
    # its own entry above. The clearance a measure once answered is a
    # requirement, `Node.clearance`, whose vocabulary is accounted
    # beside `AssertionVerdict`'s.
    #
    # THE GATE, MEASURED: every name this family owns is curated in
    # `crates/pncad/src/document.rs`, which carries NO `cfg`. The limit
    # is a LANE: a clearance verdict at `f64` is always the third
    # state, so a decided one never reaches Python.
    #
    # WHAT THIS FILE COULD NOT SEE, in both directions. `Node::Measure`
    # and `Node::Assertion` are ARMS of `Node`, which rule 1 accounts
    # whole, so two of the kernel's twenty-five recipe node kinds were
    # unconstructible from Python for the life of the binding and no
    # roster here said so. `Doc.node_kind` answered `"measure"` and
    # `"assertion"` the whole time — a committed vocabulary exhaustive
    # over the kernel enum cannot tell a word a caller can reach from
    # one it cannot. `MeasureNodeFault`'s one arm sat behind the edit
    # tag `measure_malformed`, and nine more measurement arms sit
    # behind `EvaluationError.kind`, which is a `BOUND_AS` mapping
    # this file accounts whole. The positive form is
    # `tests/test_measures.py`.
    # G18 IS GONE FROM THIS ROSTER, closed at LIB-G18b. Its six
    # families held 38 names — the pin-update door, the at-rest gate,
    # mates and the solve, instantiated parts, split/inline, the
    # product — and every one of them is accounted for: name-for-name
    # in `pncad.pyi`, or in `BOUND_AS` because their Python shape
    # differs (`NodeMap`, and `MateSide`, which
    # is both). The
    # positive form is `tests/test_assembly_author.py`.
    # B-CHECKS IS GONE FROM THIS ROSTER, closed at LIB-B-CHECKS, and
    # the id is gone from `FAMILIES` with it — a charter no entry
    # cites is what `test_every_gap_entry_names_a_defined_id`'s
    # decay half fails on. Its thirteen names are all top-level in
    # `pncad.pyi`, name for name, so none of them needed `BOUND_AS`:
    # the registry's shape crossed unchanged, including the two knob
    # TYPES whose difference is DS6's waiver rule. The positive form
    # is `tests/test_checks.py`.
    # B-PICKING IS GONE FROM THIS ROSTER, closed at LIB-B-PICKING, and
    # the id is gone from `FAMILIES` with it. Five of its seven names
    # are top-level in `pncad.pyi` name for name (`Ray`, `PickHit`,
    # `NodePick`, `NodePickError`, `HitTestError`); two are in
    # `BOUND_AS` — `pick_face` as `Evaluation.pick_face`, and
    # `PickTarget` as `NodePick`, the value that plays its role in a
    # language where a raw target has no constructor. The positive
    # form is `tests/test_picking.py`.
    # B-RESOLVE IS GONE FROM THIS ROSTER, closed at LIB-B-RESOLVE, and
    # the id is gone from `FAMILIES` with it. One of its three names is
    # top-level in `pncad.pyi` name for name (`Resolution`); two are in
    # `BOUND_AS` — `resolve` as `Evaluation.resolve`, and `RunCtx` as
    # `Evaluation`, which is the (document, evaluation) pair the Rust
    # type is. The positive form is `tests/test_resolve.py`.
    # --- gap: the seam's declared arrival (audit G1) ---------------
    # The token that DECLARES the seam's tangent joint (PATHS-DESIGN §6;
    # ruled 2026-09-02 — every zero-turn joint is a declared tangent
    # joint, so there is one token rather than two). Not absorbed into
    # the verbs the way `LineTarget`
    # is: that is a trait naming what a parameter accepts, while this
    # is a VALUE a caller writes — `line_to(Start.arrives_tangent())` —
    # so a Python author who cannot name it cannot author a loop whose
    # seam is a declared tangent joint. Same family as the profile
    # lattice itself.
    "ArrivesTangent": f"{GAP}: G1 the seam's declared tangent joint",
    # B-EXPR-READ IS GONE FROM THIS ROSTER, closed at
    # LIB-B-EXPR-READ, and the id is gone from `FAMILIES` with it.
    # `EvalError` is a top-level name in `pncad.pyi` and needed no
    # `BOUND_AS`; `eval` and `eval_count` are in `BOUND_AS` as `Doc`
    # methods, because the environment they read is the document's.
    #
    # The FIVE G1 entries left with them, and that is the decay rule
    # rather than a re-assignment: `Expr`, `ParseError`, `parse_expr`
    # and `unparse` were names Python then spelled (`Expr` and
    # `parse_expr` are `Formula` and `parse_formula` since
    # INTENT-LITERALS PR B), and a `gap:` entry Python binds is stale
    # whatever id it cites. `VarEnv` moved
    # for the OTHER reason — it is `INTERIOR` now, below, because
    # both doors that take one build it from the document in hand.
    # **G1 is not closed by any of that**, and it did not stop being
    # cited here either: `ArrivesTangent` above carries the id now,
    # for a residue of the SAME row that has nothing to do with
    # expressions. What the expression half's residue became is a
    # SIGNATURE rather than a missing name — no door then took an
    # `Expr` INTO a document — so this census structurally cannot watch that
    # half and does not pretend to; `tests/test_north_star.py` does,
    # by executing a `Formula` against the arc and parameter doors that
    # still refuse it. The positive form is
    # `tests/test_expressions.py`.
    # --- gap: geometry read-back doors (census-owned) -------------
    # The FACE half of the carrier-kind read is bound
    # (`Evaluation.face_carrier_kind`); the edge half reached the
    # façade without it, so the door a Python caller cannot reach is
    # exactly the one whose face twin it can. Not blocked on anything
    # kernel-side: the door exists, succeeds, and answers a closed
    # four-variant tag.
    "entity_pose": f"{GAP}: B-ENTITY-POSE the pose a definition reads off a named entity",
    "entity_pose_beside": f"{GAP}: B-ENTITY-POSE the flag or pivot a named face gives with another",
    "boundary_corners": f"{GAP}: B-BOUNDARY-CORNERS the ends of the edges round a named face",
    "BoundaryEdge": f"{GAP}: B-BOUNDARY-CORNERS one edge of that boundary",
    "faces_share_area": f"{GAP}: B-FACES-SHARE-AREA whether two faces share area once one is moved",
    "edge_carrier_kind": f"{GAP}: B-EDGE-KIND the named edge's stored carrier tag",
    "edge_facing": f"{GAP}: B-EDGE-KIND the outward normal of the one flat face a named edge bounds",
    # --- gap: assorted single doors -------------------------------
    # B-CANCEL IS GONE FROM THIS ROSTER, closed at LIB-B-CANCEL, and
    # the id is gone from `FAMILIES` with it. `CancelToken` is a
    # top-level name in `pncad.pyi` at that exact spelling and needed
    # no `BOUND_AS`; it was the family's only entry and it left alone.
    # B-FORMAT IS GONE FROM THIS ROSTER, closed at LIB-B-FORMAT, and
    # the id is gone from `FAMILIES` with it. All three of its names
    # left and nothing else moved with them — the paragraph above says
    # why that is the boring case and B-EXPR-READ's was not.
    # B-VALIDATE4 IS GONE FROM THIS ROSTER TOO, closed at
    # LIB-B-VALIDATE4, with its id gone from `FAMILIES`. It held ONE
    # name and moved exactly that one — B-FORMAT's case, for
    # B-FORMAT's reason (its arguments already crossed), except that
    # the second argument crossed by being CAPTURED rather than by
    # already having a spelling; `BOUND_AS` says how, and
    # `tests/test_validate.py` is the positive form.
    # B-NAME-BUILDERS IS GONE FROM THIS ROSTER, closed at LIB-PYNAMES,
    # and the id is gone from `FAMILIES` with it. All four names left
    # and none needed a `BOUND_AS`: `pncad.pyi` declares `band`,
    # `band_rim`, `meridian_vertex` and `carried` at those
    # exact spellings, so rule 1 accounts them. It is B-FORMAT's case
    # with one difference worth the line: the family was chartered
    # over a door's ANSWER rather than its argument — the name TEXT
    # `Node.fillet` and `Node.shell` already took — so nothing else
    # moved with them and nothing behind them was undercounted.
    # `tests/test_role_names.py` is the positive form.
    # --- different-shape: the analysis lane's CERTIFIED half -------
    #
    # `crates/pncad/src/analysis.rs` joined `FACADE_FILES` at LIB-MC,
    # which is the blind spot B-DISTRIBUTIONS reported and could not
    # close: three of that family's four chartered things were outside
    # this file's alphabet in BOTH directions, and so was the whole
    # advisory lane a later unit bound. The file's names are now
    # accounted like every other curated name — and forty of them
    # arrive at once, in one family, because they are the analysis
    # surface's certified half.
    #
    # THEY ANSWER AT A SCALAR THIS BINDING NEVER EVALUATES AT. The E6
    # subdivision driver and its `ParamBox`, the E4/E5 sensitivity and
    # stackup, E10's `assertion_at` and the reporting layer all compile
    # into the crate this binding compiles into, and every one of them
    # needs the certified scalar to have an answer at all, so this is
    # `different-shape` and not a `gap:` — there is no work owed while
    # the shape of the thing is "no certified scalar on this side"
    # (`work/bind/certified-analysis-half-compiles-into-the-wheel-unbound.md`
    # asks whether that shape should change). The reader this scan
    # CANNOT be: it strips comments and reads `pub use` statements, so
    # nothing tells it which scalar a door answers at and these forty
    # look exactly like the `f64` names beside them. That is why the
    # disposition is argued here rather than inferred.
    #
    # WHAT WOULD MAKE THIS ROW STOP BEING HONEST: a Python surface that HOLDS a certified evaluation — a
    # box, a leaf, a report. On that day these are doors a caller can
    # reach and every one of them owes a spelling or a `gap:`.
    #
    # THE CERTIFIED RANGE IS NOT THAT DAY, and it is bound
    # (`RangeSearch`, `src/py/range.rs`). It evaluates at the certified
    # scalar INSIDE the kernel and answers in plain numbers, so nothing
    # below crosses with it as a value. Four of these names lend it
    # words and stay this row's: `DriveConfig`'s two budget counts are
    # the `max_depth=` and `max_replays=` keywords, `RefusalReason` and
    # `BudgetKind` are the words on `NotDecided.reason` and
    # `NotDecided.budget`, and `DriveRefusal` is the word on
    # `RangeRefusal.variant` for a nominal that does not build.
    #
    # A witness's parameter point is the same: offsets per variable
    # over a box, carried only by a decided clearance, which an `f64`
    # evaluation never produces.
    "ParamWitness": SHAPE,
    # And a clearance report's payloads, which the façade exports so a
    # Rust consumer can match each refusal and name what it caught: an
    # engine refusal and what its arms hold, a selection's refusal, the
    # receipt and the widths. None reaches Python, whose evaluation is
    # `f64` and reads a clearance's third state as its class name
    # (`Verdict.refusal`, `needs_certifying_lane`) and its sentence.
    "EngineRefusal": SHAPE,
    "SelectionRefusal": SHAPE,
    "BracketBudget": SHAPE,
    "CellBudget": SHAPE,
    "CellFloor": SHAPE,
    "NearPart": SHAPE,
    "StrangerPart": SHAPE,
    "TangentReading": SHAPE,
    "SharedCell": SHAPE,
    "CertificateArm": SHAPE,
    "Which": SHAPE,
    "CellReceipt": SHAPE,
    "DischargeWidths": SHAPE,
    "BoxAxis": SHAPE,
    "BudgetKind": SHAPE,
    "CertifiedLeaf": SHAPE,
    "Chamber": SHAPE,
    "ChamberSpan": SHAPE,
    "DivergedAt": SHAPE,
    "DEFAULT_MAX_DEPTH": SHAPE,
    # A leaf's deciding node with `Unsettled`, the payload of
    # `RefusalReason`'s `ReadsNoVariable` and `Budget` arms; whether
    # Python should name a budget's node is
    # `work/pydoor/notdecided-names-the-bound-but-not-the-node-it-stopped-on.md`.
    "Deciding": SHAPE,
    "DEFAULT_MAX_LEAVES": SHAPE,
    "DEFAULT_SYM_MAX_DEGREE": SHAPE,
    "DEFAULT_SYM_MAX_TERMS": SHAPE,
    "DEFAULT_SYM_RETRY": SHAPE,
    "DriveConfig": SHAPE,
    "DriveRefusal": SHAPE,
    "HistogramRow": SHAPE,
    "LeafHistogram": SHAPE,
    "LeafResults": SHAPE,
    "LiftRefusal": SHAPE,
    "MassBasis": SHAPE,
    "MassBudget": SHAPE,
    "MeasureAccounting": SHAPE,
    "MemoDial": SHAPE,
    "NodeStoreSize": SHAPE,
    "ParamBox": SHAPE,
    # Where a `Parted` refusal's records part, the payload of
    # `RefusalReason`'s `Parted` arm; the Python word is `"parted"` alone.
    "PartedAt": SHAPE,
    "Parting": SHAPE,
    "ParamBoxVerdict": SHAPE,
    "PerParam": SHAPE,
    "ReasonClass": SHAPE,
    "Receipt": SHAPE,
    "RecordReading": SHAPE,
    "RefusalReason": SHAPE,
    "RefusedLeaf": SHAPE,
    "ReportCache": SHAPE,
    "Rss": SHAPE,
    "Sensitivity": SHAPE,
    "SensitivityOutcome": SHAPE,
    "SensitivityRefusal": SHAPE,
    "Stackup": SHAPE,
    "StackupRefusal": SHAPE,
    "SymbolicDials": SHAPE,
    "Unavailable": SHAPE,
    "Unsettled": SHAPE,
    "WorstCase": SHAPE,
    "assertion_at": SHAPE,
    "drive": SHAPE,
    # A test door behind `pncad`'s `test-support` feature: a drive's
    # witness as each lane records it at the nominal, for the suites
    # that hold E6's lane-parity rule. The wheel is never built with it.
    "lanes_at_the_nominal": INTERIOR,
    "leaf_histogram": SHAPE,
    "render_sensitivity": SHAPE,
    "report_key": SHAPE,
    "stackup": SHAPE,
    # The offset interval an analyzed axis varies over — scalar-free,
    # and its Python shape is the `(lo, hi)` pair `AnalyzedParam.offsets`
    # and `AnalyzedParam.absolute()` answer, in the axis's own
    # dimension. The leaf-pricing door takes the same two ends as two
    # arguments (`AnalyzedBox.box_mass`). A class holding two offsets
    # would add a name to import for no question it answers, which is
    # `Point2`'s argument at the top of this roster.
    "OffsetInterval": SHAPE,
    # A dual's build-of-record door (DUAL-DESIGN DL3) and its plumbing:
    # `evaluate_recorded` answers only at a dual, the two marker traits
    # say which scalar takes which door, and `RecordMispairing` is the
    # payload of a refusal only that door raises. Python evaluates at
    # `f64` alone, which is its own record, so none of the four is a
    # door a caller can reach; the refusal's class still crosses as its
    # tag (`record_mispaired`), with its sentence, should one ever
    # arrive. The same day as the certified half above: a Python surface
    # that evaluates at a dual owes each a spelling.
    "evaluate_recorded": SHAPE,
    "BoundToRecord": SHAPE,
    "OwnRecord": SHAPE,
    "RecordMispairing": SHAPE,
    # A dual's seeding (`EvalOptions::seeding`) and the reader's answer
    # when a parameter is not seeded: both mean something only at a
    # scalar that carries a tangent, which Python never evaluates at.
    "Seeding": SHAPE,
    "NotCarried": SHAPE,
}


#: Members a matched type's Python namesake does not spell, and the Python
#: spelling that answers the same question. Keyed `Type::Member`, and each
#: value is VERIFIED to exist in the stub exactly as `BOUND_AS`'s is — a row
#: naming a spelling `pncad.pyi` does not declare fails.
#:
#: WHY A SECOND TABLE AND NOT `Type::Member` KEYS IN `BOUND_AS`. Every check
#: over that roster reads its keys as CURATED NAMES: `test_the_rosters_decay`
#: fails a key the façade no longer exports, and
#: `test_every_curated_name_is_bound_or_listed` reads one as the accounting
#: of a name. `Node::Union` is not a curated name and never will be — it is a
#: member of one. Two questions, two tables, each decaying against the set it
#: is actually about, which is the same reason `BOUND_AS` and `NOT_BOUND` are
#: two tables rather than one column.
#:
#: A row the tag-word convention derives is redundant, and
#: `test_the_member_rosters_decay` fails it. Three shapes account for every
#: row that remains.
#:
#: - **An arm that crosses as a TAG WORD somewhere other than its own
#:   namesake's `variant`.** Python's exceptions carry their refusal as
#:   ATTRIBUTES, and the arm is a STRING rather than a bound payload class —
#:   the flattened-payload bullet of `NOT_BOUND`, one level in. The
#:   conventional case, the word on the namesake's own `variant`, is derived
#:   (`conventional_member_bindings`) and owes no row; a row here names the
#:   other attribute (`Resolution.status`, `SelectRefusal.reason`) or the
#:   other class (`ValidationFinding.variant`) the word rides on.
#: - **An arm that crosses as a CONSTRUCTOR** — the `Node::Extrude` ->
#:   `Node.extrude` shift, at the arms rule 1 could not see:
#:   `DocEdit::SetStructuralParam` is one door per slot.
#: - **A field that crosses as a READER**, the struct half: `Ray::dir` is
#:   `Ray.direction`, `Mesh::patches` is `Mesh.patch`.
#:
#: A row claims what a `BOUND_AS` row claims and no more: a Python caller can
#: reach what that member is about, at that spelling. Not the same shape, not
#: the same receiver, and nothing about semantics.
MEMBERS_BOUND_AS = {
    # A point's two written numbers: `Pose2Def` is a line, and a point is
    # declared.
    "Pose2Def::Written": "VarDecl.point2",
    # --- a thread's size, one class whose attributes say which arm ---
    "ThreadSize::Row": "ThreadSize.name",
    "ThreadSize::Written": ("ThreadSize.diameter", "ThreadSize.pitch"),
    "VarDecl::Size": "VarDecl.thread_size",
    # --- an interference finding's overlap and quieting assertion ---
    "InterferenceFinding::overlap": ("InterferenceFinding.faces", "InterferenceFinding.unlocalized"),
    "InterferenceFinding::quiet": "InterferenceFinding.quiet_by",
    # --- a one-of subject spelled as its arms' attributes ---------
    # A finding is about one body of a node's value or one node; Python
    # reads a body as `body` and `member`, both `None` for a node.
    "CheckFinding::subject": ("CheckFinding.body", "CheckFinding.member", "CheckFinding.node"),
    # --- a continuous arm spelled per dimension -------------------
    # A continuous free variable or value carries its dimension; Python
    # builds one per dimension, so the arm is the three constructors.
    "FreeVar::Continuous": ("FreeVar.length", "FreeVar.angle", "FreeVar.scalar"),
    "FreeValue::Continuous": ("FreeValue.length", "FreeValue.angle", "FreeValue.scalar"),
    # --- a kind no edge presents ------------------------------------
    # An edge on a periodic spline (a closed fitted section loop) is read
    # as its clamped view over the edge's span, a spline, so a selection
    # by kind sees `Nurbs` and the periodic kind never reaches Python.
    "CurveKind::Periodic": "CurveKind.Nurbs",
    # --- the placement model's members ------------------------------
    # The world is the node `Doc.world` answers; a constraint's id is
    # what `MateRef.constraint` answers.
    "Node::World": "Doc.world",
    "MateRef::id": "MateRef.constraint",
    # A mate's value: `pncad.Value` is a node's evaluated value, so the
    # constraint's value class is `MateValue`, and its fields are
    # spelled there.
    "Value::coord": "MateValue.coord",
    "Value::by": "MateValue.by",
    # A part's own census findings, carried: a route is three facts and
    # Python reads all three without holding the type, and the
    # finding's nodes are said from the part's (`str(row.finding)`), a
    # carried coincidence's from the part's document it holds.
    "CarriedAtRestFinding::route": "CarriedAtRestFinding.of",
    "CarriedAtRestFinding::held": "CarriedAtRestFinding.finding",
    "CarriedAtRestFinding::read": "CarriedAtRestFinding.census",
    "CarriedInterference::route": "CarriedInterference.of",
    "CarriedInterference::read": "CarriedInterference.census",
    "CarriedCoincidence::route": "CarriedCoincidence.of",
    "CarriedCoincidence::doc": "CarriedCoincidence.finding",
    # A carried overlap's bodies are said from the part's document too,
    # in the row that carries it.
    "CarriedInterference::doc": "CheckFinding.headline",
    "DocEdit::SetProduct": "Doc.set_product",
    # A mate's sense and orientation, held together where its kind
    # fixes a direction: Python's `Mate` reads them as its own `sense`
    # and `orient`.
    "Mate::sensed": "Mate.sense",
    # A bundle with no mate goes whole: `Doc.remove_mate` on any of its
    # values writes this edit (`DocEdit::removing`) and answers the
    # others' addresses.
    "DocEdit::RemoveConstraints": "Doc.remove_mate",
    # The VERDICT's three arms are `status`, not `variant`: `variant`
    # beside it is the failure's own arm, which is why the two words
    # are separate here (`ResolveError`/`ResolveIndeterminate` in
    # `BOUND_AS`).
    "Resolution::Resolved": "Resolution.status",
    "Resolution::Failed": "Resolution.status",
    "Resolution::Indeterminate": "Resolution.status",
    # `reason` rather than `variant`, the word this door has always
    # carried.
    "SelectRefusal::InBand": "SelectRefusal.reason",
    "SelectRefusal::TiedDisagrees": "SelectRefusal.reason",
    "SelectRefusal::Unreadable": "SelectRefusal.reason",
    "SelectRefusal::OffsetUnread": "SelectRefusal.reason",
    "SelectRefusal::LeanUnread": "SelectRefusal.reason",
    "SelectRefusal::TurnUnread": "SelectRefusal.reason",
    "SelectRefusal::NoTurnAsked": "SelectRefusal.reason",
    "SelectRefusal::NotAPlane": "SelectRefusal.reason",
    "SelectRefusal::FaceUnresolved": "SelectRefusal.reason",
    "SelectRefusal::NotALength": "SelectRefusal.reason",
    "SelectRefusal::BadValue": "SelectRefusal.reason",
    "SelectRefusal::Band": "SelectRefusal.reason",
    "SelectRefusal::Frame": "SelectRefusal.reason",
    "SelectRefusal::Family": "SelectRefusal.reason",
    "SelectRefusal::NoMember": "SelectRefusal.reason",
    "SelectRefusal::Unmarked": "SelectRefusal.reason",
    # The one door that reports MANY faults at once, so the word rides
    # the FINDING rather than the exception: `len(findings) ==
    # failure_count`, one `variant` each (`crates/pncad-py/src/
    # validation.rs`).
    "ValidationError::OutsideSessionBox": "ValidationFinding.variant",
    "ValidationError::PastRoundingReach": "ValidationFinding.variant",
    "ValidationError::SessionBoxUnshown": "ValidationFinding.variant",
    "ValidationError::SessionBoxUncovered": "ValidationFinding.variant",
    "ValidationError::Band": "ValidationFinding.variant",
    "ValidationError::Unmovable": "ValidationFinding.variant",
    "ValidationError::DanglingDescription": "ValidationFinding.variant",
    "ValidationError::UncertifiableSurface": "ValidationFinding.variant",
    "ValidationError::PoisonedSurfaceDescription": "ValidationFinding.variant",
    "ValidationError::ApproxCertification": "ValidationFinding.variant",
    "ValidationError::ScrewCertification": "ValidationFinding.variant",
    "ValidationError::ApproxLaneUnsupported": "ValidationFinding.variant",
    "ValidationError::SheetApexReached": "ValidationFinding.variant",
    "ValidationError::PoisonedSurfaceDatum": "ValidationFinding.variant",
    "ValidationError::PoisonedCurveDatum": "ValidationFinding.variant",
    "ValidationError::CreasedSurface": "ValidationFinding.variant",
    "ValidationError::CreasedCurve": "ValidationFinding.variant",
    "ValidationError::EdgeCertification": "ValidationFinding.variant",
    "ValidationError::DescriptionNotAdjacent": "ValidationFinding.variant",
    "ValidationError::PlanarFaceResidual": "ValidationFinding.variant",
    "ValidationError::PlanarFaceEscalated": "ValidationFinding.variant",
    "ValidationError::PlanarBoundaryResidual": "ValidationFinding.variant",
    "ValidationError::PlanarBoundaryEscalated": "ValidationFinding.variant",
    "ValidationError::SliverDihedral": "ValidationFinding.variant",
    "ValidationError::NoDihedralArm": "ValidationFinding.variant",
    "ValidationError::TransverseNotIntrinsic": "ValidationFinding.variant",
    "ValidationError::MixedDihedral": "ValidationFinding.variant",
    "ValidationError::EdgeTurnFolds": "ValidationFinding.variant",
    "ValidationError::TurnFolds": "ValidationFinding.variant",
    "ValidationError::TurnUndecidedAtRest": "ValidationFinding.variant",
    "ValidationError::ScaffoldAtRest": "ValidationFinding.variant",
    "ValidationError::JoinableVertexAtRest": "ValidationFinding.variant",
    "ValidationError::JoinUndecidedAtRest": "ValidationFinding.variant",
    "ValidationError::TangentNotIntrinsic": "ValidationFinding.variant",
    "ValidationError::LaminaWedge": "ValidationFinding.variant",
    "ValidationError::LoopRoleInverted": "ValidationFinding.variant",
    "ValidationError::LoopTurnUndecided": "ValidationFinding.variant",
    "ValidationError::LoopTurnUncertified": "ValidationFinding.variant",
    "ValidationError::LoopEnclosesNothing": "ValidationFinding.variant",
    "ValidationError::CurvedSenseInverted": "ValidationFinding.variant",
    "ValidationError::CurvedSideUnread": "ValidationFinding.variant",
    "ValidationError::SeamRegionOvercovered": "ValidationFinding.variant",
    "ValidationError::SeamRegionCoverUnresolved": "ValidationFinding.variant",
    "ValidationError::TorusFaceOutsideItsLoops": "ValidationFinding.variant",
    "ValidationError::ChartSingularityNotAVertex": "ValidationFinding.variant",
    "ValidationError::ChartSingularityUndecided": "ValidationFinding.variant",
    "ValidationError::WrapTipOffChartSingularity": "ValidationFinding.variant",
    "ValidationError::WrapTipUndecided": "ValidationFinding.variant",
    "ValidationError::WrapTipWithoutChartSingularity": "ValidationFinding.variant",
    "ValidationError::NegativeVolume": "ValidationFinding.variant",
    "ValidationError::SliverInsideOut": "ValidationFinding.variant",
    "ValidationError::MergeableFacesAtRest": "ValidationFinding.variant",
    "ValidationError::MergeUndecidedAtRest": "ValidationFinding.variant",
    "ValidationError::VolumeUncomputable": "ValidationFinding.variant",
    "ValidationError::VolumeSignUnresolved": "ValidationFinding.variant",
    "ValidationError::OrientationUndecided": "ValidationFinding.variant",
    "ValidationError::Pcurve": "ValidationFinding.variant",
    "ValidationError::RingMeetsOuter": "ValidationFinding.variant",
    "ValidationError::RingContactEscalated": "ValidationFinding.variant",
    "ValidationError::RingContactUnread": "ValidationFinding.variant",
    "ValidationError::RingOutsideOuter": "ValidationFinding.variant",
    "ValidationError::RingNestingUndecided": "ValidationFinding.variant",
    "ValidationError::CycleOffFaceSide": "ValidationFinding.variant",
    "ValidationError::CycleSideUndecided": "ValidationFinding.variant",
    "ValidationError::FaceRegionUnbuilt": "ValidationFinding.variant",
    "ValidationError::RingWoundWithFace": "ValidationFinding.variant",
    "ValidationError::LoopsNotShownApart": "ValidationFinding.variant",
    "ValidationError::LoopPlaceUnread": "ValidationFinding.variant",
    "ValidationError::EssentialCyclesUnpaired": "ValidationFinding.variant",
    "ValidationError::RingMeetsRing": "ValidationFinding.variant",
    "ValidationError::RingPairContactEscalated": "ValidationFinding.variant",
    "ValidationError::RingPairContactUnread": "ValidationFinding.variant",
    "ValidationError::RingInsideRing": "ValidationFinding.variant",
    "ValidationError::RingPairNestingUndecided": "ValidationFinding.variant",
    "ValidationError::PinchCornerCrossed": "ValidationFinding.variant",
    "ValidationError::PinchCornerEscalated": "ValidationFinding.variant",
    "ValidationError::LoopCrossesItself": "ValidationFinding.variant",
    "ValidationError::LoopSelfMeetingUndecided": "ValidationFinding.variant",
    "ValidationError::TiedVertexUnread": "ValidationFinding.variant",
    "ValidationError::EdgeIntoCornerUnparted": "ValidationFinding.variant",
    "ValidationError::ShellWinding": "ValidationFinding.variant",
    "ValidationError::SolidOuterShells": "ValidationFinding.variant",
    "ValidationError::ShellRoleUndecided": "ValidationFinding.variant",
    "ValidationError::UnrecordedContact": "ValidationFinding.variant",
    "ValidationError::StaleContactDeclaration": "ValidationFinding.variant",
    "ValidationError::ContactContradicted": "ValidationFinding.variant",
    "ValidationError::CensusEscalated": "ValidationFinding.variant",
    "ValidationError::CensusUnsupported": "ValidationFinding.variant",
    "ValidationError::CensusLaneUnsupported": "ValidationFinding.variant",
    "ValidationError::CensusUndecidable": "ValidationFinding.variant",
    "ValidationError::FaceThroughEdgeWedge": "ValidationFinding.variant",
    "ValidationError::FaceThroughEdgeWedgeUndecided": "ValidationFinding.variant",
    "ValidationError::CoincidentWedgesOverlap": "ValidationFinding.variant",
    "ValidationError::CoincidentWedgesOverlapUndecided": "ValidationFinding.variant",
    "ValidationError::BoundaryCrossesItself": "ValidationFinding.variant",
    "ValidationError::BoundaryCrossesItselfUndecided": "ValidationFinding.variant",
    "ValidationError::ArcEndOffCorner": "ValidationFinding.variant",
    "ValidationError::InstanceInterference": "ValidationFinding.variant",
    "ValidationError::SameSideInterference": "ValidationFinding.variant",
    "ValidationError::TouchInterference": "ValidationFinding.variant",
    "ValidationError::CuspEdgesMissing": "ValidationFinding.variant",
    "ValidationError::MaterialOnBothSides": "ValidationFinding.variant",
    "ValidationError::DanglingTopology": "ValidationFinding.variant",
    "ValidationError::DanglingGeometry": "ValidationFinding.variant",
    "ValidationError::NextPrevMismatch": "ValidationFinding.variant",
    "ValidationError::LoopCycleOverrun": "ValidationFinding.variant",
    "ValidationError::ParentLoopMismatch": "ValidationFinding.variant",
    "ValidationError::UnreachableHalfEdge": "ValidationFinding.variant",
    "ValidationError::EdgeHalvesIdentical": "ValidationFinding.variant",
    "ValidationError::EdgeSlotBackpointerMismatch": "ValidationFinding.variant",
    "ValidationError::HalfEdgeUnclaimed": "ValidationFinding.variant",
    "ValidationError::HalfEdgeMultiplyClaimed": "ValidationFinding.variant",
    "ValidationError::EdgeNotAntiparallel": "ValidationFinding.variant",
    "ValidationError::EmanatingStartMismatch": "ValidationFinding.variant",
    "ValidationError::EmptyLoopVertexWithEmanating": "ValidationFinding.variant",
    "ValidationError::LoneVertexWithIncidence": "ValidationFinding.variant",
    "ValidationError::VertexOrbitOverrun": "ValidationFinding.variant",
    "ValidationError::OrbitForeignMember": "ValidationFinding.variant",
    "ValidationError::SplitVertexOrbit": "ValidationFinding.variant",
    "ValidationError::OuterListedAsRing": "ValidationFinding.variant",
    "ValidationError::BackPointerMismatch": "ValidationFinding.variant",
    "ValidationError::OrphanEntity": "ValidationFinding.variant",
    "ValidationError::MultiplyOwned": "ValidationFinding.variant",
    "ValidationError::OrphanGeometry": "ValidationFinding.variant",
    "ValidationError::SolidWithoutShells": "ValidationFinding.variant",
    "ValidationError::ShellWithoutFaces": "ValidationFinding.variant",
    "ValidationError::EdgeAcrossShells": "ValidationFinding.variant",
    "ValidationError::MissingProvenance": "ValidationFinding.variant",
    "ValidationError::LeakedProvenance": "ValidationFinding.variant",
    "ValidationError::ScaffoldingEmptyLoop": "ValidationFinding.variant",
    "ValidationError::ScaffoldingStrutVertex": "ValidationFinding.variant",
    "ValidationError::ShellDisconnected": "ValidationFinding.variant",
    "ValidationError::NoCarrierShared": "ValidationFinding.variant",
    "ValidationError::LeakedNullFaceRecord": "ValidationFinding.variant",
    "ValidationError::StaleNullFaceLoop": "ValidationFinding.variant",
    "ValidationError::StaleNullFaceOwnership": "ValidationFinding.variant",
    "ValidationError::NoCarrierAtRest": "ValidationFinding.variant",
    "ValidationError::NullFaceAtRest": "ValidationFinding.variant",
    # --- an arm or a field that crosses as a DOOR ------------------
    # An analyzed axis's DIMENSION, which is the parameter's own — the
    # field is `dim` in the kernel and the reader is `dimension`, the
    # word every other Python door in this vocabulary spells it with
    # (`Distribution.dimension`, `Measurement.dimension`).
    "AnalyzedParam::dim": "AnalyzedParam.dimension",
    # The lattice's closed loop is handed to `Node.profile` opaquely and
    # read back only as two counts.
    "ClosedLoop::loop_": "ClosedLoop.vertex_count",
    "ClosedLoop::program": "ClosedLoop.step_count",
    # An ended path is handed to `Node.path` the same way.
    "OpenPath::chain": "OpenPath.leg_count",
    "OpenPath::program": "OpenPath.step_count",
    # `Tied` is the arm the namesake spells; `Unique` is that attribute
    # being false.
    "Denotation::Unique": "Denotation.tied",
    # The structural-slot edit, reached through one door per slot rather
    # than by naming the arm — `bind_v_degree_param` builds this arm.
    "DocEdit::SetStructuralParam": "DocEdit.bind_v_degree_param",
    # THE RUST RUN'S OWN FIELDS, under a Python class that is a different
    # type: `pncad.pyi`'s `Evaluation` is the binding's captured
    # (document, evaluation) pair. Four of its public fields carry names
    # the pair spells anyway (`order`, `recomputed`, `reused`,
    # `part_evaluations`); these are the rest. `prior_refused` is the
    # `PriorRefusal` entry's sentence in `NOT_BOUND` — the fact reaches
    # Python as `reused` being 0 with every node recomputed.
    "Evaluation::document": "Doc.id",
    "Evaluation::prior_refused": "Evaluation.reused",
    # The run's variable bindings are what `reading` evaluates over.
    "Evaluation::env": "Evaluation.reading",
    # The maintenance travels with the document handed back, so it is
    # read off that `Doc` rather than off the outcome
    # (`crates/pncad-py/src/py/refactor.rs`).
    "InlineOutcome::maintenance": "Doc.last_maintenance",
    "FlattenOutcome::maintenance": "Doc.last_maintenance",
    # One patch at a time, by index, beside `patch_count`.
    "Mesh::patches": "Mesh.patch",
    # The entity-kind filter, named for what it does at the door.
    "NamePat::kind": "NamePat.of_kind",
    # Spelled out, as the stub spells every direction.
    "Ray::dir": "Ray.direction",
    # The nested patterns a segment pattern matches its arguments with.
    "SegPat::args": "SegPat.of",
    # The alternatives, named for the door that takes them.
    "Selector::alts": "Selector.any_of",
    # As `InlineOutcome` below: the maintenance rides the document each
    # half is handed back on.
    "SplitOutcome::remainder_maintenance": "Doc.last_maintenance",
    "SplitOutcome::part_maintenance": "Doc.last_maintenance",
}

#: **The arms rule 1 accounts for by a same-named PROPERTY, written
#: down.**
#:
#: THE RULE: a snake-cased attribute is a spelling of an arm only
#: where this table says which question it answers. Rule 1 cannot ask
#: that — a property is how a field getter is spelled too, so an arm
#: is accounted the moment a FIELD of its own payload happens to carry
#: the arm's word. `InterfaceCrossing::Mate` was accounted that way
#: for the life of a `mate` getter that answered the crossing's
#: provenance id and said nothing about the arm, and the arm's absence
#: from `MEMBERS_BOUND_AS` — where it belongs, as a tag word — was
#: invisible until the field went. The blind spot is named at the top
#: of this file; this is the part of it a list can close. Every arm
#: accounted this way is here or `test_every_arm_accounted_by_a_
#: property_is_listed` fails naming it, so the next one is WRITTEN
#: rather than assumed, and a reader can see which kind it is.
#:
#: Rule 1's verdict does not move: each of these is accounted, and
#: none of them owes a `MEMBERS_BOUND_AS` row today.
ARMS_SPELLED_BY_A_PROPERTY = {
    # A PREDICATE for the arm: true exactly when the value is that
    # arm, which is the arm, read. `Denotation`'s prose says so.
    "Denotation::Tied": "Denotation.tied",
    # The arm's PAYLOAD, not the arm: the mesh index the refusal
    # carries, and the snapshot invariant's own sentence. Each arm
    # itself crosses as the tag word beside them
    # (`variant == "mesh_index"`, `variant == "snapshot"`), which is
    # the `InterfaceCrossing::Mate` shape exactly — accounted by a
    # word that is about something else.
    "NodePickError::Index": "NodePickError.index",
    "PersistError::Snapshot": "PersistError.snapshot",
    # A coincidence of words: `EditError.index` is the payload's
    # position (a transform's step, a list entry), and the arm, an index
    # refused as declared, crosses as the tag word `variant == "index"`.
    "EditError::Index": "EditError.index",
    # The arm's PAYLOAD, whole: the value the arm carries, `None` on
    # every other arm. Each arm itself crosses as the tag word beside
    # it (`variant == "interference"`, `"carried_interference"`,
    # `"at_rest"`, `"carried"`).
    "CheckEvidence::Interference": "CheckEvidence.interference",
    "CheckEvidence::CarriedInterference": "CheckEvidence.carried_interference",
    "CheckEvidence::CarriedCoincidence": "CheckEvidence.carried_coincidence",
    "CheckEvidence::AtRest": "CheckEvidence.at_rest",
    "AtRestEvidence::Carried": "AtRestEvidence.carried",
    # A FIELD getter that shares the arm's word by accident: `read` is
    # the slot's read a stranded or outside-world refusal carries. The
    # `Read` arm itself crosses as the tag word (`variant ==
    # "read_failed"`, `"read_poisoned"`, `"unknown_node"`), with its
    # node as `node`.
    "ProductError::Read": "ProductError.read",
}

#: Members with no Python spelling at all, by family — `NOT_BOUND`'s three
#: families, for their reasons, one level in.
#:
#: `different-shape` and `behind-a-door` read as they do above. A `gap:`
#: entry is OWED WORK and names the id that owns it. One of the ids here
#: is chartered in `FAMILIES` by this rule's first run — the five
#: `DocEdit` arms no Python constructor builds; the rule's other
#: findings, the two `Datum` arms, the `Mesh` field and the `Sweep` and
#: `Path` node arms, are bound and gone from this table.
MEMBERS_NOT_BOUND = {
    # A `⊔`'s piece as an evaluation holds it (`editor_core::Piece`),
    # which shares its name with Python's profile `Piece` and nothing
    # else: Python reads a `⊔`'s pieces as the bodies its value holds,
    # and a pick (`Doc.pick`) reads one, so no piece is a value of its
    # own there.
    "Piece::bodies": INTERIOR,
    "Piece::carry": INTERIOR,
    "Piece::family": INTERIOR,
    "Piece::read": INTERIOR,
    "Piece::table": INTERIOR,
    "Piece::through": INTERIOR,
    # The document a report was taken of, which the kernel's `render`
    # checks it is handed. Python's `McReport` holds that document
    # itself and renders from it, so there is no second document to
    # check against and no id to read back.
    "McReport::document": SHAPE,
    # The same for the checks report and its refusal: Python's
    # `ChecksReport` holds the evaluated document and speaks from it,
    # and `CheckRefusal` is raised with the message already spoken.
    "ChecksReport::document": SHAPE,
    # Only a report split at rest pends on a check
    # (`run_checks_at_rest_on`); Python's `run_checks` is synchronous,
    # so its report never does.
    "ChecksReport::pending": INTERIOR,
    "CheckRefusal::document": SHAPE,
    # THE PATH VERBS' ARC SPECS, one family. A spec's fields are its
    # CONSTRUCTOR's arguments — `Bulge(p, b)`, `Center(c, winding, p)` —
    # and nothing reads one back: the spec is consumed by the verb it is
    # passed to. `Side` and the radius sign are the same
    # `different-shape` argument the selector plumbing carries.
    "ArcLen::r": SHAPE,
    "ArcLen::side": SHAPE,
    "ArcLen::len": SHAPE,
    "Bulge::p": SHAPE,
    "Bulge::b": SHAPE,
    "Center::c": SHAPE,
    "Center::winding": SHAPE,
    "Center::p": SHAPE,
    "End::p": SHAPE,
    "Radius::r": SHAPE,
    "Radius::side": SHAPE,
    "Sweep::r": SHAPE,
    "Sweep::side": SHAPE,
    "Sweep::angle": SHAPE,
    "Via::q": SHAPE,
    "Via::p": SHAPE,
    # The census's verdicts on the pair are the kernel's own story, read
    # through `ValidationFinding` where a body is validated; the finding
    # names its copies and site, which is what a caller acts on.
    "InterferenceFinding::evidence": SHAPE,
    # A volume is a sum of closed forms at the scalar beside an enclosure
    # of the rest, kept apart so that the first holds its tangent and its
    # expression. Python's scalar is a float, which has neither: it reads
    # the two together, as `volume` and `surface_area` with their pads.
    "MassProperties::closed": SHAPE,
    "MassProperties::quadrature": SHAPE,
    # The replay structure is the lattice's own bookkeeping; no Python
    # value is ever one.
    "ClosedLoop::structure": INTERIOR,
    "OpenPath::structure": INTERIOR,
    # THE THREE EDITS STILL WITH NO PYTHON DOOR, and each is a
    # different sentence now that LIB-EDITS has built the two that
    # were only missing. Those two left this roster ENTIRELY rather
    # than moving into `MEMBERS_BOUND_AS`: `DocEdit.set_param` and
    # `DocEdit.rebind` spell `SetParam` and `Rebind` namesake for
    # namesake, and rule 1 accounts a member the stub spells. Their
    # doors are the CONTINUOUS slot edit — one door for every slot,
    # the opposite decision from the three `bind_*_param` doors,
    # because the continuous slots are the whole named alphabet
    # `EditError.slot` publishes and this door reads it in the other
    # direction — and the one name repair, whose halves take the role
    # suffix `EditError.from_kind` / `to_kind` take, for the reason
    # those two do: `from` is a Python keyword.
    #
    # The WITNESS PAIR is the appearance four's argument at a second
    # pair of types: `crates/pncad/src/document.rs` does not carry
    # `WitnessDatum` or `BranchCertification` at all, so the arms have
    # no payload a consumer of that module can name — in Rust or in
    # Python. Filed as
    # `work/pydoor/the-witness-edits-need-a-facade-type.md`.
    #
    # The EXPRESSION-PATH edit is neither: its payload is curated
    # (`ExprPath` is `EditError.path`) and the constructor is
    # mechanical. It waits on the shape of its address, which is still
    # a slot and is to change:
    # `work/refs/set-expression-is-still-slot-addressed.md`.
    "VarDecl::Text": f"{GAP}: B-TEXT no `VarDecl` constructor builds this arm",
    "VarDecl::Font": f"{GAP}: B-TEXT no `VarDecl` constructor builds this arm",
    "DocEdit::SetExpression": f"{GAP}: B-DOC-EDITS no `DocEdit` constructor builds this arm",
    "DocEdit::ReWitness": f"{GAP}: B-DOC-EDITS no `DocEdit` constructor builds this arm",
    "DocEdit::ReWitnessBulk": f"{GAP}: B-DOC-EDITS no `DocEdit` constructor builds this arm",
    # THE APPEARANCE FOUR, and the reason is the FAÇADE's rather than
    # this file's: `crates/pncad/src/document.rs` carries `AttrKind` and
    # leaves `Attr`, `AttrSet` and the record types out, because nothing
    # a consumer of that module holds answers in them. An arm whose
    # payload the façade does not carry has nothing for a Python
    # constructor to take, and the metadata pair is the same sentence at
    # `MetaValue`.
    "DocEdit::SetAppearance": SHAPE,
    "DocEdit::ClearAppearance": SHAPE,
    "DocEdit::SetAppearanceMeta": SHAPE,
    "DocEdit::ClearAppearanceMeta": SHAPE,
    # The epoch is minted per run and is not a caller's choice, which is
    # `EvalOptions`'s own sentence one rung in. The appearance
    # resolution is the appearance family the façade leaves out (see the
    # `DocEdit` rows).
    # The groups a part below leaves out of its world: Python reads
    # them where a door refuses over them, `ExportError` with
    # `variant == "unplaced_below"`, its `parts` naming each.
    "Evaluation::epoch": INTERIOR,
    # The records each part's run built (the symbolic scalar's session),
    # which ride the evaluation for the gather and the drive; a Python
    # caller reads a part's value, never its scope's record.
    "Evaluation::parts_sym": INTERIOR,
    "Evaluation::appearance": SHAPE,
}


class TestBindingCensus(unittest.TestCase):
    def setUp(self):
        self.curated = curated_names()
        self.top, self.members = stub_surface()
        self.attributes = stub_attributes()
        self.declarations = curated_declarations()

    def test_the_census_is_not_vacuous(self):
        """Floors on both scanners, picked by measurement.

        The Rust guard asserts `exported.len() > 150` for the same
        reason: a scanner that returned nothing would satisfy every
        set difference below and the guard would pass having read
        nothing. Measured at LIB-G15's merge base: 328 curated names,
        96 top-level stub names, 364 `Class.member` spellings — a
        SNAPSHOT, and the reason the floors below are the assertion
        and these numbers are not. The
        floors sit below those with room for ordinary shrinkage and
        far above zero.
        """
        self.assertGreater(
            len(self.curated), 300, "the façade's curated lists shrank drastically"
        )
        self.assertGreater(
            len(self.top), 75, "the stub scanner found almost nothing"
        )
        self.assertGreater(
            len(self.members), 250, "the member scanner found almost nothing"
        )
        # And the same floor on the RUST side of the member rule, whose
        # scanner is a whole second reader: 104 matched declarations
        # carrying 616 members at this unit's merge base. A resolver that
        # answered nothing would satisfy the member obligation vacuously,
        # exactly as an empty curated set would satisfy the name one.
        self.assertGreater(
            len(self.declarations),
            60,
            "no curated name resolved to a declaration with members",
        )
        self.assertGreater(
            sum(len(members) for _decl, members in self.declarations.values()),
            400,
            "the declaration scanner found almost no members",
        )

    def test_every_bound_as_spelling_exists_in_the_stub(self):
        """A mapping to a spelling the stub does not declare is a
        claim nobody is checking — the failure mode that would make
        this whole roster decorative."""
        # A row's spelling is one name, or a tuple of names when one
        # member crosses as several (a wrapping arm flattened into its
        # payload's words); each must exist.
        absent = sorted(
            f"{name} -> {spelling}"
            for table in (BOUND_AS, MEMBERS_BOUND_AS)
            for name, spellings in table.items()
            for spelling in (spellings if isinstance(spellings, tuple) else (spellings,))
            if spelling not in self.top and spelling not in self.members
        )
        self.assertEqual(
            absent,
            [],
            "a bound-as roster names Python spellings pncad.pyi does not "
            "declare",
        )

    def test_the_two_rosters_are_disjoint(self):
        overlap = sorted(set(BOUND_AS) & set(NOT_BOUND))
        overlap += sorted(set(MEMBERS_BOUND_AS) & set(MEMBERS_NOT_BOUND))
        self.assertEqual(overlap, [], "a name cannot be both bound and unbound")

    def test_every_not_bound_family_is_one_of_the_three(self):
        bad = sorted(
            f"{name}: {family}"
            for table in (NOT_BOUND, MEMBERS_NOT_BOUND)
            for name, family in table.items()
            if family not in (SHAPE, INTERIOR)
            and not family.startswith(f"{GAP}: ")
        )
        self.assertEqual(
            bad,
            [],
            f"a NOT_BOUND family must be {SHAPE!r}, {INTERIOR!r}, "
            f"or '{GAP}: <ID> <prose>'",
        )

    def test_every_gap_entry_names_a_defined_id(self):
        """**The pointers resolve — both id spaces, mechanically.**

        A `gap:` entry is OWED WORK, and the id after the colon is
        what a dispatcher works from. Before this guard those ids were
        free prose, and half of them read `register B <something>` —
        a pointer at a PARAGRAPH of LIB's log's (recoverable by
        `docs/doc-ledger/lib-leaves-the-tracker.md`) "LIB residual
        register", which is not an enumeration and cannot be
        dispatched against. So each entry now names exactly one id
        and each id must be defined:

        - an audit citation (`G` + digits) must be a gap
          `docs/guide/north-star-audit.md` actually defines, read off
          that page's own gap tables by [`audit_gap_ids`] — the
          cross-document half, which is what stops a citation from
          drifting when the page is re-cut;
        - anything else must be a `FAMILIES` key, chartered here.

        And it decays, like every other roster in this file: a
        `FAMILIES` entry no `gap:` entry cites is a charter for work
        nobody is tracking, which is the same failure as a stale
        exclusion — it fails here rather than sitting as decoration.

        **What this does NOT claim** (the module docstring says it
        too, and it matters most here): not that the cited id is the
        RIGHT owner for that door, only that it RESOLVES. `G18` being
        a defined gap is checkable; `assemble` being G18's work rather
        than the closed G15's is a reading, made by hand at the entry.
        Nor does
        it claim the prose after the id is accurate — only that there
        IS prose, because an entry reduced to a bare tag loses the one
        thing a human reader can use.
        """
        defined = audit_gap_ids()
        self.assertGreater(
            len(defined),
            12,
            "the audit page's gap tables parsed to almost nothing — its shape "
            "changed and this guard was about to pass vacuously",
        )
        bad = []
        cited = set()
        entries = sorted(NOT_BOUND.items()) + sorted(MEMBERS_NOT_BOUND.items())
        for name, family in entries:
            if not family.startswith(f"{GAP}: "):
                continue
            words = family[len(f"{GAP}: ") :].split()
            if len(words) < 2:
                bad.append(f"{name}: {family!r} — an id and then no prose")
                continue
            gap_id = words[0]
            cited.add(gap_id)
            if gap_id.startswith("G") and gap_id[1:].isdigit():
                if gap_id not in defined:
                    bad.append(
                        f"{name}: cites {gap_id}, which north-star-audit.md's "
                        "gap tables do not define"
                    )
            elif gap_id not in FAMILIES:
                bad.append(
                    f"{name}: cites {gap_id}, which FAMILIES does not charter"
                )
        self.assertEqual(
            bad,
            [],
            "a 'gap:' entry must name an audit gap id the page defines, or a "
            "FAMILIES key, and then say something readable about it",
        )
        uncited = sorted(set(FAMILIES) - cited)
        self.assertEqual(
            uncited,
            [],
            "FAMILIES charters work no NOT_BOUND entry cites — either the "
            "entries moved off it (drop the charter) or the id is a placeholder "
            "for work nobody is tracking",
        )

    def test_every_curated_name_is_bound_or_listed(self):
        """**The obligation, mechanical.**

        A door curated into the Rust façade and never spelled in
        Python fails here, at the moment it is curated, naming itself
        — which is what nothing was doing when the assembly, checks,
        picking, expression-read and content-pin families accumulated.
        """
        unaccounted = unaccounted_names(self.curated, self.top)
        self.assertEqual(
            unaccounted,
            [],
            f"{len(unaccounted)} curated façade name(s) are neither bound in "
            "Python nor listed: bind each, or add it to BOUND_AS with the "
            "Python spelling that answers the same question, or to NOT_BOUND "
            "with the family it belongs to (a 'gap:' entry must name the "
            "pointer that owns the work).",
        )

    def test_every_member_of_a_matched_type_is_spelled_or_listed(self):
        """**The member obligation, mechanical.**

        Rule 1 accounts a curated name by SPELLING, which is exactly as
        strong as the coincidence that the two sides picked the same
        word. Where that name resolves to an enum or a struct, this is
        what the match actually buys: the members the Python namesake
        spells, and nothing else. A member it does not spell is a door
        that may or may not exist, and it fails here until someone says
        which.

        `Datum::FaceFrame` is why. The curated `Datum` is `editor_core`'s
        AUTHORING enum and `pncad.pyi`'s is the read-side value — two
        types, one word — so a whole authoring arm was unbound behind a
        name-for-name match for the life of the family chartered to bind
        it. `Node::Union` and `DocEdit::SetMembers` were the same shape
        behind two more names this file accounts whole.
        """
        unaccounted = unaccounted_members(self.members)
        self.assertEqual(
            unaccounted,
            [],
            f"{len(unaccounted)} member(s) of a curated type Python spells "
            "identically are neither spelled by the namesake nor listed: "
            "spell each on the namesake (an arm as a same-named class "
            "attribute or a snake-cased constructor, a field as a same-named "
            "attribute, an enum arm as a tag word on `variant`), or add it to "
            "MEMBERS_BOUND_AS with the Python "
            "spelling that answers the same question, or to MEMBERS_NOT_BOUND "
            "with the family it belongs to.",
        )

    def test_the_member_rule_catches_a_spelling_that_moves(self):
        """**The falsifier, run rather than argued.**

        A guard that has never been seen to fail is a guard nobody has
        checked, and the member rule's whole claim is that a door
        disappearing from the Python side stops being invisible. So the
        rule is run once against a stub surface with `Node.extrude`
        taken out of it: the arm must come back unaccounted, naming
        itself, and must NOT be unaccounted against the real surface.

        `Node::Extrude` is the subject because it is the shift the rule
        is named for — an arm crossing as a snake-cased constructor —
        and because `Node` is exactly the type whose arms rule 1
        accounted whole while `Union` sat unbound behind it.
        """
        moved = {member for member in self.members if member != "Node.extrude"}
        self.assertIn(
            ("Node", "Extrude"),
            unspelled_members(moved),
            "the member rule did not notice a constructor leaving the stub",
        )
        self.assertNotIn(
            ("Node", "Extrude"),
            unspelled_members(self.members),
            "`Node.extrude` is in the stub and the rule should account it",
        )

    def test_every_arm_accounted_by_a_property_is_listed(self):
        """**The accident that hid an arm, made loud.**

        Rule 1 counts a snake-cased property as a spelling of an arm,
        and cannot ask whether the property is about the arm or about
        a field of its payload that shares the word — the second is
        how `InterfaceCrossing::Mate` went unlisted for the life of a
        `mate` getter. So the set is pinned rather than trusted: every
        arm accounted that way is in `ARMS_SPELLED_BY_A_PROPERTY` with
        the question its property answers, and a new one fails here
        until somebody writes down which kind it is.

        Both directions, as every roster here decays: an arm that
        stopped being accounted this way (its property renamed, the
        arm gone, the type no longer curated) leaves the table too.
        """
        self.assertEqual(
            arms_spelled_by_a_property(self.members, self.attributes),
            ARMS_SPELLED_BY_A_PROPERTY,
            "an arm is accounted by a same-named property that this "
            "roster does not list (or a listed one no longer is): say "
            "which question the property answers, or bind the arm",
        )

    def test_the_member_rosters_decay(self):
        """Both directions again, over the set the member rule is about.

        A row for a member the declaration no longer has — renamed,
        deleted, or its type no longer curated or no longer matched by
        rule 1 — is a decision about nothing. So is a row for a member
        the Python namesake has SINCE started spelling, which is how a
        `gap:` row is meant to leave when the door is built.
        """
        declared = {
            f"{name}::{member}"
            for name, (_decl, members) in self.declarations.items()
            for member in members
        }
        unspelled = {
            f"{name}::{member}"
            for name, member in unspelled_members(self.members)
        }
        rows = set(MEMBERS_BOUND_AS) | set(MEMBERS_NOT_BOUND)
        stale = sorted(
            f"{row} (not a member of a curated type rule 1 matches)"
            for row in rows
            if row not in declared
        )
        stale += sorted(
            f"{row} (the Python namesake spells it now; drop the row)"
            for row in rows
            if row in declared and row not in unspelled
        )
        stale += [
            f"{row} (the convention derives it; drop the row)"
            for row in redundant_rows(
                MEMBERS_BOUND_AS, conventional_member_bindings(self.members)
            )
        ]
        self.assertEqual(stale, [], "stale member rows — remove them")

    def test_the_rosters_decay(self):
        """Both directions, exactly as the Rust guard's stale check.

        A roster entry that is no longer a curated façade name, a
        `NOT_BOUND` entry Python has since started binding, or a
        `BOUND_AS` entry whose curated name Python now spells
        identically — each is a stale exclusion claiming a decision
        nobody is making.
        """
        stale = sorted(
            f"{n} (not a curated façade name)"
            for n in set(BOUND_AS) | set(NOT_BOUND)
            if n not in self.curated
        )
        stale += sorted(
            f"{n} (Python binds it top-level now)"
            for n in NOT_BOUND
            if n in self.top
        )
        stale += sorted(
            f"{n} (Python spells it identically now; drop the mapping)"
            for n in BOUND_AS
            if n in self.top
        )
        stale += [
            f"{row} (the convention derives it; drop the mapping)"
            for row in redundant_rows(
                BOUND_AS, conventional_name_bindings(self.curated, self.top)
            )
        ]
        self.assertEqual(stale, [], "stale roster entries — remove them")

    def test_the_conventions_bind_and_their_absence_reds(self):
        """**The conventions, run rather than argued.**

        A convention accounts a name or an arm only where the stub
        declares the spelling it derives, so taking that spelling out
        must bring the name back unaccounted, naming itself. And a row
        saying exactly what a convention derives is redundant: the
        decay tests red it, so the rosters hold only what a convention
        cannot produce.
        """
        top = self.top - {"mm"}
        self.assertNotIn("MM", unaccounted_names(self.curated, self.top))
        self.assertIn(
            "MM",
            unaccounted_names(self.curated, top),
            "the constant convention did not notice `mm` leaving the stub",
        )
        members = self.members - {"EditError.variant"}
        self.assertNotIn("EditError::UnknownNode", unaccounted_members(self.members))
        self.assertIn(
            "EditError::UnknownNode",
            unaccounted_members(members),
            "the tag-word convention did not notice `EditError.variant` "
            "leaving the stub",
        )
        self.assertEqual(
            redundant_rows(
                {"EditError::UnknownNode": "EditError.variant"},
                conventional_member_bindings(self.members),
            ),
            ["EditError::UnknownNode -> EditError.variant"],
            "a member row the convention derives was not read as redundant",
        )
        self.assertEqual(
            redundant_rows(
                {"MM": "mm"}, conventional_name_bindings(self.curated, self.top)
            ),
            ["MM -> mm"],
            "a name row the convention derives was not read as redundant",
        )

    def test_the_tag_word_exclusions_hold_and_decay(self):
        """An excluded enum's arms owe rows: a `Resolution` arm whose row
        is gone comes back unaccounted rather than being waved through
        by its `variant`. And an exclusion naming no matched enum whose
        namesake declares `variant` excludes nothing, so it is stale."""
        trimmed = {
            k: v for k, v in MEMBERS_BOUND_AS.items() if k != "Resolution::Resolved"
        }
        with unittest.mock.patch.dict(globals(), {"MEMBERS_BOUND_AS": trimmed}):
            self.assertIn(
                "Resolution::Resolved",
                unaccounted_members(self.members),
                "an excluded enum's arm with no row was accounted by the "
                "tag-word convention",
            )
        self.assertEqual(
            stale_exclusions({"NoSuchEnum": "made up"}, self.members),
            ["NoSuchEnum"],
            "an exclusion naming no matched enum was not read as stale",
        )
        self.assertEqual(
            stale_exclusions(VARIANT_IS_NOT_THE_ARM, self.members),
            [],
            "VARIANT_IS_NOT_THE_ARM names an enum the tag-word convention "
            "would not apply to anyway — drop the exclusion",
        )



class TestStopWords(unittest.TestCase):
    """`Stop` crosses as `MassMeasurement.stop`'s words, which are its
    variants' own names in snake case (the one-name rule, spelled in each
    language's casing). This row holds the stub's `Literal` to the Rust
    enum, in declaration order, so a variant added, removed or reordered
    on either side reds here rather than reaching a caller as a word no
    `Literal` admits."""

    def test_the_stop_literal_is_stops_variants_in_order(self):
        sweep = resolver()
        crates = sweep.dependency_set(REPO)
        index = sweep.declarations(REPO, crates)
        where = sweep.resolve_curated(REPO, ("prelude",), crates, index)["Stop"]
        decls = [d for stem in sorted(where) for d in where[stem]]
        self.assertTrue(decls, "the prelude's `Stop` resolves to a declaration")
        variants = sweep.declared_members(decls[0])
        # The binding emits `topo::Stop::word()`, so the words are read off
        # that function's own arms: one per variant, in the variants'
        # order, each its variant's name in snake case.
        settle = (REPO / "crates" / "topo" / "src" / "props" / "settle.rs").read_text(
            encoding="utf-8"
        )
        body = re.search(r"impl Stop \{.*?fn word\(self\).*?\{(.*?)\n    \}", settle, re.S)
        self.assertIsNotNone(body, "`topo::Stop::word` is the stop's one spelling")
        arms = re.findall(r'Self::([A-Za-z]+)(?:\([^)]*\))? => "([a-z_]+)"', body.group(1))
        self.assertEqual(
            [variant for variant, _ in arms],
            variants,
            "`Stop::word` spells every variant once, in declaration order",
        )
        self.assertEqual(
            [word for _, word in arms],
            [snake_case(variant) for variant in variants],
            "each stop's word is its variant's name in snake case",
        )
        words = [word for _, word in arms]
        stub = STUB.read_text(encoding="utf-8")
        found = re.search(
            r"class MassMeasurement\b.*?def stop\(self\) -> Literal\[([^\]]*)\]",
            stub,
            re.S,
        )
        self.assertIsNotNone(found, "`MassMeasurement.stop` is a `Literal` in the stub")
        literal = re.findall(r'"([a-z_]+)"', found.group(1))
        self.assertEqual(
            literal,
            words,
            "`MassMeasurement.stop`'s `Literal` must be `topo::Stop::word`'s words, "
            "in the variants' order",
        )

if __name__ == "__main__":
    unittest.main()
