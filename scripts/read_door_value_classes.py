#!/usr/bin/env python3
"""read_door_value_classes.py: each production read of a box value's
value channel names its class.

`geom_core::Sym::value` is listed in `clippy.toml`'s `disallowed-methods`
and every library root denies the lint, so each production use sits under
an `#[expect(clippy::disallowed_methods, reason = "...")]` (clippy reds one
that is missing or stale). This check reads clippy's forced report of every
use (`--force-warn clippy::disallowed_methods`, JSON, the library and
binary targets: production only) and holds that the expect over each use
of `Sym::value` gives a reason that starts with one of the classes below
and a colon. It pins no counts: the decision is the site's
(`scripts/gates/README.md`, "What a census compares the tree against").

The classes (`scripts/gates/read-door.sh`'s header says what each means):
handoff, proposal, sign, exact zero, content key, bit identity.

What it does not see: a second use inside an item already under such an
expect (clippy reds only an unfulfilled expect, so the second use is
silent, and this check reads the first expect's class for it); and a use
compiled only under a feature or cfg no pass builds.

Usage: python3 scripts/read_door_value_classes.py --check < clippy.json
       python3 scripts/read_door_value_classes.py --selftest
"""
import json
import os
import re
import sys
import tempfile

CLASSES = ("handoff", "proposal", "sign", "exact zero", "content key", "bit identity")
DOOR = "geom_core::Sym::value"
ATTR = re.compile(r"#\[\s*(expect|allow)\s*\(")
REASON = re.compile(r'reason\s*=\s*"((?:[^"\\]|\\.)*)"', re.S)


def uses(stream):
    """(file, line) of every use of the value channel clippy reported."""
    out = set()
    for raw in stream:
        raw = raw.strip()
        if not raw.startswith("{"):
            continue
        try:
            msg = json.loads(raw)
        except json.JSONDecodeError:
            continue
        diag = msg.get("message") or {}
        code = (diag.get("code") or {}).get("code", "")
        if code != "clippy::disallowed_methods" or DOOR not in diag.get("message", ""):
            continue
        for span in diag.get("spans", []):
            if span.get("is_primary"):
                out.add((span["file_name"], span["line_start"]))
    return out


def attributes(text):
    """Each `#[expect|allow(...)]` naming the lint: (its first line, the
    item's last line, its reason or None)."""
    found = []
    for m in ATTR.finditer(text):
        depth, i = 0, m.end() - 1
        while i < len(text):
            if text[i] == "(":
                depth += 1
            elif text[i] == ")":
                depth -= 1
                if depth == 0:
                    break
            i += 1
        body = text[m.end():i]
        if "clippy::disallowed_methods" not in body:
            continue
        reason = REASON.search(body)
        # The item it sits on runs from the next `{` (or `;`) to its match.
        j = i
        while j < len(text) and text[j] not in "{;":
            j += 1
        end = j
        if j < len(text) and text[j] == "{":
            depth = 0
            while end < len(text):
                if text[end] == "{":
                    depth += 1
                elif text[end] == "}":
                    depth -= 1
                    if depth == 0:
                        break
                end += 1
        found.append(
            (
                text.count("\n", 0, m.start()) + 1,
                text.count("\n", 0, end) + 1,
                reason.group(1) if reason else None,
            )
        )
    return found


def verdicts(sites, root="."):
    """The uses whose covering expect names no known class."""
    bad = []
    cache = {}
    for f, line in sorted(sites):
        path = os.path.join(root, f)
        if f not in cache:
            try:
                cache[f] = attributes(open(path, encoding="utf-8").read())
            except OSError:
                cache[f] = None
        attrs = cache[f]
        if attrs is None:
            bad.append(f"{f}:{line}: a value-channel read in a file this check cannot read")
            continue
        over = [a for a in attrs if a[0] <= line <= a[1]]
        if not over:
            # clippy's gate pass reds an uncovered use; say so here too.
            bad.append(f"{f}:{line}: a value-channel read under no #[expect(clippy::disallowed_methods)]")
            continue
        reason = max(over)[2]
        if reason is None or not any(reason.startswith(c + ":") for c in CLASSES):
            bad.append(
                f"{f}:{line}: the expect over this value-channel read gives no class "
                f"(reason {reason!r}; known: {', '.join(CLASSES)})"
            )
    return bad


def check():
    bad = verdicts(uses(sys.stdin))
    for b in bad:
        print(b)
    if bad:
        print(
            "::error::a read of a box value's value channel (geom_core::Sym::value) does not "
            "name its class: each reason starts `<class>: ` (scripts/read_door_value_classes.py)"
        )
        return 1
    print("read_door_value_classes OK: every value-channel read names its class")
    return 0


def selftest():
    src = (
        "#[expect(\n    clippy::disallowed_methods,\n"
        '    reason = "handoff: handed on, no sign read"\n)]\n'
        "fn a(v: S) -> I {\n    v.value()\n}\n"
        '#[expect(clippy::disallowed_methods, reason = "because: no class")]\n'
        "fn b(v: S) -> I {\n    v.value()\n}\n"
        "fn c(v: S) -> I {\n    v.value()\n}\n"
    )

    def diag(line):
        return json.dumps(
            {
                "reason": "compiler-message",
                "message": {
                    "code": {"code": "clippy::disallowed_methods"},
                    "message": f"use of a disallowed method `{DOOR}`",
                    "spans": [{"file_name": "src/x.rs", "line_start": line, "is_primary": True}],
                },
            }
        )

    with tempfile.TemporaryDirectory() as root:
        os.makedirs(os.path.join(root, "src"))
        with open(os.path.join(root, "src/x.rs"), "w", encoding="utf-8") as fh:
            fh.write(src)
        cases = [
            ("a classed use", [6], 0),
            ("an unclassed reason", [10], 1),
            ("a use under no expect", [13], 1),
        ]
        ok = True
        for label, lines, want in cases:
            got = len(verdicts(uses(diag(n) for n in lines), root))
            if got != want:
                print(f"selftest: {label}: {got} verdicts, wanted {want}")
                ok = False
        noise = uses(['{"reason":"compiler-message","message":{"code":{"code":"clippy::disallowed_methods"},'
                      '"message":"use of a disallowed method `geom::Conic::frame`","spans":[]}}'])
        if noise:
            print("selftest: another listed path read as the value channel")
            ok = False
    print("read_door_value_classes: selftest " + ("ok" if ok else "FAILED"))
    return 0 if ok else 1


if __name__ == "__main__":
    if sys.argv[1:] == ["--check"]:
        sys.exit(check())
    if sys.argv[1:] == ["--selftest"]:
        sys.exit(selftest())
    print(__doc__)
    sys.exit(2)
