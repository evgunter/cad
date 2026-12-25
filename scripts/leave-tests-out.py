#!/usr/bin/env python3
"""leave-tests-out.py <expr> [<root>] | --selftest

Takes the bodies of the tests ci.yml's slow-set job does not run out of what
it compiles, by editing the job's checkout. NEVER RUN IT IN A TREE YOU WORK
IN: it rewrites crates/*/src and crates/*/tests, and nothing puts them back.

<expr> is the job's selection, SLOW_EXPR (scripts/slow_set.py,
`chosen_expr`): often a handful of tests, held in test binaries of a thousand
or more. rustc generates the code a test's body instantiates, the kernel at
that test's scalars, whether or not the test runs. So every other test of the
packages <expr> names is left out: it keeps its name, its attributes and its
body, and starts with a panic, after which nothing its body calls is
instantiated. The source is type-checked as before, `cargo nextest list`
names the same tests, one that runs after all is red rather than a pass
(unless it is a `should_panic`), and no line moves, so a panic names the line
it always did.

No check rests on this job building them: the test job builds every test of
every package the diff seeds, and the slow job's packages are seeds.

It edits a `#[test]` whose `fn <name>() {` is on one line, and leaves the
rest built: a test a macro makes, a test another function calls, and one with
the name of a selected test. It is red when it finds nothing to leave out, or
cannot read <expr>, so it cannot stop working in silence.
"""
import contextlib
import io
import re
import sys
import tempfile
from collections import Counter
from pathlib import Path

import slow_set

MESSAGE = "left out of this build by scripts/leave-tests-out.py: the job selected other tests"
# `#[test]`, the attribute and comment lines under it, the head on one line,
# and any inner attributes, which only the start of a body may hold.
TEST = re.compile(
    r"^[ \t]*#\[test\]\n(?:[ \t]*(?:#\[|//).*\n)*[ \t]*(?P<head>fn (?P<name>\w+)\(\)(?: -> [^{\n]+)? \{"
    r"(?:\s*#!\[[^\n]*\])*)",
    re.M,
)
NAME = re.compile(r"\w+$")


def leave_out(base: Path, kept: set[str]) -> tuple[int, int]:
    """Edits every test under `base` whose name is not in `kept`. Returns how
    many it left out, and how many it left built since a function calls them."""
    files = {f: f.read_text() for f in sorted(base.rglob("*.rs"))}
    found = {f: [m for m in TEST.finditer(t) if m["name"] not in kept] for f, t in files.items()}
    defined = Counter(m["name"] for ms in found.values() for m in ms)
    # A name spelled with `()` more often than tests define it may be called.
    spelled = Counter(
        name[0]
        for text in files.values()
        for before in text.split("()")[:-1]
        if (name := NAME.search(before[-200:])) and name[0] in defined
    )
    done = 0
    for f, ms in found.items():
        text = files[f]
        for m in reversed(ms):
            if spelled[m["name"]] == defined[m["name"]]:
                head = f'#[allow(unreachable_code)] {m["head"]} panic!("{MESSAGE}");'
                text = text[: m.start("head")] + head + text[m.end() :]
                done += 1
        if text != files[f]:
            f.write_text(text)
    return done, sum(defined.values()) - done


def chosen(expr: str, pairs: list[tuple[str, str]]) -> list[tuple[str, str]]:
    """The entries of the slow set `pairs` that `slow_set.chosen_expr`'s text
    `expr` matches. Text it did not write is refused: a selection read short
    would leave out a test the job runs."""
    terms: list[slow_set.Term] = []
    for binary, body in re.findall(r"\(binary_id\(([\w:-]+)\) & \(((?:[^()]|\([^()]*\))*)\)\)", expr):
        for atom in body.split(" | "):
            if atom == "all()":
                terms.append((binary, "", "all"))
            elif m := re.fullmatch(r"test\(/\^([\w:]+)::/\)", atom):
                terms.append((binary, m[1], "under"))
            elif m := re.fullmatch(r"test\(=([\w:]+)\)", atom):
                terms.append((binary, m[1], "exact"))
    if not terms or slow_set.render(terms) != expr:
        raise slow_set.SlowSetError(f"not a slow-set selection: {expr[:80]!r}")
    return [(b, n) for b, n in pairs if slow_set.covers(terms, b, n)]


def run(root: Path, expr: str) -> int:
    keep = chosen(expr, slow_set.entries(slow_set.ci_filter((root / slow_set.CONFIG).read_text())))
    done = 0
    for pkg in sorted({b.split("::")[0] for b, _ in keep}):
        for tree in ("src", "tests"):
            kept = {n.split("::")[-1] for b, n in keep if b.split("::")[0] == pkg and ("::" in b) == (tree == "tests")}
            out, called = leave_out(root / "crates" / pkg / tree, kept)
            print(f"leave-tests-out: crates/{pkg}/{tree}: {out} tests left out; built: {len(kept)} selected, {called} called")
            done += out
    if not done:
        print(f"::error::leave-tests-out: found no test to leave out under {root}/crates")
        return 1
    return 0


FIXTURE = """\
use super::*;

/// What it says.
#[test]
#[cfg(debug_assertions)]
// Why it is slow.
fn slow() {
    helper(1);
}

#[test]
fn fast() {
    called();
}

mod inner {
    #[test]
    fn twice() -> Result<(), String> {
        Ok(())
    }
}

#[test]
fn twice() {
    #![allow(clippy::expect_used)]
}

#[test]
fn called() {}

fn helper(n: u8) {}
"""


def selftest() -> int:
    config = "[profile.ci]\ndefault-filter = 'not ((binary_id(a::all) & (test(=m::slow) | test(=m::inner::twice))))'\n"
    pairs = slow_set.entries(slow_set.ci_filter(config))

    def edit(names: list[str], text: str) -> tuple[int, str]:
        with tempfile.TemporaryDirectory() as tmp, contextlib.redirect_stdout(io.StringIO()):
            root = Path(tmp)
            (root / ".config").mkdir()
            (root / slow_set.CONFIG).write_text(config)
            (root / "crates/a/tests").mkdir(parents=True)
            (root / "crates/a/tests/m.rs").write_text(text)
            rc = run(root, slow_set.chosen_expr(pairs, [("a::all", n) for n in names]))
            return rc, (root / "crates/a/tests/m.rs").read_text()

    for names, want in (
        (["m::slow"], ["fast", "twice", "twice"]),
        (["m::inner::twice"], ["slow", "fast"]),
        (["m::slow", "m::inner::twice"], ["fast"]),
    ):
        rc, text = edit(names, FIXTURE)
        gone = re.findall(r"#\[allow\(unreachable_code\)\] fn (\w+)\(\).* \{(?:\s*#!\[.*\])* panic!", text)
        assert (rc, gone) == (0, want), text
        assert re.sub(r"#\[allow\(unreachable_code\)\] | panic!\(\".*?\"\);", "", text) == FIXTURE, text
    assert edit(["m::slow"], "#[test]\nfn slow() {}\n")[0] == 1, "nothing to leave out is red"
    whole = slow_set.chosen_expr(pairs, pairs)
    assert chosen(whole, pairs) == pairs, whole
    for bad in ("", "none()", whole.replace("all()", "test(~m)"), whole + " | all()"):
        try:
            chosen(bad, pairs)
        except slow_set.SlowSetError:
            continue
        raise AssertionError(f"read a selection it cannot: {bad}")
    print("leave-tests-out selftest OK")
    return 0


if __name__ == "__main__":
    args = sys.argv[1:]
    if args == ["--selftest"]:
        sys.exit(selftest())
    if len(args) not in (1, 2) or args[0].startswith("-"):
        sys.exit(__doc__)
    try:
        sys.exit(run(Path(args[1] if len(args) == 2 else "."), args[0]))
    except slow_set.SlowSetError as e:
        sys.exit(f"::error::leave-tests-out: {e}")
