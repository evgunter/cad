"""The known-point fence (scripts/gates/known-point-fence.sh).

Reads `gate_rust_code --skip-cfg-test --keep-literals` records
(`path:line:code`) on stdin, and `clippy.toml` from the path given.

1. THE LIST IS COMPLETE. Every `pub fn` of `crates/geom-brep/src/extent.rs`
   whose body names `KnownPoint(` or `points_in_span(` places a point known
   on a reach, and is listed in `clippy.toml`'s `disallowed-methods` as
   `geom_brep::extent::<Owner>::<name>`, `<Owner>` the type of the `impl`
   block whose braces hold it (`Reach`, `InsidePoint`), or as
   `geom_brep::extent::<name>` for a free fn; every listed name is such a
   fn.
2. EVERY PRODUCTION CALL SAYS WHY, AS A KNOWN POINT. A call of a listed
   constructor outside `extent.rs` sits in a statement or fn that carries
   `#[expect(clippy::disallowed_methods, reason = "known-point: …")]`: the
   lint (clippy) reds a call with no attribute, and this reds one whose
   reason is for another family. A call is `<seg>::<name>(` or
   `<seg>::<name>::<…>(`, `<seg>` its owner, a `use … <Owner> as <seg>`
   alias of it in the same file, or a path's last segment for a free fn;
   `Self` is read as
   the type of the nearest `impl` header above the call; a `<seg>` that
   names no type (`Self` outside an impl, a qualified `<…>` path) is an
   owner the fence cannot read, and the call is reported. A `<seg>` that
   is another type's name is a namesake, and passes.

The fence counts calls, not crates: `InsidePoint` is `pub` in geom-brep
because its token crosses into topo, and its one production mint is
`topo::face_reach`'s, the only module that reads it; a second call site
in any crate is a new `known-point:` reason this fence asks for.

    known_point_fence.py CLIPPY_TOML
"""
import re
import sys

HOME = "crates/geom-brep/src/extent.rs"
PREFIX = "geom_brep::extent::"
PLACES = re.compile(r"\b(?:KnownPoint|points_in_span)\(")
FN = re.compile(r"\bpub\s+fn\s+(\w+)")
IMPL = re.compile(r"\bimpl\b\s*(?:<[^{]*?>)?\s*(\w+)\s*(?:<|\{)")
ATTR = re.compile(r"#\[\s*(?:expect|allow)\s*\(\s*clippy::disallowed_methods")


def listed(clippy):
    """`(owner, name)` of each listed constructor; `owner` is "" for a
    free fn of extent.rs."""
    names = set()
    for m in re.finditer(r'path\s*=\s*"' + re.escape(PREFIX) + r'(?:(\w+)::)?(\w+)"', open(clippy).read()):
        names.add((m.group(1) or "", m.group(2)))
    return names


def block_end(text, start):
    """The index of the `}` closing the block opened at `start`."""
    depth, i = 0, start
    while i < len(text):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                return i
        i += 1
    return i


def placing_fns(lines):
    """`(owner, name)` of each `pub fn` in HOME whose body names a
    point-placing token, `owner` the type of the `impl` block over it."""
    text = "\n".join(lines)
    impls = []
    for m in IMPL.finditer(text):
        start = text.find("{", m.start())
        impls.append((start, block_end(text, start), m.group(1)))
    found = set()
    for m in FN.finditer(text):
        start = text.find("{", m.end())
        semi = text.find(";", m.end())
        if start < 0 or (0 <= semi < start):
            continue
        i = block_end(text, start)
        if PLACES.search(text[start:i]):
            # The impl whose braces hold the fn; none for a free fn.
            owners = [o for a, b, o in impls if a < m.start() < b]
            found.add((owners[-1] if owners else "", m.group(1)))
    return found


def label(owner, name):
    return f"{owner}::{name}" if owner else name


# The owner segment, a turbofish on it (`Reach::<T>::`) or on the name
# (`::of_span::<T>(`) read through.
CALL = re.compile(r"(<[^()]*>|\w+(?:\s*::\s*<[^()]*?>)?)?\s*::\s*(\w+)\s*(?:::\s*<[^()]*>\s*)?\(")
TYPE_TURBOFISH = re.compile(r"\s*::\s*<.*$")


def calls(code, names, aliases, self_type=None):
    """Whether `code` calls a listed constructor: `"call"`, `"unread"` (a
    listed name whose owner the fence cannot read), or None."""
    by_name = {}
    for owner, name in names:
        by_name.setdefault(name, set()).add(owner)
    found = None
    for m in CALL.finditer(code):
        seg, name = m.group(1) or "", m.group(2)
        if not seg.startswith("<"):
            seg = TYPE_TURBOFISH.sub("", seg)
        if name not in by_name:
            continue
        owners = by_name[name]
        if seg == "Self" and self_type is not None:
            seg = self_type
        if seg in owners or aliases.get(seg) in owners:
            return "call"
        if "" in owners and (seg == "" or seg[:1].islower()):
            return "call"
        if seg in ("", "Self") or seg.startswith("<"):
            found = "unread"
    return found


def main(argv):
    names = listed(argv[1])
    by_file = {}
    for rec in sys.stdin:
        path, _, rest = rec.rstrip("\n").partition(":")
        num, _, code = rest.partition(":")
        if not num.isdigit():
            continue
        by_file.setdefault(path, []).append((int(num), code))
    bad = []
    home = [c for _, c in by_file.get(HOME, [])]
    placing = placing_fns(home)
    for owner, name in sorted(placing - names):
        bad.append(f"UNLISTED {HOME}: {label(owner, name)} places a known point and is not in clippy.toml's disallowed-methods as {PREFIX}{label(owner, name)}")
    for owner, name in sorted(names - placing):
        bad.append(f"STALE clippy.toml: {PREFIX}{label(owner, name)} is listed and places no known point in {HOME}")
    for path, recs in by_file.items():
        if path == HOME or not names:
            continue
        aliases = {}
        for _, code in recs:
            for m in re.finditer(r"\b(\w+)\s+as\s+(\w+)", code):
                if code.lstrip().startswith(("use ", "pub use ")) or "use " in code:
                    aliases[m.group(2)] = m.group(1)
        for k, (num, code) in enumerate(recs):
            # `Self` is the type of the nearest `impl` header above.
            self_type = next((m.group(1) for _, c in reversed(recs[:k + 1]) for m in [IMPL.search(c)] if m), None)
            seen = calls(code, names, aliases, self_type)
            if seen is None:
                continue
            if seen == "unread":
                bad.append(f"UNREAD {path}:{num}: a call of a known-point constructor's name whose owner the fence cannot read")
                continue
            # The statement and its fn: back to the fn's header, and the
            # attributes stacked over it.
            window = []
            j = k
            while j >= 0:
                window.append(recs[j][1])
                if re.search(r"\bfn\s+\w+", recs[j][1]):
                    j -= 1
                    while j >= 0 and recs[j][1].strip().startswith(("#[", ")]", "reason", "clippy::")):
                        window.append(recs[j][1])
                        j -= 1
                    break
                j -= 1
            joined = " ".join(reversed(window))
            attrs = [joined[m.start():joined.find(")]", m.start()) + 2] for m in ATTR.finditer(joined)]
            if not any(re.search(r'reason\s*=\s*"known-point:', a) for a in attrs):
                bad.append(f"UNREASONED {path}:{num}: a call of a known-point constructor with no `reason = \"known-point: …\"` over it")
    for b in bad:
        print(b)
    print(f"TOTAL listed={len(names)} placing={len(placing)} problems={len(bad)}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
