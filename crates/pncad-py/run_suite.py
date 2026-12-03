"""Run the Python suite across worker processes.

    python run_suite.py [--jobs N] [--durations K] [TESTS_DIR]

Discovery is `unittest discover` over TESTS_DIR (start and top-level
directory alike), so the set of tests is the one a serial
`python -m unittest discover` runs. The unit of work is a TestCase
class with a `setUpClass` or `tearDownClass` (or in a module with a
`setUpModule`), whose tests run in order in one worker so the fixture
runs once as it does serially; every other test is a unit of its own.
Workers are spawned, not forked, and take the next unit as they free
up. A unit that fails, or runs 10 s or more, is reported as it ends.

Each test's output is buffered and shown only with its failure. The
log ends the way unittest's does, with `Ran N tests in Xs` and `OK` or
`FAILED (...)`, and the exit status is non-zero on any failure, on a
discovery error, on a worker that dies, and on a run of zero tests.
Skipped tests count as run, as in unittest, and are listed with their
reasons.
"""

import argparse
import concurrent.futures
import contextlib
import io
import multiprocessing
import os
import sys
import time
import unittest


def _flatten(suite):
    for item in suite:
        if isinstance(item, unittest.TestSuite):
            yield from _flatten(item)
        else:
            yield item


def _discover(top):
    loader = unittest.TestLoader()
    suite = loader.discover(start_dir=top, top_level_dir=top)
    units = {}
    for test in _flatten(suite):
        cls = type(test)
        name = f"{cls.__module__}.{cls.__qualname__}"
        if not _has_shared_fixture(cls):
            name = test.id()
        units.setdefault(name, []).append(test.id())
    return loader.errors, units


def _has_shared_fixture(cls):
    """Whether a test's class or module sets up state its tests share."""
    base = unittest.TestCase
    if any(getattr(cls, hook).__func__ is not getattr(base, hook).__func__ for hook in ("setUpClass", "tearDownClass")):
        return True
    module = sys.modules[cls.__module__]
    return hasattr(module, "setUpModule") or hasattr(module, "tearDownModule")


def _init_worker(top):
    sys.path.insert(0, top)


def _run_unit(name, ids):
    stream = io.StringIO()
    suite = unittest.TestLoader().loadTestsFromNames(ids)
    runner = unittest.TextTestRunner(stream=stream, verbosity=0, buffer=True)
    start = time.perf_counter()
    # A failing test's buffered output is in its report; this drops the
    # copy unittest also echoes to the worker's own stdout and stderr.
    with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
        result = runner.run(suite)
    elapsed = time.perf_counter() - start
    reports = [
        (kind, str(test), text)
        for kind, rows in (("FAIL", result.failures), ("ERROR", result.errors))
        for test, text in rows
    ]
    reports += [("UNEXPECTED SUCCESS", str(test), "") for test in result.unexpectedSuccesses]
    return {
        "name": name,
        "run": result.testsRun,
        "skipped": [(str(test), reason) for test, reason in result.skipped],
        "expected_failures": len(result.expectedFailures),
        "reports": reports,
        "elapsed": elapsed,
        "durations": list(result.collectedDurations),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("tests_dir", nargs="?", default=os.path.join(os.path.dirname(os.path.abspath(__file__)), "tests"))
    parser.add_argument("--jobs", type=int, default=os.cpu_count())
    parser.add_argument("--durations", type=int, default=25, help="print the K slowest tests, units and modules")
    args = parser.parse_args()
    top = os.path.abspath(args.tests_dir)

    sys.path.insert(0, top)
    errors, units = _discover(top)
    if errors:
        for error in errors:
            print(error, file=sys.stderr)
        print(f"FAILED: {len(errors)} module(s) did not import", file=sys.stderr)
        return 1
    total = sum(len(ids) for ids in units.values())
    print(f"{total} tests in {len(units)} units over {args.jobs} workers", flush=True)

    start = time.perf_counter()
    results = []
    # The biggest units go first so a long one does not start last.
    order = sorted(units, key=lambda name: -len(units[name]))
    context = multiprocessing.get_context("spawn")
    with concurrent.futures.ProcessPoolExecutor(args.jobs, mp_context=context, initializer=_init_worker, initargs=(top,)) as pool:
        pending = {pool.submit(_run_unit, name, units[name]): name for name in order}
        try:
            for future in concurrent.futures.as_completed(pending):
                outcome = future.result()
                results.append(outcome)
                if outcome["reports"] or outcome["elapsed"] >= 10:
                    mark = "FAIL" if outcome["reports"] else "ok  "
                    print(f"{mark} {outcome['name']} ({outcome['run']} tests, {outcome['elapsed']:.1f}s)", flush=True)
        except concurrent.futures.process.BrokenProcessPool:
            done = {outcome["name"] for outcome in results}
            lost = sorted(set(pending.values()) - done)
            print(f"FAILED: a worker process died; {len(lost)} unit(s) did not finish:", file=sys.stderr)
            for name in lost:
                print(f"  {name}", file=sys.stderr)
            return 1
    wall = time.perf_counter() - start

    reports = [report for outcome in results for report in outcome["reports"]]
    for kind, test, text in reports:
        print("=" * 70)
        print(f"{kind}: {test}")
        print("-" * 70)
        print(text)

    if args.durations:
        durations = sorted((d for outcome in results for d in outcome["durations"]), key=lambda d: -d[1])
        print(f"\nSlowest {args.durations} tests:")
        for test, seconds in durations[: args.durations]:
            print(f"  {seconds:8.2f}s  {test}")
        print(f"\nSlowest {args.durations} units (class fixtures included):")
        for outcome in sorted(results, key=lambda o: -o["elapsed"])[: args.durations]:
            print(f"  {outcome['elapsed']:8.2f}s  {outcome['name']} ({outcome['run']} tests)")
        modules = {}
        for outcome in results:
            module = outcome["name"].split(".", 1)[0]
            modules[module] = modules.get(module, 0.0) + outcome["elapsed"]
        print("\nModules by time:")
        for module, seconds in sorted(modules.items(), key=lambda m: -m[1]):
            print(f"  {seconds:8.2f}s  {module}")

    skips = [skip for outcome in results for skip in outcome["skipped"]]
    if skips:
        print(f"\nSkipped {len(skips)}:")
        for test, reason in sorted(skips):
            print(f"  {test}: {reason}")
    run = sum(outcome["run"] for outcome in results)
    print("-" * 70)
    print(f"Ran {run} tests in {wall:.3f}s")
    failures = sum(1 for kind, _, _ in reports if kind == "FAIL")
    errs = sum(1 for kind, _, _ in reports if kind == "ERROR")
    unexpected = sum(1 for kind, _, _ in reports if kind == "UNEXPECTED SUCCESS")
    skipped = len(skips)
    expected = sum(outcome["expected_failures"] for outcome in results)
    extras = [f"{label}={n}" for label, n in (("skipped", skipped), ("expected failures", expected)) if n]
    if reports:
        counts = [f"{label}={n}" for label, n in (("failures", failures), ("errors", errs), ("unexpected successes", unexpected)) if n]
        print(f"FAILED ({', '.join(counts + extras)})")
        return 1
    if run != total:
        print(f"FAILED: discovered {total} tests but ran {run}")
        return 1
    if run == 0:
        print("FAILED: no tests ran")
        return 1
    print("OK" + (f" ({', '.join(extras)})" if extras else ""))
    return 0


if __name__ == "__main__":
    sys.exit(main())
