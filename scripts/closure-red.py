#!/usr/bin/env python3
"""What a red `closure.yml` run does about its PR, called from that run.

    scripts/closure-red.py --pr N --run-url URL --failures FILE [--dry-run]

closure.yml tests the part of a PR's dependent closure the gate does not, so
it can go red after the PR has merged. Then:

- **the PR is still open**: nothing is filed. The red check is on the PR, and
  its author reads it before merging.
- **the PR has merged** and every failing test is named in an open `work/`
  item: the red is a known main red. The PR gets a comment naming the items,
  and nothing is filed.
- **the PR has merged** otherwise: the PR gets a comment, and an issue goes
  on GREEN's slate (`work/green/`), committed to main from the Actions token
  the way work-status.yml commits the board.

FILE is nextest-failures.py's `$RUNNER_TEMP/nextest-failures.txt`; its
`FAIL [<label>] <binary> <test>` lines name the failing tests. A red with no
named test (a build or doc-test failure) is never known, so it is filed.
"""

import argparse
import os
import re
import subprocess
import sys

PROGRAM = "green"
FAIL_RE = re.compile(r"^FAIL \[[^\]]*\] (\S+) (\S+)$")


def failing_tests(text: str) -> list[tuple[str, str]]:
    """`(binary, test)` for every FAIL line, in order, without repeats."""
    out: list[tuple[str, str]] = []
    for line in text.splitlines():
        m = FAIL_RE.match(line.strip())
        if m and (m.group(1), m.group(2)) not in out:
            out.append((m.group(1), m.group(2)))
    return out


def open_items_naming(root: str, test: str) -> list[str]:
    """The open `work/` items whose text names `test`'s last path segment."""
    leaf = test.rsplit("::", 1)[-1]
    hits = []
    for base, _, names in os.walk(os.path.join(root, "work")):
        for name in sorted(names):
            if not name.endswith(".md") or name in ("README.md", "STATUS.md"):
                continue
            path = os.path.join(base, name)
            with open(path, encoding="utf-8") as fh:
                text = fh.read()
            if leaf in text and not re.search(r"^status:\s*closed\s*$", text, re.M):
                hits.append(os.path.relpath(path, root))
    return hits


def verdict(root: str, tests: list[tuple[str, str]]) -> tuple[bool, dict[str, list[str]]]:
    """(known, {test: the open items naming it}). Known only when every
    failing test is named, and there is at least one."""
    named = {f"{b} {t}": open_items_naming(root, t) for b, t in tests}
    return bool(tests) and all(named.values()), named


def item_text(pr: int, run_url: str, tests: list[tuple[str, str]]) -> str:
    lines = [
        f"`closure.yml` went red on PR {pr} after it merged ({run_url}). That",
        "run tests the dependent closure less the crates the PR seeds, outside",
        "`gate ok`, so the gate was green when the PR merged.",
        "",
    ]
    if tests:
        lines.append("Failing tests, none of them named by an open item:")
        lines.append("")
        lines.extend(f"- `{b} {t}`" for b, t in tests)
    else:
        lines.append("No failing test is named: the red is in the build or the doc-tests; read the run.")
    lines += [
        "",
        "Done when: each is green on main, or pinned on a row that owns it, and",
        f"the cause is traced to PR {pr} or to a merge beside it.",
        "",
    ]
    return "\n".join(lines)


def comment_text(pr: int, run_url: str, known: bool, named: dict[str, list[str]], item: str | None) -> str:
    head = f"`closure.yml` is red on this merged PR: {run_url}"
    if known:
        rows = "\n".join(f"- `{t}`: {', '.join(f'`{p}`' for p in ps)}" for t, ps in named.items())
        return f"{head}\n\nEvery failing test is named by an open `work/` item, so nothing new is filed:\n\n{rows}\n"
    return f"{head}\n\nFiled `{item}` on GREEN's slate. If this PR caused the red, the fix is yours.\n"


def sh(*args: str, cwd: str | None = None) -> str:
    return subprocess.run(args, cwd=cwd, check=True, capture_output=True, text=True).stdout


def file_item(root: str, item_id: str, title: str, body: str) -> str:
    """Commit the item to main, re-syncing when main moved under the push."""
    sh("git", "config", "user.name", "github-actions[bot]", cwd=root)
    sh("git", "config", "user.email", "41898282+github-actions[bot]@users.noreply.github.com", cwd=root)
    for attempt in range(1, 5):
        sh("git", "fetch", "-q", "origin", "main", cwd=root)
        sh("git", "reset", "-q", "--hard", "origin/main", cwd=root)
        path = os.path.join(root, "work", PROGRAM, item_id + ".md")
        if os.path.exists(path):
            return os.path.relpath(path, root)
        sh("python3", "scripts/work.py", "new", item_id, "--kind", "issue", "--title", title,
           "--program", PROGRAM, "--set", "priority=P1", cwd=root)
        with open(path, "a", encoding="utf-8") as fh:
            fh.write("\n" + body)
        sh("python3", "scripts/work.py", "lint", cwd=root)
        sh("git", "add", path, cwd=root)
        sh("git", "commit", "-q", "-m", f"work: file {item_id} (closure.yml red after merge)", cwd=root)
        if subprocess.run(["git", "push", "-q", "origin", "HEAD:main"], cwd=root).returncode == 0:
            return os.path.relpath(path, root)
        print(f"closure-red: push rejected (main moved); retry {attempt}", file=sys.stderr)
    raise SystemExit("closure-red: could not land the item on main after 4 attempts")


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--pr", type=int)
    ap.add_argument("--run-url")
    ap.add_argument("--failures")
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
    merged = sh("gh", "api", f"repos/{repo}/pulls/{a.pr}", "--jq", ".merged").strip() == "true"
    if not merged:
        print(f"closure-red: PR {a.pr} has not merged; its red check is its author's to read. Nothing filed.")
        return 0
    text = open(a.failures, encoding="utf-8").read() if os.path.exists(a.failures) else ""
    tests = failing_tests(text)
    sh("git", "fetch", "-q", "origin", "main", cwd=root)
    sh("git", "checkout", "-q", "--detach", "origin/main", cwd=root)
    known, named = verdict(root, tests)
    item = None
    if not known:
        item_id = f"main-red-closure-yml-is-red-after-pr-{a.pr}-merged"
        first = f" ({tests[0][0]} {tests[0][1].rsplit('::', 1)[-1]})" if tests else ""
        title = f"main red: closure.yml is red after PR {a.pr} merged{first}"
        body = item_text(a.pr, a.run_url, tests)
        if a.dry_run:
            print(f"closure-red: would file work/{PROGRAM}/{item_id}.md, titled {title!r}:\n{body}")
            item = f"work/{PROGRAM}/{item_id}.md"
        else:
            item = file_item(root, item_id, title, body)
    comment = comment_text(a.pr, a.run_url, known, named, item)
    if a.dry_run:
        print(f"closure-red: would comment on PR {a.pr}:\n{comment}")
    else:
        sh("gh", "pr", "comment", str(a.pr), "--repo", repo, "--body", comment)
    return 0


def selftest() -> None:
    import tempfile

    text = (
        "FAIL [closure default eps] topo ruled_region::rows::a_known_row\n"
        "    panicked at x\n"
        "FAIL [closure default eps] sweep::all mod_a::a_new_row\n"
        "FAIL [closure default eps] topo ruled_region::rows::a_known_row\n"
    )
    tests = failing_tests(text)
    assert tests == [("topo", "ruled_region::rows::a_known_row"), ("sweep::all", "mod_a::a_new_row")], tests
    with tempfile.TemporaryDirectory() as root:
        os.makedirs(os.path.join(root, "work", "green"))
        with open(os.path.join(root, "work", "green", "open-row.md"), "w") as fh:
            fh.write("---\nstatus: open\n---\n`topo ruled_region::rows::a_known_row` is red\n")
        with open(os.path.join(root, "work", "green", "closed-row.md"), "w") as fh:
            fh.write("---\nstatus: closed\n---\nmod_a::a_new_row was red once\n")
        known, named = verdict(root, tests)
        assert not known, "a test only a closed item names is not known"
        assert named["topo ruled_region::rows::a_known_row"] == ["work/green/open-row.md"], named
        assert named["sweep::all mod_a::a_new_row"] == [], named
        known, _ = verdict(root, tests[:1])
        assert known, "every failing test named by an open item is known"
        known, _ = verdict(root, [])
        assert not known, "a red with no named test is never known"
    body = item_text(7, "https://run", [])
    assert "No failing test is named" in body, body
    print("closure-red selftest OK: FAIL lines read once each; known only when every failing test is named by an open item; a red with no named test is filed")


if __name__ == "__main__":
    sys.exit(main())
