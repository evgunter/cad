"""The reader door's census: where code catches an undecided outcome and
carries on, read off the code view (`gate_rust_code --skip-cfg-test`,
one `path:line:text` record per line) on stdin.

Prints one `SITE <shape> <file> <line> <word>` per hazard site (`cast`,
`unanswered`), each of which carries its decision in a `reader_door`
marker; one `SITE logged <file> <line> <word>` per catch of a logged
door's outcome, a debt counted against the base's tree; then a
`COUNT logged <n> <file>` line per file (the delta's
counter, `census_ratchet.py`), and `DONE <n>` last. `<word>` is the
token the site's line holds (the door's name or the pattern's head),
for `site_markers.py`'s walk.

The shapes (`scripts/gates/reader-door-catches.sh` says why each is
read, and what none of them can see):

- `logged`: an outcome of a logged door (the funnel's doors and the
  crate wrappers of them in `LOGGED_DOORS`) matched on its `Err`
  without propagating it: read by `matches!`, `if let Ok`, `if let Err`,
  `let Ok … else`, `let Err … else`, a comparison with `Ok(…)` or
  `Err(…)`, a combinator that maps the `Err` to a value (after any
  `.map(…)`, `.map_err(…)` or `.and_then(…)` chained before it), the
  outcome handed to `Result::ok`/`Result::is_ok`/…, or a `match` whose
  `Err` arm, or whose catch-all (`_` or a named binding), does not
  propagate.
- `cast`: a pattern naming `RayFault::InBand` whose arm does not
  propagate an `Err`.
- `unanswered`: a pattern naming `Unanswered::`, or the side reader's
  `SideUnread::InBand` or `SideUnread::Fallback`, whose arm does not
  propagate an `Err`; or an `Unanswered`'s attempts read
  (`.into_attempts()`).

`check_unlogged`, `unlogged`, `detached`, `map_detached` and `sealed` (and
`profile`'s `gate::check_unlogged`) are named items, so clippy holds
them (`clippy.toml`'s `disallowed-methods`), whatever form the call's
outcome is caught in. One `NAMED <file> <line> <item>` line per call,
homes included, is printed for the gate's check that the call's `fn`
carries its `#[expect(clippy::disallowed_methods, reason = "reader door,
…")]` (CI's clippy force-warns the lint for the conic census, so clippy
alone does not hold a new call there). Ladders answering past a kept
rung are `any-climb-pins`'. One `LETGO <file> <line> detached` line is
printed beside it where the run's recording is let go in the same statement,
bound to a `_` name or left behind by `.0`: `k_stats::Sealed::dropped_under` is
the door for that, and names the ledger row that argues it.
"""
import re
import sys

LOGGED_DOORS = (
    "decide", "decide_reported", "decide_flagged", "decide_flagged_reported",
    "decide_positive", "decide_negative", "decide_nonzero", "decide_nonzero_reported",
    "decide_magnitude", "decide_magnitude_reported", "decide_across",
    "decide_across_reported", "decide_across_served", "decide_passing", "decide_bound",
    "decide_bound_reaching", "decide_bound_flagged", "decide_apart", "decide_past",
    "decide_past_between", "prove", "param_order",
    "gate_measured", "check_residual", "require_zero", "require_extent",
    "gap_is_zero", "signed_is_zero",
)
# The items clippy holds by name.
NAMED_ITEMS = ("check_unlogged", "unlogged_but_escalations", "unlogged", "detached", "map_detached", "sealed")
# A held run whose recording is let go where it is taken: the pair's first
# half alone bound, or read off the call.
LET_GO = re.compile(r"let\s*\(\s*(?:mut\s+)?\w+\s*,\s*_\w*\s*\)\s*(?::[^=;]*)?=\s*$")
# The carriers of an unanswered question: the path a pattern goes through,
# and the variants it names there.
UNANSWERED = (("Unanswered::", r"\w+"), ("SideUnread::", r"(?:InBand|Fallback)\b"))
# The funnel's own home and the ladder's: the door and the ladders are
# where these shapes are meant to live.
HOMES = (
    "crates/geom-core/src/k_stats.rs",
    # The frames' home: it calls no logged door, so a catch added there
    # is the reviewer's to read.
    "crates/geom-core/src/scope.rs",
    "crates/geom-core/src/ladder.rs",
)

COMBINATOR = re.compile(
    r"\s*\.\s*(ok|is_ok|is_err|is_ok_and|is_err_and|unwrap_or|unwrap_or_else|"
    r"unwrap_or_default|map_or|map_or_else|err|or|or_else|into_iter|iter|flatten)\b"
)
# Combinators that keep the outcome a `Result`, read past to the catch
# chained after them.
CARRIED = re.compile(r"\s*\.\s*(map|map_err|and_then|inspect|inspect_err|as_ref|as_mut)\s*(?:::<[^()]*>)?\s*\(")
# The outcome handed straight to a function of the `Result` that drops
# its `Err` (`Result::ok(decide(…))`).
HANDED = re.compile(r"\b(?:Result::)?(ok|is_ok|is_err|err|is_ok_and|is_err_and)\s*\(\s*$")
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


def spells(text, names):
    return any(name in text for name in names)


def door_catches(text, names):
    """Each call of a door in `names` whose outcome is caught: its offset."""
    if not spells(text, names):
        return
    call = re.compile(
        r"(?<![\w.])(?:[\w:]+::)?(" + "|".join(names) + r")\s*(?:::<[^()]*>)?\s*\("
    )
    for m in call.finditer(text):
        if re.search(r"fn\s+$", text[max(0, m.start() - 8) : m.start()]):
            continue
        end = close(text, m.end() - 1)
        # Past any combinator that keeps it a `Result`.
        while True:
            c = CARRIED.match(text, end + 1)
            if not c:
                break
            end = close(text, c.end() - 1)
        after = text[end + 1 : end + 200]
        if after.lstrip().startswith("?"):
            # Propagated: whatever reads it next reads a decided value.
            continue
        cut = max(text.rfind(";", 0, m.start()), text.rfind("{", 0, m.start()),
                  text.rfind("}", 0, m.start()))
        before = text[cut + 1 : m.start()]
        caught = False
        if COMBINATOR.match(after) or COMPARED.match(after):
            caught = True
        elif HANDED.search(before):
            caught = True
        elif re.search(r"\b(if|while)\s+let\s+(Ok|Err)\b[^;]*=\s*$", before) or re.search(
            r"\blet\s+(Ok|Err)\b[^;]*=\s*$", before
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
                # A catch-all, `_` or a named binding, standing for `Err`.
                for arm in re.finditer(r"(?:^|[,{]\s*)(_|[a-z_][a-z_0-9]*)\s*(?:if[^=]*)?=>", body):
                    if not PROPAGATES.match(arm_body(body, arm.end() - 2)) and "Err" not in body:
                        caught = True
                        break
        if caught:
            yield m.start(), m.group(1)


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
                yield m.start(), m.group(0).split("::")[0]
        elif re.search(r"(\bif\s+let|\blet|matches!\s*\()[^;=]*$", before):
            yield m.start(), m.group(0).split("::")[0]


def line_at(starts, offset):
    """The line number of `offset`, from each line's start offset."""
    lo, hi = 0, len(starts) - 1
    while lo < hi:
        mid = (lo + hi + 1) // 2
        if starts[mid][0] <= offset:
            lo = mid
        else:
            hi = mid - 1
    return starts[lo][1]


def main(argv):
    del argv
    files = {}
    for raw in sys.stdin:
        raw = raw.rstrip("\n")
        parts = raw.split(":", 2)
        if len(parts) < 3 or not parts[1].isdigit():
            continue
        files.setdefault(parts[0], []).append((int(parts[1]), parts[2]))
    sites = 0
    items = "|".join(NAMED_ITEMS)
    unanswered = "|".join(r"\b" + path + variant for path, variant in UNANSWERED)
    named = re.compile(
        r"(?<![\w.])(?:[\w:]+::)?(" + items + r")\s*(?:::<[^()]*>)?\s*\("
    )
    aliased = re.compile(r"\b(" + items + r")\s+as\s+\w+")
    # As a value: after `=`, `(` or `,` and before `;`, `)` or `,`, not a
    # call (an import list is `{a, b}` and is not matched: no `=`/`(`
    # stands before it on a `use` line's name).
    valued = re.compile(
        r"(?:=|\(|,)\s*(?:[\w:]+::)?(" + items + r")\s*(?:::<[^()]*>)?\s*(?=[;),])"
    )
    for path, numbered in files.items():
        starts, at = [], 0
        for n, line in numbered:
            starts.append((at, n))
            at += len(line) + 1
        text = "\n".join(line for _, line in numbered)
        held = text if spells(text, NAMED_ITEMS) else ""
        for m in named.finditer(held):
            if re.search(r"fn\s+$", text[max(0, m.start() - 8) : m.start()]):
                continue
            print(f"NAMED {path} {line_at(starts, m.start())} {m.group(1)}")
            if m.group(1) == "detached" and path not in HOMES and (
                LET_GO.search(text[: m.start()][-200:])
                or re.match(r"\s*\.\s*0\b", text[close(text, m.end() - 1) + 1 :][:80])
            ):
                print(f"LETGO {path} {line_at(starts, m.start())} detached")
        # An alias of a named item (`use … detached as held_run`) is a
        # call clippy resolves and this gate would not: red where it is
        # written (it stands in no fn, so it carries no reason). A named
        # item taken as a value (`let f = unlogged::<u8>;`, `.map(detached)`)
        # is a call site of its own: its fn carries the reason.
        for m in aliased.finditer(held):
            print(f"NAMED {path} {line_at(starts, m.start())} {m.group(1)}-alias")
        uses = [u.span() for u in re.finditer(r"\buse\s[^;]*;", held)]
        for m in valued.finditer(held):
            if any(a <= m.start() < b for a, b in uses):
                continue
            print(f"NAMED {path} {line_at(starts, m.start())} {m.group(1)}")
        if path in HOMES:
            continue
        hits = []
        hits += [("cast", o, w) for o, w in pattern_catches(text, r"RayFault::InBand\b")]
        if spells(text, [path for path, _ in UNANSWERED]):
            hits += [("unanswered", o, w) for o, w in pattern_catches(text, unanswered)]
        hits += [("unanswered", m.start(), "into_attempts")
                 for m in re.finditer(r"\.\s*into_attempts\s*\(", text)]
        hits += [("logged", o, w) for o, w in door_catches(text, LOGGED_DOORS)]
        logged = 0
        for shape, offset, word in hits:
            print(f"SITE {shape} {path} {line_at(starts, offset)} {word}")
            sites += 1
            logged += shape == "logged"
        if logged:
            print(f"COUNT logged {logged} {path}")
    print(f"DONE {sites}")


if __name__ == "__main__":
    main(sys.argv)
