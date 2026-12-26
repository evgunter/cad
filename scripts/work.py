#!/usr/bin/env python3
"""The tracker's one tool. `work/README.md` is the contract this script
enforces; this header says only what the contract does not.

    work.py lint                         every rule in work/README.md
    work.py status [--program P]         the render, to stdout (P: an id, or a group)
    work.py render [--out PATH]          the render, to work/STATUS.md
    work.py new ID --kind K --title T [--program P] [--set key=value ...]
    work.py set ID key=value [key=value ...]
    work.py territory (--base REF | --files LIST) [--branch NAME] [--strict]
    work.py incoming [--base REF] [--program P]   what the base carries into work/P/ that HEAD lacks
    work.py --selftest

STDLIB ONLY, AND ITS OWN FRONT-MATTER READER. The header format is a
subset of YAML small enough to state in one sentence (`key: scalar` and
`key: [a, b]`, nothing nested), so a parser that accepts exactly that
subset is a lint rule, not a limitation: anything a real YAML library
would silently accept beyond it — anchors, block lists, multi-line
strings — is refused here by name. The runner image is not asked for a
library, matching every other cheap tripwire under scripts/.

WHAT LINT CANNOT SEE, stated because a disclosed blind spot is a work
order. Ints in `blocked_on`, `refs` and `pr` are PR or issue numbers
on GitHub and are not resolved AGAINST GITHUB — the tracker is version
control and does not call out; to have a blocker checked, name the
item instead of the number. Territory globs are matched with
`fnmatch`, where `*` crosses `/` — `crates/mesh/*` is the whole crate,
which is what every territory in the tree means by it.
"""

from __future__ import annotations

import argparse
import datetime as dt
import fnmatch
import os
import re
import shutil
import subprocess
import sys
import tempfile
from collections import defaultdict
from dataclasses import dataclass, field

WORK = "work"
STATUS_FILE = "work/STATUS.md"
FREE_FILES = {"README.md", "STATUS.md"}       # unparsed, at the top of work/
NARRATIVE = {"plan.md", "log.md", "process-observations.md"}   # inside a program, unparsed
LOG_EXEMPT = {"docs/DUAL-REVIEW-LOG.md",     # the non-program logs in docs/
              "docs/DESIGN-FORK-LOG.md",
              "docs/OPUS-FIRST-LOG.md"}
LOG_EXEMPT_DUAL = "docs/DUAL-REVIEW-LOG.md"
STALE_DAYS = 14


def _dual_review_log():  # a module loaded by path: its file name has a hyphen
    import importlib.util
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "dual-review-log.py")
    spec = importlib.util.spec_from_file_location("dual_review_log", path)
    assert spec is not None and spec.loader is not None
    mod = importlib.util.module_from_spec(spec)
    sys.modules.setdefault("dual_review_log", mod)
    spec.loader.exec_module(mod)
    return mod

KINDS = ("program", "unit", "issue", "ruling")
ITEM_STATUS = ("open", "spec", "dispatched", "review", "closed", "parked", "deferred")
# The two not-now statuses, ordered last above so a slate lists them furthest
# from dispatchable: `parked` waits on a named trigger, `deferred` is a
# ratified not-now whose reason is prose in the body (see work/README.md).
RULING_STATUS = ("open", "closed")
# A PROGRAM's status is about the track, not about a row. Two facts tell the
# three apart: whether an orchestrator holds the track, and whether anything on
# it can be picked up (`DISPATCHABLE`, below). Only the second is in the tree,
# so it is the only one lint checks; `active` is the program's own word.
# `blocked` never has an orchestrator BY CONSTRUCTION: an orchestrator that has
# run out of non-blocked units cuts the blocked rows into a new program and
# closes what it finishes, rather than holding a whole track hostage to its
# slowest blocker (Ev, in chat, 2026-09-21; work/README.md).
# There is no `closed`: a program that closes is DELETED in the sweep that
# closes it, so a closed program is an ABSENT one and no status has to say so.
PROGRAM_STATUS = ("ready", "active", "blocked")
# A program's place in the hierarchy the board shows (work/README.md, "The
# header"): `kernel/boolean/split`. The directories stay flat, so re-filing a
# program edits one header line and no `work/<id>/` citation moves.
GROUP_RE = re.compile(r"^[a-z0-9-]+(/[a-z0-9-]+)*$")

# The priority bands (work/README.md, "Priority"). P0 is most urgent. A band
# says WHAT to do, never WHEN: dispatch order is priority together with cost
# and with whether design work is open, which is the orchestrator's judgement
# and is deliberately not a field. Rows carry a band and programs do not: a
# program's place on the board is computed from its rows and what they unblock
# (`_board_key`), so it cannot outlive the work that put it there.
PRIORITIES = ("P0", "P1", "P2", "P3", "P4")

# The cost class is EFFORT only (Ev, in chat, 2026-09-27): E the fix is written
# in the item or obvious, M between the two, H getting it right is technically
# hard. Whether a design question is open is a separate fact, the `design` flag,
# because the two vary independently. The weights are what make one budget say
# "about 4 hard rows or about 30 easy ones" in a single number; they were set
# from the measured effort of closed rows (analysis/cost-tiers/ on the
# `analysis/cost-tier-effort` branch), H's including the follow-up rows a hard
# row typically files. C, a chore, is priced 0 because chores are dispatched
# only in bundles, never with an implementer of their own. X, extra hard, is a
# row larger than any H, typically a feature that will grow into a program;
# it carries its price by hand in `points:`, and only X does.
#
# D is LEGACY. The 2026-09-03 cut (docs/WORK-TRACKS-2026-09.md) defined it as
# "a design question is open", but the README never said so and rows priced
# before 2026-09-27 used it for middling effort too, so a `cost: D` on a row
# opened before then means "M, and maybe design work": re-price it when you
# touch the row. A row opened on or after LEGACY_D_UNTIL may not carry it.
COSTS = ("C", "E", "M", "H", "X", "D")
COST_WEIGHT = {"C": 0, "E": 1, "M": 3, "H": 8, "D": 3}   # X: the row's own `points:`
LEGACY_D_UNTIL = "2026-09-27"  # the first `opened:` date that refuses `cost: D`
DEFAULT_BUDGET = 30            # points; 30 E, 10 M, or about 4 H
UNPRICED_WEIGHT = COST_WEIGHT["M"]   # an unscored row is priced mid-range

# A row can be picked up now only while it is DISPATCHABLE. A row counts against
# its track's budget while it is dispatchable, or parked on nothing but work the
# track itself will finish (`_within_reach`): both are work its orchestrator
# will come to. A row in flight, deferred, closed, or parked on anything outside
# the track is not.
DISPATCHABLE = ("open", "spec")
IN_FLIGHT = ("dispatched", "review")

# ...and only while its band is one a sitting dispatches. While the sitting
# rule stands (memories/orchestration-model.md: a sitting ends when its
# track's P0 and P1 rows are done), rows at P2 and below are in general not
# dispatched, so they are not a claim on a sitting either and the budget does
# not count them (Ev, in chat, 2026-11-02). If that rule changes, change this.
# An UNBANDED row still counts, as an unpriced one is charged M: a track cannot
# come in under budget by declining to band its rows.
SITTING_BANDS = ("P0", "P1")
TAIL_BANDS = tuple(b for b in PRIORITIES if b not in SITTING_BANDS)

# key -> (type, kinds that may carry it). Types: str, int, date, ref,
# reflist (ids or ints), strlist, enum:<name>.
SCHEMA: dict[str, tuple[str, tuple[str, ...]]] = {
    "id": ("str", KINDS),
    "kind": ("enum:kind", KINDS),
    "title": ("str", KINDS),
    "status": ("enum:status", KINDS),
    "opened": ("date", KINDS),
    "closed": ("date", KINDS),
    "refs": ("reflist", KINDS),
    "parent": ("ref", ("unit", "issue", "ruling")),
    "blocked_on": ("reflist", ("unit", "issue", "ruling")),
    "rides_with": ("ref", ("unit", "issue", "ruling")),
    "pr": ("int", ("unit", "issue", "ruling")),
    "branch": ("str", ("unit", "issue", "ruling")),
    "priority": ("enum:priority", ("unit", "issue", "ruling")),
    "cost": ("enum:cost", ("unit", "issue", "ruling")),
    "points": ("int", ("unit", "issue", "ruling")),
    "design": ("flag", ("unit", "issue", "ruling")),
    "group": ("group", ("program",)),
    "prefix": ("str", ("program",)),
    "tag": ("str", ("program",)),
    "ab_band": ("str", ("program",)),
    "paths": ("strlist", ("program",)),
    "keep_out": ("strlist", ("program",)),
    "budget": ("int", ("program",)),
}
REQUIRED = ("id", "kind", "title", "status", "opened")
LIST_TYPES = ("reflist", "strlist")   # the fields `set` accepts a bare scalar for

ID_RE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._-]*$")
DATE_RE = re.compile(r"^\d{4}-\d{2}-\d{2}$")
INT_RE = re.compile(r"^-?\d+$")
KEY_RE = re.compile(r"^([a-z_]+):(?:\s+(.*))?$")


class Bail(Exception):
    """Input this tool refuses. Never a pass."""


@dataclass
class Item:
    path: str                       # repo-relative
    program: str | None             # directory name
    fields: dict[str, object]
    body: str
    order: list[str] = field(default_factory=list)

    @property
    def id(self) -> str:
        return str(self.fields.get("id", ""))

    @property
    def kind(self) -> str:
        return str(self.fields.get("kind", ""))

    @property
    def status(self) -> str:
        return str(self.fields.get("status", ""))

    def get(self, key: str, default: object = None) -> object:
        return self.fields.get(key, default)


# --------------------------------------------------------------------------
# front matter
# --------------------------------------------------------------------------

def _scalar(text: str) -> object:
    text = text.strip()
    if text == "":
        return None
    if len(text) >= 2 and text[0] == text[-1] and text[0] in "'\"":
        return text[1:-1]
    if INT_RE.match(text):
        return int(text)
    if text in ("true", "false"):
        return text == "true"
    return text


def parse_front_matter(raw: str, where: str) -> tuple[dict[str, object], list[str], str]:
    """(fields, key order, body). Refuses everything outside the subset."""
    lines = raw.split("\n")
    if not lines or lines[0] != "---":
        raise Bail(f"{where}: no front matter (file must open with a `---` line)")
    fields: dict[str, object] = {}
    order: list[str] = []
    for n, line in enumerate(lines[1:], start=2):
        if line == "---":
            body = "\n".join(lines[n:])
            _refuse_fallen_header(lines[n:], n + 1, where)
            return fields, order, body
        if line.strip() == "" or line.lstrip().startswith("#"):
            continue
        if line[0] in " \t":
            raise Bail(f"{where}:{n}: indented line in front matter — nesting and block lists "
                       f"are not in the subset (use `key: [a, b]`)")
        m = KEY_RE.match(line)
        if not m:
            raise Bail(f"{where}:{n}: not a `key: value` line: {line!r}")
        key, value = m.group(1), (m.group(2) or "")
        if key in fields:
            raise Bail(f"{where}:{n}: duplicate key `{key}`")
        value = value.strip()
        if value.startswith("["):
            if not value.endswith("]"):
                raise Bail(f"{where}:{n}: list for `{key}` must close on the same line")
            inner = value[1:-1].strip()
            fields[key] = [] if inner == "" else [_scalar(p) for p in inner.split(",")]
        elif value.startswith(("&", "*", "|", ">", "{")):
            raise Bail(f"{where}:{n}: `{value[0]}` starts a YAML feature outside the subset")
        else:
            fields[key] = _scalar(value)
        order.append(key)
    raise Bail(f"{where}: front matter never closed (no second `---` line)")


def _refuse_fallen_header(body: list[str], first: int, where: str) -> None:
    """A header whose fields were appended BELOW its closing `---` and closed
    again — `priority:` and `cost:` added after `work.py new` wrote the header —
    parses as a short header and a body that opens with the lost fields, which
    then escape validation and the board alike. So the body's first non-blank
    lines being known header keys, closed by a `---` line, is refused. A lone
    Markdown rule in a body is not: only key lines followed by `---` are."""
    keys = 0
    for n, line in enumerate(body, start=first):
        if line.strip() == "" and keys == 0:
            continue
        m = KEY_RE.match(line)
        if m and m.group(1) in SCHEMA:
            keys += 1
            continue
        if line == "---" and keys:
            raise Bail(f"{where}:{n}: {keys} header field(s) fell below the closing `---` into the "
                       f"body — move them up into the front matter, where lint reads them")
        return


def format_front_matter(fields: dict[str, object], order: list[str]) -> str:
    keys = [k for k in order if k in fields] + [k for k in fields if k not in order]
    out = ["---"]
    for k in keys:
        v = fields[k]
        if isinstance(v, list):
            out.append(f"{k}: [{', '.join(_fmt_scalar(x, in_list=True) for x in v)}]")
        elif v is None:
            out.append(f"{k}:")
        else:
            out.append(f"{k}: {_fmt_scalar(v)}")
    out.append("---")
    return "\n".join(out) + "\n"


def _fmt_scalar(v: object, in_list: bool = False) -> str:
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, int):
        return str(v)
    s = str(v)
    if in_list and "," in s:
        raise Bail(f"a list element may not contain a comma: {s!r}")
    looks_typed = bool(INT_RE.match(s)) or s in ("true", "false")
    # QUOTE ONLY WHAT THE READER WOULD MISREAD, and let `_scalar` be the judge
    # of that rather than a second list of characters. The two disagreed: the
    # reader strips a pair of quotes only when the value opens AND closes with
    # one, so a title that merely BEGINS with a quoted phrase round-trips bare
    # — while the writer quoted on the first character alone and then refused
    # the value for containing a quote. The result was a header `work.py` could
    # read and could not write, so `set` failed on the whole item for the shape
    # of one field it was not touching (`S58`, 2026-09-20).
    needs_quoting = (s == "" or s != s.strip() or s[0] in "[&*|>{"
                     or looks_typed or _scalar(s) != s)
    if needs_quoting:
        if '"' in s:
            raise Bail(f"cannot quote a value that contains a double quote: {s!r}")
        return '"' + s + '"'
    return s


# --------------------------------------------------------------------------
# loading
# --------------------------------------------------------------------------

def tracked_files(root: str) -> list[str]:
    r = subprocess.run(["git", "-C", root, "ls-files", "-z"], capture_output=True, check=False)
    if r.returncode != 0:
        raise Bail(f"git ls-files failed under {root}: {r.stderr.decode(errors='replace').strip()}")
    return [p for p in r.stdout.decode().split("\0") if p]


def load_tree(root: str) -> tuple[list[Item], list[str]]:
    """Every parsed file under work/, plus structural errors."""
    errors: list[str] = []
    items: list[Item] = []
    wdir = os.path.join(root, WORK)
    if not os.path.isdir(wdir):
        raise Bail(f"{WORK}/ does not exist under {root}")
    for entry in sorted(os.listdir(wdir)):
        full = os.path.join(wdir, entry)
        rel = f"{WORK}/{entry}"
        if os.path.isfile(full):
            if entry not in FREE_FILES:
                errors.append(f"{rel}: a file at the top of {WORK}/ must be one of {sorted(FREE_FILES)}; "
                              f"items live in a program directory")
            continue
        if not ID_RE.match(entry) or entry != entry.lower():
            errors.append(f"{rel}/: a program directory is a lowercase id")
            continue
        names = sorted(os.listdir(full))
        if "program.md" not in names:
            errors.append(f"{rel}/: no program.md")
            continue
        for name in names:
            p = os.path.join(full, name)
            if os.path.isdir(p) or name in NARRATIVE or not name.endswith(".md"):
                continue          # narrative and free-form subtrees are unparsed
            _load_item(p, f"{rel}/{name}", entry, items, errors)
    return items, errors


def _load_item(path: str, rel: str, program: str | None, items: list[Item], errors: list[str]) -> None:
    with open(path, encoding="utf-8") as f:
        raw = f.read()
    try:
        fields, order, body = parse_front_matter(raw, rel)
    except Bail as e:
        errors.append(str(e))
        return
    items.append(Item(rel, program, fields, body, order))


# --------------------------------------------------------------------------
# lint
# --------------------------------------------------------------------------

def _check_type(item: Item, key: str, typ: str, value: object) -> list[str]:
    w = f"{item.path}: `{key}`"
    if value is None:
        return [] if key == "closed" else [f"{w} is empty"]
    if typ == "str":
        return [] if isinstance(value, str) and value != "" else [f"{w} must be a string"]
    if typ == "int":
        return [] if isinstance(value, int) and not isinstance(value, bool) else [f"{w} must be an int (a PR or issue number)"]
    if typ == "date":
        return [] if isinstance(value, str) and DATE_RE.match(value) else [f"{w} must be a YYYY-MM-DD date"]
    if typ == "flag":
        return [] if value is True else [f"{w} is either `true` or absent"]
    if typ == "ref":
        return [] if isinstance(value, str) and ID_RE.match(value) else [f"{w} must be an item id"]
    if typ == "reflist":
        if not isinstance(value, list):
            return [f"{w} must be a list"]
        bad = [x for x in value if not (isinstance(x, int) and not isinstance(x, bool)) and not (isinstance(x, str) and ID_RE.match(x))]
        return [f"{w}: {x!r} is neither an item id nor a number" for x in bad]
    if typ == "strlist":
        if not isinstance(value, list):
            return [f"{w} must be a list"]
        return [f"{w}: {x!r} is not a string" for x in value if not isinstance(x, str) or x == ""]
    if typ == "enum:kind":
        return [] if value in KINDS else [f"{w} must be one of {KINDS}"]
    if typ == "group":
        return [] if isinstance(value, str) and GROUP_RE.match(value) else [
            f"{w} must be lowercase segments joined by `/`, like `kernel/boolean`"]
    if typ == "enum:priority":
        return [] if value in PRIORITIES else [f"{w} must be one of {PRIORITIES}"]
    if typ == "enum:cost":
        return [] if value in COSTS else [f"{w} must be one of {COSTS}"]
    if typ == "enum:status":
        vocab = PROGRAM_STATUS if item.kind == "program" else RULING_STATUS if item.kind == "ruling" else ITEM_STATUS
        return [] if value in vocab else [f"{w} must be one of {vocab} for kind {item.kind}"]
    raise AssertionError(typ)


def _listed(item: Item, key: str) -> list[object]:
    """A list-typed field's members, or none when the header does not hold a
    list. `_check_type` has already reported the shape; every reader past it
    goes through here so a malformed field is DIAGNOSED rather than crashing
    the run that was about to say so."""
    v = item.get(key)
    return v if isinstance(v, list) else []


def _within_reach(rows: list[Item], by_id: dict[str, Item]) -> set[str]:
    """The ids of one program's parked rows that its own work will unblock:
    every live blocker is a row of this program that is dispatchable, in
    flight, or itself within reach. Anything the program cannot finish by
    itself is taken to stay as it is: another program's row (even one that
    waits on this program in turn), a program, a PR number, a deferred row,
    and a ruling, which only Ev closes. Grown from the unblocked rows outward,
    so rows parked on each other in a cycle are never reached."""
    done = {r.id for r in rows if r.kind != "ruling" and r.status in DISPATCHABLE + IN_FLIGHT}
    reached: set[str] = set()
    waiting = {r.id: _blockers(r, by_id)[1] for r in rows if r.status == "parked"}
    while new := {i for i, live in waiting.items() if i not in reached and done.issuperset(live)}:
        reached |= new
        done |= new
    return reached


def _load(rows: list[Item], by_id: dict[str, Item]) -> int:
    """The weighted load a program's slate is carrying, in budget points: its
    rows outside the TAIL_BANDS that are DISPATCHABLE or `_within_reach`, the
    rows its orchestrator will come to without waiting on anyone else. An
    unpriced row is charged the middle weight rather than nothing, and an
    unbanded one is counted, so a track cannot come in under budget by
    declining to price or band itself."""
    total = 0
    reach = _within_reach(rows, by_id)
    for r in rows:
        if not (r.status in DISPATCHABLE or r.id in reach) or str(r.get("priority")) in TAIL_BANDS:
            continue
        c, pts = r.get("cost"), r.get("points")
        if c == "X" and isinstance(pts, int) and not isinstance(pts, bool):
            total += pts
        else:
            total += COST_WEIGHT.get(str(c), UNPRICED_WEIGHT)
    return total


def _path(p: Item) -> str:
    """A program as the board names it: its group, then its id."""
    g = p.get("group")
    return f"{g}/{p.id}" if isinstance(g, str) and g else p.id


def _budget(p: Item) -> int:
    b = p.get("budget")
    return b if isinstance(b, int) and not isinstance(b, bool) else DEFAULT_BUDGET


def _fmt_load(rows: list[Item], p: Item, by_id: dict[str, Item]) -> str:
    load, cap = _load(rows, by_id), _budget(p)
    n = f"{load:g}/{cap}"
    return f"**{n}**" if load > cap else n


def _prio_key(it: Item) -> int:
    v = it.get("priority")
    return PRIORITIES.index(str(v)) if str(v) in PRIORITIES else len(PRIORITIES)


def _band_counts(rows: list[Item]) -> tuple[int, ...]:
    bands = [str(r.get("priority")) for r in rows]
    return tuple(bands.count(b) for b in PRIORITIES)


def _waiters(items: list[Item]) -> dict[str, list[Item]]:
    """Each id that a live row's `blocked_on` names, to the rows that name it."""
    out: dict[str, list[Item]] = defaultdict(list)
    for it in items:
        if it.kind != "program" and it.status != "closed":
            for v in _listed(it, "blocked_on"):
                if isinstance(v, str):
                    out[v].append(it)
    return out


def _unblocks(rows: list[Item], waiters: dict[str, list[Item]]) -> list[Item]:
    """The live rows, of any program, that wait on `rows` directly or through a
    chain, each once and none of `rows` itself. A row with several blockers is
    credited to every one of them in full: none of them can be skipped."""
    seen = {r.id for r in rows}
    out: list[Item] = []
    todo = list(rows)
    while todo:
        for w in waiters.get(todo.pop().id, []):
            if w.id not in seen:
                seen.add(w.id)
                out.append(w)
                todo.append(w)
    return out


def _fmt_bands(rows: list[Item]) -> str:
    """`2 P0, 1 P3`; an unbanded row is not named, as it is not ranked."""
    return ", ".join(f"{n} {b}" for b, n in zip(PRIORITIES, _band_counts(rows), strict=True) if n)


def _dispatchable(rows: list[Item]) -> list[Item]:
    return [r for r in rows if r.status in DISPATCHABLE]


def _board_key(rows: list[Item], waiters: dict[str, list[Item]]) -> tuple[int, ...]:
    """Where a program sits on the board: by the bands of its DISPATCHABLE rows
    and of every row they unblock, compared band by band from P0 down, so one
    P0 outranks any number of P1s and among equal tops the one that moves more
    work ranks first. The program's own live rows only break ties: one in
    flight, parked or deferred is nothing to pick up next, and what waits on it
    is no reason to pick this program up."""
    ready = _dispatchable(rows)
    live = [r for r in rows if r.status != "closed"]
    return tuple(-n for n in _band_counts(ready + _unblocks(ready, waiters)) + _band_counts(live))


def _top_band(rows: list[Item]) -> str:
    counts = _band_counts(_dispatchable(rows))
    return next((b for b, n in zip(PRIORITIES, counts, strict=True) if n), "—")


def _say_fired(vs: list[str]) -> str:
    """Fired blockers, named."""
    return ", ".join(f"`{v}`" for v in vs)


def _blockers(it: Item, by_id: dict[str, Item]) -> tuple[list[str], list[str]]:
    """`it`'s `blocked_on`, split into the fired (items that are closed) and
    the live (everything else, formatted). An int is a PR or issue number lint
    cannot resolve, so it is taken at its word and counts as live; so is a
    program, which is deleted when it closes. An id that names nothing is the
    references check's error, and counts as live here."""
    fired = [v for v in _listed(it, "blocked_on")
             if isinstance(v, str) and v in by_id and by_id[v].status == "closed"]
    live = [_fmt_ref(v) for v in _listed(it, "blocked_on") if v not in fired]
    return fired, live


def _names(text: str, program_id: str) -> bool:
    """Does a `keep_out` text name this program? Whole word, case-insensitive,
    so the role spellings the clauses actually use — `S-BOOL`, `DOCM`, `view` —
    all resolve to the id, and `bool` does not match `boolean`.

    BLIND SPOT, stated: many ids are ordinary English (`view`, `shell`, `fix`,
    `trim`, `blend`, `meta`, `curved`), so a clause that happens to use the word
    reads as a record and SUPPRESSES the warning. It fails quiet, in the
    direction of not nagging, which is the right way round for an advisory —
    and it is a measured hazard, not a hypothetical: today `bool`'s clause
    contains "ops.rs's curved arm" as well as the real "are CURVED's", and only
    the second is a record. Checked at the landing: all three currently-passing
    pairs are genuine mutual records. The fix, if this ever passes a pair it
    should not, is a `keep_out` that names programs in a field rather than in
    prose — a schema change, filed with the error flip."""
    return re.search(rf"\b{re.escape(program_id)}\b", text, re.I) is not None


def _double_claims(root: str, programs: list[Item]) -> list[str]:
    """Pairs of OPEN programs whose `paths` globs match a common tracked path,
    less those both `keep_out`s name — the territory map at rest.

    **Shared ground between programs is legitimate and expected**, and an
    overlap neither side wrote down is not a conflict (Ev, in chat,
    2026-09-20: *"it's ok if units have shared ground, they should just be
    aware of each other if working at the same time"*). What two programs owe
    each other is awareness while a lane is LIVE on a shared file, and that is
    a per-branch question `territory` already answers — it reads a branch's
    diff and names every path another program claims. This census answers the
    at-rest question instead: which programs share ground at all.

    So it is a REPORT, printed by `work.py territory --overlaps`, and not a
    lint warning. It used to fire on every `lint` run, which put 25 warnings in
    front of every reader of every program for a condition none of them was
    expected to fix — a warning nobody can act on trains people to skip
    warnings, which costs more than the census is worth. The rule it used to
    enforce is gone from `work/README.md` with it; the open row that carried
    the error flip, `double-claim-lint-rule-waits-on-the-tests-seam`, records
    the ruling that retired the question."""
    if len(programs) < 2:
        return []
    tracked = tracked_files(root)
    owners: dict[str, list[str]] = {}
    for p in programs:
        globs = [g for g in _listed(p, "paths") if isinstance(g, str)]
        if not globs:
            continue
        for path in tracked:
            if any(fnmatch.fnmatchcase(path, g) for g in globs):
                owners.setdefault(path, []).append(p.id)
    shared: dict[tuple[str, str], int] = {}
    for ids in owners.values():
        if len(ids) > 1:
            for i in range(len(ids)):
                for j in range(i + 1, len(ids)):
                    key = (ids[i], ids[j]) if ids[i] < ids[j] else (ids[j], ids[i])
                    shared[key] = shared.get(key, 0) + 1
    keep_out = {p.id: " ".join(str(x) for x in _listed(p, "keep_out")) for p in programs}
    path_of = {p.id: p.path for p in programs}
    out = []
    for (a, b), n in sorted(shared.items(), key=lambda kv: (-kv[1], kv[0])):
        ab, ba = _names(keep_out[a], b), _names(keep_out[b], a)
        if ab and ba:
            continue
        if ab or ba:
            first, second = (a, b) if ab else (b, a)
            why = (f"recorded by `{first}` only, so it is not visible from `{second}`'s "
                   f"side — worth a line there if a lane is likely to be live on both")
        else:
            why = "recorded by neither, so a live lane on one is invisible to the other"
        out.append(f"{path_of[a]}: shares {n} tracked path{'s' if n != 1 else ''} with `{b}`; {why}")
    return out


def lint(root: str, warnings: list[str] | None = None) -> list[str]:
    """Errors, sorted and deduped. `warnings` (an out-parameter) collects the
    advisories: a lint error blocks a merge, a warning names a row and leaves
    the fix to whoever owns it."""
    items, errors = load_tree(root)
    warns: list[str] = []
    by_id: dict[str, Item] = {}
    for it in items:
        # keys and types
        for key in it.fields:
            if key not in SCHEMA:
                errors.append(f"{it.path}: unknown key `{key}` (add it to SCHEMA in scripts/work.py in the PR that first uses it)")
        for key in REQUIRED:
            if key not in it.fields:
                errors.append(f"{it.path}: missing `{key}`")
        for key, value in it.fields.items():
            if key not in SCHEMA:
                continue
            typ, kinds = SCHEMA[key]
            if it.kind in KINDS and it.kind not in kinds:
                errors.append(f"{it.path}: `{key}` is not a field of kind {it.kind}")
                continue
            errors.extend(_check_type(it, key, typ, value))
        # placement and naming
        stem = os.path.basename(it.path)[:-3]
        if it.kind == "program":
            if it.get("group") is None:
                errors.append(f"{it.path}: missing `group` (work/README.md, The header)")
            if stem != "program":
                errors.append(f"{it.path}: kind program belongs only in program.md")
            elif it.id != it.program:
                errors.append(f"{it.path}: id `{it.id}` must equal the directory name `{it.program}`")
        else:
            if stem == "program":
                errors.append(f"{it.path}: program.md must have kind program")
            elif it.id and it.id != stem:
                errors.append(f"{it.path}: id `{it.id}` must equal the file name")
        if it.id:
            if it.id in by_id:
                errors.append(f"{it.path}: id `{it.id}` is already {by_id[it.id].path}")
            else:
                by_id[it.id] = it
    programs = {it.id: it for it in items if it.kind == "program" and it.id}
    owned: dict[str, list[Item]] = defaultdict(list)
    for it in items:
        if it.kind != "program" and it.program:
            owned[it.program].append(it)
    tracked: list[str] | None = None
    for it in items:
        # status-coupled fields
        if it.status == "closed" and it.get("closed") is None:
            errors.append(f"{it.path}: status closed needs a `closed:` date")
        if it.status != "closed" and it.get("closed") is not None:
            errors.append(f"{it.path}: `closed:` is set but status is {it.status}")
        # Both dates are shape-checked YYYY-MM-DD, so they order as strings.
        if (it.get("closed") is not None and it.get("opened") is not None
                and str(it.get("closed")) < str(it.get("opened"))):
            errors.append(f"{it.path}: closed {it.get('closed')} is before opened "
                          f"{it.get('opened')} — one of the two dates is wrong")
        if it.status == "parked" and not it.get("blocked_on"):
            errors.append(f"{it.path}: parked needs a non-empty `blocked_on`")
        if it.get("cost") == "D" and str(it.get("opened")) >= LEGACY_D_UNTIL:
            errors.append(f"{it.path}: `cost: D` is legacy (opened before {LEGACY_D_UNTIL} only) — "
                          f"price the effort C, E, M, H or X, and set `design: true` if a design question is open")
        if it.get("cost") == "X" and it.get("points") is None:
            errors.append(f"{it.path}: `cost: X` is priced by hand — set `points:` and say why in the body")
        if it.get("points") is not None and it.get("cost") != "X":
            errors.append(f"{it.path}: `points:` prices only a `cost: X` row; every other cost has its fixed weight")
        pts = it.get("points")
        if isinstance(pts, int) and not isinstance(pts, bool) and pts < 0:
            errors.append(f"{it.path}: `points:` must not be negative")
        if it.status == "deferred" and it.get("blocked_on"):
            errors.append(f"{it.path}: deferred is a ratified not-now, not a wait on a named trigger — "
                          f"a row with `blocked_on` is parked; cite the ratification in the body instead")
        if it.status in DISPATCHABLE and it.get("blocked_on"):
            # The board counts an open or spec row as work to pick up, so one
            # that waits on a trigger is misfiled: that is what `parked` says.
            named, rest = _blockers(it, by_id)
            if rest:
                errors.append(f"{it.path}: {it.status} row names {', '.join(rest)} in `blocked_on`, "
                              f"which is live — a row that waits on a trigger is parked; "
                              f"park it, or prune the entry if it does not gate this row")
            else:
                warns.append(f"{it.path}: {it.status} row names {_say_fired(named)} in `blocked_on`, "
                             f"which is closed — that trigger has fired, so prune the entry "
                             f"(move it to `refs` if it is worth keeping)")
        if it.status == "parked":
            # A trigger that has fired. `blocked_on` still resolves, so nothing
            # else here objects and the row reads blocked forever.
            named, rest = _blockers(it, by_id)
            if named:
                if not rest:
                    errors.append(f"{it.path}: parked on {_say_fired(named)}, which is closed — "
                                  f"that trigger has fired and nothing else gates this row; "
                                  f"re-park it on what does, open it, or defer it")
                else:
                    # Still blocked, so the status is true and only the entry is stale.
                    warns.append(f"{it.path}: parked on {_say_fired(named)}, which is closed — "
                                 f"that trigger has fired; it still waits on {', '.join(rest)}, "
                                 f"so prune the fired entry")
        # A blocker inherits the band of what waits on it (work/README.md,
        # Priority): the part of it that stands in the way is that band's
        # work, or the row that waits is finished in its blocker's turn. A row
        # in flight waits as a parked one does, and may be re-banded there. (An
        # `open` or `spec` row may name no live blocker at all.) A program
        # carries no band, and a band-less row has none to lend.
        if it.status in ("parked", *IN_FLIGHT) and str(it.get("priority")) in PRIORITIES:
            for v in _listed(it, "blocked_on"):
                if not (isinstance(v, str) and v in by_id):
                    continue
                b = by_id[v]
                if b.status == "closed" or b.kind == "program" or _prio_key(b) <= _prio_key(it):
                    continue
                parked = it.status == "parked"
                errors.append(f"{it.path}: {it.get('priority')} row {'parked' if parked else it.status + ' and waiting'} "
                              f"on {_say_fired([v])}, "
                              f"which is {b.get('priority') or 'unbanded'} — a blocker inherits the band of what "
                              f"waits on it: re-band the blocker, split off the part that unblocks at "
                              f"{it.get('priority')} and wait on that, or "
                              f"{'open this row' if parked else 'drop the entry'}")
        # references
        for key in ("parent", "rides_with"):
            v = it.get(key)
            if isinstance(v, str) and v not in by_id:
                errors.append(f"{it.path}: `{key}` names `{v}`, which is no item")
        for key in ("blocked_on", "refs"):
            for v in _listed(it, key):
                if isinstance(v, str) and v not in by_id:
                    errors.append(f"{it.path}: `{key}` names `{v}`, which is no item")
        carrier = it.get("rides_with")
        if isinstance(carrier, str) and carrier in by_id and by_id[carrier].status == "closed" and it.status != "closed":
            errors.append(f"{it.path}: rides with `{carrier}`, which is closed — re-home it (a struck row may not delete its passengers)")
        if it.kind == "program":
            live = [o for o in owned.get(it.id, []) if o.status != "closed"]
            disp = [o.id for o in live if o.status in DISPATCHABLE]
            if it.status == "blocked":
                # What `blocked` claims about an orchestrator is unfalsifiable
                # here; what it claims about the slate is not.
                if disp:
                    errors.append(f"{it.path}: program is blocked but {disp} are dispatchable — a track with "
                                  f"a row to pick up is `ready`, or `active` if an orchestrator holds it")
                elif not live:
                    errors.append(f"{it.path}: program is blocked but holds no live row — a track waiting on "
                                  f"nothing is finished, not blocked; close it")
            elif it.status == "ready" and live and not disp:
                errors.append(f"{it.path}: program is ready but none of its {len(live)} live rows is "
                              f"dispatchable — a track nobody can pick up is `blocked`, or `active` if an "
                              f"orchestrator holds it")
            prefix = it.get("prefix")
            if isinstance(prefix, str) and not prefix.endswith("/"):
                errors.append(f"{it.path}: `prefix` must end in `/`")
            for g in _listed(it, "paths"):
                if not isinstance(g, str):
                    continue
                if tracked is None:
                    tracked = tracked_files(root)
                if not any(fnmatch.fnmatchcase(p, g) for p in tracked):
                    errors.append(f"{it.path}: territory glob `{g}` matches no tracked path")
    # nothing of a program's lives in docs/ any more
    docs = os.path.join(root, "docs")
    if os.path.isdir(docs):
        for name in sorted(os.listdir(docs)):
            rel = f"docs/{name}"
            if (name.endswith("-PLAN.md") or name.endswith("-LOG.md")) and rel not in LOG_EXEMPT:
                errors.append(f"{rel}: plans and logs live in {WORK}/<program>/ (plan.md, log.md), not in docs/")
    # the dual-review log: one file per row, the index a render of them
    # (scripts/dual-review-log.py, whose header says why)
    if os.path.isdir(os.path.join(root, "docs/dual-review-log")) or os.path.isfile(os.path.join(root, LOG_EXEMPT_DUAL)):
        errors.extend(_dual_review_log().lint(root))
    if not programs and not errors:
        errors.append(f"{WORK}/ holds no program")
    if warnings is not None:
        warnings.extend(sorted(set(warns)))
    return sorted(set(errors))


# --------------------------------------------------------------------------
# render
# --------------------------------------------------------------------------

def _last_touched(root: str) -> dict[str, str]:
    """path -> date of the last commit touching it, from one git call."""
    r = subprocess.run(["git", "-C", root, "log", "--format=%x00%cs", "--name-only", "--", WORK],
                       capture_output=True, check=False)
    out: dict[str, str] = {}
    if r.returncode != 0:
        return out
    date = ""
    for line in r.stdout.decode(errors="replace").split("\n"):
        if line.startswith("\0"):
            date = line[1:].strip()
        elif line.strip() and line.strip() not in out:
            out[line.strip()] = date
    return out


def _fmt_ref(v: object) -> str:
    return f"#{v}" if isinstance(v, int) else str(v)


def render(root: str, only_program: str | None = None, today: dt.date | None = None) -> str:
    items, errors = load_tree(root)
    if errors:
        raise Bail("cannot render an invalid tree; run `work.py lint`:\n  " + "\n  ".join(errors))
    today = today or dt.date.today()
    touched = _last_touched(root)
    by_id = {it.id: it for it in items}
    by_program: dict[str | None, list[Item]] = defaultdict(list)
    for it in items:
        if it.kind != "program":
            by_program[it.program].append(it)
    waiters = _waiters(items)
    programs = sorted((it for it in items if it.kind == "program"),
                      key=lambda p: (_board_key(by_program.get(p.id, []), waiters), _path(p)))
    live = [it for it in items if it.kind != "program" and it.status != "closed"]
    if only_program:
        # a program's id or full path, or a group: the whole subtree under it
        programs = [p for p in programs if only_program in (p.id, _path(p))
                    or _path(p).startswith(only_program.rstrip("/") + "/")]
        if not programs:
            raise Bail(f"no program or group `{only_program}`")

    out: list[str] = []
    out.append("# Work status")
    out.append("")
    out.append(f"Generated by `scripts/work.py render` on {today.isoformat()} — do not edit; "
               "`work/README.md` says how this file is produced and what each section means.")
    out.append("")

    # board
    out.append("## Programs")
    out.append("")
    bands = " | ".join(PRIORITIES)
    out.append(f"| program | top | unblocks | {bands} | load | status | open | spec | dispatched | review | parked | deferred | closed |")
    out.append("|---|---|---|" + "---|" * len(PRIORITIES) + "---|---|---|---|---|---|---|---|---|")
    totals = {b: 0 for b in PRIORITIES}
    for p in programs:
        rows = by_program.get(p.id, [])
        c = {s: sum(1 for r in rows if r.status == s) for s in ITEM_STATUS}
        # Band counts are over LIVE rows, whatever their status: a parked P0 is
        # still P0 work this track holds, and the status columns beside them
        # already say which rows are dispatchable.
        live_rows = [r for r in rows if r.status != "closed"]
        band = {b: sum(1 for r in live_rows if str(r.get("priority")) == b) for b in PRIORITIES}
        for b in PRIORITIES:
            totals[b] += band[b]
        cells = " | ".join(str(band[b] or "") for b in PRIORITIES)
        out.append(f"| `{_path(p)}` | {_top_band(rows)} | {_fmt_bands(_unblocks(_dispatchable(rows), waiters))} | {cells} | "
                   f"{_fmt_load(rows, p, by_id)} | {p.status} | {c['open']} | {c['spec']} | "
                   f"{c['dispatched']} | {c['review']} | {c['parked']} | {c['deferred']} | {c['closed']} |")
    out.append("| **all programs** | | | " + " | ".join(f"**{totals[b]}**" for b in PRIORITIES)
               + " | | | | | | | | | |")
    out.append("")
    out.append("`P0`–`P4` count this program's LIVE rows in each band "
               "(`work/README.md`, Priority); a row is counted whatever its "
               "status, and the status columns say which of them are "
               "dispatchable. `status` is the TRACK's own state: `ready` "
               "(no orchestrator, and a row to pick up), `active` (an "
               "orchestrator holds it), `blocked` (no orchestrator, and "
               "nothing dispatchable). `load` is the weight of the P0, P1 and "
               "unbanded rows that are dispatchable, or parked only on this "
               "program's own unblocked work, against the track's budget "
               "(Track size); bold is over. `top` is the "
               "highest band among the DISPATCHABLE rows, `unblocks` counts "
               "the other live rows, in any program, that wait on them, and "
               "the table is ordered by the band counts of the two together, "
               "P0 first (Priority).")
    out.append("")

    # per-program slates
    for p in programs:
        rows = [r for r in by_program.get(p.id, []) if r.status != "closed"]
        out.append(f"## `{_path(p)}` — {p.get('title')}")
        out.append("")
        meta = []
        for key in ("prefix", "tag", "ab_band"):
            if p.get(key) is not None:
                meta.append(f"{key} `{p.get(key)}`")
        if meta:
            out.append("; ".join(meta) + ".")
            out.append("")
        if p.status == "blocked":
            out.append("Blocked: no orchestrator, and no row that can be picked up.")
            out.append("")
        if not rows:
            out.append("No open items.")
            out.append("")
            continue
        out.append("| pri | item | kind | cost | status | title | unblocks | blocked on | PR |")
        out.append("|---|---|---|---|---|---|---|---|---|")
        freed = {r.id: _unblocks([r], waiters) for r in rows}
        for r in sorted(rows, key=lambda i: (_prio_key(i), tuple(-n for n in _band_counts(freed[i.id])), ITEM_STATUS.index(i.status) if i.status in ITEM_STATUS else 9, i.id)):
            blocked = ", ".join(_fmt_ref(b) for b in _listed(r, "blocked_on"))
            pr = f"#{r.get('pr')}" if r.get("pr") is not None else ""
            cost = (r.get("cost") or "—") + (" +design" if r.get("design") is not None else "")
            out.append(f"| {r.get('priority') or '—'} | `{r.id}` | {r.kind} | {cost} | "
                       f"{r.status} | {r.get('title')} | {_fmt_bands(freed[r.id])} | {blocked} | {pr} |")
        out.append("")

    if only_program:
        return "\n".join(out)

    # blocked
    blocked = [it for it in live if it.get("blocked_on")]
    out.append("## Blocked")
    out.append("")
    if blocked:
        out.append("| item | program | status | blocked on |")
        out.append("|---|---|---|---|")
        for it in sorted(blocked, key=lambda i: (i.program or "", i.id)):
            out.append(f"| `{it.id}` | {it.program or '—'} | {it.status} | "
                       f"{', '.join(_fmt_ref(b) for b in _listed(it, 'blocked_on'))} |")
    else:
        out.append("Nothing.")
    out.append("")

    # stale
    stale = []
    for it in live:
        if it.status in ("parked", "deferred"):
            continue
        d = touched.get(it.path)
        if d:
            age = (today - dt.date.fromisoformat(d)).days
            if age >= STALE_DAYS:
                stale.append((age, it))
    out.append(f"## Untouched for {STALE_DAYS}+ days")
    out.append("")
    if stale:
        out.append("| days | item | program | status | title |")
        out.append("|---|---|---|---|---|")
        for age, it in sorted(stale, key=lambda t: (-t[0], t[1].id)):
            out.append(f"| {age} | `{it.id}` | {it.program or '—'} | {it.status} | {it.get('title')} |")
    else:
        out.append("Nothing.")
    out.append("")
    return "\n".join(out)


# --------------------------------------------------------------------------
# new / set
# --------------------------------------------------------------------------

def _parse_assignment(text: str) -> tuple[str, object]:
    if "=" not in text:
        raise Bail(f"expected key=value, got {text!r}")
    key, value = text.split("=", 1)
    key = key.strip()
    if key not in SCHEMA:
        raise Bail(f"unknown key `{key}`")
    value = value.strip()
    if value == "":
        return key, None
    if value.startswith("[") and value.endswith("]"):
        inner = value[1:-1].strip()
        return key, [] if inner == "" else [_scalar(p) for p in inner.split(",")]
    # A scalar written into a list-typed field is what a caller means, not a
    # malformed header: `blocked_on=2171` is one blocker. Without this the bare
    # spelling wrote `blocked_on: 2171` and the next lint died reading it, and
    # nothing told the caller `[2171]` was the working spelling. lint diagnoses
    # the shape too (a header may be hand-written), but the tool no longer
    # produces it.
    if SCHEMA[key][0] in LIST_TYPES:
        return key, [_scalar(value)]
    return key, _scalar(value)


def _find(root: str, item_id: str) -> Item:
    items, _ = load_tree(root)
    for it in items:
        if it.id == item_id:
            return it
    raise Bail(f"no item `{item_id}`")


def cmd_new(root: str, item_id: str, kind: str, title: str, program: str | None, extra: list[str]) -> str:
    if not ID_RE.match(item_id):
        raise Bail(f"`{item_id}` is not an id")
    if kind == "program":
        raise Bail("a program is created by hand: work/<id>/program.md, plan.md, log.md")
    if not program:
        raise Bail("an item needs --program: every item lives on the slate of the program that owns it")
    d = os.path.join(root, WORK, program)
    if not os.path.isfile(os.path.join(d, "program.md")):
        raise Bail(f"no program `{program}`")
    path = os.path.join(d, item_id + ".md")
    if os.path.exists(path):
        raise Bail(f"{os.path.relpath(path, root)} exists")
    fields: dict[str, object] = {"id": item_id, "kind": kind, "title": title, "status": "open",
                                 "opened": dt.date.today().isoformat()}
    order = list(fields)
    for a in extra:
        k, v = _parse_assignment(a)
        fields[k] = v
        if k not in order:
            order.append(k)
    with open(path, "w", encoding="utf-8") as f:
        f.write(format_front_matter(fields, order))
        f.write("\n")
    return os.path.relpath(path, root)


def cmd_set(root: str, item_id: str, assignments: list[str]) -> str:
    it = _find(root, item_id)
    for a in assignments:
        k, v = _parse_assignment(a)
        if v is None:
            it.fields.pop(k, None)
        else:
            it.fields[k] = v
            if k not in it.order:
                it.order.append(k)
    # RENDER BEFORE OPENING. `format_front_matter` can refuse (a value the
    # subset cannot spell), and `open(..., "w")` truncates on the way in — so
    # rendering inside the `with` left the item EMPTY whenever `set` refused,
    # which is a refusal destroying the thing it declined to change. Build the
    # whole text first; the file is only touched once it is certain to be
    # written whole (found 2026-09-20, on `S58`).
    text = format_front_matter(it.fields, it.order) + it.body
    with open(os.path.join(root, it.path), "w", encoding="utf-8") as f:
        f.write(text)
    return it.path


# --------------------------------------------------------------------------
# territory
# --------------------------------------------------------------------------

def territory(root: str, base: str | None, branch: str | None, files: list[str] | None = None) -> tuple[list[str], str | None]:
    """(collision lines, the program the branch belongs to). `files` replaces the
    diff against `base` — hosted CI hands in the PR's own path list."""
    items, errors = load_tree(root)
    if errors:
        raise Bail("invalid tree; run `work.py lint`")
    programs = [it for it in items if it.kind == "program"]
    if branch is None:
        branch = _current_branch(root)
    mine = _branch_program(programs, branch)
    if files is None:
        if base is None:
            raise Bail("territory needs --base or --files")
        _refuse_stale_base(root, base)
        r = subprocess.run(["git", "-C", root, "diff", "--name-only", f"{base}...HEAD"], capture_output=True, check=False)
        if r.returncode != 0:
            raise Bail(f"git diff against {base} failed: {r.stderr.decode(errors='replace').strip()}")
        files = r.stdout.decode().split("\n")
    lines = []
    for path in sorted(p.strip() for p in files if p.strip()):
        owners = sorted(p.id for p in programs
                        if any(fnmatch.fnmatchcase(path, g) for g in _listed(p, "paths") if isinstance(g, str)))
        others = [o for o in owners if o != mine]
        if not others:
            continue
        if mine in owners:
            # The case this check was blind to until 2026-09-11: a path the
            # branch's own program claims TOO. Reported with different wording,
            # because it is a different fact — not "you are in someone else's
            # territory" but "two programs claim this and one of them may not
            # know". Silence here is what let FIX and SHELL both hold
            # crates/topo/src/transform.rs for a day.
            lines.append(f"{path}: also claimed by {', '.join(others)}; "
                         f"{mine} claims it too — a shared claim, not a crossing")
        else:
            lines.append(f"{path}: owned by {', '.join(others)}"
                         + (f"; this branch is {mine}'s" if mine else "; this branch has no program prefix"))
    return lines, mine


def _refuse_stale_base(root: str, base: str) -> None:
    """Refuses a `base` that is a local branch behind the same branch on
    origin. A fresh worktree's `main` can be a thousand commits old, and the
    answer against it is a list of real paths with real owners, so nothing in
    it looks wrong. A base that is no local branch, or that has no counterpart
    on origin, has nothing to be compared with and passes."""
    local, remote = f"refs/heads/{base}", f"refs/remotes/origin/{base}"
    if not (_branch_exists(root, local) and _branch_exists(root, remote)):
        return
    r = subprocess.run(["git", "-C", root, "rev-list", "--count", f"{local}..{remote}"], capture_output=True, check=False)
    if r.returncode != 0:
        raise Bail(f"git rev-list {local}..{remote} failed: {r.stderr.decode(errors='replace').strip()}")
    behind = int(r.stdout.decode().strip())
    if behind:
        raise Bail(f"the local branch {base} is {behind} commit(s) behind origin/{base}, "
                   f"so its answer would be wrong; pass --base origin/{base}")


def _current_branch(root: str) -> str:
    r = subprocess.run(["git", "-C", root, "rev-parse", "--abbrev-ref", "HEAD"], capture_output=True, check=False)
    return r.stdout.decode().strip() if r.returncode == 0 else ""


def _branch_program(programs: list, branch: str) -> str | None:
    """The program whose `prefix` is the longest one `branch` starts with."""
    mine = None
    best = -1
    for p in programs:
        pre = p.get("prefix")
        if isinstance(pre, str) and branch.startswith(pre) and len(pre) > best:
            mine, best = p.id, len(pre)
    return mine


# --------------------------------------------------------------------------
# incoming
# --------------------------------------------------------------------------

def incoming(root: str, base: str, program: str | None, branch: str | None) -> tuple[str, int, str]:
    """(program, commit count, `git log -p`) for every commit on `base` that
    touches `work/<program>/` and is not yet in HEAD.

    WHY IT IS KEYED TO BASE, NOT TO A MERGE. A program's `log.md` merges with
    git's union driver (`.gitattributes`), so another program's notice lands
    in it with no conflict to point at it. The conflict never was a reliable
    alert — it fired only when the owner had appended too, buried among its
    own lanes' collisions — so the read is made explicit instead. `HEAD..base`
    lists a commit until it reaches this branch by any route (a base merge, a
    reset onto the base), so no merge direction can skip one; the owner's own
    lane entries show too, once their units land, and are recognisable as its
    own."""
    items, errors = load_tree(root)
    if errors:
        raise Bail("invalid tree; run `work.py lint`")
    programs = [it for it in items if it.kind == "program"]
    if program is None:
        branch = branch if branch is not None else _current_branch(root)
        program = _branch_program(programs, branch)
        if program is None:
            raise Bail(f"branch {branch!r} carries no program prefix; pass --program")
    elif program not in {p.id for p in programs}:
        raise Bail(f"no program {program!r} under {WORK}/")
    rng, path = f"HEAD..{base}", f"{WORK}/{program}/"
    r = subprocess.run(["git", "-C", root, "rev-list", "--count", rng, "--", path], capture_output=True, check=False)
    if r.returncode != 0:
        raise Bail(f"git rev-list {rng} failed (fetch {base} first?): {r.stderr.decode(errors='replace').strip()}")
    count = int(r.stdout.decode().strip())
    r = subprocess.run(["git", "-C", root, "log", "-p", "--reverse", rng, "--", path], capture_output=True, check=False)
    if r.returncode != 0:
        raise Bail(f"git log {rng} failed: {r.stderr.decode(errors='replace').strip()}")
    return program, count, r.stdout.decode(errors="replace")


# --------------------------------------------------------------------------
# selftest
# --------------------------------------------------------------------------

def _write(root: str, rel: str, text: str) -> None:
    p = os.path.join(root, rel)
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "w", encoding="utf-8") as f:
        f.write(text)


def _fixture(root: str) -> None:
    subprocess.run(["git", "-C", root, "init", "-q"], check=True)
    subprocess.run(["git", "-C", root, "config", "user.email", "x@example.invalid"], check=True)
    subprocess.run(["git", "-C", root, "config", "user.name", "fixture"], check=True)
    _write(root, "crates/mesh/src/lib.rs", "")
    _write(root, "crates/topo/src/lib.rs", "")
    _write(root, "work/README.md", "contract\n")
    _write(root, "work/mesh/program.md",
           "---\nid: mesh\nkind: program\ntitle: S-MESH\nstatus: active\nopened: 2026-08-31\n"
           "group: kernel\nprefix: mesh/\nab_band: 1200-1299\npaths: [crates/mesh/*]\n---\n")
    _write(root, "work/mesh/plan.md", "plan\n")
    _write(root, "work/mesh/log.md", "log\n")
    _write(root, "work/mesh/MESH-1.md",
           "---\nid: MESH-1\nkind: unit\ntitle: first\nstatus: review\nopened: 2026-09-01\npr: 1605\n"
           "blocked_on: [MESH-2, 1601]\n---\n\nbody\n")
    _write(root, "work/mesh/MESH-2.md",
           "---\nid: MESH-2\nkind: issue\ntitle: second\nstatus: open\nopened: 2026-09-01\nbranch: mesh/second\n---\n")
    _write(root, "work/topo/program.md",
           "---\nid: topo\nkind: program\ntitle: swept clean\nstatus: ready\nopened: 2026-08-01\n"
           "group: kernel/shape\nprefix: topo/\npaths: [crates/topo/*]\n---\n")
    _write(root, "work/topo/T-1.md",
           "---\nid: T-1\nkind: unit\ntitle: done\nstatus: closed\nopened: 2026-08-01\nclosed: 2026-08-19\n---\n")
    subprocess.run(["git", "-C", root, "add", "-A"], check=True)
    subprocess.run(["git", "-C", root, "commit", "-q", "-m", "fixture"], check=True)


def selftest() -> int:
    failures: list[str] = []

    def expect(name: str, errors: list[str], *needles: str) -> None:
        if not needles:
            if errors:
                failures.append(f"{name}: expected clean, got {errors}")
            return
        for n in needles:
            if not any(n in e for e in errors):
                failures.append(f"{name}: no error containing {n!r}; got {errors}")

    # The fixture is COMMITTED now, so "untouched" ages are measured from
    # the real today, not from the items' authored dates: a render date
    # fixed in the calendar stopped being STALE_DAYS past the commit the
    # day the calendar caught up with it (2026-09-07, every run red).
    far = dt.date.today() + dt.timedelta(days=STALE_DAYS + 5)

    with tempfile.TemporaryDirectory() as root:
        _fixture(root)
        warns: list[str] = []
        expect("clean fixture", lint(root, warns))
        expect("clean fixture (warnings)", warns)
        text = render(root, today=far)
        for needle in ("`MESH-2`", "## Blocked", "MESH-2, #1601", "`kernel/shape/topo`"):
            if needle not in text:
                failures.append(f"render lacks {needle!r}")
        if "MESH-1" not in text.split("## Untouched")[1]:
            failures.append(f"render: fixture items committed 'today' should still be listed stale at +{STALE_DAYS + 5} days")
        p = render(root, only_program="mesh", today=far)
        if "## Blocked" in p or "`kernel/shape/topo`" in p:
            failures.append("--program render leaked whole-board sections")
        if "`kernel/shape/topo`" not in render(root, only_program="kernel/shape", today=far) \
                or "`kernel/mesh`" in render(root, only_program="kernel/shape", today=far):
            failures.append("--program with a group should render exactly that subtree")

        # new / set round-trip, the CLI spelling included
        if main(["--root", root, "new", "MESH-4", "--kind", "issue", "--title", "fourth", "--program", "mesh", "--set", "branch=R", "--set", "opened=2026-09-03"]) != 0:
            failures.append("CLI `new` with --set fields failed")
        elif _find(root, "MESH-4").get("branch") != "R":
            failures.append("CLI `new` dropped its trailing assignments")
        os.remove(os.path.join(root, "work/mesh/MESH-4.md"))
        rel = cmd_new(root, "MESH-3", "unit", "third", "mesh", ["branch=R"])
        expect("after new", lint(root))
        cmd_set(root, "MESH-3", ["status=parked", "blocked_on=[MESH-1, 42]", "branch="])
        it = _find(root, "MESH-3")
        if it.get("blocked_on") != ["MESH-1", 42] or it.get("branch") is not None or it.status != "parked":
            failures.append(f"set round-trip: {it.fields}")
        expect("after set", lint(root))
        os.remove(os.path.join(root, rel))

        # `new` refuses an item with no --program, and a directory of items
        # with no program.md (the retired `work/issues/` shape) is a lint error.
        try:
            cmd_new(root, "STRAY-1", "issue", "stray", None, [])
            failures.append("`new` without --program should refuse")
        except Bail:
            pass
        _write(root, "work/issues/stray-thing.md",
               "---\nid: stray-thing\nkind: issue\ntitle: unowned\nstatus: open\nopened: 2026-09-02\n---\n")
        expect("an ownerless directory of items is refused", lint(root), "no program.md")
        shutil.rmtree(os.path.join(root, "work/issues"))
        expect("ownerless directory gone", lint(root))

        # one mutation per rule, each restored
        cases: list[tuple[str, str, str, str]] = [
            ("unknown key", "work/mesh/MESH-2.md", "branch: mesh/second", "colour: red"),
            ("dangling ref", "work/mesh/MESH-1.md", "blocked_on: [MESH-2, 1601]", "blocked_on: [MESH-9]"),
            ("id vs file name", "work/mesh/MESH-1.md", "id: MESH-1", "id: MESH-7"),
            ("bad status", "work/mesh/MESH-1.md", "status: review", "status: landed"),
            ("closed needs date", "work/mesh/MESH-1.md", "status: review", "status: closed"),
            ("parked needs blocker", "work/mesh/MESH-2.md", "status: open", "status: parked"),
            ("glob matches nothing", "work/mesh/program.md", "paths: [crates/mesh/*]", "paths: [crates/nope/*]"),
            ("prefix shape", "work/mesh/program.md", "prefix: mesh/", "prefix: mesh"),
            ("group shape", "work/mesh/program.md", "group: kernel\n", "group: Kernel/\n"),
            ("group required", "work/mesh/program.md", "group: kernel\n", ""),
            ("program field on a unit", "work/mesh/MESH-1.md", "pr: 1605", "prefix: x/"),
            ("nested yaml refused", "work/mesh/MESH-1.md", "pr: 1605", "pr:\n  - 1605"),
            ("parked on a fired trigger", "work/mesh/MESH-1.md",
             "status: review\nopened: 2026-09-01\npr: 1605\nblocked_on: [MESH-2, 1601]",
             "status: parked\nopened: 2026-09-01\npr: 1605\nblocked_on: [T-1]"),
            ("a fired trigger beside a live one only warns", "work/mesh/MESH-1.md",
             "status: review\nopened: 2026-09-01\npr: 1605\nblocked_on: [MESH-2, 1601]",
             "status: parked\nopened: 2026-09-01\npr: 1605\nblocked_on: [T-1, MESH-2]"),
            ("deferred may not name a blocker", "work/mesh/MESH-1.md",
             "status: review", "status: deferred"),
            ("legacy D on a new row", "work/mesh/MESH-2.md",
             "opened: 2026-09-01", f"opened: {LEGACY_D_UNTIL}\ncost: D"),
            ("design is a bare true", "work/mesh/MESH-2.md",
             "status: open", "status: open\ndesign: yes"),
            ("a program carries no band", "work/topo/program.md",
             "status: ready", "status: ready\npriority: P0"),
            ("closed before opened", "work/topo/T-1.md",
             "closed: 2026-08-19", "closed: 2026-07-31"),
            ("header fields fallen into the body", "work/mesh/MESH-2.md",
             "branch: mesh/second\n---\n", "branch: mesh/second\n---\npriority: P3\ncost: E\n---\n"),
        ]
        expectations = ["unknown key", "no item", "must equal the file name", "must be one of",
                        "needs a `closed:` date", "non-empty `blocked_on`",
                        "matches no tracked path", "must end in `/`", "lowercase segments joined by `/`", "missing `group`", "not a field of kind unit",
                        "indented line",
                        "nothing else gates this row", "so prune the fired entry",
                        "cite the ratification in the body",
                        "`cost: D` is legacy", "either `true` or absent",
                        "not a field of kind program", "is before opened",
                        "fell below the closing `---`"]
        for (name, rel, old, new), needle in zip(cases, expectations, strict=True):
            p = os.path.join(root, rel)
            with open(p, encoding="utf-8") as f:
                original = f.read()
            if old not in original:
                failures.append(f"{name}: fixture lacks {old!r}")
                continue
            _write(root, rel, original.replace(old, new))
            warns = []
            expect(name, lint(root, warns) + warns, needle)
            _write(root, rel, original)
        expect("restored fixture", lint(root))

        # A dispatchable row that names a live blocker is misfiled as work to
        # pick up: an error, whether the blocker is an item or a number (taken
        # at its word, as a parked row's is). Naming only fired triggers is a
        # stale entry: a warning and no error. A row in flight is not checked.
        p2 = os.path.join(root, "work/mesh/MESH-2.md")
        with open(p2, encoding="utf-8") as f:
            o2 = f.read()
        for status, blockers in (("open", "[MESH-1]"), ("spec", "[1601]"), ("open", "[T-1, MESH-1]")):
            _write(root, "work/mesh/MESH-2.md",
                   o2.replace("status: open", f"status: {status}\nblocked_on: {blockers}"))
            expect(f"a {status} row on live {blockers} is refused", lint(root),
                   f"{status} row names", "a row that waits on a trigger is parked")
        _write(root, "work/mesh/MESH-2.md", o2.replace("status: open", "status: open\nblocked_on: [T-1]"))
        warns = []
        errs = lint(root, warns)
        if errs:
            failures.append(f"an open row on fired triggers only should only warn, got {errs!r}")
        if not any("open row names `T-1`" in w and "prune the entry" in w for w in warns):
            failures.append(f"an open row on fired triggers only should warn to prune, got {warns!r}")
        _write(root, "work/mesh/MESH-2.md", o2.replace("status: open", "status: dispatched\nblocked_on: [MESH-1]"))
        expect("a row in flight may name a live blocker", lint(root))
        _write(root, "work/mesh/MESH-2.md", o2)
        expect("restored fixture", lint(root))

        # A blocker inherits the band of what waits on it: a naming of a
        # lower-banded live blocker errors, a number is not checked,
        # and a blocker at the parked row's band or above passes.
        m1, m2 = (os.path.join(root, f"work/mesh/MESH-{n}.md") for n in (1, 2))
        with open(m1, encoding="utf-8") as f:
            orig1 = f.read()
        with open(m2, encoding="utf-8") as f:
            orig2 = f.read()
        parked_p0 = orig1.replace("status: review", "status: parked\npriority: P0")
        _write(root, "work/mesh/MESH-2.md", orig2.replace("status: open", "status: open\npriority: P2"))
        _write(root, "work/mesh/MESH-1.md", parked_p0.replace("[MESH-2, 1601]", "[MESH-2]"))
        expect("a P0 parked on a P2 errors", lint(root), "a blocker inherits the band")
        for flying in IN_FLIGHT:
            _write(root, "work/mesh/MESH-1.md",
                   parked_p0.replace("[MESH-2, 1601]", "[MESH-2]").replace("status: parked", f"status: {flying}"))
            expect(f"a P0 in {flying} waiting on a P2 errors", lint(root), "a blocker inherits the band")
        _write(root, "work/mesh/MESH-1.md", parked_p0.replace("[MESH-2, 1601]", "[1601]"))
        warns = []
        expect("a P0 parked on a number is not checked", lint(root, warns) + warns)
        _write(root, "work/mesh/MESH-2.md", orig2.replace("status: open", "status: open\npriority: P0"))
        _write(root, "work/mesh/MESH-1.md", parked_p0.replace("[MESH-2, 1601]", "[MESH-2]"))
        expect("a P0 parked on a P0 passes", lint(root))
        _write(root, "work/mesh/MESH-1.md", orig1)
        _write(root, "work/mesh/MESH-2.md", orig2)
        expect("restored fixture after the band rule", lint(root))
        o2 = open(os.path.join(root, "work/mesh/MESH-2.md"), encoding="utf-8").read()
        _write(root, "work/mesh/MESH-2.md", o2.replace("status: open", "status: open\ncost: D"))
        expect("legacy D on a row opened before the cut is clean", lint(root))
        # the load: an unpriced row is charged as M, a chore nothing, and an X
        # its own `points:`, which only an X may carry
        for header, cell in (("", "| 3/30 |"), ("cost: C\n", "| 0/30 |"),
                             ("cost: H\n", "| 8/30 |"), ("cost: X\npoints: 31\n", "| **31/30** |")):
            _write(root, "work/mesh/MESH-2.md", o2.replace("status: open\n", "status: open\n" + header))
            expect(f"load with {header!r} is clean", lint(root))
            if cell not in render(root, today=far):
                failures.append(f"render: load with {header!r} lacks {cell!r}")
        _write(root, "work/mesh/MESH-2.md", o2.replace("status: open", "status: open\ncost: X"))
        expect("X without points", lint(root), "set `points:`")
        _write(root, "work/mesh/MESH-2.md", o2.replace("status: open", "status: open\ncost: H\npoints: 9"))
        expect("points on a non-X row", lint(root), "prices only a `cost: X` row")
        _write(root, "work/mesh/MESH-2.md", o2.replace("status: open", "status: open\ncost: X\npoints: -1"))
        expect("negative points", lint(root), "must not be negative")
        _write(root, "work/mesh/MESH-2.md",
               o2.replace("opened: 2026-09-01", f"opened: {LEGACY_D_UNTIL}\ncost: M\ndesign: true"))
        expect("M with design on a new row is clean", lint(root))
        if "| M +design |" not in render(root, only_program="mesh", today=far):
            failures.append("render: a design row does not say so in its cost column")
        _write(root, "work/mesh/MESH-2.md", o2)

        # THE BOARD'S ORDER comes from the rows. With no banded row anywhere it
        # falls back to the program's path; a dispatchable P1 on topo puts it first,
        # and a parked P0 on mesh does not take the lead back from it.
        def board_order() -> list[str]:
            table = render(root, today=far).split("## Programs")[1].split("all programs")[0]
            return [ln.split("`")[1].rsplit("/", 1)[-1] for ln in table.splitlines() if ln.startswith("| ") and "`" in ln]
        if board_order() != ["mesh", "topo"]:
            failures.append(f"board order with one live slate: {board_order()}")
        _write(root, "work/topo/T-2.md",
               "---\nid: T-2\nkind: issue\ntitle: tail\nstatus: open\nopened: 2026-09-02\npriority: P1\n---\n")
        _write(root, "work/mesh/MESH-2.md", o2.replace("status: open", "status: parked\nblocked_on: [MESH-1]\npriority: P0"))
        # Its blocker carries its band, as the band rule above requires.
        o1 = open(os.path.join(root, "work/mesh/MESH-1.md"), encoding="utf-8").read()
        _write(root, "work/mesh/MESH-1.md", o1.replace("status: review", "status: review\npriority: P0"))
        expect("board-order fixture", lint(root))
        if board_order() != ["topo", "mesh"]:
            failures.append(f"board order: a dispatchable P1 should lead a parked P0, got {board_order()}")
        if "| `kernel/shape/topo` | P1 |" not in render(root, today=far):
            failures.append("render: `top` is not the best dispatchable band")
        os.remove(os.path.join(root, "work/topo/T-2.md"))
        _write(root, "work/mesh/MESH-2.md", o2)
        _write(root, "work/mesh/MESH-1.md", o1)

        # THE PROGRAM'S OWN STATUS. `active` is unfalsifiable from the tree,
        # so the two checkable halves are the ones tested: a blocked track with
        # a row to pick up, and a ready track with nothing to pick up.
        mp0 = open(os.path.join(root, "work/mesh/program.md"), encoding="utf-8").read()
        _write(root, "work/mesh/program.md", mp0.replace("status: active", "status: blocked"))
        expect("blocked with a dispatchable row", lint(root), "but ['MESH-2'] are dispatchable")
        _write(root, "work/mesh/program.md", mp0.replace("status: active", "status: ready"))
        expect("ready with a dispatchable row is clean", lint(root))
        o2 = open(os.path.join(root, "work/mesh/MESH-2.md"), encoding="utf-8").read()
        _write(root, "work/mesh/MESH-2.md", o2.replace("status: open", "status: deferred"))
        expect("ready with nothing dispatchable", lint(root), "none of its 2 live rows is dispatchable")
        _write(root, "work/mesh/program.md", mp0.replace("status: active", "status: blocked"))
        expect("blocked with nothing dispatchable is clean", lint(root))
        text = render(root, today=far)
        if "Blocked: no orchestrator" not in text:
            failures.append("render: a blocked track does not say so on its slate")
        _write(root, "work/mesh/MESH-2.md", o2)
        _write(root, "work/topo/program.md",
               open(os.path.join(root, "work/topo/program.md"), encoding="utf-8").read()
               .replace("status: ready", "status: blocked"))
        expect("blocked with no live row at all", lint(root), "waiting on nothing is finished")
        subprocess.run(["git", "-C", root, "checkout", "-q", "--", "work/topo/program.md"], check=True)
        _write(root, "work/mesh/program.md", mp0)
        expect("restored after the program-status cases", lint(root))

        # deferred: a ratified not-now, no blocker, its own render column, and
        # NOT the fired-trigger error's subject
        orig2 = open(os.path.join(root, "work/mesh/MESH-2.md"), encoding="utf-8").read()
        _write(root, "work/mesh/MESH-2.md", orig2.replace("status: open", "status: deferred"))
        warns = []
        expect("a deferred row needs no blocker", lint(root, warns))
        expect("a deferred row raises no warning", warns)
        text = render(root, today=far)
        if "| parked | deferred | closed |" not in text:
            failures.append("render: the programs table has no deferred column")
        if "`MESH-2` | issue | — | deferred" not in text:
            failures.append("render: a deferred row does not read deferred on its program's slate")
        if "MESH-2" in text.split("## Untouched")[1]:
            failures.append("render: a deferred row is listed stale for going untouched")
        _write(root, "work/mesh/MESH-2.md", orig2)

        # SCALAR ROUND-TRIP: every value the reader accepts, the writer must be
        # able to write back. The two used to disagree on a value that opens
        # with a quote and does not close with one, which `set` met as a refusal
        # to touch the item at all rather than as a note about one field.
        for _v in ('"A phrase in quotes" and then prose', "plain", "123", "true",
                   "", " leading", "'whole'", "[bracketed]", 'a "quoted" middle',
                   'trailing quote"'):
            try:
                if _scalar(_fmt_scalar(_v)) != _v:
                    failures.append(f"scalar round-trip: {_v!r} does not survive the writer")
            except Bail as _e:
                failures.append(f"scalar round-trip: {_v!r} refused by the writer ({_e})")

        # A REFUSED `set` LEAVES THE ITEM ALONE. The write used to truncate on
        # the way in and render inside the handle, so a field the subset cannot
        # spell emptied the file that `set` had declined to change — and the
        # offending field is usually one the caller never touched, since `set`
        # re-renders the WHOLE header. The value is planted by hand because
        # `_parse_assignment` normalises away every spelling that reaches it
        # through the CLI, which is why this only ever bit a header written
        # before the writer's rule was what it is.
        _bad = os.path.join(root, "work/mesh/MESH-1.md")
        _before = open(_bad, encoding="utf-8").read()
        _write(root, "work/mesh/MESH-1.md",
               re.sub(r"^title: .*$", "title: \"'a \"b\" c'\"", _before,
                      count=1, flags=re.M))
        _planted = open(_bad, encoding="utf-8").read()
        _refused = False
        try:
            cmd_set(root, "MESH-1", ["branch=mesh/atomicity"])
        except Bail:
            _refused = True
        if not _refused:
            failures.append("the atomicity fixture no longer refuses; the case is not being tested")
        elif open(_bad, encoding="utf-8").read() != _planted:
            failures.append("a refused `set` changed the item it refused")
        _write(root, "work/mesh/MESH-1.md", _before)

        # a fired trigger BLOCKS when nothing else gates the row, and only WARNS
        # when a live blocker remains — the two channels, told apart
        orig1 = open(os.path.join(root, "work/mesh/MESH-1.md"), encoding="utf-8").read()
        _write(root, "work/mesh/MESH-1.md",
               orig1.replace("status: review", "status: parked").replace("[MESH-2, 1601]", "[T-1]"))
        warns = []
        expect("a wholly fired trigger is an error", lint(root, warns), "nothing else gates this row")
        expect("a wholly fired trigger raises no warning", warns)
        _write(root, "work/mesh/MESH-1.md",
               orig1.replace("status: review", "status: parked").replace("[MESH-2, 1601]", "[T-1, MESH-2]"))
        warns = []
        expect("a fired trigger beside a live one is not an error", lint(root, warns))
        expect("a fired trigger beside a live one warns", warns, "prune the fired entry")
        _write(root, "work/mesh/MESH-1.md", orig1)
        expect("restored again", lint(root))

        # a scalar in a list-typed field: `set` no longer writes one, and lint
        # DIAGNOSES a hand-written one instead of dying reading it
        cmd_set(root, "MESH-2", ["refs=1601"])
        if _find(root, "MESH-2").get("refs") != [1601]:
            failures.append(f"set: a scalar into a reflist should become a one-element list, got {_find(root, 'MESH-2').get('refs')!r}")
        expect("after a scalar set", lint(root))
        cmd_set(root, "MESH-2", ["refs="])
        _write(root, "work/mesh/MESH-1.md", orig1.replace("blocked_on: [MESH-2, 1601]", "blocked_on: MESH-2"))
        warns = []
        expect("a hand-written scalar reflist is reported, not a crash", lint(root, warns), "must be a list")
        _write(root, "work/mesh/MESH-1.md", orig1)


        # two open programs claiming one path: a warning naming both, and
        # silence once both keep_outs name the other
        mp = open(os.path.join(root, "work/mesh/program.md"), encoding="utf-8").read()
        _write(root, "work/verbs/program.md",
               "---\nid: verbs\nkind: program\ntitle: VERBS\nstatus: ready\nopened: 2026-09-01\n"
               "group: kernel\nprefix: verbs/\npaths: [crates/mesh/*]\n---\n")
        _write(root, "work/verbs/plan.md", "plan\n")
        _write(root, "work/verbs/log.md", "log\n")
        warns = []
        expect("a double claim is not an error", lint(root, warns))
        if any("shares" in w and "verbs" in w for w in warns):
            failures.append("shared ground must not warn on lint: it is legitimate (Ev, 2026-09-20)")
        progs = [it for it in load_tree(root)[0] if it.kind == "program"]
        rep = " ".join(_double_claims(root, progs))
        for want in ("shares", "verbs", "recorded by neither"):
            if want not in rep:
                failures.append(f"the at-rest overlap report should still name it: {want!r} not in {rep!r}")
        _write(root, "work/verbs/program.md",
               "---\nid: verbs\nkind: program\ntitle: VERBS\nstatus: ready\nopened: 2026-09-01\n"
               "group: kernel\nprefix: verbs/\npaths: [crates/mesh/*]\nkeep_out: [the mesh crate is S-MESH's until it cedes it]\n---\n")
        warns = []
        expect("a one-sided record is not an error", lint(root, warns))
        progs = [it for it in load_tree(root)[0] if it.kind == "program"]
        if "recorded by `verbs` only" not in " ".join(_double_claims(root, progs)):
            failures.append("the report should say which side recorded a one-sided overlap")
        _write(root, "work/mesh/program.md",
               mp.replace("paths: [crates/mesh/*]", "paths: [crates/mesh/*]\nkeep_out: [verbs holds the verb seat inside this crate]"))
        warns = []
        expect("an overlap both keep_outs name is silent", lint(root, warns))
        progs = [it for it in load_tree(root)[0] if it.kind == "program"]
        if any("verbs" in line for line in _double_claims(root, progs)):
            failures.append("an overlap both keep_outs name should leave the report too")
        _write(root, "work/mesh/program.md", mp)
        for name in ("program.md", "plan.md", "log.md"):
            os.remove(os.path.join(root, "work/verbs", name))
        os.rmdir(os.path.join(root, "work/verbs"))
        expect("restored after the double-claim cases", lint(root))

        # rides-along on a closed carrier
        _write(root, "work/topo/T-2.md",
               "---\nid: T-2\nkind: issue\ntitle: passenger\nstatus: open\nopened: 2026-08-02\nrides_with: T-1\n---\n")
        expect("passenger on struck row", lint(root), "re-home it")
        os.remove(os.path.join(root, "work/topo/T-2.md"))

        # a plan left in docs/
        _write(root, "docs/S-MESH-LOG.md", "old\n")
        expect("log in docs", lint(root), "plans and logs live in work/")
        os.remove(os.path.join(root, "docs/S-MESH-LOG.md"))
        _write(root, "docs/OPUS-FIRST-LOG.md", "experiment\n")
        expect("the exempt log", lint(root))

        # territory
        subprocess.run(["git", "-C", root, "checkout", "-q", "-b", "topo/x"], check=True)
        _write(root, "crates/mesh/src/other.rs", "")
        _write(root, "crates/topo/src/other.rs", "")
        subprocess.run(["git", "-C", root, "add", "-A"], check=True)
        subprocess.run(["git", "-C", root, "commit", "-q", "-m", "x"], check=True)
        crossing = "crates/topo/src/other.rs"
        lines, mine = territory(root, "master" if _branch_exists(root, "master") else "main", "mesh/y")
        if mine != "mesh" or [ln for ln in lines if crossing not in ln] or len(lines) != 1:
            failures.append(f"territory (own program is silent, the crossing is not): {mine} {lines}")
        lines, mine = territory(root, "master" if _branch_exists(root, "master") else "main", "verbs/z")
        if mine is not None or len(lines) != 2 or not all(
                any(f"crates/{c}/src/other.rs" in ln for ln in lines) for c in ("mesh", "topo")):
            failures.append(f"territory (foreign branch, every program's claim counts): {mine} {lines}")
        # THE BLIND SPOT: a path the branch's OWN program claims and another
        # program claims too was reported by nothing until 2026-09-11.
        mp2 = open(os.path.join(root, "work/mesh/program.md"), encoding="utf-8").read()
        _write(root, "work/verbs2/program.md",
               "---\nid: verbs2\nkind: program\ntitle: VERBS2\nstatus: ready\nopened: 2026-09-01\n"
               "group: kernel\nprefix: verbs2/\npaths: [crates/mesh/*]\n---\n")
        _write(root, "work/verbs2/plan.md", "plan\n")
        _write(root, "work/verbs2/log.md", "log\n")
        lines, mine = territory(root, "master" if _branch_exists(root, "master") else "main", "mesh/y")
        if mine != "mesh" or not any("also claimed by verbs2" in ln and "a shared claim" in ln for ln in lines):
            failures.append(f"territory (a path the branch's own program ALSO claims): {mine} {lines}")
        for name in ("program.md", "plan.md", "log.md"):
            os.remove(os.path.join(root, "work/verbs2", name))
        os.rmdir(os.path.join(root, "work/verbs2"))
        lines, mine = territory(root, "master" if _branch_exists(root, "master") else "main", "mesh/y")
        if any("crates/mesh" in ln for ln in lines) or len(lines) != 1:
            failures.append(f"territory (own program, sole claimant): {lines}")
        # A local base behind its counterpart on origin is refused; one level
        # with it, and the counterpart itself, answer.
        base = "master" if _branch_exists(root, "master") else "main"
        remote = f"refs/remotes/origin/{base}"
        subprocess.run(["git", "-C", root, "update-ref", remote, base], check=True)
        if territory(root, base, "mesh/y")[0] != lines:
            failures.append("territory (a base level with origin's answers as before)")
        subprocess.run(["git", "-C", root, "update-ref", remote, "HEAD"], check=True)
        try:
            territory(root, base, "mesh/y")
            failures.append("territory (a base behind origin's was answered)")
        except Bail as e:
            if f"1 commit(s) behind origin/{base}" not in str(e) or f"--base origin/{base}" not in str(e):
                failures.append(f"territory (the stale base's refusal names the distance and the spelling): {e}")
        territory(root, f"origin/{base}", "mesh/y")
        subprocess.run(["git", "-C", root, "update-ref", "-d", remote], check=True)
        _write(root, "work/mesh/program.md", mp2)

        # incoming: a note another program leaves in mesh's log reaches the
        # base; it is listed until this branch has it, however it arrives.
        base = "master" if _branch_exists(root, "master") else "main"
        subprocess.run(["git", "-C", root, "checkout", "-q", base], check=True)
        with open(os.path.join(root, "work/mesh/log.md"), "a", encoding="utf-8") as f:
            f.write("a note from topo\n")
        subprocess.run(["git", "-C", root, "commit", "-q", "-am", "topo: note on mesh's log"], check=True)
        subprocess.run(["git", "-C", root, "checkout", "-q", "topo/x"], check=True)
        prog, n, text = incoming(root, base, "mesh", None)
        if prog != "mesh" or n != 1 or "a note from topo" not in text:
            failures.append(f"incoming (a foreign note on the base is listed): {prog} {n} {text!r}")
        prog, n, _ = incoming(root, base, None, "topo/x")
        if prog != "topo" or n != 0:
            failures.append(f"incoming (the branch's program, untouched on the base): {prog} {n}")
        subprocess.run(["git", "-C", root, "merge", "-q", "--no-edit", base], check=True)
        if incoming(root, base, "mesh", None)[1] != 0:
            failures.append("incoming (a note already merged in is still listed)")

    # the budget counts only the rows a track will come to by itself, at P0 or
    # P1, or unbanded: open or spec ones first
    def _row(status: str, prio: str | None, cost: str) -> Item:
        return Item("x.md", "p", {"status": status, "priority": prio, "cost": cost}, "")
    got = _load([_row("open", "P0", "H"), _row("spec", "P1", "E"), _row("open", None, "M"),
                 _row("open", "P2", "H"), _row("open", "P4", "M"), _row("dispatched", "P0", "H")], {})
    if got != 12:
        failures.append(f"load (only dispatchable P0/P1/unbanded rows count): {got}, expected 12")

    # ...and the parked ones that the track's own work unblocks. Each case is
    # one parked P1 `E` row (1 point) beside rows that weigh nothing.
    def _reach(blocked_on: list[object]) -> int:
        def it(id_: str, status: str, program: str = "p", kind: str = "unit", on: list[object] | None = None) -> Item:
            return Item(f"{id_}.md", program, {"id": id_, "kind": kind, "status": status, "priority": "P1",
                                               "cost": "C", "blocked_on": on}, "")
        tree = [it("open", "open"), it("flying", "dispatched"), it("shut", "closed"), it("later", "deferred"),
                it("ask", "open", kind="ruling"), it("chained", "parked", on=["open"]),
                it("far", "open", "q"), it("far-shut", "closed", "q"), it("far-back", "parked", "q", on=["open"]),
                it("via-far", "parked", on=["far-back"]), it("loop-a", "parked", on=["loop-b"]),
                it("loop-b", "parked", on=["loop-a"]), it("q", "ready", "q", "program")]
        row = it("row", "parked", on=blocked_on)
        row.fields["cost"] = "E"
        tree.append(row)
        return _load([i for i in tree if i.program == "p"], {i.id: i for i in tree})
    reach_cases: tuple[tuple[list[object], int], ...] = (
        (["open"], 1), (["flying"], 1), (["chained"], 1), (["open", "chained", "far-shut", "shut"], 1),
        (["far"], 0), (["open", "far"], 0), (["far-back"], 0), (["via-far"], 0), (["later"], 0),
        (["ask"], 0), ([1601], 0), (["q"], 0), (["loop-a"], 0), (["row"], 0))
    for on, want in reach_cases:
        if (n := _reach(on)) != want:
            failures.append(f"load (a row parked on {on}): {n}, expected {want}")

    # a program is placed by its dispatchable rows and by what they unblock
    def _placed(*rows: tuple[str, str, str, list[object]]) -> tuple[int, ...]:
        """The P0 and P1 counts that place program `p`. `go` is its open P1;
        each row given is (id, program, status, blocked_on), a P0."""
        tree = [Item("go.md", "p", {"id": "go", "kind": "unit", "status": "open", "priority": "P1"}, "")]
        tree += [Item(f"{i}.md", prog, {"id": i, "kind": "unit", "status": st, "priority": "P0", "blocked_on": on}, "")
                 for i, prog, st, on in rows]
        return tuple(-n for n in _board_key([i for i in tree if i.program == "p"], _waiters(tree))[:2])
    for what, got_key, want_key in (
        ("nothing waits", _placed(), (0, 1)),
        ("another program's row waits", _placed(("a", "q", "parked", ["go"])), (1, 1)),
        ("a chain waits", _placed(("a", "q", "parked", ["go"]), ("b", "p", "parked", ["a"])), (2, 1)),
        ("two paths to one row count it once",
         _placed(("a", "q", "parked", ["go"]), ("b", "q", "parked", ["go"]), ("c", "q", "parked", ["a", "b"])), (3, 1)),
        ("a row with another blocker counts in full", _placed(("a", "q", "parked", ["go", 1601])), (1, 1)),
        ("a cycle ends", _placed(("a", "q", "parked", ["go", "b"]), ("b", "q", "parked", ["a"])), (2, 1)),
        ("a closed row waits for nothing", _placed(("a", "q", "closed", ["go"])), (0, 1)),
        ("a row in flight lends nothing", _placed(("a", "p", "dispatched", []), ("b", "q", "parked", ["a"])), (0, 1)),
    ):
        if got_key != want_key:
            failures.append(f"board key ({what}): {got_key}, expected {want_key}")

    if failures:
        for f in failures:
            print(f"SELFTEST FAIL: {f}", file=sys.stderr)
        return 1
    print("work.py selftest: ok")
    return 0


def _branch_exists(root: str, name: str) -> bool:
    r = subprocess.run(["git", "-C", root, "rev-parse", "--verify", "-q", name], capture_output=True, check=False)
    return r.returncode == 0


# --------------------------------------------------------------------------
# main
# --------------------------------------------------------------------------

def _repo_root() -> str:
    r = subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, check=False)
    if r.returncode != 0:
        raise Bail("not inside a git checkout")
    return r.stdout.decode().strip()


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(prog="work.py", description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--selftest", action="store_true")
    ap.add_argument("--root", help="repo root (default: the enclosing checkout)")
    sub = ap.add_subparsers(dest="cmd")
    sub.add_parser("lint")
    s = sub.add_parser("status")
    s.add_argument("--program")
    s = sub.add_parser("render")
    s.add_argument("--out", default=STATUS_FILE)
    s = sub.add_parser("new")
    s.add_argument("id")
    s.add_argument("--kind", required=True, choices=[k for k in KINDS if k != "program"])
    s.add_argument("--title", required=True)
    s.add_argument("--program", required=True, help="the program whose slate the item goes on")
    s.add_argument("--set", dest="assignments", action="append", default=[], metavar="KEY=VALUE",
                   help="extra header fields, one per --set")
    s = sub.add_parser("set")
    s.add_argument("id")
    s.add_argument("assignments", nargs="+")
    s = sub.add_parser("territory")
    s.add_argument("--base", help="diff `<base>...HEAD` is the change set")
    s.add_argument("--files", help="a newline-separated path list, or `-` for stdin, instead of --base")
    s.add_argument("--branch")
    s.add_argument("--strict", action="store_true", help="exit 1 on a collision")
    s.add_argument("--overlaps", action="store_true",
                   help="instead of a diff: the at-rest map of which open programs share ground")
    s = sub.add_parser("incoming")
    s.add_argument("--base", default="origin/main", help="the branch notices arrive on (fetch it first)")
    s.add_argument("--program", help="default: the program whose prefix the current branch carries")
    args = ap.parse_args(argv)

    try:
        if args.selftest:
            return selftest()
        if not args.cmd:
            ap.print_help()
            return 2
        root = args.root or _repo_root()
        if args.cmd == "lint":
            warnings: list[str] = []
            errors = lint(root, warnings)
            for e in errors:
                print(e)
            for w in warnings:
                print(f"warning: {w}")
                if os.environ.get("GITHUB_ACTIONS"):
                    print(f"::warning file={w.split(':', 1)[0]}::{w}")
            print(f"work.py lint: {'FAIL' if errors else 'ok'} ({len(errors)} problem{'s' if len(errors) != 1 else ''}"
                  f", {len(warnings)} warning{'s' if len(warnings) != 1 else ''})")
            return 1 if errors else 0
        if args.cmd == "status":
            print(render(root, args.program))
            return 0
        if args.cmd == "render":
            text = render(root)
            with open(os.path.join(root, args.out), "w", encoding="utf-8") as f:
                f.write(text + "\n")
            print(f"wrote {args.out}")
            return 0
        if args.cmd == "new":
            print(cmd_new(root, args.id, args.kind, args.title, args.program, args.assignments))
            return 0
        if args.cmd == "set":
            print(cmd_set(root, args.id, args.assignments))
            return 0
        if args.cmd == "territory":
            if args.overlaps:
                progs = [it for it in load_tree(root)[0] if it.kind == "program"]
                lines = _double_claims(root, progs)
                for line in lines:
                    print(f"overlap: {line}")
                print(f"work.py territory --overlaps: {len(lines)} unrecorded pair(s) over {len(progs)} open programs")
                return 0
            files = None
            if args.files is not None:
                files = (sys.stdin.read() if args.files == "-" else open(args.files, encoding="utf-8").read()).split("\n")
            lines, mine = territory(root, args.base, args.branch, files)
            for line in lines:
                print(f"territory: {line}")
                if os.environ.get("GITHUB_ACTIONS"):
                    print(f"::warning file={line.split(':', 1)[0]}::{line}")
            print(f"work.py territory: branch program {mine or '(none)'}, {len(lines)} path(s) in another program's territory")
            return 1 if (lines and args.strict) else 0
        if args.cmd == "incoming":
            prog, n, text = incoming(root, args.base, args.program, None)
            if text:
                print(text, end="" if text.endswith("\n") else "\n")
            print(f"work.py incoming: {n} commit(s) on {args.base} touch {WORK}/{prog}/ that this branch lacks")
            return 0
        raise AssertionError(args.cmd)
    except Bail as e:
        print(f"work.py: {e}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
