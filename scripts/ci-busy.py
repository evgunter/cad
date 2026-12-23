#!/usr/bin/env python3
"""CI's busy mode: the switch, and how long PR CI has been waiting for runners.

    scripts/ci-busy.py status            print the mode
    scripts/ci-busy.py on | off          set it in this checkout, to be committed
    scripts/ci-busy.py queue [--hours H] PR CI's wait for a runner (default 2 h)
    scripts/ci-busy.py nightly           the nightly's alarm on a mode left on
    scripts/ci-busy.py --selftest

In busy mode `closure.yml` runs nothing, and programs work as
`memories/orchestration-model.md`'s "Busy mode" says. The switch is one word
in the `if:` of closure.yml's test job, because GitHub decides that `if:`
before the job has a runner: a file of its own could only be read by a job
that had already waited for one. A `pull_request` run takes the workflow from
the PR's merge with its base, so a flip on main reaches every run created
after it, with no merge of main into the branch.

A job's wait is from its creation, when the jobs it needs are done, to its
start on a runner. A job still waiting, or cancelled while it waited, counts
with the time it had waited so far.

If busy mode is oscillating (turned on again soon after it was turned off),
consider an intermediate mode: work/ciw/an-intermediate-ci-mode-if-busy-mode-oscillates.md.
"""

import argparse
import concurrent.futures
import datetime as dt
import json
import os
import pathlib
import re
import statistics
import subprocess
import sys

WORKFLOW = pathlib.Path(__file__).resolve().parent.parent / ".github/workflows/closure.yml"
SWITCH_RE = re.compile(r"^(    if: .*&& ')(normal|busy)(' != 'busy')$", re.M)
WORDS = {"on": "busy", "off": "normal"}
OSCILLATING = ("if it keeps being turned on and off, consider an intermediate mode: "
               "work/ciw/an-intermediate-ci-mode-if-busy-mode-oscillates.md")

# The nightly's bar: with nine jobs in ten on a runner inside this many
# minutes over the last day, nothing was queueing and the mode is only
# costing coverage. p90 and not the median, so that one bad evening in an
# otherwise quiet day still counts as a queue.
LIGHT_P90_MIN = 10
# Runs read, evenly spaced over the window: one API call each, and an Actions
# token has 1,000 an hour for the whole repository.
SAMPLE = 120
CANCEL_ARTEFACT_S = 10


def mode(text: str) -> str:
    found = SWITCH_RE.findall(text)
    if len(found) != 1:
        raise SystemExit(f"ci-busy: expected one switch in {WORKFLOW.name}, found {len(found)}")
    return found[0][1]


def with_mode(text: str, word: str) -> str:
    mode(text)
    return SWITCH_RE.sub(rf"\g<1>{word}\g<3>", text)


def when(stamp: str) -> dt.datetime:
    return dt.datetime.fromisoformat(stamp.replace("Z", "+00:00"))


def wait_minutes(job: dict, now: dt.datetime) -> float | None:
    """Minutes `job` waited for a runner, or None if it never asked for one."""
    if job.get("conclusion") == "skipped":
        return None
    created = when(job["created_at"])
    if job.get("runner_id"):
        end = when(job["started_at"])
    elif job.get("completed_at"):
        end = when(job["completed_at"])
        # Cancelling a run creates the jobs it had not reached yet, already
        # cancelled. They never waited, and they outnumber the ones that did.
        if (end - created).total_seconds() < CANCEL_ARTEFACT_S:
            return None
    else:
        end = now
    return max(0.0, (end - created).total_seconds() / 60)


def p90(waits: list[float]) -> float:
    return sorted(waits)[min(len(waits) - 1, int(0.9 * len(waits)))]


def verdict(word: str, waits: list[float]) -> tuple[int, str]:
    """The nightly's exit code and line, for a mode and a day's waits."""
    if word != "busy":
        return 0, "busy mode is off"
    if not waits:
        return 1, "busy mode is on and no PR CI job ran in the last day: turn it off"
    line = f"busy mode is on; {summary(waits)}"
    if p90(waits) < LIGHT_P90_MIN:
        return 1, f"{line}. That is no queue (p90 under {LIGHT_P90_MIN} min): turn it off"
    return 0, f"{line}. Closure tests are not running on PRs"


def summary(waits: list[float]) -> str:
    return (f"PR CI jobs waited a median of {statistics.median(waits):.0f} min for a runner, "
            f"p90 {p90(waits):.0f} min (n={len(waits)})")


def api(path: str) -> dict:
    out = subprocess.run(["gh", "api", path], check=True, capture_output=True, text=True)
    return json.loads(out.stdout)


def measured_waits(hours: float) -> list[float]:
    repo = os.environ.get("GITHUB_REPOSITORY", "evgunter/cad")
    now = dt.datetime.now(dt.timezone.utc)
    since = (now - dt.timedelta(hours=hours)).strftime("%Y-%m-%dT%H:%M:%SZ")
    runs: list[int] = []
    page = 1
    while batch := api(f"repos/{repo}/actions/workflows/ci.yml/runs?event=pull_request"
                       f"&created=%3E%3D{since}&per_page=100&page={page}")["workflow_runs"]:
        runs += [r["id"] for r in batch if r["conclusion"] != "skipped"]
        page += 1
    step = max(1, -(-len(runs) // SAMPLE))

    def jobs(run: int) -> list[dict]:
        return api(f"repos/{repo}/actions/runs/{run}/jobs?per_page=100")["jobs"]

    with concurrent.futures.ThreadPoolExecutor(8) as pool:
        read = [j for js in pool.map(jobs, runs[::step]) for j in js]
    waits = (wait_minutes(j, now) for j in read)
    return [w for w in waits if w is not None]


def selftest() -> None:
    normal = "    if: github.event.pull_request.draft != true && 'normal' != 'busy'\n"
    busy = with_mode(normal, "busy")
    assert mode(normal) == "normal" and mode(busy) == "busy"
    assert with_mode(busy, "normal") == normal
    for broken in ("    if: true\n", normal + normal):
        try:
            mode(broken)
        except SystemExit:
            continue
        raise AssertionError(f"read a mode off {broken!r}")
    mode(WORKFLOW.read_text())

    now = when("2026-01-01T01:00:00Z")
    job = {"created_at": "2026-01-01T00:00:00Z", "started_at": "2026-01-01T00:20:00Z",
           "completed_at": "2026-01-01T00:50:00Z", "conclusion": "success", "runner_id": 7}
    assert wait_minutes(job, now) == 20
    assert wait_minutes(job | {"runner_id": None, "conclusion": "cancelled"}, now) == 50
    never = job | {"runner_id": 0, "conclusion": "cancelled", "completed_at": job["created_at"]}
    assert wait_minutes(never, now) is None
    waiting = job | {"runner_id": None, "conclusion": None, "completed_at": None}
    assert wait_minutes(waiting, now) == 60
    assert wait_minutes(job | {"conclusion": "skipped"}, now) is None

    assert verdict("normal", [])[0] == 0
    assert verdict("busy", [])[0] == 1
    assert verdict("busy", [1.0] * 100)[0] == 1
    # A bad evening in a quiet day: the median is light and the mode is earned.
    assert verdict("busy", [1.0] * 80 + [45.0] * 20)[0] == 0
    print("ci-busy selftest OK")


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("command", nargs="?", choices=["status", "on", "off", "queue", "nightly"])
    ap.add_argument("--hours", type=float, default=2)
    ap.add_argument("--selftest", action="store_true")
    args = ap.parse_args()
    if args.selftest:
        selftest()
        return 0
    if args.command is None:
        ap.error("a command, or --selftest")
    text = WORKFLOW.read_text()
    if args.command == "status":
        print(mode(text))
    elif args.command in WORDS:
        WORKFLOW.write_text(with_mode(text, WORDS[args.command]))
        print(f"busy mode is {args.command} in this checkout; it takes effect once merged to main")
        print(OSCILLATING)
    elif args.command == "queue":
        waits = measured_waits(args.hours)
        print(f"last {args.hours:g} h: " + (summary(waits) if waits else "no PR CI job ran"))
    else:
        word = mode(text)
        code, line = verdict(word, measured_waits(24) if word == "busy" else [])
        level = "error" if code else "warning" if word == "busy" else "notice"
        print(f"::{level} title=CI busy mode::{line}")
        if path := os.environ.get("GITHUB_STEP_SUMMARY"):
            with open(path, "a") as f:
                f.write(line + "\n")
        return code
    return 0


if __name__ == "__main__":
    sys.exit(main())
