#!/usr/bin/env python3
"""Fail the per-PR gate when a fast-set test costs too much.

    check-fast-set-times.py --new-since <base> [--carried-from <ref>...] > new-tests.txt
        print the `pkg:ident` tokens of the Rust lines HEAD adds to <base>,
        and the `pkg:fn:` / `pkg:file:` tokens of the files it edits, less
        what HEAD carries in from each <ref>
    check-fast-set-times.py <label> <nextest rc> <new-tests.txt> <cargo scope> [--save <dir>]
        read the `ci` profile's junit report, re-time alone the passing
        tests it reads over a bar, and fail on a test whose cost is over it
    check-fast-set-times.py --selftest

The `ci` profile's default filter holds back the slow set, so every test the
default-eps step runs is a fast-set test. A test's cost is its time run alone
on the gate's build, scaled to the median hosted runner by the speed
reference timed beside it (fast_set_alone.py), and two bars apply to it:

- BAR (0.25 s) to a test this diff adds or edits (`is_new` or `is_edited`);
- CEILING (1.0 s) to every fast-set test, so the PR that makes an old test
  dramatically slower is the one that goes red.

The parallel pass's reading is a screen: no test reads faster alone than in
the contended pass, and no runner reads faster than FASTEST times the median
one (fast_set_alone.py fails a pass that does), so only a test the pass reads
at or over its bar times FASTEST is re-run alone, in the same step and on the same binaries, under `<cargo
scope>` (the step's own): one pass, then up to RUNS in all for a test still
at or over its bar on every pass so far and under CLEAR times it
(`fast_set_alone.retime`). The fastest re-run, scaled, is its cost. A test
whose cost is under its bar is printed in the log and fails nothing; a test
that drifts past BAR on main without reaching CEILING is the drift check's
(`fast-set-drift.py`), not this PR's.

A test over its bar gets an `::error` naming the bar, its parallel reading,
its readings alone, the runner's factor and its scaled cost (the first ANNOTATED, then one counting the
rest: GitHub keeps 10 error annotations per step, and the step also carries
nextest-failures.py's and the runner's own) and a row in the step summary
naming its fix. A test that fails a re-run alone, having passed in parallel,
is over its bar too: its cost cannot be read. A failing test is not timed:
its own report is nextest-failures.py's, which reads the same junit
afterwards.

WHAT COUNTS AS ADDED. `--new-since` takes `git diff --no-renames -U0 <base>
HEAD` (two-dot: the per-PR checkout is the test merge, whose first parent is
the base, and the base is fetched at depth 1 beside it) over the
`*.rs` files and collects every identifier on an added line, keyed by the
package whose Cargo.toml is nearest above the file, plus a `mod` token for
each module an added line declares. A test is added when its leaf name is
one of its package's identifiers, or a module on its path is one of its
package's added `mod`s (`slow_set.is_new`). A renamed or moved test is
added; so is an existing test whose name an added line merely mentions.

WHAT COUNTS AS EDITED: for every Rust file the diff edits and HEAD holds,
`pkg:fn:<name>` for each `fn` it defines and `pkg:file:<module>` for the
module it stands for (`file_module`). A Rust file whose string literals
spell the file name of a non-Rust file the diff edits counts as edited too
(`slow_set.is_edited`). The same tokens select the slow-set tests the PR
runs. What neither reading sees is slow_set.py's to say; such a test meets
CEILING here and BAR in the drift check.

WHAT A MERGE CARRIES IN. A PR whose head merges main into a branch other
than main (an integration branch taking main) diffs every change main made
since that branch last took it, and none of it is the PR's. So each
`--carried-from` ref (ci.yml passes main's tip and HEAD's merge bases with
main) takes its share out: a file is edited only if HEAD differs from the
base AND from every carried ref there, and a token is added only if an
added line spells it in the diff from the base AND in the diff from every
carried ref. A main merge is then left with its conflict resolutions; a PR
to main, whose base is main, loses nothing.

The parallel report is the one nextest-failures.py reads and deletes, so
this runs first; the re-runs overwrite it, so it is put back after them,
and `--save <dir>` copies it to `<dir>/junit.xml` (with the re-timed rows in
`<dir>/alone.tsv`) for the drift check's upload. It exits 0 when nothing is
over its bar, 1 when a test is, and 2 when it cannot read a report nextest's
rc 0 says exists, or a re-run cannot time a test it was asked to.
"""

from __future__ import annotations

import os
import re
import shlex
import subprocess
import sys
import tempfile
import time
import tomllib
from collections.abc import Callable, Sequence
from pathlib import Path, PurePosixPath

import fast_set_alone as alone
from slow_set import is_edited, is_new, selected

BAR = alone.BAR
CEILING = 1.0
ANNOTATED = 3
CONFIG = ".config/nextest.toml"
IDENT_RE = re.compile(r"\b[a-z_][A-Za-z0-9_]*\b")
FN_RE = re.compile(r"\bfn\s+([A-Za-z_][A-Za-z0-9_]*)")
MOD_RE = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z_][A-Za-z0-9_]*)")


def _escape_data(s: str) -> str:
    return s.replace("%", "%25").replace("\r", "%0D").replace("\n", "%0A")


def _escape_property(s: str) -> str:
    return _escape_data(s).replace(":", "%3A").replace(",", "%2C")


def _error(title: str, message: str) -> None:
    print(f"::error title={_escape_property(title)}::{_escape_data(message)}")


# --- what the diff adds -------------------------------------------------------


def _package_of(path: Path, cache: dict[Path, str | None]) -> str | None:
    for d in path.parents:
        if d not in cache:
            manifest = d / "Cargo.toml"
            name = None
            if manifest.is_file():
                with open(manifest, "rb") as f:
                    name = tomllib.load(f).get("package", {}).get("name")
            cache[d] = name
        if cache[d]:
            return cache[d]
    return None


def added_tokens(diff: str, root: Path, only: set[str] | None = None) -> set[str]:
    """`pkg:ident` for every identifier on an added line, `pkg:mod:name` for
    every module an added line declares; with `only`, in those files alone."""
    tokens: set[str] = set()
    cache: dict[Path, str | None] = {}
    pkg = None
    for line in diff.splitlines():
        if line.startswith("+++ "):
            target = line[4:].strip()
            pkg = None
            if (
                target.startswith("b/")
                and target.endswith(".rs")
                and (only is None or target[2:] in only)
            ):
                pkg = _package_of(root / target[2:], cache)
        elif line.startswith("+") and pkg:
            body = line[1:]
            tokens.update(f"{pkg}:{w}" for w in IDENT_RE.findall(body))
            if m := MOD_RE.match(body):
                tokens.add(f"{pkg}:mod:{m.group(1)}")
    return tokens


def file_module(path: str) -> str:
    """The module name a Rust file stands for: its stem, its directory's name
    for a `mod.rs` or a `tests.rs` below the crate root, `tests` for the
    crate root's own `tests.rs`, and `lib` for `lib.rs`."""
    p = PurePosixPath(path)
    if p.stem == "mod" or (p.stem == "tests" and p.parent.name != "src"):
        return p.parent.name
    return p.stem


def spells_a_name(names: list[str]) -> re.Pattern[str]:
    """A line whose string literal spells one of `names`: a `"` opens the
    run the name ends."""
    return re.compile("|".join(f'"[^"]*{re.escape(n)}' for n in names))


def edited_tokens(
    paths: list[str],
    root: Path,
    read: Callable[[str], str | None],
    referrers: Callable[[list[str]], list[str]],
) -> set[str]:
    """`pkg:fn:name` for every `fn` defined in a Rust file the diff edits,
    and `pkg:file:module` for the module that file stands for. A Rust file
    whose string literals spell the name of a non-Rust file the diff edits
    (`include_str!("golden.txt")`, a fixture path) counts as edited too.
    `read(path)` is the file at HEAD, `None` when the diff deletes it."""
    rust = {p for p in paths if p.endswith(".rs")}
    data = {PurePosixPath(p).name for p in paths if not p.endswith(".rs")}
    rust.update(referrers(sorted(data)))
    tokens: set[str] = set()
    cache: dict[Path, str | None] = {}
    for path in sorted(rust):
        text = read(path)
        pkg = _package_of(root / path, cache)
        if text is None or not pkg:
            continue
        tokens.add(f"{pkg}:file:{file_module(path)}")
        tokens.update(f"{pkg}:fn:{n}" for n in FN_RE.findall(text))
    return tokens


def _git(root: Path, *args: str, ok: tuple[int, ...] = (0,)) -> str | None:
    """git's stdout in `root`, paths unquoted; `None` on an exit code in
    `ok` other than 0, and a raise on any other."""
    out = subprocess.run(
        ["git", "-c", "core.quotepath=off", *args],
        cwd=root,
        capture_output=True,
        text=True,
        errors="replace",
    )
    if out.returncode not in ok:
        raise RuntimeError(f"git {args[0]} exited {out.returncode}: {out.stderr.strip()}")
    return out.stdout if out.returncode == 0 else None


def _git_referrers(root: Path) -> Callable[[list[str]], list[str]]:
    def referrers(names: list[str]) -> list[str]:
        if not names:
            return []
        pats = (a for n in names for a in ("-e", n))
        out = _git(root, "grep", "-I", "-F", *pats, "HEAD", "--", "*.rs", ok=(0, 1)) or ""
        spelled = spells_a_name(names)
        hits = (line.split(":", 2)[1:] for line in out.splitlines())
        return sorted({path for path, text in hits if spelled.search(text)})

    return referrers


def diff_tokens(base: str, root: Path, carried: Sequence[str] = ()) -> set[str]:
    """Every token `--new-since` prints, for the diff `base..HEAD` of the
    checkout at `root`, less what HEAD carries in from each `carried` ref
    (main: WHAT A MERGE CARRIES IN). Packages are read from the checkout's
    own `Cargo.toml`s, which is why the far end is HEAD and nothing else."""

    def diff(*args: str) -> str:
        return _git(root, "diff", "--no-renames", "--no-color", *args) or ""

    def changed(ref: str) -> set[str]:
        return set(diff("--name-only", ref, "HEAD").splitlines())

    own = changed(base)
    for ref in carried:
        own &= changed(ref)
    added = added_tokens(diff("-U0", base, "HEAD", "--", "*.rs"), root, own)
    for ref in carried:
        added &= added_tokens(diff("-U0", ref, "HEAD", "--", "*.rs"), root, own)
    return added | edited_tokens(
        sorted(own),
        root,
        lambda path: _git(root, "show", f"HEAD:{path}", ok=(0, 128)),
        _git_referrers(root),
    )


def new_since(base: str, carried: list[str]) -> int:
    print(" ".join(sorted(diff_tokens(base, Path.cwd(), carried))))
    return 0


# --- the report ----------------------------------------------------------------

# (binary id, name, seconds in the parallel pass, added or edited by the diff)
Row = tuple[str, str, float, bool]
# (its row, its readings alone, its cost: the fastest, `None` if one failed)
Verdict = tuple[Row, list[float | None], float | None]


def bar(touched: bool) -> float:
    return BAR if touched else CEILING


def bar_text(touched: bool) -> str:
    return f"added or edited in this diff: {BAR} s" if touched else f"any fast-set test: {CEILING} s"


def screen(report: Path, tokens: set[str]) -> tuple[int, list[Row]]:
    """(passing tests timed, the ones the parallel pass reads at or over
    their bar times FASTEST: a fast runner reads a test over its bar under
    the bar raw)."""
    timed, rows = 0, []
    for (binary, name), secs in alone.readings(report).items():
        if secs is None:
            continue
        timed += 1
        touched = is_new(binary, name, tokens) or is_edited(binary, name, tokens)
        if secs >= bar(touched) * alone.FASTEST:
            rows.append((binary, name, secs, touched))
    return timed, rows


def judge(rows: list[Row], run: alone.Runner) -> tuple[list[Verdict], list[Verdict], float]:
    """The screened rows re-timed alone: (over their bar, costliest first;
    under it; the runner's factor, 1.0 when nothing was re-timed)."""
    if not rows:
        return [], [], 1.0
    touched = {(b, n): t for b, n, _, t in rows}
    got, factor = alone.retime(list(touched), run, lambda p: bar(touched[p]))
    verdicts = [(r, got[r[0], r[1]], alone.scaled(got[r[0], r[1]], factor)) for r in rows]
    over = [v for v in verdicts if v[2] is None or v[2] >= bar(v[0][3])]
    under = [v for v in verdicts if v not in over]
    over.sort(key=lambda v: (v[2] is not None, -(v[2] or 0.0)))
    return over, under, factor


def fix(binary: str, name: str) -> str:
    return (
        f"make it faster, or add `binary_id({binary}) & test(={name})` "
        f"to the slow set in {CONFIG}"
    )


def scaling_text(readings: list[float | None], factor: float) -> str:
    """The raw reading, the factor it is scaled by, and the runner's CPU: one
    reference workload can misread a CPU class for a family of rows, so the
    CPU is in every verdict, where a hardware tail shows at once
    (work/green/the-speed-reference-misses-a-runner-that-runs-sweep-construction-rows-two-to-three-times-slower.md)."""
    return (
        f"fastest alone {alone.cost(readings):.3f} s on a runner at {factor:.3f}x the median one"
        f" ({alone.cpu_model()})"
    )


def verdict_text(v: Verdict, factor: float) -> str:
    (binary, name, secs, touched), readings, cost = v
    if cost is None:
        return (
            f"{binary} {name} failed a re-run alone (readings alone: {alone.show(readings)}; "
            f"{secs:.3f} s in the parallel pass): its cost cannot be read"
        )
    runs = f"{scaling_text(readings, factor)}; {alone.show(readings)} s alone, {secs:.3f} s in the parallel pass"
    return (
        f"{binary} {name} costs {cost:.3f} s ({runs}; bar: {bar_text(touched)}): "
        f"{fix(binary, name)}"
    )


def report_rows(
    label: str,
    timed: int,
    rows: list[Row],
    over: list[Verdict],
    under: list[Verdict],
    factor: float,
    spent: float,
) -> None:
    print(
        f"check-fast-set-times [{label}]: {timed} passing tests timed; {len(rows)} read at or "
        f"over their bar times {alone.FASTEST} in the parallel pass ({BAR} s added or edited, "
        f"{CEILING} s any) and were re-run alone (up to {alone.RUNS} passes) in {spent:.1f} s"
        + (f", on a runner at {factor:.3f}x the median one" if rows else "")
        + f"; {len(over)} cost their bar or more"
    )
    for v in under:
        (binary, name, secs, touched), readings, cost = v
        print(
            f"  under its bar alone: {binary} {name} {cost:.3f} s scaled "
            f"({alone.show(readings)} s alone; {secs:.3f} s in parallel; {bar_text(touched)})"
        )
    for i, v in enumerate(over):
        if i < ANNOTATED:
            _error(f"{label}: slow fast-set test", verdict_text(v, factor))
        else:
            print(f"  {verdict_text(v, factor)}")
    if len(over) > ANNOTATED:
        _error(
            label,
            f"{len(over) - ANNOTATED} more slow fast-set tests: see the step summary",
        )
    if over and (path := os.environ.get("RUNNER_TEMP")):
        # The file the test job's last step prints, so the slow rows close the log.
        with open(Path(path) / "nextest-failures.txt", "a") as f:
            for v in over:
                f.write(f"SLOW [{label}] {verdict_text(v, factor)}\n")
    if over and (path := os.environ.get("GITHUB_STEP_SUMMARY")):
        with open(path, "a") as f:
            f.write(
                f"### Fast-set tests over their bar: {label}\n\n"
                "Make each faster, or add its entry to the slow set "
                f"(`{CONFIG}`, the `ci` profile's `default-filter`).\n\n"
                f"Costs are scaled to the median runner; this runner ({alone.cpu_model()}) read at {factor:.3f}x it.\n\n"
                "| cost (scaled) | alone (raw) | parallel | bar | entry |\n|---|---|---|---|---|\n"
            )
            for (binary, name, secs, touched), readings, cost in over:
                shown = "failed" if cost is None else f"{cost:.3f} s"
                f.write(
                    f"| {shown} | {alone.show(readings)} | {secs:.3f} s | {bar_text(touched)} "
                    f"| `binary_id({binary}) & test(={name})` |\n"
                )
            f.write("\n")


def save_rows(save: Path, verdicts: list[Verdict], factor: float) -> None:
    with open(save / "alone.tsv", "w") as f:
        f.write("binary\tname\tparallel\talone\tfactor\tcost\ttouched\tcpu\n")
        cpu = alone.cpu_model()
        for (binary, name, secs, touched), readings, cost in verdicts:
            shown = "" if cost is None else f"{cost:.3f}"
            f.write(
                f"{binary}\t{name}\t{secs:.3f}\t{alone.show(readings)}\t{factor:.3f}\t{shown}\t{touched}\t{cpu}\n"
            )


def main(
    label: str,
    rc: int,
    tokens: set[str],
    run: alone.Runner,
    save: Path | None = None,
) -> int:
    report = alone.report_path()
    if not report.exists():
        if rc == 0:
            _error(
                label,
                f"nextest exited 0 but wrote no junit report at {report}; no test was timed",
            )
            return 2
        return 0
    parallel = report.read_bytes()
    if save:
        save.mkdir(parents=True, exist_ok=True)
        (save / "junit.xml").write_bytes(parallel)
    timed, rows = screen(report, tokens)
    started = time.monotonic()
    try:
        over, under, factor = judge(rows, run)
    finally:
        report.write_bytes(parallel)
    if save:
        save_rows(save, over + under, factor)
    report_rows(label, timed, rows, over, under, factor, time.monotonic() - started)
    return 1 if over else 0


# --- selftest --------------------------------------------------------------------


FIXTURE = """<?xml version="1.0" encoding="UTF-8"?>
<testsuites name="nextest-run" tests="12" failures="1" errors="0">
  <testsuite name="geom::all" tests="7" failures="1">
    <testcase name="fit::under" classname="geom::all" time="0.200"/>
    <testcase name="fit::untouched_mid" classname="geom::all" time="0.600"/>
    <testcase name="fit::added_row" classname="geom::all" time="0.600"/>
    <testcase name="fit::added_cheap" classname="geom::all" time="0.400"/>
    <testcase name="fit::added_tiny" classname="geom::all" time="0.180"/>
    <testcase name="fit::added_under_bar" classname="geom::all" time="0.200"/>
    <testcase name="fit::added_noisy" classname="geom::all" time="0.500"/>
    <testcase name="fit::slow_but_failing" classname="geom::all" time="3.000"><failure message="boom"/></testcase>
  </testsuite>
  <testsuite name="topo" tests="5">
    <testcase name="chord::tests::off_path_near_bar" classname="topo" time="1.050"/>
    <testcase name="chord::tests::dramatically_slower" classname="topo" time="1.600"/>
    <testcase name="chord::tests::just_under" classname="topo" time="0.740"/>
    <testcase name="chord::tests::flips_alone" classname="topo" time="0.500"/>
    <testcase name="fresh::tests::inherits_its_module" classname="topo" time="0.250"/>
  </testsuite>
</testsuites>
"""

# Each screened test's three readings alone; `None` is a pass it failed.
ALONE: dict[tuple[str, str], list[float | None]] = {
    ("geom::all", "fit::added_row"): [0.31, 0.30, 0.33],  # added, 0.30 s: over BAR
    ("geom::all", "fit::added_cheap"): [0.20, 0.22, 0.19],  # added, 0.4 s in parallel only
    # Added, under BAR in parallel and over BAR times FASTEST: a fast runner
    # can read a test costing BAR under it, so it is re-timed.
    ("geom::all", "fit::added_under_bar"): [0.19, 0.19, 0.19],
    # Off the diff's path at 1.05 s in parallel: the old rule's 1.0 s bar on
    # the parallel reading redded the PR for it.
    ("topo", "chord::tests::off_path_near_bar"): [0.41, 0.40, 0.44],
    ("topo", "chord::tests::dramatically_slower"): [1.20, 1.00, 1.10],  # at CEILING
    # Edited, and fails its first pass alone: red, however cheap a later
    # pass would have read it.
    ("topo", "chord::tests::flips_alone"): [None, 0.10, 0.10],
    # Added, over BAR on its first pass and under it on its second: the
    # fastest of the passes is its cost, and no third pass is paid for.
    ("geom::all", "fit::added_noisy"): [0.40, 0.22, 0.50],
    ("topo", "fresh::tests::inherits_its_module"): [0.12, 0.11, 0.13],  # added module, at BAR
}
OVER = {"fit::added_row", "chord::tests::dramatically_slower", "chord::tests::flips_alone"}

DIFF = """diff --git a/crates/geom/tests/all/fit.rs b/crates/geom/tests/all/fit.rs
--- a/crates/geom/tests/all/fit.rs
+++ b/crates/geom/tests/all/fit.rs
@@ -10,0 +11,2 @@
+#[test]
+fn added_row() {
+fn added_cheap() {
+fn added_tiny() {
+fn added_under_bar() {
+fn added_noisy() {
diff --git a/crates/topo/src/lib.rs b/crates/topo/src/lib.rs
--- a/crates/topo/src/lib.rs
+++ b/crates/topo/src/lib.rs
@@ -3,0 +4 @@
+pub(crate) mod fresh;
+// mentions at_new_bar_old, but in another package
diff --git a/docs/x.md b/docs/x.md
--- a/docs/x.md
+++ b/docs/x.md
@@ -1 +1 @@
+fit under at_bar
"""


def report_selftest(root: Path, tokens: set[str]) -> None:
    """`main` over FIXTURE with ALONE's re-runs, from a checkout at `root`."""
    import contextlib
    import io

    (root / ".config").mkdir()
    (root / CONFIG).write_text('[profile.ci.junit]\npath = "junit.xml"\n')
    report = root / "target" / "nextest" / "ci" / "junit.xml"
    report.parent.mkdir(parents=True)
    asked: list[str] = []
    speed = [1.0]  # the runner's factor: every reading alone times it
    table = {**ALONE, alone.REFERENCE: [alone.REFERENCE_NOMINAL] * alone.RUNS}

    def run(filterset: str) -> Path:
        i = len(asked)
        asked.append(filterset)
        rows = "".join(
            f'<testcase classname="{b}" name="{n}" time="{(ts[i] or 0) * speed[0]}">'
            + ("<failure/>" if ts[i] is None else "")
            + "</testcase>"
            for (b, n), ts in table.items()
            if f"test(={n})" in filterset
        )
        report.write_text(f"<testsuites><testsuite>{rows}</testsuite></testsuites>")
        return report

    def skipped(filterset: str) -> Path:
        report.write_text("<testsuites><testsuite></testsuite></testsuites>")
        return report

    def quiet(f: Callable[[], int]) -> tuple[int, str]:
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            rc = f()
        return rc, out.getvalue()

    old_cwd, old_target = os.getcwd(), os.environ.get("CARGO_TARGET_DIR")
    os.environ["CARGO_TARGET_DIR"] = str(root / "built-elsewhere")  # no report is read there
    old_runner_temp = os.environ.pop("RUNNER_TEMP", None)
    old_summary = os.environ.pop("GITHUB_STEP_SUMMARY", None)
    os.chdir(root)
    try:
        report.write_text(FIXTURE)
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            rc = main("default eps", 0, tokens, run, root / "saved")
        log = out.getvalue()
        assert rc == 1, log
        assert len(asked) == alone.RUNS, f"up to RUNS passes alone: {asked}"
        assert all(f"test(={alone.REFERENCE[1]})" in f for f in asked), f"every pass times the reference: {asked}"
        passes = [{n for _, n in ALONE if f"test(={n})" in f} for f in asked]
        assert passes[0] == {n for _, n in ALONE}, f"pass 1 is every screened test: {asked[0]}"
        assert passes[1] == {"fit::added_row", "chord::tests::dramatically_slower", "fit::added_noisy"}, (
            f"pass 2 is the tests still at or over their bar: {passes[1]}"
        )
        assert passes[2] == {"fit::added_row", "chord::tests::dramatically_slower"}, passes[2]
        for f in asked:
            for n in ("fit::untouched_mid", "chord::tests::just_under", "fit::added_tiny"):
                assert n not in f, f"{n} reads under its bar times FASTEST in parallel and is not re-run"
        errors = [line for line in log.splitlines() if line.startswith("::error")]
        assert len(errors) == len(OVER), log
        red = {n for n in OVER if any(n in e for e in errors)}
        assert red == OVER, f"the tests over their bar alone, and only those: {log}"
        assert not any("off_path_near_bar" in e for e in errors), (
            "an off-path test 1.05 s in parallel and 0.41 s alone is under CEILING"
        )
        added = next(e for e in errors if "fit::added_row" in e)
        for part in (f"added or edited in this diff: {BAR} s", "0.310, 0.300, 0.330 s alone",
                     "costs 0.300 s", "0.600 s in the parallel pass",
                     "fastest alone 0.300 s on a runner at 1.000x the median one"):  # fmt: skip
            assert part in added, f"the annotation names the bar and every reading: {added}"
        assert f"any fast-set test: {CEILING} s" in next(
            e for e in errors if "dramatically_slower" in e
        ), errors
        assert "under its bar alone: topo chord::tests::off_path_near_bar 0.410 s scaled" in log, log
        assert "under its bar alone: geom::all fit::added_noisy 0.220 s scaled" in log, log
        assert "runner factor 1.000 on " in log, f"the factor is logged with the CPU model: {log}"
        assert "chord::tests::flips_alone failed a re-run alone (readings alone: failed;" in next(
            e for e in errors if "flips_alone" in e
        ), errors
        assert report.read_text() == FIXTURE, "the parallel report is put back for nextest-failures.py"
        assert (root / "saved" / "junit.xml").read_text() == FIXTURE
        saved = (root / "saved" / "alone.tsv").read_text().splitlines()
        assert len(saved) == 1 + len(ALONE) and saved[0].split("\t")[4:6] == ["factor", "cost"], saved
        # A fast runner (0.8x): fit::added_row reads 0.240 s alone, under the
        # bar raw, and costs 0.300 s scaled: red, and the error says why.
        speed[0] = 0.8
        asked.clear()
        report.write_text(FIXTURE)
        rc, log = quiet(lambda: main("default eps", 0, tokens, run))
        assert rc == 1, log
        added = next(e for e in log.splitlines() if e.startswith("::error") and "fit::added_row" in e)
        for part in ("costs 0.300 s", "fastest alone 0.240 s on a runner at 0.800x the median one",
                     "0.248, 0.240, 0.264 s alone"):  # fmt: skip
            assert part in added, f"the raw reading, the factor and the scaled cost: {added}"
        assert "fit::added_cheap 0.200 s scaled" in log, f"0.160 s raw on a fast runner is 0.2 s: {log}"
        # A slow runner (1.32x): fit::added_noisy reads 0.290 s alone, over
        # the bar raw, and costs 0.220 s scaled: green.
        speed[0] = 1.32
        asked.clear()
        report.write_text(FIXTURE)
        rc, log = quiet(lambda: main("default eps", 0, tokens, run))
        assert rc == 1 and "fit::added_noisy 0.220 s scaled" in log, log
        assert not any("added_noisy" in e for e in log.splitlines() if e.startswith("::error")), log
        assert {n for n in OVER if any(n in e for e in log.splitlines() if e.startswith("::error"))} == OVER, (
            f"the same tests are red on every runner class: {log}"
        )
        # A runner faster than FASTEST: no verdict, a loud error.
        speed[0] = 0.7
        asked.clear()
        report.write_text(FIXTURE)
        try:
            quiet(lambda: main("default eps", 0, tokens, run))
        except alone.RetimeError as e:
            assert "under FASTEST" in str(e), e
        else:
            raise AssertionError("a runner faster than FASTEST is a red, never a reading")
        assert report.read_text() == FIXTURE, "put back after a re-run that failed too"
        speed[0] = 1.0
        try:
            main("default eps", 0, tokens, skipped)
        except alone.RetimeError:
            pass
        else:
            raise AssertionError("a re-run that times no test is a red, never a pass")
        assert report.read_text() == FIXTURE, "put back after a re-run that failed too"
        calm = FIXTURE.replace('time="1.600"', 'time="0.700"').replace('time="1.050"', 'time="0.740"')
        report.write_text(calm)
        asked.clear()
        with contextlib.redirect_stdout(io.StringIO()):
            assert main("default eps", 0, set(), run) == 0
        assert asked == [], "nothing at or over its bar in parallel: no re-run is paid for"
    finally:
        os.chdir(old_cwd)
        for k, v in (("CARGO_TARGET_DIR", old_target), ("RUNNER_TEMP", old_runner_temp),
                     ("GITHUB_STEP_SUMMARY", old_summary)):  # fmt: skip
            if v is None:
                os.environ.pop(k, None)
            else:
                os.environ[k] = v


def selftest() -> int:
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        for crate, name in (("geom", "geom"), ("topo", "topo")):
            (root / "crates" / crate).mkdir(parents=True)
            (root / "crates" / crate / "Cargo.toml").write_text(
                f'[package]\nname = "{name}"\n'
            )
        tokens = added_tokens(DIFF, root)
        assert "geom:added_row" in tokens and "topo:mod:fresh" in tokens, tokens
        assert (
            "topo:at_new_bar_old" in tokens and "geom:at_new_bar_old" not in tokens
        ), "a token is keyed by the package of the file it is added in"
        assert not any(t.endswith(":at_bar") for t in tokens), (
            "a non-Rust file adds nothing"
        )
        tokens.add("topo:fn:flips_alone")  # an edited file defines it
        report = root / "junit.xml"
        report.write_text(FIXTURE)
        timed, rows = screen(report, tokens)
        got = {name: touched for _, name, _, touched in rows}
        assert timed == 12, f"the failing test is not timed ({timed})"
        assert got == {
            "fit::added_row": True,
            "fit::added_cheap": True,
            "fit::added_under_bar": True,
            "fit::added_noisy": True,
            "chord::tests::off_path_near_bar": False,
            "chord::tests::dramatically_slower": False,
            "chord::tests::flips_alone": True,
            "fresh::tests::inherits_its_module": True,
        }, got
        assert "fit::untouched_mid" not in got, "an untouched test at 0.6 s is under CEILING"
        assert "chord::tests::just_under" not in got, "0.74 s is under CEILING times FASTEST"
        assert "fit::added_tiny" not in got, "an added test at 0.18 s is under BAR times FASTEST"
        assert "fit::slow_but_failing" not in got, (
            "a failing test's report is nextest-failures.py's"
        )
        assert "binary_id(geom::all) & test(=fit::added_row)" in fix(
            "geom::all", "fit::added_row"
        )
        report_selftest(root, tokens)
        edited_selftest(root)
    print("check-fast-set-times: selftest ok")
    return 0


# A slow test's pinned count moves on a line that does not spell its name; a
# table it reads moves in the same file; a golden it `include_str!`s moves
# with no Rust line at all; a file the diff deletes holds no test.
EDITED_DIFF = """diff --git a/crates/geom/tests/all/census.rs b/crates/geom/tests/all/census.rs
--- a/crates/geom/tests/all/census.rs
+++ b/crates/geom/tests/all/census.rs
@@ -4 +4 @@
-    assert_eq!(refused, 12);
+    assert_eq!(refused, 10);
"""
EDITED_FILES = {
    "crates/geom/tests/all/census.rs": (
        "const ROSTER: &[(&str, usize)] = &[(\"a\", 1)];\n"
        "#[test]\nfn every_read_is_counted() {\n    let refused = 10;\n"
        "    assert_eq!(refused, 10);\n}\n"
    ),
    "crates/topo/src/chord/tests.rs": "#[test]\nfn reads_its_golden() {\n"
    '    let g = include_str!("golden/chord_rows.txt");\n}\n',
    "crates/topo/src/lib.rs": "#[test]\nfn at_the_root() {}\n",
}


def git_selftest(root: Path) -> None:
    """`diff_tokens` through real git: the reads `--new-since` makes."""

    def git(*args: str) -> None:
        _git(root, "-c", "user.name=t", "-c", "user.email=t@t", *args)

    files = {**EDITED_FILES, "crates/topo/src/chord/golden/chord_rows.txt": "1\n"}
    for rel, text in files.items():
        (root / rel).parent.mkdir(parents=True, exist_ok=True)
        (root / rel).write_text(text.replace("10", "12"))
    git("init", "-q")
    git("add", "-A")
    git("commit", "-qm", "base")
    git("tag", "base")
    (root / "crates/topo/src/chord/golden/chord_rows.txt").write_text("2\n")
    git("commit", "-qam", "re-cut the golden")
    got = diff_tokens("base", root)
    assert got == {"topo:file:chord", "topo:fn:reads_its_golden"}, (
        f"a golden's re-cut reaches the file that reads it: {got}"
    )
    census = "crates/geom/tests/all/census.rs"
    (root / census).write_text(EDITED_FILES[census])
    (root / "crates/geom/tests/all/\u00e9t\u00e9.rs").write_text("fn summer_row() {}\n")
    git("add", "-A")
    git("commit", "-qm", "move the pin")
    got = diff_tokens("HEAD~1", root)
    assert "geom:fn:every_read_is_counted" in got and not any(":file:chord" in t for t in got), got
    assert {"geom:file:\u00e9t\u00e9", "geom:fn:summer_row", "geom:summer_row"} <= got, (
        f"a non-ASCII path is read unquoted, by both readers: {got}"
    )
    merge_selftest()


def merge_selftest() -> None:
    """`--carried-from`: an integration branch's PR that merges main is left
    with what it resolves and edits itself."""
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)

        def git(*args: str) -> str:
            return _git(root, "-c", "user.name=t", "-c", "user.email=t@t", *args) or ""

        def put(rel: str, text: str) -> None:
            (root / rel).parent.mkdir(parents=True, exist_ok=True)
            (root / rel).write_text(text)

        put("crates/geom/Cargo.toml", '[package]\nname = "geom"\n')
        for f in ("main_only", "gate_only", "both", "own"):
            put(f"crates/geom/tests/all/{f}.rs", "fn first_row() {}\n")
        git("init", "-q", "-b", "main")
        git("add", "-A")
        git("commit", "-qm", "base")
        git("branch", "gate")
        # main's file also spells `gate_side`, which every carried diff reads
        # on both.rs's gate-side lines: only the file filter drops it.
        put(
            "crates/geom/tests/all/main_only.rs",
            "fn first_row() {}\nfn main_row() {}\nfn calls() { gate_side(); }\n",
        )
        put("crates/geom/tests/all/both.rs", "fn first_row() {}\nfn main_side() {}\n")
        git("commit", "-qam", "main moves")
        git("checkout", "-q", "gate")
        put("crates/geom/tests/all/gate_only.rs", "fn first_row() {}\nfn gate_row() {}\n")
        put("crates/geom/tests/all/both.rs", "fn first_row() {}\nfn gate_side() {}\n")
        git("commit", "-qam", "gate moves")
        git("checkout", "-q", "-b", "take-main")
        _git(root, "-c", "user.name=t", "-c", "user.email=t@t", "merge", "-q", "main", ok=(0, 1))
        put(
            "crates/geom/tests/all/both.rs",
            "fn first_row() {}\nfn gate_side() {}\nfn main_side() {}\nfn resolved_row() {}\n",
        )
        put("crates/geom/tests/all/own.rs", "fn first_row() {}\nfn own_row() {}\n")
        git("add", "-A")
        git("commit", "-qm", "take main; resolve both.rs; edit own.rs")
        main = git("rev-parse", "main").strip()
        bases = git("merge-base", "--all", "HEAD", "main").split()
        whole = diff_tokens("gate", root)
        assert {"geom:main_row", "geom:file:main_only"} <= whole, (
            f"read from the gate alone, main's own edits count: {whole}"
        )
        got = diff_tokens("gate", root, [main, *bases])
        assert got == {
            "geom:fn",
            "geom:resolved_row",
            "geom:own_row",
            "geom:file:both",
            "geom:fn:first_row",
            "geom:fn:gate_side",
            "geom:fn:main_side",
            "geom:fn:resolved_row",
            "geom:file:own",
            "geom:fn:own_row",
        }, f"a main merge keeps its resolution and its own edit, and nothing main carried: {got}"
        git("checkout", "-q", "main")
        put("crates/geom/tests/all/own.rs", "fn first_row() {}\nfn to_main_row() {}\n")
        git("commit", "-qam", "a PR to main")
        got = diff_tokens("HEAD~1", root, [git("rev-parse", "HEAD~1").strip()])
        assert got == diff_tokens("HEAD~1", root) == {
            "geom:fn",
            "geom:to_main_row",
            "geom:file:own",
            "geom:fn:first_row",
            "geom:fn:to_main_row",
        }, f"a PR to main, whose base is main, loses nothing: {got}"


def edited_selftest(root: Path) -> None:
    paths = [
        "crates/geom/tests/all/census.rs",
        "crates/topo/src/chord/golden/chord_rows.txt",
        "crates/topo/src/gone.rs",
        "docs/x.md",
    ]

    def referrers(names: list[str]) -> list[str]:
        assert names == ["chord_rows.txt", "x.md"], names
        spelled = spells_a_name(names)
        return [p for p, text in EDITED_FILES.items() if spelled.search(text)]

    edited = edited_tokens(paths, root, EDITED_FILES.get, referrers)
    assert edited == {
        "geom:file:census",
        "geom:fn:every_read_is_counted",
        "topo:file:chord",
        "topo:fn:reads_its_golden",
    }, edited
    assert file_module("crates/topo/src/lib.rs") == "lib"
    assert file_module("crates/topo/src/tests.rs") == "tests", "the root's `tests` module"
    assert file_module("crates/topo/src/chord/tests.rs") == "chord"
    assert file_module("crates/topo/src/chord/mod.rs") == "chord"
    root_tests = edited_tokens(["crates/topo/src/tests.rs"], root, lambda _: "", lambda _: [])
    assert selected([("topo", "tests::made_by_macro"), ("topo", "made_by_macro")], root_tests) == [
        ("topo", "tests::made_by_macro")
    ], f"an edit to src/tests.rs selects the tests under `tests::` ({root_tests})"
    slow = [
        ("geom::all", "census::every_read_is_counted"),
        ("geom::all", "other::every_read_is_counted_elsewhere"),
        ("topo", "chord::tests::reads_its_golden"),
        ("topo", "at_the_root"),
    ]
    git_selftest(root)
    added = added_tokens(EDITED_DIFF, root)
    assert selected(slow, added) == [], "the edit spells no slow test's name"
    assert selected(slow, added | edited) == slow[0:1] + slow[2:3], (
        "the edited test and the golden's reader are selected, and nothing else"
    )


if __name__ == "__main__":
    args = sys.argv[1:]
    if args == ["--selftest"]:
        sys.exit(selftest())
    if args[:1] == ["--new-since"] and len(args) >= 2 and args[2:3] in ([], ["--carried-from"]):
        sys.exit(new_since(args[1], args[3:]))
    if args[:1] == ["--new-since"]:
        args = []  # malformed: the usage below, not the four-argument form
    save = None
    if len(args) == 6 and args[4] == "--save":
        save, args = Path(args[5]), args[:4]
    if len(args) == 4:
        try:
            sys.exit(
                main(
                    args[0],
                    int(args[1]),
                    set(Path(args[2]).read_text().split()),
                    alone.nextest_runner(shlex.split(args[3])),
                    save,
                )
            )
        except Exception as exc:  # noqa: BLE001 — a checker that cannot read is a red, named
            _error("check-fast-set-times.py failed", f"{type(exc).__name__}: {exc}")
            sys.exit(2)
    sys.exit(
        "usage: check-fast-set-times.py --new-since <base> [--carried-from <ref>...] "
        "| <label> <rc> <tokens file> <cargo scope> [--save <dir>] | --selftest"
    )
