"""The known-point fence (scripts/gates/known-point-fence.sh).

Reads `gate_rust_code --skip-cfg-test --keep-literals` records
(`path:line:code`) on stdin, and `clippy.toml` from the path given.

1. THE LIST IS COMPLETE. Every `pub fn` of `crates/geom-brep/src/extent.rs`
   whose body names `KnownPoint(` or `points_in_span(` places a point known
   on a reach, and is listed in `clippy.toml`'s `disallowed-methods` as
   `geom_brep::extent::<Owner>::<name>`, `<Owner>` the type of the `impl`
   block it sits in (`Reach`, `InsidePoint`); every listed name is such a
   fn.
2. EVERY PRODUCTION CALL SAYS WHY, AS A KNOWN POINT. A call `<Owner>::<name>(` of a
   listed constructor outside `extent.rs` sits in a statement or fn that
   carries `#[expect(clippy::disallowed_methods, reason = "known-point: …")]`:
   the lint (clippy) reds a call with no attribute, and this reds one whose
   reason is for another family.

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
    names = set()
    for m in re.finditer(r'path\s*=\s*"' + re.escape(PREFIX) + r'(\w+)::(\w+)"', open(clippy).read()):
        names.add((m.group(1), m.group(2)))
    return names


def placing_fns(lines):
    """`(owner, name)` of each `pub fn` in HOME whose body names a
    point-placing token, `owner` the type of the `impl` block over it."""
    text = "\n".join(lines)
    found = set()
    for m in FN.finditer(text):
        start = text.find("{", m.end())
        semi = text.find(";", m.end())
        if start < 0 or (0 <= semi < start):
            continue
        depth, i = 0, start
        while i < len(text):
            if text[i] == "{":
                depth += 1
            elif text[i] == "}":
                depth -= 1
                if depth == 0:
                    break
            i += 1
        if PLACES.search(text[start:i]):
            impls = list(IMPL.finditer(text, 0, m.start()))
            owner = impls[-1].group(1) if impls else "?"
            found.add((owner, m.group(1)))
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
        bad.append(f"UNLISTED {HOME}: {owner}::{name} places a known point and is not in clippy.toml's disallowed-methods as {PREFIX}{owner}::{name}")
    for owner, name in sorted(names - placing):
        bad.append(f"STALE clippy.toml: {PREFIX}{owner}::{name} is listed and places no known point in {HOME}")
    call = re.compile(r"\b(?:" + "|".join(sorted(re.escape(o) + "::" + re.escape(n) for o, n in names)) + r")\s*\(") if names else None
    for path, recs in by_file.items():
        if path == HOME or call is None:
            continue
        for k, (num, code) in enumerate(recs):
            if not call.search(code):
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
