#!/usr/bin/env bash
# any-first-mutant.sh — every pin an `// any-climb: pin — <test>` marker
# names (`scripts/gates/any-climb-pins.sh`) goes RED under the
# first-refusal mutant. The nightly runs it
# (`.github/workflows/nightly.yml`, job `any-first-mutant`); by hand, run
# it from the repository root.
#
# THE RULE. A pin for an `Answering::Any` ladder is a test that reads the
# production function with a reading kept ahead of an answer, red under a
# first-refusal loop. The gate checks that each pin names a test; only
# running it under that loop checks that it reaches the answer past a
# kept rung. So this builds with `--cfg any_first_mutant`, under which
# `geom_core::ladder::climb_evidence` refuses an `Any` ladder at its first
# kept rung (as `climb_agreeing` and `climb_differing` do), runs every
# marked pin with the mutant restricted to the functions its markers sit
# in (the plan, `<pin>=<file>:<lo>-<hi>,…`; the climb's caller read through
# `#[track_caller]`, the running test through its thread's name), and fails on
# each one that passes (it does not pin its site; a pin red only for another
# site it passes through stays green here) or that no package ran (it names no
# test). A control run of the same pins without the mutant comes first, and a
# pin red there fails too: a red with another cause (a main red) says nothing
# about the mutant.
#
# One build serves both runs: the plan is a file that the test binaries read
# when they start, and with an empty one the mutant fires nowhere, which is the
# control. The build goes to its own target dir
# (`${CARGO_TARGET_DIR:-target}/any-first-mutant`), so it does not
# rebuild the plain one. Slow tests a pin names run too
# (`--run-ignored all`, `--ignore-default-filter`).
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

# The pins, and the package of the crate each is declared in.
plan=$(python3 - <<'PY'
import glob, re, sys, tomllib
# Each `// any-climb: pin — <test>` marker under `crates/*/src`, with the
# `fn` it sits in (the nearest `fn` line above it, the function the
# ladder runs in).
MARK = re.compile(r"(^|[^/`])//[ \t]+any-climb:[ \t]*pin[ \t]+—[ \t]*([A-Za-z_0-9]+)")
FN = re.compile(r"^(\s*)(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?(?:async\s+)?fn\s+([A-Za-z_0-9]+)")
marked = []
for p in sorted(glob.glob("crates/*/src/**/*.rs", recursive=True)):
    with open(p, errors="replace") as fh:
        name = None
        for l in fh:
            f = FN.match(l)
            if f:
                name = f.group(2)
            m = MARK.search(l)
            if m and name:
                marked.append((p, name, m.group(2)))
pins = list(dict.fromkeys(pin for _, _, pin in marked))
declared = re.compile(r"\bfn\s+([A-Za-z_0-9]+)\b")
packages = set()
for p in glob.glob("crates/*/**/*.rs", recursive=True):
    with open(p, errors="replace") as fh:
        if not set(pins).isdisjoint(declared.findall(fh.read())):
            with open("/".join(p.split("/")[:2]) + "/Cargo.toml", "rb") as m:
                packages.add(tomllib.load(m)["package"]["name"])
# Each pin's sites: the line range of every function a marker naming it
# sits in, `<file>:<lo>-<hi>`, comma-separated (the plan). A
# range runs from the `fn` line to the next item at its indentation or
# shallower (a fn, a `mod`, an attribute, an `impl` or a type), so the last
# fn before a test module does not take the module in.
END = re.compile(r"^(\s*)(?:#\[|(?:pub(?:\([^)]*\))?\s+)?(?:mod|impl|struct|enum|trait|type|const|static)\b)")
sites = {}
for path, name, pin in sorted(set(marked)):
    src = open(path, errors="replace").read().split("\n")
    for i, l in enumerate(src):
        m = FN.match(l)
        if not m or m.group(2) != name:
            continue
        indent, hi = len(m.group(1)), len(src)
        for j in range(i + 1, len(src)):
            n = FN.match(src[j]) or END.match(src[j])
            if n and len(n.group(1)) <= indent:
                hi = j
                break
        sites.setdefault(pin, []).append(f"{path}:{i + 1}-{hi}")
print(" ".join(sorted(packages)))
print(" ".join(pins))
print(" ".join(f"{pin}={','.join(sites.get(pin, []))}" for pin in pins))
PY
)
packages=$(sed -n 1p <<<"$plan")
pins=$(sed -n 2p <<<"$plan")
sites=$(sed -n 3p <<<"$plan")
if [ -z "$pins" ]; then
  echo "any-first-mutant: no // any-climb: pin marker names a pin under crates/*/src" >&2
  exit 1
fi
args=()
for p in $packages; do args+=(-p "$p"); done
filter=$(tr ' ' '|' <<<"$pins")

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# The binaries know the plan's path (`geom_core::ladder` compiles
# `AFM_PLAN_FILE` in), so it is the same from one call to the next.
mkdir -p "${CARGO_TARGET_DIR:-target}/any-first-mutant"
target=$(cd "${CARGO_TARGET_DIR:-target}/any-first-mutant" && pwd)
export CARGO_TARGET_DIR="$target" AFM_PLAN_FILE="$target/plan"
export RUSTFLAGS="${RUSTFLAGS:-} --cfg any_first_mutant"
: > "$AFM_PLAN_FILE"
cargo nextest run --no-run --tests "${args[@]}" --profile ci
run() { # run NAME: every pin; its log and junit report to $work/NAME.*
  local name=$1 report=target/nextest/ci/junit.xml # nextest's store, under the workspace root
  rm -f "$report"
  set +e
  cargo nextest run --tests "${args[@]}" --profile ci --no-fail-fast \
    --run-ignored all --ignore-default-filter \
    --success-output never --failure-output never \
    -E "test(/::($filter)\$/)" >"$work/$name.log" 2>&1
  set -e
  cp "$report" "$work/$name.xml" 2>/dev/null || true
}
# The control: every pin, with a plan that names none. A pin red without the
# mutant is red for some other reason (a main red), so its red under the mutant
# says nothing about the mutant; it fails here instead.
run control
# The mutant, with each pin's own marked sites, so a pin fires it only there,
# and one red only for another site it passes through stays green and fails.
printf '%s' "${sites// /;}" > "$AFM_PLAN_FILE"
run mutant

python3 - "$work" $pins <<'PY'
import os, sys, xml.etree.ElementTree as ET
work, pins = sys.argv[1], sys.argv[2:]
def outcomes(what):
    """{test leaf: {"PASS" | "FAIL"}} from the run's junit report."""
    report = os.path.join(work, f"{what}.xml")
    if not os.path.exists(report):
        print(open(os.path.join(work, f"{what}.log"), errors="replace").read()[-4000:])
        print(f"any-first-mutant: the {what} run wrote no junit report (the build failed?)", file=sys.stderr)
        sys.exit(1)
    ran = {}
    for case in ET.parse(report).getroot().iter("testcase"):
        red = case.find("failure") is not None or case.find("error") is not None
        ran.setdefault(case.get("name").rsplit("::", 1)[-1], set()).add("FAIL" if red else "PASS")
    return ran
control = outcomes("control")
mutant = outcomes("mutant")
bad = []
for pin in pins:
    plain, mutated = control.get(pin), mutant.get(pin)
    if not plain or not mutated:
        bad.append(f"{pin}: no package ran it (a pin must name a test)")
    elif plain != {"PASS"}:
        bad.append(f"{pin}: red without the mutant, so its red under it pins nothing; fix it first")
    elif "PASS" in mutated:
        bad.append(f"{pin}: green under the first-refusal mutant, so it does not reach the answer past a kept rung")
if bad:
    print("\n".join(bad))
    print(f"any-first-mutant: {len(bad)} of {len(pins)} pins do not pin (above)", file=sys.stderr)
    sys.exit(1)
print(f"any-first-mutant OK: all {len(pins)} pins are green plain and red under the first-refusal mutant")
PY
