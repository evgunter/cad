#!/usr/bin/env bash
# bare-rounding-allowlist.sh — a bare `f64::EPSILON`, or a use of one of
# geom-core's rounding-charge doors, in production code outside
# `geom-core` is a finding, and each carries its decision at the site.
# ONE home; ci.yml's `lint` job runs every gate in this directory.
#
# THE RULE (DESIGN `[simple.conditioned]`; `crates/geom-core/README.md`,
# "Float rounding"). Every computation is posed well-conditioned where
# its result is decided, and at `f64` is then treated as exact. The one
# statement about rounding is the run's admission rule
# (`geom_core::tolerance::admissible`), and no site charges, pads or
# estimates rounding. A site that names the unit roundoff is therefore
# either a test's oracle or a formula or stored form owed a re-posing.
# This gate is the backstop: it makes every production site a marked
# decision. Test code reads the unit roundoff as a test's oracle and is
# not scanned.
#
# THE SCAN is production code (`scripts/gates/README.md`, "What a census
# compares the tree against"): every `.rs` file under `crates/*/src`
# (but `crates/geom-core/`) and `interval-transcendentals/src`, less the
# files a `#[cfg(test)] mod` mounts (`lib.sh`'s `gate_production_sources`)
# and the lines of `#[cfg(test)]` items (`gate_rust_code --skip-cfg-test`),
# comments and string literals stripped. A site is `f64::EPSILON` (any
# path ending in it), a call of `carrier_resolution::resolution(`,
# geom-brep's charge for a carrier's stored terms, or a use of one of
# geom-core's CHARGE DOORS, read from geom-core itself (`doors`): every
# `pub` item at the top of `geom_core::running`, wherever on its line it
# starts (`#[inline] pub fn` included), so a door declared there is
# counted the day it lands, and a `pub` item of a kind the gate cannot
# classify, or one inside a macro's body, reds UNRECOGNISED rather than
# going uncounted. The root's
# re-exports of them (`lib.rs`'s `pub use running::…`, an `as` rename
# included) are read the same way. A fn or constant counts by any path
# through `geom_core::running` (or a name `running` is imported or
# re-exported under), or through `geom_core` (or a crate alias of it,
# direct or through another crate's re-export) for a re-exported one;
# an alias resolves only inside its own block, or the file for a
# top-level one, and `running` alone, never imported, is another crate's
# module; a
# type (`Rounded`) by a construction, `Rounded::…` or `Rounded { … }`,
# a charging method of it (a `pub fn with_…` declared in `running`'s
# impls, which adds a charge to a bound) by every call, `.with_…(` or
# `::with_…(`,
# or a qualified path `<Rounded<T>>::…`, never by naming it in a
# signature. Bare, a door counts where a `use` or a `type` alias in scope
# binds it (its block, or the file for a top-level one; an `as` rename
# and a glob bind too), and anywhere if no other item of the tree shares
# its name; a generic name (`dot`, `cross`) counts only where bound. The
# `use` itself is not a site.
#
# THE MARKER. Each site carries
#
#   // bare-rounding: <class> — <reason>
#
# on its line or on the comment lines above it in the same statement
# (`measure_door_census.py`'s `marker_line` walk), so one marker heads a
# statement however many sites it holds. Every `re-pose` and `pose`
# site is scheduled by
# `work/oneround/site-rounding-charges-owed-a-re-posing.md`, which lists
# its file; a `far-centre` site by the far-centre conic row. The classes:
#
#   re-pose     a formula or stored form that charges its own rounding,
#               owed a re-posing (a distance form, a pose decided first)
#               so that the charge can go;
#   pose        a pose decision reading rounding as its zero (a sign of
#               an exact value), owed a decision at the band;
#   far-centre  a charge for a conic stored far from the arc it serves,
#               which waits on
#               `work/oneround/a-conics-point-is-evaluated-from-its-far-centre-not-its-vertex.md`;
#   exact-arith an error-free transformation (a compensated sum or
#               product), which reads the unit roundoff to compute
#               exactly, not to charge.
#
# A use of one of `running`'s doors is a site like any other, and no
# class is a door's own: it carries the class of what its statement
# computes.
#
# WHAT REDS:
#
#   UNMARKED  a production site with no marker over it;
#   CLASS     a marker whose class is not one of the four, or that gives
#             no reason after its class;
#   ORPHAN    a marker in a production file with no site under it (the
#             site went: the marker goes with it);
#   UNRECOGNISED  a `pub` item of `running`, or a root re-export under
#             it, that is no door kind the gate reads, and any `pub`
#             inside a macro's body in `running`.
#
# KNOWN GAPS. A token scan sees spellings, not values: a literal
# `2.220446049250313e-16`, `2f64.powi(-52)`, `f64::EPSILON` re-exported
# under another name, a crate-local constant, function, field or
# variable carrying a charge (its making is a site; its uses are not,
# so one `noise` read by three decisions is one site), a `Rounded` value
# carried through arithmetic or its non-charging methods (only the paths that make
# one, and its charging methods, are counted), a door re-exported by a crate other than geom-core,
# a bare generic door bound by an import in a parent file and reached
# through `use super::*`, a bare door fn passed point-free, a type alias
# naming a door through another alias, and a `pub(…)`-restricted item
# of `running` (which no other crate can name).
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

gate() {
  gate_require_crate_sources
  local extra report live=$GATE_VIEW_FILE.live
  mapfile -t extra < <(find interval-transcendentals/src -type f -name '*.rs' 2>/dev/null | sort)
  GATE_SOURCE_FILES+=(${extra[@]+"${extra[@]}"})
  gate_production_sources
  # The production lines: a site on no line here is in a `#[cfg(test)]` item.
  if ! (gate_rust_code --skip-cfg-test "${GATE_PRODUCTION_FILES[@]}") | cut -d: -f1,2 > "$live"; then
    gate_error "$(gate_name): the production view could not be read under $PWD — the gate could not read its subject, which is not a pass"
    exit 1
  fi
  if ! report=$(python3 - "$live" "${GATE_PRODUCTION_FILES[@]}" <<'PY'
import functools, glob, os, re, sys

sys.path.insert(0, os.environ["GATE_LIB_DIR"])
import rust_strip  # noqa: E402
from rust_strip import matching  # noqa: E402
from measure_door_census import marker_line  # noqa: E402

live_path, production = sys.argv[1], sys.argv[2:]
RUNNING, LIB = "crates/geom-core/src/running.rs", "crates/geom-core/src/lib.rs"
# A word is tested for its start after it is found (`use(?<!\wuse)` is
# `\buse`): the search then jumps from one spelling to the next, where a
# leading `\b` stops it at every character.
FIXED = (re.compile(r"f64::EPSILON(?<!\wf64::EPSILON)\b"),
         re.compile(r"carrier_resolution::resolution(?<!\wcarrier_resolution::resolution)\s*\("))
USE = re.compile(r"use(?<!\wuse)\s+([^;]*);")
EXTERN = re.compile(r"extern(?<!\wextern)\s+crate\s+geom_core\s+as\s+(\w+)")
ALIAS = re.compile(r"type(?<!\wtype)\s+(\w+)\s*(?:<[^=]*>)?\s*=\s*((?:\w+\s*::\s*)*\w+)")
CLASSES = ("re-pose", "pose", "far-centre", "exact-arith")
MARKER = "// bare-rounding:"
MARKED = re.compile(r"//\s*bare-rounding:\s*(\S+)\s+—\s*\S")


def strip(text):
    return rust_strip.strip(text, literal_newlines=True)


@functools.lru_cache(maxsize=None)
def read_stripped(path):
    with open(path, encoding="utf-8") as fh:
        return strip(fh.read())


ITEM = (
    ("fn", re.compile(r"(?:(?:const|unsafe|async|extern\s*(?:\"[^\"]*\")?)\s+)*fn\s+(\w+)")),
    ("value", re.compile(r"(?:const|static(?:\s+mut)?)\s+(\w+)")),
    ("type", re.compile(r"(?:struct|enum|union|type|trait)\s+(\w+)")),
)


def use_items(tree):
    """`(segments, alias)` for each leaf of a `use` tree."""
    toks = re.findall(r"\w+|::|[{},*]", tree)
    out, i = [], 0

    def items(prefix):
        nonlocal i
        while i < len(toks) and toks[i] != "}":
            segs = []
            while i < len(toks) and toks[i] not in (",", "}", "{"):
                if toks[i] != "::":
                    segs.append(toks[i])
                i += 1
            alias = None
            if len(segs) >= 3 and segs[-2] == "as":
                segs, alias = segs[:-2], segs[-1]
            if i < len(toks) and toks[i] == "{":
                i += 1
                items(prefix + segs)
                i += 1
            elif segs:
                out.append((prefix + segs, alias))
            if i < len(toks) and toks[i] == ",":
                i += 1

    items([])
    return out


def lead(segs):
    """A `use` path without its leading `crate`, `self` or `super`s."""
    while segs and segs[0] in ("crate", "self", "super"):
        segs = segs[1:]
    return segs


def pub_tokens(text):
    """Every `pub` token of `text`, with where it sits: `top` (outside
    every bracket: an item of the module, whatever precedes it on its
    line), `macro` (inside the body of a macro, `name! { … }` or
    `macro_rules! name { … }`, where an item is text the gate cannot
    read) or `nested` (in an `impl`, a fn or a struct: a method or a
    field, no door)."""
    pubs = {m.start() for m in re.finditer(r"\bpub\b", text)}
    out, stack = [], []
    for i, c in enumerate(text):
        if i in pubs:
            out.append((i, "macro" if any(stack) else "nested" if stack else "top"))
        if c in "{([":
            stack.append(bool(re.search(r"!\s*(?:\w+\s*)?$", text[max(0, i - 64):i])))
        elif c in "})]" and stack:
            stack.pop()
    return out


def doors():
    """The charge doors, read from geom-core itself.

    DOORS maps every `pub` item at the top of `geom_core::running` to its
    kind: `fn`, `value` (a const or static) or `type` (a struct, enum,
    union, type alias or trait). Every `pub` token is read
    (`pub_tokens`), wherever on its line it sits, so an attributed
    `#[inline] pub fn` is a door. A `pub(…)`-restricted item cannot be
    reached outside geom-core, so it is no door. Any other `pub` item
    (`pub mod`, `pub use`), and any `pub` inside a macro's body, is
    UNRECOGNISED and reds: the gate never skips a door it cannot
    classify.

    ROOT maps each name `geom_core`'s `lib.rs` re-exports from `running`
    (renamed with `as`, through `crate::` or `self::`, or by a glob) to
    its door, and RMODS holds the names it re-exports `running` itself
    under. A re-export of something under `running` that is no door is
    UNRECOGNISED."""
    for need in (RUNNING, LIB):
        if not os.path.isfile(need):
            sys.exit(f"REFUSED {need} is missing: the charge doors cannot be read")
    kinds, odd, methods = {}, [], set()
    text = read_stripped(RUNNING)
    for at, where in pub_tokens(text):
        m = re.match(r"pub\b(\s*\([^)]*\))?\s*([^\n]*)", text[at:])
        if where == "nested":
            charging = re.match(r"fn\s+(with_\w+)\b", m.group(2))
            if charging and not m.group(1):
                methods.add(charging.group(1))
            continue
        if where == "macro":
            odd.append(f"UNRECOGNISED {RUNNING}: `pub {m.group(2).strip()}` sits in a macro's body, which this gate cannot read for a door")
            continue
        if m.group(1):
            continue
        for kind, shape in ITEM:
            got = shape.match(m.group(2))
            if got:
                kinds[got.group(1)] = kind
                break
        else:
            odd.append(f"UNRECOGNISED {RUNNING}: `pub {m.group(2).strip()}` is no fn, const, static or type")
    if not kinds:
        sys.exit(f"REFUSED {RUNNING} declares no `pub` item: the charge doors cannot be read")
    root, rmods = {}, set()
    lib = read_stripped(LIB)
    reexports = [re.match(r"pub\s+use\s+([^;]*);", lib[at:]) for at, where in pub_tokens(lib) if where == "top"]
    for m in filter(None, reexports):
        for segs, alias in use_items(m.group(1)):
            segs = lead(segs)
            if not segs or segs[0] != "running":
                continue
            rest = segs[1:]
            if rest in ([], ["self"]):
                rmods.add(alias or "running")
            elif rest == ["*"]:
                root.update({n: n for n in kinds})
            elif len(rest) == 1 and rest[0] in kinds:
                root[alias or rest[0]] = rest[0]
            else:
                odd.append(f"UNRECOGNISED {LIB}: `pub use {'::'.join(segs)}` re-exports no door of `running`")
    return kinds, root, rmods, odd, methods


DOORS, ROOT, RMODS, ODD, METHODS = doors()


def blocks(text):
    """Every `{ … }` span of a file, as `(open, close)`."""
    out, stack = [], []
    for m in re.finditer(r"[{}]", text):
        i = m.start()
        if m.group() == "{":
            stack.append(i)
        elif stack:
            out.append((stack.pop(), i))
    return out


def scope_of(spans, at, n):
    """The innermost block holding `at`, or the whole file."""
    inner = [(o, c) for o, c in spans if o < at < c]
    return max(inner, key=lambda oc: oc[0]) if inner else (0, n)


def bindings(text):
    """What a file's imports and aliases bind, each with the span it is in
    scope over (its block, or the whole file at the top level):
    `names`, a local name of a door; `modules`, a local name of the
    `running` module (or of a root re-export of it); `crates`, a local
    name of `geom_core` itself, by default `geom_core` over the file, and
    any `as` name of a path ending in `geom_core`, direct or through
    another crate (`use pncad::geom_core as gc`). A `type NAME = PATH;`
    naming a door type binds NAME like an import. A path resolves
    through an alias only inside that alias's own scope."""
    n = len(text)
    spans = blocks(text)
    names, modules, crates = [], [], [("geom_core", (0, n))]

    def in_scope(pairs, at):
        return {name for name, (lo, hi) in pairs if lo <= at < hi}

    uses = [(m.start(), use_items(m.group(1))) for m in USE.finditer(text)]
    for m in EXTERN.finditer(text):
        crates.append((m.group(1), scope_of(spans, m.start(), n)))
    for start, items in uses:
        for segs, alias in items:
            if alias and lead(segs) and lead(segs)[-1] == "geom_core":
                crates.append((alias, scope_of(spans, start, n)))
    for start, items in uses:
        scope = scope_of(spans, start, n)
        crate_names = in_scope(crates, start)
        module_names = in_scope(modules, start)
        for segs, alias in items:
            segs = lead(segs)
            if segs and segs[-1] == "self":
                segs = segs[:-1]
            if len(segs) < 2:
                continue
            head, last = segs[-2], segs[-1]
            if head in crate_names and last in RMODS | {"running"}:
                modules.append((alias or last, scope))
            elif last == "*" and head in module_names | ({"running"} if len(segs) >= 3 and segs[-3] in crate_names else set()):
                names += [(d, d, scope) for d in DOORS]
            elif last == "*" and head in crate_names and len(segs) == 2:
                names += [(r, d, scope) for r, d in ROOT.items()]
            elif last in DOORS and (head in module_names or (head in RMODS | {"running"} and len(segs) >= 3 and segs[-3] in crate_names)):
                names.append((alias or last, last, scope))
            elif head in crate_names and len(segs) == 2 and last in ROOT:
                names.append((alias or last, ROOT[last], scope))
    for m in ALIAS.finditer(text):
        segs = lead(re.findall(r"\w+", m.group(2)))
        bound = {local: door for local, door, (lo, hi) in names if lo <= m.start() < hi}
        crate_names = in_scope(crates, m.start())
        mods_here = in_scope(modules, m.start())
        door = None
        if len(segs) >= 2 and segs[-1] in DOORS and (segs[-2] in mods_here or (segs[-2] in RMODS | {"running"} and len(segs) >= 3 and segs[-3] in crate_names)):
            door = segs[-1]
        elif len(segs) == 2 and segs[0] in crate_names and segs[1] in ROOT:
            door = ROOT[segs[1]]
        elif len(segs) == 1 and segs[0] in bound:
            door = bound[segs[0]]
        if door and DOORS[door] == "type":
            names.append((m.group(1), door, scope_of(spans, m.start(), n)))
    return names, modules, crates


def declared_elsewhere():
    """Door names (and root re-export names) some other file of the tree
    declares too: a bare one of those is read only where an import binds
    it."""
    names = set(DOORS) | set(ROOT)
    decl = re.compile(r"\b(?:fn|const|static|struct|enum|union|type|trait|mod)\s+(" + "|".join(map(re.escape, names)) + r")\b")
    found = set()
    for path in glob.glob("crates/*/**/*.rs", recursive=True) + glob.glob("interval-transcendentals/**/*.rs", recursive=True):
        if path == RUNNING or "/target/" in path:
            continue
        # Only a file that spells a name not yet found can add one.
        with open(path, encoding="utf-8") as fh:
            raw = fh.read()
        if any(name in raw for name in names - found):
            found |= set(decl.findall(read_stripped(path)))
    return found


SHARED = declared_elsewhere()
SHAPE = {"fn": r"\s*(?:\(|::\s*<)", "value": r"\b", "type": r"\s*(?:::|\{)"}
GENERICS = r"(?:\s*<(?:[^<>]|<(?:[^<>]|<[^<>]*>)*>)*>)?"


def qualified(code, path, lo, hi, prefix=r"(?:\w+\s*::\s*)*"):
    """Offsets of `<PATH<…> as …>::` or `<PATH<…>>::` in `code[lo:hi]`, a
    door type read through a qualified path: the `<` must open the path,
    not open a generic list (`Vec<PATH>`, `W::<PATH>::new` name a type)."""
    out = set()
    for m in re.compile(r"<\s*" + prefix + path + GENERICS + r"\s*(?:>\s*::|as\b)").finditer(code, lo, hi):
        before = code[:m.start()].rstrip()
        if not before or not (before[-1].isalnum() or before[-1] in "_>:"):
            out.add(m.start())
    return out


def sites(text):
    """The offsets of one file's sites: a bare `f64::EPSILON` or a
    `carrier_resolution` call, and every use of a door — by a path through
    `running` (any shape for a fn or a value, a construction or a
    qualified path for a type), through the crate root for a re-exported
    one, or bare where an import or a type alias in scope binds the name
    or no other item of the tree shares it. An import is not a site."""
    names, modules, crates = bindings(text)
    code = USE.sub(lambda m: " " * len(m.group(0)), text)
    n = len(code)
    at = {m.start() for shape in FIXED for m in shape.finditer(code)}
    # A charging method (`Rounded::with_…`) is a site at every call: it
    # adds a charge to a bound without constructing one.
    for name in METHODS:
        at |= {m.start(1) for m in re.finditer(r"(?:\.|::)\s*(" + re.escape(name) + r")\s*\(", code)}
    # A path is a site at its door's name, so a path read two ways (a
    # crate alias's `gc::running::dot` and a module's `running::dot`)
    # is one site.
    via = [(r"\b" + re.escape(c) + r"\s*::\s*(?:" + "|".join(map(re.escape, sorted(RMODS | {"running"}))) + r")\s*::\s*", scope, DOORS)
           for c, scope in crates]
    via += [(r"\b" + re.escape(mname) + r"\s*::\s*", scope, DOORS) for mname, scope in modules]
    via += [(r"\b" + re.escape(c) + r"\s*::\s*", scope, ROOT) for c, scope in crates]
    for prefix, (lo, hi), table in via:
        for name in table:
            if code.find(name, lo, hi) < 0:
                continue
            door = table[name] if table is ROOT else name
            kind = DOORS[door]
            pat = re.compile("(" + prefix + ")" + re.escape(name) + (SHAPE[kind] if kind == "type" else r"\b"))
            at |= {m.end(1) for m in pat.finditer(code, lo, hi)}
            if kind == "type":
                at |= qualified(code, prefix + re.escape(name), lo, hi, prefix="")
    names += [(d, d, (0, n)) for d in DOORS if d not in SHARED]
    names += [(r, d, (0, n)) for r, d in ROOT.items() if r not in SHARED and r not in DOORS]
    for name, door, (lo, hi) in names:
        if code.find(name, lo, hi) < 0:
            continue
        local = r"(?<![\w.:])" + re.escape(name)
        at |= {m.start() for m in re.compile(local + SHAPE[DOORS[door]]).finditer(code, lo, hi)}
        if DOORS[door] == "type":
            at |= qualified(code, local, lo, hi, prefix="")
    return sorted(at)


live = set(l.strip() for l in open(live_path, encoding="utf-8"))
bad, total = [], 0
for path in production:
    if path.startswith("crates/geom-core/"):
        continue
    with open(path, encoding="utf-8") as fh:
        lines = fh.read().split("\n")
    text = read_stripped(path)
    claimed = set()
    for k in sites(text):
        ln = text.count("\n", 0, k) + 1
        if f"{path}:{ln}" not in live:
            continue
        total += 1
        at = marker_line(lines, ln, MARKER)
        if at is None:
            bad.append(f"UNMARKED {path}:{ln}: {lines[ln - 1].strip()}")
            continue
        claimed.add(at)
        m = MARKED.search(lines[at])
        if not m or m.group(1) not in CLASSES:
            bad.append(f"CLASS {path}:{at + 1}: {lines[at].strip()}")
    for at, line in enumerate(lines):
        if MARKER in line and at not in claimed:
            bad.append(f"ORPHAN {path}:{at + 1}: {line.strip()}")
for b in ODD + bad:
    print(b)
print(f"TOTAL {total}")
PY
  ); then
    gate_error "$(gate_name): the counter failed under $PWD (its own message is above, if it had one) — the gate could not read its subject, which is not a pass"
    exit 1
  fi
  if grep -q '^UNRECOGNISED ' <<<"$report"; then
    grep '^UNRECOGNISED ' <<<"$report"
    gate_error "geom_core::running declares or re-exports an item this gate cannot classify as a door (above): a door it cannot classify would go uncounted, so teach \`doors\` its kind"
    exit 1
  fi
  local failed=0
  if grep -q '^UNMARKED ' <<<"$report"; then
    grep '^UNMARKED ' <<<"$report"
    gate_error "a bare f64::EPSILON / UNIT_ROUNDOFF or a rounding charge in production code outside geom-core (above): no site charges rounding ([simple.conditioned]). Re-pose the formula (a distance form, a pose decided first); a site that stays carries '// bare-rounding: <class> — <reason>' on its line or above it in the same statement"
    failed=1
  fi
  if grep -q '^CLASS ' <<<"$report"; then
    grep '^CLASS ' <<<"$report"
    gate_error "a bare-rounding marker (above) must read '// bare-rounding: <class> — <reason>', its class one of: re-pose, pose, far-centre, exact-arith"
    failed=1
  fi
  if grep -q '^ORPHAN ' <<<"$report"; then
    grep '^ORPHAN ' <<<"$report"
    gate_error "a bare-rounding marker with no rounding site under it (above): the site went, so the marker goes with it"
    failed=1
  fi
  [ "$failed" -eq 0 ] || exit 1
  gate_ok "every bare f64::EPSILON / UNIT_ROUNDOFF and rounding charge in production code outside geom-core carries its marker ($(sed -n 's/^TOTAL //p' <<<"$report") sites)"
}

# The fixture's geom-core: the doors as `running` declares them, a
# generic `dot` declared again outside it, and the root's re-exports.
gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/crates/geom-core/src"
  {
    printf 'pub const UNIT_ROUNDOFF: f64 = f64::EPSILON * 0.5;\npub const DIRECTION_UNITS: f64 = 4.0;\n'
    printf 'pub fn rounding_charge(t: f64) -> f64 { t }\npub fn direction_rounding(t: f64) -> f64 { t }\n'
    printf 'pub fn exact_vec(v: f64) -> f64 { v }\npub fn dot(a: f64, b: f64) -> f64 { a * b }\n'
    printf 'pub struct Rounded { pub value: f64 }\nfn private_helper() {}\npub(crate) mod hidden {}\n'
  } > "$1/crates/geom-core/src/running.rs"
  printf 'pub mod running;\npub use running::{Rounded, UNIT_ROUNDOFF, rounding_charge, dot, exact_vec as rexact};\n' > "$1/crates/geom-core/src/lib.rs"
  printf 'pub fn dot(a: f64, b: f64) -> f64 { a + b }\npub fn use_it() -> f64 { dot(1.0, 2.0) }\n' >> "$1/crates/clean/src/lib.rs"
}

add_clean() { printf '%s\n' "$2" >> "$1/crates/clean/src/lib.rs"; }
mark() { add_clean "$1" "// bare-rounding: ${2:-re-pose} — a probe's charge."; }

plant_new_site() {
  printf 'pub fn pad(x: f64) -> f64 { x * (1.0 + 4.0 * f64::EPSILON) }\n' >> "$1/crates/clean/src/lib.rs"
}

plant_new_roundoff() {
  printf 'pub fn pad(x: f64) -> f64 { x * geom_core::UNIT_ROUNDOFF }\n' >> "$1/crates/clean/src/lib.rs"
}

plant_marked() { mark "$1"; plant_new_site "$1"; }
plant_marked_on_its_line() { add_clean "$1" 'pub const U: f64 = f64::EPSILON; // bare-rounding: exact-arith — a compensated sum'"'"'s split.'; }
# A marker heads its statement, the site on a continuation line.
plant_marked_over_lines() {
  add_clean "$1" 'pub fn pad(x: f64) -> f64 {'
  add_clean "$1" '    // bare-rounding: pose — the sign of an exact value.'
  add_clean "$1" '    let t = x'
  add_clean "$1" '        * f64::EPSILON;'
  add_clean "$1" '    t'
  add_clean "$1" '}'
}
# A marker over the statement before does not cover the next one.
plant_marker_on_another_statement() {
  add_clean "$1" 'pub fn pad(x: f64) -> f64 {'
  add_clean "$1" '    // bare-rounding: re-pose — a probe.'
  add_clean "$1" '    let y = x * f64::EPSILON;'
  add_clean "$1" '    y * f64::EPSILON'
  add_clean "$1" '}'
}
plant_unknown_class() { mark "$1" oracle; plant_new_site "$1"; }
plant_no_reason() { add_clean "$1" '// bare-rounding: re-pose'; plant_new_site "$1"; }
plant_orphan() { mark "$1"; add_clean "$1" 'pub fn pad(x: f64) -> f64 { x }'; }
plant_orphan_in_a_test() { printf '#[cfg(test)]\nmod tests {\n    // bare-rounding: re-pose — a probe.\n    const U: f64 = f64::EPSILON;\n}\n' >> "$1/crates/clean/src/lib.rs"; }

# Test code is not scanned: a test module, a `#[cfg(test)]` item, a
# mounted test file and a crate's tests/ directory.
plant_test_module() {
  printf '#[cfg(test)]\nmod tests {\n    const U: f64 = f64::EPSILON;\n}\n' >> "$1/crates/clean/src/lib.rs"
}
plant_cfg_test_item() {
  printf '#[cfg(test)]\nfn oracle() -> f64 {\n    f64::EPSILON\n}\n' >> "$1/crates/clean/src/lib.rs"
}
plant_mounted_test_file() {
  printf '#[cfg(test)]\nmod probe;\n' >> "$1/crates/clean/src/lib.rs"
  printf 'pub const U: f64 = f64::EPSILON;\n' > "$1/crates/clean/src/probe.rs"
}
plant_tests_dir() {
  mkdir -p "$1/crates/clean/tests"
  printf 'pub const U: f64 = f64::EPSILON;\n' > "$1/crates/clean/tests/t.rs"
}
plant_interval_site() {
  mkdir -p "$1/interval-transcendentals/src"
  printf 'pub const U: f64 = f64::EPSILON;\n' > "$1/interval-transcendentals/src/lib.rs"
}

# A comment, a string and geom-core itself are not sites.
plant_new_charge() {
  printf 'pub fn pad(x: f64) -> f64 { x + geom_core::rounding_charge(x) }\n' >> "$1/crates/clean/src/lib.rs"
}

plant_new_running() {
  printf 'pub fn pad(x: f64) -> f64 { geom_core::running::Rounded::exact(x).value }\n' >> "$1/crates/clean/src/lib.rs"
}

plant_new_carrier_charge() {
  printf 'pub fn pad(c: &C) -> f64 { geom_brep::carrier_resolution::resolution(c, 0.0, 1.0) }\n' >> "$1/crates/clean/src/lib.rs"
}

plant_not_sites() {
  printf '// f64::EPSILON in a comment\npub const S: &str = "UNIT_ROUNDOFF";\n' >> "$1/crates/clean/src/lib.rs"
  printf 'pub const OWN: f64 = f64::EPSILON * UNIT_ROUNDOFF;\n' >> "$1/crates/geom-core/src/lib.rs"
}

# Doors no spelling of the gate names: derived from `running`.
plant_direction_charge() { add_clean "$1" 'pub fn pad(x: f64) -> f64 { geom_core::running::direction_rounding(x) }'; }
plant_door_declared() {
  printf 'pub fn fresh_charge(t: f64) -> f64 { t }\n' >> "$1/crates/geom-core/src/running.rs"
  add_clean "$1" 'pub fn pad(x: f64) -> f64 { geom_core::running::fresh_charge(x) }'
}
plant_door_constant() { add_clean "$1" 'pub fn pad(x: f64) -> f64 { x * geom_core::running::DIRECTION_UNITS }'; }
plant_alias() { add_clean "$1" 'use geom_core::rounding_charge as rc;'; add_clean "$1" 'pub fn pad(x: f64) -> f64 { rc(x) }'; }
plant_module_alias() { add_clean "$1" 'use geom_core::running as r;'; add_clean "$1" 'pub fn pad(x: f64) -> f64 { r::exact_vec(x) }'; }
plant_glob() { add_clean "$1" 'mod g { use geom_core::running::*; pub fn pad(x: f64) -> f64 { dot(x, x) } }'; }
# A generic door name counts only under an import in scope: `a`'s two,
# not `b`'s, a method or the file's own `dot`.
plant_scoped_import() {
  mark "$1"
  add_clean "$1" 'pub fn a(x: f64, v: V) -> f64 { use geom_core::running::{dot, exact_vec}; v.dot(x); dot(exact_vec(x), x) }'
  add_clean "$1" 'pub fn b(x: f64, v: V) -> f64 { v.dot(x); dot(x, x) }'
}
# An import is not a site, nor a door type named in a signature or a
# generic list, nor a restricted item of `running`.
plant_import_only() {
  add_clean "$1" 'use geom_core::{UNIT_ROUNDOFF, running::Rounded};'
  add_clean "$1" 'pub fn f(r: Rounded, v: Vec<geom_core::running::Rounded>) -> Vec<Rounded> { let _ = <Vec<geom_core::running::Rounded>>::new(); W::<geom_core::running::Rounded>::new() }'
}
# Each binding arm, planted alone.
plant_self_as() { add_clean "$1" 'use geom_core::running::{self as r};'; add_clean "$1" 'pub fn pad(x: f64) -> f64 { r::dot(x, x) }'; }
plant_root_glob() { add_clean "$1" 'mod g { use geom_core::*; pub fn pad(x: f64) -> f64 { dot(x, x) } }'; }
plant_running_alias() { add_clean "$1" 'mod g { use geom_core::running::dot as rd; pub fn pad(x: f64) -> f64 { rd(x, x) } }'; }
plant_crate_alias() { add_clean "$1" 'use geom_core as gc;'; add_clean "$1" 'pub fn pad(x: f64) -> f64 { gc::rounding_charge(x) }'; }
plant_type_alias() { add_clean "$1" 'type R = geom_core::Rounded;'; add_clean "$1" 'pub fn pad() -> f64 { R::exact(0.0).value }'; }
plant_qualified() { add_clean "$1" 'pub fn pad() -> f64 { <geom_core::running::Rounded>::exact(0.0).value }'; }
# Doors of each kind `running` may declare, and the root's spellings.
plant_const_fn_door() {
  printf 'pub const fn fresh(t: f64) -> f64 { t }\n' >> "$1/crates/geom-core/src/running.rs"
  add_clean "$1" 'pub fn pad(x: f64) -> f64 { geom_core::running::fresh(x) }'
}
plant_type_door() {
  printf 'pub type Charge = Rounded;\n' >> "$1/crates/geom-core/src/running.rs"
  add_clean "$1" 'pub fn pad() -> f64 { geom_core::running::Charge::exact(0.0).value }'
}
plant_renamed_root() { add_clean "$1" 'pub fn pad(x: f64) -> f64 { geom_core::rexact(x) }'; }
plant_crate_path_root() {
  printf 'pub use crate::running::DIRECTION_UNITS as UNITS;\n' >> "$1/crates/geom-core/src/lib.rs"
  add_clean "$1" 'pub fn pad(x: f64) -> f64 { x * geom_core::UNITS }'
}
# An attributed one-line door is a door; one a macro makes reds.
plant_attributed_door() {
  printf '#[inline] pub fn fresh_inline(t: f64) -> f64 { t }\n' >> "$1/crates/geom-core/src/running.rs"
  add_clean "$1" 'pub fn pad(x: f64) -> f64 { geom_core::running::fresh_inline(x) }'
}
plant_macro_rules_door() {
  printf 'macro_rules! doors { () => { pub fn made(t: f64) -> f64 { t } }; }\n' >> "$1/crates/geom-core/src/running.rs"
}
plant_macro_call_door() {
  printf 'doors! {\n    pub fn made(t: f64) -> f64 { t }\n}\n' >> "$1/crates/geom-core/src/running.rs"
}
# An alias resolves inside its own scope only, and `running` unimported is
# not geom-core's: neither call here is a site.
plant_alias_out_of_scope() {
  add_clean "$1" 'mod a { use geom_core as gc; }'
  add_clean "$1" 'mod n { use other as gc; pub fn pad(x: f64) -> f64 { gc::rounding_charge(x) } }'
  add_clean "$1" 'mod b { use geom_core::running as r; }'
  add_clean "$1" 'mod m { use other::stuff as r; pub fn pad(x: f64) -> f64 { r::exact_vec(x) } }'
}
plant_running_unbound() { add_clean "$1" 'pub fn pad(x: f64) -> f64 { crate::running::exact_vec(x) }'; }
# A crate alias through another crate's re-export of geom_core.
plant_indirect_crate_alias() { add_clean "$1" 'use pncad::geom_core as gc;'; add_clean "$1" 'pub fn pad(x: f64) -> f64 { gc::rounding_charge(x) }'; }
# A one-line attributed re-export is read like any other.
plant_attributed_reexport() {
  printf '#[doc(hidden)] pub use running::DIRECTION_UNITS as HIDDEN_UNITS;\n' >> "$1/crates/geom-core/src/lib.rs"
  add_clean "$1" 'pub fn pad(x: f64) -> f64 { x * geom_core::HIDDEN_UNITS }'
}

# A charging method adds a charge without a construction: each call is a site.
plant_charging_method() {
  printf 'impl Rounded {\n    pub fn with_charge(self, c: f64) -> Self { self }\n}\n' >> "$1/crates/geom-core/src/running.rs"
  add_clean "$1" 'pub fn pad(r: R) -> R { r.with_charge(1.0) }'
}

plant_unrecognised_item() { printf 'pub mod inner {}\n' >> "$1/crates/geom-core/src/running.rs"; }
plant_unrecognised_root() { printf 'pub use running::private_helper;\n' >> "$1/crates/geom-core/src/lib.rs"; }

gate_selftest() {
  gate_selftest_clean
  local p
  for p in plant_new_site plant_new_roundoff plant_new_charge plant_new_running plant_new_carrier_charge \
      plant_direction_charge plant_door_declared plant_door_constant plant_alias plant_module_alias plant_glob \
      plant_self_as plant_root_glob plant_running_alias plant_crate_alias plant_type_alias plant_qualified \
      plant_type_door plant_renamed_root plant_crate_path_root plant_const_fn_door plant_attributed_door \
      plant_charging_method plant_indirect_crate_alias plant_attributed_reexport plant_interval_site \
      plant_marker_on_another_statement; do
    gate_selftest_case "UNMARKED" "$p"
  done
  gate_selftest_case "UNRECOGNISED" plant_macro_rules_door
  gate_selftest_case "UNRECOGNISED" plant_macro_call_door
  gate_selftest_case "UNRECOGNISED" plant_unrecognised_item
  gate_selftest_case "UNRECOGNISED" plant_unrecognised_root
  gate_selftest_case "CLASS" plant_unknown_class
  gate_selftest_case "CLASS" plant_no_reason
  gate_selftest_case "ORPHAN" plant_orphan
  gate_selftest_case "ORPHAN" plant_orphan_in_a_test
  gate_selftest_passes "a marked site" plant_marked
  gate_selftest_passes "a site marked on its own line" plant_marked_on_its_line
  gate_selftest_passes "a marker heading a statement split over lines" plant_marked_over_lines
  gate_selftest_passes "an alias used outside its own scope" plant_alias_out_of_scope
  gate_selftest_passes "another crate's running module" plant_running_unbound
  gate_selftest_passes "a generic door name under its import, marked" plant_scoped_import
  gate_selftest_passes "an import and a type in a signature" plant_import_only
  gate_selftest_passes "a comment, a string and geom-core's own" plant_not_sites
  gate_selftest_passes "a site in a test module" plant_test_module
  gate_selftest_passes "a site in a #[cfg(test)] item" plant_cfg_test_item
  gate_selftest_passes "a site in a file a test module mounts" plant_mounted_test_file
  gate_selftest_passes "a site under a crate's tests/" plant_tests_dir
  printf '%s selftest OK: passes a clean fixture, a site marked above or on its line or over a statement split across lines, comments, strings and geom-core itself, a generic door name counted only under its import in scope, an import or a door type named in a signature, an alias used outside its scope and another crate'"'"'s running module, and test code (a test module, a #[cfg(test)] item, a mounted test file, tests/); fires UNMARKED on a production site of each spelling (bare f64::EPSILON and UNIT_ROUNDOFF, a rounding_charge call, a Rounded path, a carrier_resolution call, doors the gate never names, each binding and root spelling, a const fn, attributed or type-alias door, a charging method, interval-transcendentals) and on a marker over the statement before; fires CLASS on an unknown class or a marker with no reason, ORPHAN on a marker with no site (in production or in a test), UNRECOGNISED on a running item it cannot classify\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
