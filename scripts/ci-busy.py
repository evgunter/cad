#!/usr/bin/env python3
"""CI's mode, `normal`, `mindful` or `busy`: the switch, and what says to move it;
and the alarm on how long a pull request's gate takes.

    scripts/ci-busy.py status [--stdin]        print the mode, of this checkout's
                                               closure.yml or of one on stdin
    scripts/ci-busy.py busy | mindful | normal set it in this checkout, to be committed
    scripts/ci-busy.py queue [--hours H]       PR CI's wait for a runner (default 2 h)
    scripts/ci-busy.py demand [--hours H] [--until T]
                                               the runners asked for, and what nobody
                                               holding back would have asked for (24 h)
    scripts/ci-busy.py nightly                 the nightly's alarm on a mode left on
    scripts/ci-busy.py latency --limit M [--hours H]
                                               red if the PR runs that did work took
                                               more than M minutes at the median (24 h)
    scripts/ci-busy.py --selftest

What programs do in each mode is in `docs/prompts/ci-and-merging.md`, "Runners".
Of the workflows only `closure.yml` reads it: in busy mode it runs nothing.
The switch is one word in the `if:` of its test job, because GitHub decides
that `if:` before the job has a runner: a file of its own could only be read
by a job that had already waited for one. A `pull_request` run takes
the workflow from the PR's merge with its base, so a flip on main reaches
every run created after it, with no merge of main into the branch. A run
created before the flip reads main's word again once it has a runner, and
stands down in seconds if that is `busy`.

A job's wait is from its creation, when the jobs it needs are done, to its
start on a runner. A job still waiting, or cancelled while it waited, counts
with the time it had waited so far.

`demand` counts the runs created each hour and prices each at the mean
runner-minutes of its workflow and event, from a sample that takes most of its
runs from those that took longest and weights them back. A workflow with few
runs is read whole, and its jobs counted in the hours they ran: a nightly runs
for six. Added back are the gates that draft PRs skipped and the `closure`
runs that were skipped or stood down, each at the mean of those that ran. It
cannot see a change verified locally instead of on CI, and reads low by those.
`merge-ref.yml` is left out (nearly half of all runs, and 2 runner-hours a day),
and so is a workflow that this checkout does not have.

`latency` reads the runs of `ci.yml` that ended green or red, from creation to
their last update, the wait for runners included. A draft PR's run does nothing
and ends in a minute; `ci.yml`'s `run-name` marks it, and it is left out. A run
that a push cancelled is left out too, so the median reads a little low. A PR
that changes only docs runs only `lint`, so a day of many such PRs reads low as
well.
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

REPO = os.environ.get("GITHUB_REPOSITORY", "evgunter/cad")
WORKFLOW = pathlib.Path(__file__).resolve().parent.parent / ".github/workflows/closure.yml"
GATE = WORKFLOW.with_name("ci.yml")
# How GATE names a draft's run: the words before the pull request's title.
DRAFT_NAME_RE = re.compile(r"^run-name: .*\.draft && format\('([^'{]+)\{0\}', ", re.M)
WORDS = ("normal", "mindful", "busy")
SWITCH_RE = re.compile(rf"^(    if: .*&& ')({'|'.join(WORDS)})(' != 'busy')$", re.M)

# With nine jobs in ten on a runner inside this many minutes, nothing queues.
# While anything does, a mode stays on. p90 and not the median, so that one bad
# evening in an otherwise quiet day still counts as a queue.
NO_QUEUE_P90_MIN = 2
# Runs read, evenly spaced over the window: one API call each, and an Actions
# token has 1,000 an hour for the whole repository.
SAMPLE = 120
# The same for `demand`, by workflow and event: the most runs read of each.
DEMAND_SAMPLE = {("ci.yml", "pull_request"): 90, ("probe.yml", "workflow_dispatch"): 40,
                 ("closure.yml", "pull_request"): 30}
DEMAND_SAMPLE_OTHER = 8
# Of a sample, LONG_READ is read from the LONG_RUNS of the runs that took
# longest, since a few long runs hold most of the runner time. Replayed with 100
# different samples of each of the 24 h to 13:02Z and to 19:54Z on 2026-12-23,
# the total wanted had a standard deviation of 12% and 9%.
LONG_RUNS = 0.3
LONG_READ = 0.7
# Hours read before the window, for the jobs still running when it opens.
LOOKBACK_H = 3
BUSIEST_H = 3
RUNNERS = 40
# The most runners wanted at which they still keep up. On 2026-12-23, 34 in use
# had almost no wait, and 38 had a median rising to 15 minutes.
KEEPS_UP = 34
# The step of closure.yml that runs only when the job stood down.
STOOD_DOWN_STEP = "stood down: CI is in busy mode"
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


def queued(waits: list[float]) -> bool:
    """Whether PR jobs queued at all, at the minute that `summary` prints."""
    return bool(waits) and round(p90(waits)) > NO_QUEUE_P90_MIN


def busy_verdict(waits: list[float]) -> tuple[int, str]:
    """The nightly's exit code and line in busy mode, from a day's waits."""
    if not waits:
        return 1, "CI is in busy mode and no PR CI job ran in the last day: go to mindful"
    line = f"CI is in busy mode; {summary(waits)}"
    if not queued(waits):
        return 1, f"{line}. That is no queue (p90 of {NO_QUEUE_P90_MIN} min or less): go to mindful"
    return 0, f"{line}. Closure tests are not running on PRs"


def mindful_verdict(asked: float, wanted: float, read_waits) -> tuple[int, str]:
    """The same in mindful mode, from the day's demand and, only where the
    runners would have kept up with that, its waits."""
    line = f"CI is in mindful mode; {demand_summary(asked, wanted)}"
    if round(wanted) > KEEPS_UP:
        return 0, f"{line}. The runners keep up with {KEEPS_UP}"
    line += f". The runners keep up with that ({KEEPS_UP} or fewer)"
    if queued(waits := read_waits()):
        return 0, f"{line}, but {summary(waits)}: stay while anything queues"
    return 1, f"{line} and nothing queued: go to normal"


def summary(waits: list[float]) -> str:
    return (f"PR CI jobs waited a median of {statistics.median(waits):.0f} min for a runner, "
            f"p90 {p90(waits):.0f} min (n={len(waits)})")


def demand_summary(asked: float, wanted: float, hours: int = 24) -> str:
    return (f"the busiest {min(hours, BUSIEST_H)} h of {hours} asked for {asked:.0f} of the "
            f"{RUNNERS} runners, and would have asked for about {wanted:.0f} with nobody holding back")


def api(path: str) -> dict:
    out = subprocess.run(["gh", "api", path], check=True, capture_output=True, text=True)
    return json.loads(out.stdout)


def jobs_of(run: int) -> list[dict]:
    return api(f"repos/{REPO}/actions/runs/{run}/jobs?per_page=100")["jobs"]


def measured_waits(hours: float) -> list[float]:
    now = dt.datetime.now(dt.timezone.utc)
    since = (now - dt.timedelta(hours=hours)).strftime("%Y-%m-%dT%H:%M:%SZ")
    runs: list[int] = []
    page = 1
    while batch := api(f"repos/{REPO}/actions/workflows/ci.yml/runs?event=pull_request"
                       f"&created=%3E%3D{since}&per_page=100&page={page}")["workflow_runs"]:
        runs += [r["id"] for r in batch if r["conclusion"] != "skipped"]
        page += 1
    step = max(1, -(-len(runs) // SAMPLE))

    with concurrent.futures.ThreadPoolExecutor(8) as pool:
        read = [j for js in pool.map(jobs_of, runs[::step]) for j in js]
    waits = (wait_minutes(j, now) for j in read)
    return [w for w in waits if w is not None]


def held_back(job: dict) -> bool:
    """Whether `job` shows that its run did not do its work: a draft PR's gate
    skips `lint`, which every other PR runs, and a closure run stood down."""
    if job["name"].startswith("lint"):
        return job["conclusion"] == "skipped"
    return any(s["name"] == STOOD_DOWN_STEP and s["conclusion"] == "success"
               for s in job.get("steps") or [])


def hours_held(job: dict, start: dt.datetime, now: dt.datetime) -> tuple[float, float] | None:
    """When `job` held a runner, in hours since `start`, or None if it never did."""
    if not job.get("runner_id"):
        return None
    end = when(job["completed_at"]) if job.get("completed_at") else now
    return tuple((t - start).total_seconds() / 3600 for t in (when(job["started_at"]), end))


def mean(weighted: list[tuple[float, float]]) -> float:
    """The mean of `(weight, value)` pairs, 0 if there are none."""
    total = sum(w for w, _ in weighted)
    return sum(w * v for w, v in weighted) / total if total else 0.0


def evenly(items: list, n: int) -> list:
    return [items[int((i + 0.5) * len(items) / n)] for i in range(n)] if len(items) > n else items


def sample(runs: list[dict], n: int) -> list[tuple[float, dict]]:
    """At most `n` of `runs`, each with the number of runs that it stands for."""
    if len(runs) <= n:
        return [(1, r) for r in runs]
    by_length = sorted(runs, key=lambda r: when(r["run_started_at"]) - when(r["updated_at"]))
    cut = round(LONG_RUNS * len(runs))
    long = evenly(by_length[:cut], round(LONG_READ * n))
    rest = evenly(by_length[cut:], n - len(long))
    return ([(cut / len(long), r) for r in long]
            + [((len(runs) - cut) / len(rest), r) for r in rest])


def hourly_demand(runs: list[dict], read_jobs, start: dt.datetime, hours: int,
                  now: dt.datetime) -> tuple[list[float], list[float]]:
    """Runners asked for, and held back, in each of the `hours` from `start`.

    `read_jobs` takes a list of run ids to the list of their jobs."""
    asked, held = [0.0] * hours, [0.0] * hours
    groups: dict[tuple[str, str], list[dict]] = {}
    for run in runs:
        groups.setdefault((run["path"].rsplit("/", 1)[-1], run["event"]), []).append(run)
    for (workflow, event), group in groups.items():
        ran = [r for r in group if r["conclusion"] != "skipped"]
        few = len(ran) <= (n := DEMAND_SAMPLE.get((workflow, event), DEMAND_SAMPLE_OTHER))
        read = sample(ran if few else [r for r in ran if r["status"] == "completed"], n)
        price, worked = [], []
        for (weight, _), jobs in zip(read, read_jobs([r["id"] for _, r in read]), strict=True):
            spans = [s for j in jobs if (s := hours_held(j, start, now))]
            price.append((weight, sum(b - a for a, b in spans)))
            if event != "pull_request" or not any(map(held_back, jobs)):
                worked.append(price[-1])
            if few:
                for h in range(hours):
                    asked[h] += sum(max(0.0, min(b, h + 1) - max(a, h)) for a, b in spans)
        share_held = 1 - sum(w for w, _ in worked) / sum(w for w, _ in price) if price else 0.0
        for run in group:
            h = int((when(run["created_at"]) - start).total_seconds() // 3600)
            if run["conclusion"] != "skipped":
                asked[h] += 0 if few else mean(price)
                held[h] += share_held * mean(worked)
            elif workflow == "closure.yml":
                held[h] += mean(worked)
    return asked, held


def busiest(asked: list[float], held: list[float]) -> tuple[int, float, float]:
    """The busiest hours by what was wanted: the first, and the mean asked and wanted."""
    n = min(BUSIEST_H, len(asked))
    first = max(range(len(asked) - n + 1), key=lambda h: sum(asked[h:h + n]) + sum(held[h:h + n]))
    used = sum(asked[first:first + n]) / n
    return first, used, used + sum(held[first:first + n]) / n


def listed(workflow: str, start: dt.datetime, end: dt.datetime) -> list[dict]:
    """The workflow's runs created from `start` up to `end`. A query shows at most 1,000."""
    last = end - dt.timedelta(seconds=1)
    path = (f"repos/{REPO}/actions/workflows/{workflow}/runs?per_page=100"
            f"&created={start:%Y-%m-%dT%H:%M:%SZ}..{last:%Y-%m-%dT%H:%M:%SZ}")
    first = api(path)
    if first["total_count"] > 1000:
        middle = (start + (end - start) / 2).replace(microsecond=0)
        return listed(workflow, start, middle) + listed(workflow, middle, end)
    pages = -(-first["total_count"] // 100)
    return first["workflow_runs"] + [r for p in range(2, pages + 1)
                                     for r in api(f"{path}&page={p}")["workflow_runs"]]


def measured_demand(hours: int, until: dt.datetime) -> tuple[dt.datetime, float, float]:
    """When the busiest hours began, and the runners they asked for and wanted."""
    until = until.replace(microsecond=0)
    start = until - dt.timedelta(hours=hours + LOOKBACK_H)
    workflows = [f.name for f in WORKFLOW.parent.glob("*.yml") if f.name != "merge-ref.yml"]
    with concurrent.futures.ThreadPoolExecutor(8) as pool:
        runs = [r for rs in pool.map(lambda w: listed(w, start, until), workflows) for r in rs]
        asked, held = hourly_demand(runs, lambda ids: pool.map(jobs_of, ids), start,
                                    hours + LOOKBACK_H, dt.datetime.now(dt.timezone.utc))
    first, used, wanted = busiest(asked[LOOKBACK_H:], held[LOOKBACK_H:])
    return start + dt.timedelta(hours=LOOKBACK_H + first), used, wanted


def draft_name(text: str) -> str:
    found = DRAFT_NAME_RE.findall(text)
    if len(found) != 1:
        raise SystemExit(f"ci-busy: {GATE.name}'s run-name no longer marks a draft's run")
    return found[0]


def latency_verdict(runs: list[dict], draft: str, limit: float, hours: float) -> tuple[int, str]:
    """The alarm's exit code and line, from every run of GATE in the window."""
    ended = [r for r in runs if r["event"] == "pull_request"
             and r["conclusion"] in ("success", "failure")]
    worked = [(when(r["updated_at"]) - when(r["created_at"])).total_seconds() / 60
              for r in ended if not r["display_title"].startswith(draft)]
    empty = len(ended) - len(worked)
    if not worked:
        return 0, f"no PR run did any work in the last {hours:g} h ({empty} drafts' runs left out)"
    line = (f"PR runs that did work took {statistics.median(worked):.1f} min at the median, "
            f"p90 {p90(worked):.1f}, over the last {hours:g} h (n={len(worked)}, "
            f"{empty} drafts' runs left out); the limit is {limit:g}")
    return int(statistics.median(worked) > limit), line


def latency(hours: float, limit: float) -> int:
    now = dt.datetime.now(dt.timezone.utc)
    runs = listed(GATE.name, now - dt.timedelta(hours=hours), now)
    code, line = latency_verdict(runs, draft_name(GATE.read_text()), limit, hours)
    print(f"::{'error' if code else 'notice'} title=PR CI latency::{line}")
    if path := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(path, "a") as f:
            f.write(line + "\n")
    return code


def selftest() -> None:
    normal = "    if: github.event.pull_request.draft != true && 'normal' != 'busy'\n"
    busy = with_mode(normal, "busy")
    for word in WORDS:
        assert mode(with_mode(busy, word)) == word
        shown = subprocess.run([sys.executable, __file__, "status", "--stdin"], check=True,
                               input=with_mode(busy, word), capture_output=True, text=True)
        assert shown.stdout == f"{word}\n"
    assert with_mode(busy, "normal") == normal
    for broken in ("    if: true\n", normal + normal):
        try:
            mode(broken)
        except SystemExit:
            continue
        raise AssertionError(f"read a mode off {broken!r}")
    mode(WORKFLOW.read_text())
    assert f"name: '{STOOD_DOWN_STEP}'" in WORKFLOW.read_text()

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

    assert busy_verdict([])[0] == 1
    assert busy_verdict([1.0] * 100)[0] == 1
    # A bad evening in a quiet day: the median is light and the mode is earned.
    assert busy_verdict([1.0] * 80 + [45.0] * 20)[0] == 0
    assert busy_verdict([0.0] * 80 + [4.0] * 20)[0] == 0
    assert mindful_verdict(20, KEEPS_UP, lambda: [1.0] * 100)[0] == 1
    assert mindful_verdict(20, KEEPS_UP, lambda: [])[0] == 1
    assert mindful_verdict(20, KEEPS_UP, lambda: [0.0] * 80 + [4.0] * 20)[0] == 0
    assert mindful_verdict(20, KEEPS_UP + 1, lambda: [])[0] == 0

    selftest_demand()
    selftest_latency()
    print("ci-busy selftest OK")


def selftest_latency() -> None:
    draft = draft_name(GATE.read_text())
    try:
        draft_name("run-name: ${{ github.event.pull_request.title }}\n")
    except SystemExit:
        pass
    else:
        raise AssertionError("read a draft's mark off a run-name without one")

    def run(minutes: int, title: str = "A title", **more) -> dict:
        return {"event": "pull_request", "conclusion": "success", "display_title": title,
                "created_at": "2026-01-01T00:00:00Z",
                "updated_at": f"2026-01-01T00:{minutes:02}:00Z"} | more

    worked = [run(10), run(30, conclusion="failure"), run(50)]
    others = [run(1, draft + "A title")] * 9 + [
        run(2, conclusion="cancelled"), run(2, conclusion=None), run(2, event="push")]
    code, line = latency_verdict(worked + others, draft, 20, 24)
    assert code == 1 and "took 30.0 min" in line and "(n=3, 9 drafts'" in line
    assert latency_verdict(worked + others, draft, 30, 24)[0] == 0
    assert latency_verdict(others, draft, 20, 24)[0] == 0


def selftest_demand() -> None:
    start = when("2026-01-01T00:00:00Z")

    def at(hour: float) -> str:
        return f"{start + dt.timedelta(hours=hour):%Y-%m-%dT%H:%M:%SZ}"

    def run(ident: int, workflow: str, hour: float, conclusion: str = "success") -> dict:
        return {"id": ident, "path": f".github/workflows/{workflow}", "event": "pull_request",
                "created_at": at(hour), "conclusion": conclusion, "status": "completed"}

    def job(name: str, begin: float, end: float, **more) -> dict:
        return {"name": name, "conclusion": "success", "runner_id": 7,
                "started_at": at(begin), "completed_at": at(end)} | more

    def measured(runs: list[dict], jobs: dict[int, list[dict]]) -> list[list[float]]:
        got = hourly_demand(runs, lambda ids: [jobs[i] for i in ids], start, 4, when(at(4)))
        return [[round(v, 6) for v in hours] for hours in got]

    # Read whole: a job counts in the hours it ran, and one with no runner not at all.
    unfinished = job("late", 3.5, 0, completed_at=None)
    waiting = job("waited", 0, 4, runner_id=None)
    assert measured([run(1, "nightly.yml", 0)], {1: [job("a", 0.5, 2.25), unfinished, waiting]}) \
        == [[0.5, 1, 0.25, 0.5], [0] * 4]
    # A draft's gate is added back at the mean of the gates that ran. A docs-only
    # PR runs `lint`, so it is one of those, and a `closed` event's run is neither.
    gates = [run(1, "ci.yml", 0), run(2, "ci.yml", 0), run(3, "ci.yml", 1),
             run(4, "ci.yml", 2, "skipped")]
    gate_jobs = {1: [job("lint (fmt)", 0, 0.5), job("test", 0, 1)],
                 2: [job("lint (fmt)", 0, 0.5)],
                 3: [job("lint (fmt)", 1, 1, conclusion="skipped", runner_id=0)]}
    asked, held = measured(gates, gate_jobs)
    assert asked == [2, 0, 0, 0]
    assert sum(held) == 1 and held[2:] == [0, 0]
    # A closure run that was skipped, or that stood down, at the mean of those that ran.
    step = {"name": STOOD_DOWN_STEP, "conclusion": "success"}
    stood_down = job("closure tests", 1, 1, steps=[step])
    tested = job("closure tests", 0, 0.5, steps=[step | {"conclusion": "skipped"}])
    closures = [run(1, "closure.yml", 0), run(2, "closure.yml", 1),
                run(3, "closure.yml", 3, "skipped")]
    asked, held = measured(closures, {1: [tested], 2: [stood_down]})
    assert asked == [0.5, 0, 0, 0] and held == [0.25, 0.25, 0, 0.5]
    # More runs than are read: each at the weighted mean, in the hour it was created.
    # The sample is mostly the 30 long ones, and the mean is still that of all 100.
    many = [run(i, "work-status.yml", i % 4) | {"run_started_at": at(0),
                                                "updated_at": at(2 if i < 30 else 0.2)}
            for i in range(100)]
    read = sample(many, 10)
    assert sorted(w for w, _ in read) == [30 / 7] * 7 + [70 / 3] * 3
    assert [r["id"] < 30 for _, r in read] == [True] * 7 + [False] * 3
    assert sample(many, 100) == [(1, r) for r in many]
    asked, held = measured(many, {i: [job("a", 0, 1 if i < 30 else 0.1)] for i in range(100)})
    assert asked == [25 * 0.37] * 4 and held == [0] * 4
    # Drafts are short, so the share of them is weighted too.
    drafts = [r | {"path": ".github/workflows/ci.yml"} for r in many * 2]
    lint = {True: job("lint", 0, 1), False: job("lint", 0, 0, conclusion="skipped", runner_id=0)}
    asked, held = measured(drafts, {i: [lint[i < 30]] for i in range(100)})
    assert asked == [15] * 4 and held == [35] * 4

    assert evenly([1, 2, 3], 5) == [1, 2, 3] and evenly(list(range(9)), 3) == [1, 4, 7]
    assert busiest([9, 0, 0, 4, 4, 4], [0, 0, 0, 0, 0, 3]) == (3, 4, 5)
    assert busiest([2], [1]) == (0, 2, 3)


def nightly(word: str) -> int:
    if word == "busy":
        code, line = busy_verdict(measured_waits(24))
    elif word == "mindful":
        code, line = mindful_verdict(*measured_demand(24, dt.datetime.now(dt.timezone.utc))[1:],
                                     lambda: measured_waits(24))
    else:
        code, line = 0, "CI is in normal mode"
    level = "error" if code else "notice" if word == "normal" else "warning"
    print(f"::{level} title=CI mode::{line}")
    if path := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(path, "a") as f:
            f.write(line + "\n")
    return code


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("command", nargs="?",
                    choices=["status", *WORDS, "queue", "demand", "nightly", "latency"])
    ap.add_argument("--hours", type=float,
                    help="queue: default 2; demand: whole hours, default 24; latency: default 24")
    ap.add_argument("--limit", type=float, help="latency: the median, in minutes, to be red over")
    ap.add_argument("--until", type=when, default=dt.datetime.now(dt.timezone.utc),
                    help="demand: the window's end, as 2026-01-31T06:00:00Z (default now)")
    ap.add_argument("--stdin", action="store_true", help="status: read closure.yml from stdin")
    ap.add_argument("--selftest", action="store_true")
    args = ap.parse_args()
    if args.selftest:
        selftest()
        return 0
    if args.command is None:
        ap.error("a command, or --selftest")
    if args.command == "latency":
        if args.limit is None:
            ap.error("latency needs --limit")
        return latency(args.hours or 24, args.limit)
    if args.command == "status":
        print(mode(sys.stdin.read() if args.stdin else WORKFLOW.read_text()))
    elif args.command in WORDS:
        WORKFLOW.write_text(with_mode(WORKFLOW.read_text(), args.command))
        print(f"CI's mode is {args.command} in this checkout; it takes effect once merged to main")
    elif args.command == "queue":
        hours = args.hours or 2
        waits = measured_waits(hours)
        print(f"last {hours:g} h: " + (summary(waits) if waits else "no PR CI job ran"))
    elif args.command == "demand":
        hours = max(1, round(args.hours or 24))
        first, asked, wanted = measured_demand(hours, args.until)
        print(f"{hours} h to {args.until:%Y-%m-%dT%H:%MZ}: {demand_summary(asked, wanted, hours)} "
              f"(from {first:%H:%MZ}). The runners keep up with {KEEPS_UP}")
    else:
        return nightly(mode(WORKFLOW.read_text()))
    return 0


if __name__ == "__main__":
    sys.exit(main())
