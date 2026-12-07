"""How stale does a windowed workspace cache get? For main's first-parent history over N days,
sample times t every 30 min; the cache was built at the last window boundary W(t) (window H hours,
plus a build lag of LAG seconds, default 1800). Report, per crate, the fraction of samples where
that crate's src (or anything it depends on) changed between W(t) and t: those libs rebuild.
usage (repo root): [LAG=900] python3 staleness.py <days> <window-hours>..."""
import json
import os
import subprocess
import sys

days = int(sys.argv[1])
windows = [float(x) for x in sys.argv[2:]]
lag = int(os.environ.get("LAG", "1800"))
log = subprocess.run(["git", "log", "--first-parent", "origin/main", f"--since={days} days ago",
                      "--format=@%ct", "--name-only"], capture_output=True, text=True, check=True).stdout
commits = []
cur = None
for line in log.splitlines():
    if line.startswith("@"):
        cur = [int(line[1:]), set()]
        commits.append(cur)
    elif line.strip() and cur:
        p = line.strip()
        if p.startswith("crates/") and (p.split("/")[2:3] == ["src"] or p.endswith("/Cargo.toml")):
            cur[1].add(p.split("/")[1])
        elif p in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml") or p.startswith((".cargo/", "interval-transcendentals/")):
            cur[1].add("*ROOT*")
commits.sort()
md = json.loads(subprocess.run(["cargo", "metadata", "--format-version", "1"],
                               capture_output=True, text=True, check=True).stdout)
names = {p["id"]: p["name"] for p in md["packages"]}
ws = {p["name"] for p in md["packages"] if p["source"] is None}
deps = {
    names[n["id"]]: [names[d["pkg"]] for d in n["deps"]
                     if any(k["kind"] is None for k in d["dep_kinds"]) and names[d["pkg"]] in ws]
    for n in md["resolve"]["nodes"]
}
closure: dict[str, set[str]] = {}


def down(c: str) -> set[str]:
    if c not in closure:
        s = {c}
        for d in deps.get(c, []):
            s |= down(d)
        closure[c] = s
    return closure[c]


crates = ["quantity", "geom-core", "bvh", "geom", "profile", "geom-brep", "topo", "sweep", "mesh", "verbs", "editor-core"]
t0, t1 = commits[0][0], commits[-1][0]
print(f"{len(commits)} first-parent commits over {(t1 - t0) / 86400:.1f} days")
for hours in windows:
    window = int(hours * 3600)
    stale = dict.fromkeys(crates, 0)
    n = 0
    t = t0 + window + lag
    while t < t1:
        built = ((t - lag) // window) * window  # the cache reflects main at the window boundary
        changed = set()
        for ct, ch in commits:
            if built < ct <= t:
                changed |= ch
        for c in crates:
            if "*ROOT*" in changed or changed & down(c):
                stale[c] += 1
        n += 1
        t += 1800
    print(f"window {hours:>4}h: fraction of PR start times whose cached lib must rebuild: "
          + ", ".join(f"{c} {stale[c] / n:.0%}" for c in crates))
