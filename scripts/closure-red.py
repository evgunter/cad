#!/usr/bin/env python3
"""What a red `closure.yml` run does about its PR, called from that run's
`report` job.

    scripts/closure-red.py --pr N --run-url URL --failures FILE [--other-red | --unfinished] [--dry-run]

closure.yml tests the part of a PR's dependent closure the gate does not, so
its red is not the gate's. It is said on the PR whenever it happens, and once
the PR has merged into main it is a red on main:

- **the job did not finish and no test failed** (`--unfinished`: its runner
  was lost, or the run was cancelled or timed out, so no step reported what
  else went red): the run says nothing about the PR. The comment says to
  re-run it, and nothing is filed, merged or not. An unfinished run with
  failing rows is judged by those rows, as below.
- **the PR merged into a branch that is not main** (a program's staging
  branch, say): the red is that branch's, not main's. The comment says so,
  and nothing is filed; the red reaches main only when that branch's own PR
  into main merges, and that PR's closure run judges it there.
- **every failing test is named by an open `work/` item** (`unit`, `issue` or
  `ruling`, not closed): a known main red. The comment names the items, and
  nothing is filed.
- **the only rows are fast-set tests over the 1 s bar**: the comment says so,
  and nothing is filed; the drift check (`fast-set-drift.yml`) owns slow rows.
- **otherwise**: an issue goes on GREEN's slate (`work/green/`), committed to
  main from the Actions token the way work-status.yml commits the board.
  `--other-red` (a red build, wrapper check, doc-test or classification) is
  never known, and neither is a red with no row named.

FILE is the job's `$RUNNER_TEMP/nextest-failures.txt`: nextest-failures.py
writes `FAIL [<label>] <binary> <test>` lines to it and check-fast-set-times.py
`SLOW [<label>] <binary> <test> ...` lines.
"""

import argparse
import os
import re
import subprocess
import sys

PROGRAM = "green"
ROW_RE = re.compile(r"^(FAIL|SLOW) \[[^\]]*\] (\S+) (\S+)")
ITEM_KINDS = ("unit", "issue", "ruling")


def rows(text: str) -> tuple[list[tuple[str, str]], list[tuple[str, str]]]:
    """`(failing, slow)`, each `(binary, test)` in order without repeats."""
    out: dict[str, list[tuple[str, str]]] = {"FAIL": [], "SLOW": []}
    for line in text.splitlines():
        m = ROW_RE.match(line.strip())
        if m and (m.group(2), m.group(3)) not in out[m.group(1)]:
            out[m.group(1)].append((m.group(2), m.group(3)))
    return out["FAIL"], out["SLOW"]


def _open_item(text: str) -> bool:
    head = re.match(r"---\n(.*?)\n---\n", text, re.S)
    if not head:
        return False
    kind = re.search(r"^kind:\s*(\S+)\s*$", head.group(1), re.M)
    status = re.search(r"^status:\s*(\S+)\s*$", head.group(1), re.M)
    return bool(kind and kind.group(1) in ITEM_KINDS and status and status.group(1) != "closed")


def open_items_naming(root: str, test: str) -> list[str]:
    """The open `work/` items whose text spells `test`'s whole path, not as a
    piece of a longer one."""
    pat = re.compile(r"(?<![\w:])" + re.escape(test) + r"(?![\w:])")
    hits = []
    for base, _, names in os.walk(os.path.join(root, "work")):
        for name in sorted(names):
            if not name.endswith(".md"):
                continue
            path = os.path.join(base, name)
            with open(path, encoding="utf-8") as fh:
                text = fh.read()
            if _open_item(text) and pat.search(text):
                hits.append(os.path.relpath(path, root))
    return hits


def verdict(root: str, failing: list[tuple[str, str]], other_red: bool) -> tuple[bool, dict[str, list[str]]]:
    """(known, {test: the open items naming it}). Known only when no other
    step is red, at least one test failed, and every failing test is named."""
    named = {f"{b} {t}": open_items_naming(root, t) for b, t in failing}
    return (not other_red) and bool(failing) and all(named.values()), named


def case(merged: bool, base: str, failing: list, slow: list, other_red: bool, unfinished: bool) -> str:
    """Which case a red run is: `unfinished`, `open` (not merged),
    `off_main` (merged into `base`, a branch that is not main) and
    `slow_only` file nothing; `judge` files unless `verdict` calls it known."""
    if unfinished and not failing:
        return "unfinished"
    if not merged:
        return "open"
    if base != "main":
        return "off_main"
    if slow and not failing and not other_red:
        return "slow_only"
    return "judge"


def item_text(pr: int, run_url: str, failing: list[tuple[str, str]], other_red: bool) -> str:
    lines = [
        f"`closure.yml` went red on PR {pr} after it merged ({run_url}). That",
        "run tests the dependent closure less the crates the PR seeds, outside",
        "`gate ok`, so the gate was green when the PR merged.",
        "",
    ]
    if failing:
        lines += ["Failing tests:", ""] + [f"- `{b} {t}`" for b, t in failing] + [""]
    if other_red or not failing:
        lines += ["A step other than the test run is red (build, wrapper check, doc-tests or classification); read the run.", ""]
    lines += [
        "Done when: each is green on main, or pinned on a row that owns it, and",
        f"the cause is traced to PR {pr} or to a merge beside it.",
        "",
    ]
    return "\n".join(lines)


def comment_text(pr: int, run_url: str, kind: str, filing: bool,
                 named: dict[str, list[str]], item: str | None, base: str = "main") -> str:
    head = f"`closure.yml` is red on this PR: {run_url}"
    if kind == "unfinished":
        return (f"`closure.yml` did not finish on this PR: {run_url}\n\nIts runner was lost, or the run was "
                "cancelled or timed out, before any test failed, so the run says nothing about this PR and "
                "nothing is filed. Re-run it to get a reading.\n")
    if kind == "open":
        return (f"{head}\n\nIt tests the crates that depend on the ones this PR touches, outside `gate ok`. "
                "Read it before merging: a red this change caused is the PR's to fix.\n")
    if kind == "off_main":
        return (f"{head}\n\nThis PR merged into `{base}`, not main, so the red is that branch's and nothing "
                "is filed on main. It reaches main only when that branch merges, and that PR's own closure "
                "run judges it there.\n")
    if kind == "slow_only":
        return f"{head}\n\nThe only rows are fast-set tests over the 1 s bar; the drift check owns those, so nothing is filed.\n"
    if not filing:
        listed = "\n".join(f"- `{t}`: {', '.join(f'`{p}`' for p in ps)}" for t, ps in named.items())
        return f"{head}\n\nEvery failing test is named by an open `work/` item, so nothing new is filed:\n\n{listed}\n"
    return f"{head}\n\nThe PR has merged, so this is a red on main: filed as `{item}` on GREEN's slate. If this PR caused it, the fix is the PR's.\n"


def sh(*args: str, cwd: str | None = None) -> str:
    r = subprocess.run(args, cwd=cwd, capture_output=True, text=True)
    if r.returncode:
        raise SystemExit(f"closure-red: `{' '.join(args)}` exited {r.returncode}:\n{r.stdout}{r.stderr}")
    return r.stdout


def file_item(root: str, item_id: str, title: str, body: str) -> str:
    """Commit the item to main, re-syncing when main moved under the push."""
    sh("git", "config", "user.name", "github-actions[bot]", cwd=root)
    sh("git", "config", "user.email", "41898282+github-actions[bot]@users.noreply.github.com", cwd=root)
    rel = os.path.join("work", PROGRAM, item_id + ".md")
    for attempt in range(1, 5):
        sh("git", "fetch", "-q", "origin", "main", cwd=root)
        sh("git", "checkout", "-q", "--detach", "origin/main", cwd=root)
        if os.path.exists(os.path.join(root, rel)):
            return rel
        sh("python3", "scripts/work.py", "new", item_id, "--kind", "issue", "--title", title,
           "--program", PROGRAM, "--set", "priority=P1", cwd=root)
        with open(os.path.join(root, rel), "a", encoding="utf-8") as fh:
            fh.write("\n" + body)
        sh("python3", "scripts/work.py", "lint", cwd=root)
        sh("git", "add", rel, cwd=root)
        sh("git", "commit", "-q", "-m", f"work: file {item_id} (closure.yml red after merge)", cwd=root)
        if subprocess.run(["git", "push", "-q", "origin", "HEAD:main"], cwd=root).returncode == 0:
            return rel
        print(f"closure-red: push rejected (main moved); retry {attempt}", file=sys.stderr)
    raise SystemExit("closure-red: could not land the item on main after 4 attempts")


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--pr", type=int)
    ap.add_argument("--run-url")
    ap.add_argument("--failures")
    finish = ap.add_mutually_exclusive_group()
    finish.add_argument("--other-red", action="store_true", help="a step other than the test run is red")
    finish.add_argument("--unfinished", action="store_true",
                        help="the job did not finish, so whether another step is red is unknown")
    ap.add_argument("--dry-run", action="store_true", help="say what would be done; write nothing")
    ap.add_argument("--selftest", action="store_true")
    a = ap.parse_args()
    if a.selftest:
        selftest()
        return 0
    if a.pr is None or not a.run_url or not a.failures:
        ap.error("--pr, --run-url and --failures are required")
    root = sh("git", "rev-parse", "--show-toplevel").strip()
    repo = os.environ["GITHUB_REPOSITORY"]
    # The base matters as much as the merge: a PR merged into a staging
    # branch has not put its red on main.
    merged_s, base = sh("gh", "api", f"repos/{repo}/pulls/{a.pr}", "--jq",
                        '"\\(.merged) \\(.base.ref)"').split()
    merged = merged_s == "true"
    text = open(a.failures, encoding="utf-8").read() if os.path.exists(a.failures) else ""
    failing, slow = rows(text)
    kind = case(merged, base, failing, slow, a.other_red, a.unfinished)
    known, named, filing, item = False, {}, False, None
    if kind == "judge":
        sh("git", "fetch", "-q", "origin", "main", cwd=root)
        sh("git", "checkout", "-q", "--detach", "origin/main", cwd=root)
        known, named = verdict(root, failing, a.other_red)
        filing = not known
    item_id = f"main-red-closure-yml-is-red-after-pr-{a.pr}-merged"
    if filing:
        item = f"work/{PROGRAM}/{item_id}.md"
    # The comment goes first, so a filing that fails still leaves the red said.
    comment = comment_text(a.pr, a.run_url, kind, filing, named, item, base)
    if a.dry_run:
        print(f"closure-red: would comment on PR {a.pr}:\n{comment}")
    else:
        sh("gh", "pr", "comment", str(a.pr), "--repo", repo, "--body", comment)
    if filing:
        first = f" ({failing[0][0]} {failing[0][1].rsplit('::', 1)[-1]})" if failing else ""
        title = f"main red: closure.yml is red after PR {a.pr} merged{first}"
        body = item_text(a.pr, a.run_url, failing, a.other_red)
        if a.dry_run:
            print(f"closure-red: would file {item}, titled {title!r}:\n{body}")
        else:
            print(f"closure-red: filed {file_item(root, item_id, title, body)}")
    return 0


def selftest() -> None:
    import tempfile

    text = (
        "FAIL [closure default eps] topo ruled_region::rows::a_known_row\n"
        "    panicked at x\n"
        "FAIL [closure default eps] sweep::all mod_a::a_new_row\n"
        "FAIL [closure default eps] topo ruled_region::rows::a_known_row\n"
        "SLOW [closure default eps] geom::all fit::slow costs 1.2 s (...)\n"
    )
    failing, slow = rows(text)
    assert failing == [("topo", "ruled_region::rows::a_known_row"), ("sweep::all", "mod_a::a_new_row")], failing
    assert slow == [("geom::all", "fit::slow")], slow

    def item(kind: str, status: str, body: str) -> str:
        return f"---\nid: x\nkind: {kind}\nstatus: {status}\n---\n{body}\n"

    with tempfile.TemporaryDirectory() as root:
        os.makedirs(os.path.join(root, "work", "green"))
        for name, text in (
            ("open-row.md", item("issue", "open", "`topo ruled_region::rows::a_known_row` is red")),
            ("closed-row.md", item("issue", "closed", "mod_a::a_new_row was red once")),
            ("longer-row.md", item("issue", "open", "mod_a::a_new_row_two is red")),
            ("log.md", "mod_a::a_new_row is red, a log entry says\n"),
            ("program.md", item("program", "ready", "mod_a::a_new_row")),
        ):
            with open(os.path.join(root, "work", "green", name), "w") as fh:
                fh.write(text)
        known, named = verdict(root, failing, False)
        assert not known, "a test named only by a closed item, a log, a program or a longer name is not known"
        assert named["topo ruled_region::rows::a_known_row"] == ["work/green/open-row.md"], named
        assert named["sweep::all mod_a::a_new_row"] == [], named
        known, _ = verdict(root, failing[:1], False)
        assert known, "every failing test named by an open item is known"
        known, _ = verdict(root, failing[:1], True)
        assert not known, "another red step is never known"
        known, _ = verdict(root, [], False)
        assert not known, "a red with no named test is never known"
    assert "A step other than the test run is red" in item_text(7, "https://run", [], False)
    assert "Read it before merging" in comment_text(7, "u", "open", False, {}, None)

    for merged in (False, True):
        assert case(merged, "main", [], [], False, True) == "unfinished", f"an unfinished run with no FAIL row files nothing (merged={merged})"
        assert case(merged, "main", [], slow, False, True) == "unfinished", "a SLOW row does not make an unfinished run judged"
    assert case(True, "main", failing, [], False, True) == "judge", "an unfinished run with FAIL rows is judged by them"
    assert case(False, "main", failing, [], False, True) == "open", "an unfinished open PR with FAIL rows is told before it merges"
    assert case(True, "main", [], slow, False, False) == "slow_only", slow
    assert case(True, "main", [], slow, True, False) == "judge", "another red step beside SLOW rows is judged"
    assert case(True, "main", [], [], True, False) == "judge", "a merged red with no rows is judged"
    for unf in (False, True):
        assert case(True, "embedgate/gate", failing, [], False, unf) == "off_main", \
            "a merged PR whose base is not main files nothing, even with failing rows"
        assert case(True, "embedgate/gate", [], [], True, unf) == ("unfinished" if unf else "off_main"), \
            "an off-main red with another red step files nothing either"
    assert case(False, "embedgate/gate", failing, [], False, False) == "open", \
        "an open PR into another branch is told before it merges"
    off = comment_text(7, "https://run", "off_main", False, {}, None, "embedgate/gate")
    assert "`embedgate/gate`, not main" in off and "nothing is filed" in off and "https://run" in off, off
    assert "filed as" not in off, off
    unfinished = comment_text(7, "https://run", "unfinished", False, {}, None)
    assert "did not finish" in unfinished and "Re-run it" in unfinished and "https://run" in unfinished, unfinished
    assert "filed as" not in unfinished and "is red on this PR" not in unfinished, unfinished
    print("closure-red selftest OK: FAIL and SLOW rows read once each; known only when no other step is red "
          "and every failing test's whole path is named by an open unit, issue or ruling; a red with no "
          "named test, or another red step, is filed; an open PR is told before it merges; a PR merged "
          "into a branch that is not main files nothing; an unfinished "
          "run with no failing test files nothing and asks for a re-run, and one with failing tests is "
          "judged by them")


if __name__ == "__main__":
    sys.exit(main())
