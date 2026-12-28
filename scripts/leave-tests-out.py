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

A selected test can reach another: it calls it, holds it in a table of
functions, or runs its own binary again at the other's name. So a test stays
built when anything but its own head spells its name in code or in a string.
So does one written in a macro's body, one whose `fn <name>() {` is not on
one line, and one with the name of a selected test. The script is red when it
finds nothing to leave out, or cannot read <expr>.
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
WORD = re.compile(r"\w+")
MACRO = re.compile(r"^([ \t]*)(?:pub(?:\([^)\n]*\))? )?macro_rules! .*\n(?:.*\n)*?\1[})]", re.M)
COMMENT = re.compile(r"^[ \t]*//.*", re.M)


def leave_out(base: Path, kept: dict[str, set[str]]) -> dict[str, tuple[int, int]]:
    """Edits the tests of the crate at `base`, a tree (`src`, `tests`) at a
    time, but those whose names are in the tree's `kept`. Returns, by tree,
    how many it left out, and how many it left built since something names
    them or a macro makes them."""
    files = {f: f.read_text() for f in sorted(base.rglob("*.rs"))}
    heads = Counter(m["name"] for t in files.values() for m in TEST.finditer(t))
    words = Counter(w for t in files.values() for w in WORD.findall(COMMENT.sub("", t)) if w in heads)
    count = {}
    for tree, names in kept.items():
        out = built = 0
        for f, text in files.items():
            if not f.is_relative_to(base / tree):
                continue
            macros = [m.span() for m in MACRO.finditer(text)]
            for m in reversed([m for m in TEST.finditer(text) if m["name"] not in names]):
                if words[m["name"]] > heads[m["name"]] or any(a < m.start() < b for a, b in macros):
                    built += 1
                    continue
                head = f'#[allow(unreachable_code)] {m["head"]} panic!("{MESSAGE}");'
                text = text[: m.start("head")] + head + text[m.end() :]
                out += 1
            if text != files[f]:
                f.write_text(text)
        count[tree] = out, built
    return count


def run(root: Path, expr: str) -> int:
    keep = slow_set.chosen_by(slow_set.entries(slow_set.ci_filter((root / slow_set.CONFIG).read_text())), expr)
    done = 0
    for pkg in sorted({b.split("::")[0] for b, _ in keep}):
        kept = {
            tree: {n.split("::")[-1] for b, n in keep if b.split("::")[0] == pkg and ("::" in b) == (tree == "tests")}
            for tree in ("src", "tests")
        }
        for tree, (out, built) in leave_out(root / "crates" / pkg, kept).items():
            print(f"leave-tests-out: crates/{pkg}/{tree}: {out} left out; built: {len(kept[tree])} selected, {built} named elsewhere")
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

#[test]
#[ignore = "run by its parent"]
fn child() {}

#[test]
fn in_a_table() {}

/// Naming `fast` or `twice` in prose reaches neither.
const TABLE: [fn(); 1] = [in_a_table];

fn helper(n: u8) {
    rerun("m::child");
}

#[macro_export]
macro_rules! rows {
    () => {
        #[test]
        fn made() {
            $crate::helper(1);
        }
    };
}

#[test]
fn last() {}
"""


def selftest() -> int:
    config = "[profile.ci]\ndefault-filter = 'not ((binary_id(a::all) & (test(=m::slow) | test(=m::inner::twice))))'\n"
    pairs = slow_set.entries(slow_set.ci_filter(config))

    def edit(names: list[str], text: str) -> tuple[int, str]:
        return edit_with(slow_set.chosen_expr(pairs, [("a::all", n) for n in names]), text)

    def edit_with(expr: str, text: str = FIXTURE) -> tuple[int, str]:
        with tempfile.TemporaryDirectory() as tmp, contextlib.redirect_stdout(io.StringIO()):
            root = Path(tmp)
            (root / ".config").mkdir()
            (root / slow_set.CONFIG).write_text(config)
            (root / "crates/a/tests").mkdir(parents=True)
            (root / "crates/a/tests/m.rs").write_text(text)
            rc = run(root, expr)
            return rc, (root / "crates/a/tests/m.rs").read_text()

    for names, want in (
        (["m::slow"], ["fast", "twice", "twice", "last"]),
        (["m::inner::twice"], ["slow", "fast", "last"]),
        (["m::slow", "m::inner::twice"], ["fast", "last"]),
    ):
        rc, text = edit(names, FIXTURE)
        gone = re.findall(r"#\[allow\(unreachable_code\)\] fn (\w+)\(\).* \{(?:\s*#!\[.*\])* panic!", text)
        assert (rc, gone) == (0, want), text
        assert re.sub(r"#\[allow\(unreachable_code\)\] | panic!\(\".*?\"\);", "", text) == FIXTURE, text
    assert edit(["m::slow"], "#[test]\nfn slow() {}\n")[0] == 1, "nothing to leave out is red"
    try:
        edit_with("none()")
    except slow_set.SlowSetError:
        pass
    else:
        raise AssertionError("an unreadable selection is red")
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
