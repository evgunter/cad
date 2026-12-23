#!/usr/bin/env python3
"""The census of production calls into the system libm, taken by clippy.

D9: the kernel's transcendentals are the pure-Rust `libm` crate's,
because a system libm differs between platforms (and glibc versions) in
the last ulp. std's inexact float functions (`f64::sin`, `f64::hypot`,
`f64::powf`, `f64::ln`, ... and their `f32` twins) call the system's.
`clippy.toml` disallows each of them, by type, so `x.sin()` on an `f64`
is reported and `x.sin()` on a `T: Real` is not; it also disallows
`libm`'s own trig, because trig at `f64` has one spelling,
`geom_core::Real::sin(x)` (whose `f64` impl is `libm`'s).

WHAT IS PRODUCTION: what a build of the library and binary targets
compiles, and nothing else. The census reads cargo's JSON from the lint
job's two library-only passes,

    cargo clippy <scope> --lib --bins --message-format=json \
        -- --force-warn clippy::disallowed_methods
    cargo clippy <scope> --lib --bins --examples --all-features \
        --message-format=json \
        -- -D warnings --force-warn clippy::disallowed_methods

(the second replays the job's every-target pass from cargo's cache, whose
arguments and dev-dependency features it repeats; the examples' own lines
are dropped before they reach here),

and `--scope '<scope>'` names the packages they selected (cargo's JSON
reports a selected package and a dependency alike; only a selected
one's calls are linted, so only its are held).

(the first sees `cfg(not(feature = ..))` code, the second every
feature's, `test-support` fixtures included), and EVERY listed call
either pass reports is red, however often it is reported, whatever file
it is in and whatever attribute sits over it (`--force-warn`). No test
harness is built, so `#[cfg(test)]` code is absent and `cfg(not(test))`
code is present, which is the whole point.

THE RULE: no such call, in any crate under `crates/` the passes
checked, except:
- `libm`'s trig in `<f64 as Real>`'s home, `crates/geom-core/src/real.rs`;
- `libm`'s trig at the sites in `CERTIFICATION_SITES`, exactly: a
  certification file may not name `Real`
  (`scripts/gates/certification-doors.sh`, rule REAL), so there trig at
  `f64` is `libm`'s directly, the same function
  (`real.rs`'s `libm_trig_is_reals_f64_trig` holds the bits equal).
  A count above the table is a new site and red; a count below it is a
  site gone, and red until the table falls.

`--tests FILE` also reads the lint job's `--all-targets --all-features`
JSON and prints how many listed calls are in test code only (reported
there and in neither library pass): not held, a count to watch.

WHAT IT CANNOT SEE: a dependency's own calls (clippy reads this
workspace's sources only; `nm -u` on the built rlibs reads them); a
call in a macro defined in another crate; code under a `cfg` neither
pass enables (`not(debug_assertions)`, a feature combination other than
none and all, another target); a function the list does not name (a
newly stabilised std method, or a `num_traits::Float` method, whose
`std` feature the graph unifies on); crates outside `crates/`
(`interval-transcendentals` is held only by its own job's plain clippy
and its root's deny line, which a scope over a call hides); the viewer
on a run whose scope excludes it (the viewer job's plain clippy, which a
scope hides likewise); and a macro defined in a crate the scoped run did
not select. `scripts/gates/system-libm-calls.sh` says what its pin of
the scopes holds and what it does not.

`--check` exits 1 on a red; `--selftest` drives `main()` over planted
diagnostics, the cases in `SELFTEST`.
"""
import collections
import json
import os
import re
import sys
import tempfile

HOME = "crates/geom-core/src/real.rs"
LINT = "clippy::disallowed_methods"
CALLEE = re.compile(r"`((?:f64|f32|libm)::\w+)`")
LIB_KINDS = ("lib", "bin", "rlib", "cdylib", "proc-macro")
# `libm`'s trig in a certification file, per (file, function): the
# sites that exist, held exactly.
CERTIFICATION_SITES = {
    ("crates/geom-brep/src/pcurve_cache/speed.rs", "libm::sin"): 1,
    ("crates/geom-brep/src/pcurve_cache/speed.rs", "libm::cos"): 1,
    ("crates/geom-brep/src/pcurve_cache/speed.rs", "libm::atan2"): 1,
    ("crates/step-import/src/on_built.rs", "libm::sin"): 1,
    ("crates/step-import/src/on_built.rs", "libm::cos"): 1,
    ("crates/step-import/src/recognize_curve.rs", "libm::sin"): 1,
}


def scope_crates(scope, root="."):
    """The crate directories a cargo scope selects: `--workspace` with its
    `--exclude`s, or its `-p`s (a package's name is its directory's here;
    `system-libm-calls.sh` holds that)."""
    words = scope.split()
    if "--workspace" in words:
        excluded = {words[i + 1] for i, w in enumerate(words[:-1]) if w == "--exclude"}
        return {f"crates/{d}/" for d in sorted(os.listdir(os.path.join(root, "crates")))
                if os.path.isfile(os.path.join(root, "crates", d, "Cargo.toml")) and d not in excluded}
    return {f"crates/{words[i + 1]}/" for i, w in enumerate(words[:-1]) if w == "-p"}


def read(lines):
    """(spans `(file, line, col, callee)` reported by a library or binary
    target, crate directories built) from cargo's JSON lines."""
    spans, crates = set(), set()
    for line in lines:
        line = line.strip()
        if not line.startswith("{"):
            continue
        try:
            msg = json.loads(line)
        except json.JSONDecodeError:
            continue
        manifest = msg.get("manifest_path", "")
        kind = (msg.get("target") or {}).get("kind", [""])[0]
        if msg.get("reason") == "compiler-artifact" and kind in LIB_KINDS and "/crates/" in manifest:
            crates.add("crates/" + manifest.split("/crates/")[1].split("/")[0] + "/")
        if msg.get("reason") != "compiler-message" or kind not in LIB_KINDS:
            continue
        diag = msg["message"]
        if (diag.get("code") or {}).get("code") != LINT:
            continue
        callee = CALLEE.search(diag.get("message", ""))
        if not callee:
            continue
        for span in diag["spans"]:
            if span["is_primary"] and span["file_name"].startswith("crates/"):
                spans.add((span["file_name"], span["line_start"], span["column_start"], callee.group(1)))
    return spans, crates


def verdict(spans, crates):
    """The lines that say what is red, of the crates `crates` checked."""
    out = []
    cert = collections.Counter()
    for file, line, col, callee in sorted(spans):
        if callee.startswith("libm::") and file == HOME:
            continue
        if (file, callee) in CERTIFICATION_SITES:
            cert[(file, callee)] += 1
            continue
        out.append(f"{file}:{line}:{col}: {callee}")
    for key, want in sorted(CERTIFICATION_SITES.items()):
        if not any(key[0].startswith(c) for c in crates):
            continue
        got = cert[key]
        if got != want:
            out.append(f"{key[0]}: {got} {key[1]} call(s), CERTIFICATION_SITES holds {want}"
                       + (" (a new site: spell it through Real, or argue the table up)" if got > want
                          else " (a site went away: lower the table)"))
    return out


def main(argv, stdin):
    if "--selftest" in argv:
        return selftest()
    if "--scope" not in argv:
        print("system_libm_census: --scope '<the cargo scope the passes ran with>' is required", file=sys.stderr)
        return 1
    spans, built = read(stdin)
    crates = scope_crates(argv[argv.index("--scope") + 1]) & built
    if not crates:
        print("system_libm_census: no library target of the scope in the diagnostics read, so nothing was counted, which is not a pass", file=sys.stderr)
        return 1
    held = {s for s in spans if any(s[0].startswith(c) for c in crates)}
    bad = verdict(held, crates)
    if "--tests" in argv:
        with open(argv[argv.index("--tests") + 1]) as f:
            every, _ = read(f)
        test_only = {s[:3] for s in every} - {s[:3] for s in spans}
        print(f"system_libm_census: {len(test_only)} listed call(s) in test code only, not held")
    for line in bad:
        print(line)
    if bad:
        print("ERROR: production code calls the system libm (above), against D9: trig at f64 is geom_core::Real's (`Real::sin(x)`), every other transcendental is the `libm` crate's (`libm::hypot(a, b)`)", file=sys.stderr)
        return 1
    print(f"system_libm_census OK: no production call into the system libm in {len(crates)} crates' library and binary targets, "
          f"and libm's trig at its home and at the {sum(CERTIFICATION_SITES.values())} certification sites")
    return 0


def _message(file, line, callee, kind="lib"):
    return json.dumps({
        "reason": "compiler-message",
        "manifest_path": "/r/" + "/".join(file.split("/")[:2]) + "/Cargo.toml",
        "target": {"kind": [kind]},
        "message": {"code": {"code": LINT}, "message": f"use of a disallowed method `{callee}`", "spans": [
            {"is_primary": True, "file_name": file, "line_start": line, "column_start": 5}]},
    })


def _artifact(crate, kind="lib"):
    return json.dumps({"reason": "compiler-artifact", "manifest_path": f"/r/crates/{crate}/Cargo.toml",
                       "target": {"kind": [kind]}, "profile": {"test": False}})


_CERT = [_message(f, 10 + i, c) for (f, c), n in CERTIFICATION_SITES.items() for i in range(n)]
_CLEAN = [
    _artifact("geom-core"), _artifact("geom-brep"), _artifact("step-import"), _artifact("stl"),
    _message(HOME, 3, "libm::sin"),
    *_CERT,
    _message("crates/geom/src/a.rs", 11, "geom::Conic::frame"),
]
# (name, extra lines, red?, `--tests` lines or None). Every case runs
# `main()` on a real temporary input, the way the lint job does.
SELFTEST = [
    ("a clean census: the home's libm trig, the certification sites, another door's diagnostic", [], False, None),
    ("no library target in the input", None, True, None),
    ("a cfg(not(test)) call, reported once by the library pass", [_message("crates/stl/src/lib.rs", 40, "f64::sin")], True, None),
    ("an ungated module named test_support_plant", [_message("crates/stl/src/test_support_plant.rs", 2, "f64::tan")], True, None),
    ("a call in a test-support fixture compiled under the feature", [_message("crates/stl/src/test_support.rs", 7, "f64::cos")], True, None),
    ("an ungated hypot", [_message("crates/stl/src/lib.rs", 9, "f64::hypot")], True, None),
    ("a call under #[allow(clippy::disallowed_methods)] (force-warn reports it)", [_message("crates/stl/src/lib.rs", 12, "f64::atan2")], True, None),
    ("an f32 powf", [_message("crates/stl/src/lib.rs", 13, "f32::powf")], True, None),
    ("libm's trig outside the home and the table", [_message("crates/stl/src/lib.rs", 14, "libm::atan2")], True, None),
    ("a std call in the home", [_message(HOME, 99, "f64::hypot")], True, None),
    ("a new libm trig site in a certification file", [_message("crates/step-import/src/recognize_curve.rs", 500, "libm::sin")], True, None),
    ("a certification site gone", "drop-cert", True, None),
    ("a binary target's call", [_message("crates/stl/src/main.rs", 3, "f64::exp", "bin")], True, None),
    ("test-only calls are counted, not held", [], False, [_message("crates/stl/src/lib.rs", 70, "f64::sin")]),
    ("a scoped run that did not select the certification files", "scoped", False, None),
    ("a call in a crate the scope did not select", "unselected", False, None),
]


def selftest():
    with tempfile.TemporaryDirectory() as tmp:
        for name, extra, red, tests in SELFTEST:
            scope = "-p geom-core -p geom-brep -p step-import -p stl"
            if extra == "scoped":
                scope, lines = "-p stl", [_artifact("stl"), _artifact("step-import")]
            elif extra == "unselected":
                scope, lines = "-p stl", [_artifact("stl"), _artifact("geom"), _message("crates/geom/src/a.rs", 4, "f64::sin")]
            elif extra is None:
                lines = [_message("crates/stl/src/lib.rs", 1, "f64::sin")]
            elif extra == "drop-cert":
                lines = [line for line in _CLEAN if line != _CERT[-1]]
            else:
                lines = _CLEAN + extra
            argv = ["--check", "--scope", scope]
            if tests is not None:
                path = os.path.join(tmp, "tests.json")
                with open(path, "w") as f:
                    f.write("\n".join(_CLEAN + tests) + "\n")
                argv += ["--tests", path]
            path = os.path.join(tmp, "lib.json")
            with open(path, "w") as f:
                f.write("\n".join(lines) + "\n")
            saved = sys.stdout, sys.stderr
            sys.stdout = sys.stderr = open(os.devnull, "w")
            try:
                with open(path) as f:
                    rc = main(argv, f)
            finally:
                sys.stdout.close()
                sys.stdout, sys.stderr = saved
            if (rc != 0) != red:
                print(f"system_libm_census selftest: {name}: expected {'red' if red else 'green'}, main() returned {rc}", file=sys.stderr)
                return 1
    print(f"system_libm_census selftest OK: {len(SELFTEST)} cases through main(): "
          + "; ".join(f"{'red' if red else 'green'} on {name}" for name, _, red, _ in SELFTEST))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:], sys.stdin))
