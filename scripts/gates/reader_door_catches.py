"""The reader door's census: where code catches an undecided outcome and
carries on, read off the code view (`gate_rust_code --skip-cfg-test`,
one `path:line:text` record per line) on stdin.

Arguments: the ladder's entry points (`gate_ladder_entry_points`).

Prints one `HIT <shape> <file> <fn>` per site, `LOGGED <file> <fn>` per
catch of a logged door's outcome, and `DONE <n>` last. `<fn>` is the
nearest `fn` above the site (a closure's site is its enclosing fn's).

The shapes (`scripts/gates/reader-door-catches.sh` says why each is
read, and what none of them can see):

- `unlogged`: an outcome of `check_unlogged` or `unlogged` matched on
  its `Err` without propagating it, read by `matches!`, `if let Ok`,
  `let Ok … else`, a comparison with `Ok(…)` or `Err(…)`, or a
  combinator that maps the `Err` to a value.
- `logged`: the same catch of a logged door's outcome (the funnel's
  doors and the crate wrappers of them in `LOGGED_DOORS`).
- `cast`: a pattern naming `RayFault::InBand` whose arm does not
  propagate an `Err`.
- `unanswered`: a pattern naming `Unanswered::`, or the side reader's
  `SideUnread::InBand` or `SideUnread::Fallback`, whose arm does not
  propagate an `Err`.
- `ladder`: an `Answering::Any` argument, or a call of a ladder entry
  point that takes no `Answering` (each answers past a kept rung).
- `detached`: a call of `detached` or `map_detached` outside the
  funnel's own home: a run held as a value, whose recording its caller
  splices whole, splices superseded or drops.
"""
import re
import sys

UNLOGGED_DOORS = ("check_unlogged", "unlogged")
LOGGED_DOORS = (
    "decide", "decide_reported", "decide_flagged", "decide_flagged_reported",
    "decide_positive", "decide_negative", "decide_nonzero", "decide_nonzero_reported",
    "decide_magnitude", "decide_magnitude_reported", "decide_across",
    "decide_across_reported", "decide_passing", "prove", "param_order",
    "gate_measured", "check_residual", "require_zero", "require_extent",
    "gap_is_zero", "signed_is_zero",
)
# The funnel's own home and the ladder's: the door and the ladders are
# where these shapes are meant to live.
HOMES = ("crates/geom-core/src/k_stats.rs", "crates/geom-core/src/ladder.rs")

FN = re.compile(r"\bfn\s+([A-Za-z_][A-Za-z_0-9]*)")
COMBINATOR = re.compile(
    r"\s*\.\s*(ok|is_ok|is_err|is_ok_and|is_err_and|unwrap_or|unwrap_or_else|"
    r"unwrap_or_default|map_or|map_or_else|err|or|or_else)\b"
)
# An outcome compared with a value (`== Ok(Sign::Positive)`), which reads
# its `Err` as "not that".
COMPARED = re.compile(r"\s*(==|!=)\s*(Ok|Err)\b")
# An arm that hands the refusal on: an `Err` returned or yielded, or a
# panic (loud, never carrying on).
PROPAGATES = re.compile(
    r"\s*(\{\s*)?(return\s+Err\b|Err\b|unreachable!|panic!|return\s+Some\(\s*Err\b)"
)


def close(text, i):
    """The index of the bracket closing the one at `i`."""
    depth = 0
    while i < len(text):
        c = text[i]
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
            if depth == 0:
                return i
        i += 1
    return len(text)


def arm_body(text, i):
    """The arm body after the `=>` at `i`: to its `,` or the match's `}`."""
    j = i + 2
    depth = 0
    while j < len(text):
        c = text[j]
        if c in "([{":
            depth += 1
        elif c in ")]}":
            if depth == 0:
                break
            depth -= 1
        elif c == "," and depth == 0:
            break
        j += 1
    return text[i + 2 : j]


def fn_at(fns, offset):
    name = None
    for start, n in fns:
        if start > offset:
            break
        name = n
    return name


def door_catches(text, names):
    """Each call of a door in `names` whose outcome is caught: its offset."""
    call = re.compile(
        r"(?<![\w.])(?:[\w:]+::)?(" + "|".join(names) + r")\s*(?:::<[^()]*>)?\s*\("
    )
    for m in call.finditer(text):
        if re.search(r"fn\s+$", text[max(0, m.start() - 8) : m.start()]):
            continue
        end = close(text, m.end() - 1)
        after = text[end + 1 : end + 200]
        cut = max(text.rfind(";", 0, m.start()), text.rfind("{", 0, m.start()),
                  text.rfind("}", 0, m.start()))
        before = text[cut + 1 : m.start()]
        caught = False
        if COMBINATOR.match(after) or COMPARED.match(after):
            caught = True
        elif re.search(r"\b(if|while)\s+let\s+Ok\b[^;]*=\s*$", before) or re.search(
            r"\blet\s+Ok\b[^;]*=\s*$", before
        ):
            caught = True
        elif re.search(r"matches!\s*\(\s*$", before):
            caught = True
        elif re.search(r"\bmatch\s+$", before):
            b = text.find("{", end)
            body = text[b : close(text, b)]
            for arm in re.finditer(r"\bErr\s*\([^=]*?=>", body):
                if not PROPAGATES.match(arm_body(body, arm.end() - 2)):
                    caught = True
                    break
            else:
                if re.search(r"(^|[,{|]\s*)_\s*(if[^=]*)?=>", body) and "Err" not in body:
                    caught = True
        if caught:
            yield m.start()


def in_arm_body(text, i):
    """Whether `i` lies in an arm's body (a value), not its pattern: the
    first `=>`, `,`, `;`, `{` or `}` behind it outside brackets is `=>`."""
    depth = 0
    j = i - 1
    while j > 0 and j > i - 2000:
        c = text[j]
        if c == "}" and depth == 0:
            # The end of a block behind it: a block arm's body, or a
            # statement's. Either way the needle starts what follows.
            return False
        if c in ")]}":
            depth += 1
        elif c in "([{":
            if depth == 0 and c == "{":
                return False
            depth = max(depth - 1, 0)
        elif depth == 0:
            if text.startswith("=>", j - 1):
                return True
            if c in ",;":
                return False
        j -= 1
    return False


def pattern_catches(text, needle):
    """Each pattern naming `needle` whose arm does not propagate."""
    for m in re.finditer(needle, text):
        # A pattern is followed, within its arm head, by `=>`; a value is
        # not. The variant's own fields are skipped, then the head ends
        # at the first `=>`, `;`, or block `{` outside them.
        j = m.end()
        while j < len(text) and text[j] in " \n":
            j += 1
        if j < len(text) and text[j] in "({":
            j = close(text, j) + 1
        depth, end = 0, None
        while j < len(text) and j < m.end() + 600:
            c = text[j]
            if text.startswith("=>", j) and depth <= 0:
                end = ("=>", j)
                break
            if c == ";" and depth <= 0:
                end = (";", j)
                break
            if c == "{" and depth <= 0:
                end = ("{", j)
                break
            if c in "([{":
                depth += 1
            elif c in ")]}":
                depth -= 1
            j += 1
        before = text[max(0, m.start() - 80) : m.start()]
        if in_arm_body(text, m.start()):
            continue
        if end and end[0] == "=>":
            if not PROPAGATES.match(arm_body(text, end[1])):
                yield m.start()
        elif re.search(r"(\bif\s+let|\blet|matches!\s*\()[^;=]*$", before):
            yield m.start()


def main(argv):
    entries = argv[1:]
    files = {}
    for raw in sys.stdin:
        raw = raw.rstrip("\n")
        parts = raw.split(":", 2)
        if len(parts) < 3 or not parts[1].isdigit():
            continue
        files.setdefault(parts[0], []).append(parts[2])
    sites = 0
    unanswering = [e for e in entries if e in ("climb_agreeing", "climb_differing")]
    ladder = re.compile(
        r"Answering::Any\b"
        + (r"|(?<![\w.])(?:[\w:]+::)?(" + "|".join(unanswering) + r")\s*\(" if unanswering else "")
    )
    for path, lines in files.items():
        if path in HOMES:
            continue
        text = "\n".join(lines)
        fns = [(m.start(), m.group(1)) for m in FN.finditer(text)]
        hits = []
        hits += [("unlogged", o) for o in door_catches(text, UNLOGGED_DOORS)]
        hits += [("cast", o) for o in pattern_catches(text, r"RayFault::InBand\b")]
        hits += [("unanswered", o) for o in pattern_catches(text, r"\bUnanswered::\w+|\bSideUnread::(InBand|Fallback)\b")]
        hits += [("ladder", m.start()) for m in ladder.finditer(text)
                 if not re.search(r"fn\s+$", text[max(0, m.start() - 8) : m.start()])]
        hits += [("detached", m.start()) for m in re.finditer(
            r"(?<![\w.])(?:[\w:]+::)?(detached|map_detached)\s*\(", text)
            if not re.search(r"fn\s+$", text[max(0, m.start() - 8) : m.start()])]
        for shape, offset in hits:
            print(f"HIT {shape} {path} {fn_at(fns, offset)}")
            sites += 1
        for o in door_catches(text, LOGGED_DOORS):
            print(f"LOGGED {path} {fn_at(fns, o)}")
            sites += 1
    print(f"DONE {sites}")


if __name__ == "__main__":
    main(sys.argv)
