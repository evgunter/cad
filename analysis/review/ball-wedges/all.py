#!/usr/bin/env python3
"""Every probe scene on two builds, and what the head loses.

    python3 all.py <head-stage> <base-stage> [--jobs N] [--timeout S] [--out DIR] [module ...]

A stage is a directory that holds a built `pncad.so`. Each scene runs in a
process of its own. Exit 1 where a scene that the base builds is lost: refused,
crashed, timed out, invalid, not watertight, of another volume, or (`n1`, every
member order) built in fewer orders. Scenes that time out on the base are listed,
since nothing was compared there.
"""
import argparse, collections, concurrent.futures as cf, json, os, pathlib, subprocess, sys

HERE = pathlib.Path(__file__).resolve().parent
MODULES = "s1 s2 s3 s4 s5 s6 s7 s8 s10 n1 n2 n3 n4 n5 n7 n8".split()
RUN = ('import sys,json;sys.path.insert(0,".");M=__import__(sys.argv[1]);'
       'print("@@"+json.dumps(M.scenes[sys.argv[2]]()))')
LIST = 'import sys;sys.path.insert(0,".");print("\\n".join(__import__(sys.argv[1]).scenes))'


def python(stage, *args, timeout=None):
    env = dict(os.environ, STAGE=str(stage), PYTHONDONTWRITEBYTECODE="1")
    return subprocess.run([sys.executable, "-c", *args], cwd=HERE, env=env,
                          capture_output=True, text=True, timeout=timeout)


def scene(stage, module, name, timeout):
    try:
        p = python(stage, RUN, module, name, timeout=timeout)
    except subprocess.TimeoutExpired:
        return {"ERR": "TIMEOUT"}
    for line in p.stdout.splitlines():
        if line.startswith("@@"):
            return json.loads(line[2:])
    return {"ERR": "CRASH " + (p.stderr.strip().splitlines() or ["?"])[-1][:400]}


def loss(h, b):
    """Why `h` is less than what the base built, or None."""
    if "ERR" in b or b.get("built") == 0:
        return None
    if "ERR" in h:
        return h["ERR"]
    if "built" in b:
        return f"{h['built']} orders of {h['n']} build, {b['built']} on the base" if h["built"] < b["built"] else None
    if "empty" in b or "empty" in h:
        return None if h.keys() == b.keys() else "one side is empty and the other is not"
    if h["ok"] is not True and b["ok"] is True:
        return f"invalid: {h['ok']}"
    if not h["wt"] and b["wt"]:
        return "the mesh is not watertight"
    v, w = float(h["v"]), float(b["v"])
    return f"volume {v} against {w}" if abs(v - w) > 2e-6 * max(1.0, abs(w)) else None


def main():
    a = argparse.ArgumentParser()
    a.add_argument("head", type=pathlib.Path)
    a.add_argument("base", type=pathlib.Path)
    a.add_argument("modules", nargs="*", default=[])
    a.add_argument("--jobs", type=int, default=os.cpu_count())
    a.add_argument("--timeout", type=int, default=150)
    a.add_argument("--out", type=pathlib.Path)
    a = a.parse_args()
    stages = {"head": a.head.resolve(), "base": a.base.resolve()}
    for s in stages.values():
        if not (s / "pncad.so").exists():
            sys.exit(f"no pncad.so in {s}")
    work = []
    for m in a.modules or MODULES:
        p = python(stages["head"], LIST, m)
        if p.returncode or not p.stdout.split():
            sys.exit(f"{m} lists no scene: {p.stderr[-400:]}")
        work += [(m, n) for n in p.stdout.split()]
    got = {}
    with cf.ThreadPoolExecutor(a.jobs) as pool:
        jobs = {pool.submit(scene, s, m, n, a.timeout): (m, n, w) for m, n in work for w, s in stages.items()}
        for i, f in enumerate(cf.as_completed(jobs), 1):
            got[jobs[f]] = f.result()
            if i % 100 == 0:
                print(f"  {i} of {len(jobs)} runs", flush=True)
    count, lost, unread, orders = collections.Counter(), [], [], []
    for m, n in work:
        h, b = got[m, n, "head"], got[m, n, "base"]
        built = lambda r: "ERR" not in r and r.get("built") != 0
        why = loss(h, b)
        count["LOST" if why else "both" if built(h) and built(b) else "gained" if built(h) else "neither"] += 1
        if why:
            lost.append(f"LOST {m} {n}: {why[:300]}")
        if b.get("ERR") == "TIMEOUT":
            unread.append(f"{m} {n}")
        if h.get("ORDER_NAMES") or h.get("ORDER_PLACES"):
            orders.append(f"{m} {n}")
    if a.out:
        a.out.mkdir(parents=True, exist_ok=True)
        for w in stages:
            (a.out / f"{w}.json").write_text(json.dumps({f"{m} {n}": got[m, n, w] for m, n in work}, indent=1))
    print(*lost, sep="\n")
    print("timed out on the base, not compared:", unread or "none")
    print("named by member order on the head (reported, not a loss):", orders or "none")
    print(len(work), "scenes:", dict(count))
    sys.exit(bool(lost))


if __name__ == "__main__":
    main()
