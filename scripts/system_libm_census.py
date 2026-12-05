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

Reads cargo's JSON diagnostics on stdin, from the lint job's

    cargo clippy <scope> --all-targets --all-features --message-format=json \
        -- -D warnings --force-warn clippy::disallowed_methods

and holds THE RULE: no production call, in any workspace crate, outside
the one home (`Real`'s `f64` impl, `crates/geom-core/src/real.rs`, for
`libm`'s trig). There are no pins: the count is zero.

THE ONE EXCEPTION to the trig spelling: a certification file may not
name `Real` (`scripts/gates/certification-doors.sh`, rule REAL), so
there trig at `f64` is `libm`'s directly, the same function. The files
are the ones that gate lists (`CERT_IMPORTERS`), read from it here, so
the two lists cannot drift; std's functions are held there as anywhere.

WHICH CALLS ARE PRODUCTION: as `scripts/conic_centre_census.py` reads
them, a span reported at least twice by a `lib` or `bin` target (the
target as itself and as its test harness), so `#[cfg(test)]` code and
`tests/`, `benches/`, `examples/` are not held. A span the compiler
reports twice from test code alone (a test-only `macro_rules!` expanded
twice) reads as production too: a false red, never a hidden call. A
local run read one such, in a `#[test]` of
`crates/topo/src/clearance.rs`, which is spelled `Real::atan2` for it
(`work/green/conic-census-reads-a-test-macros-double-expansion-as-production.md`).

FIXTURE CODE: a test-support module compiled into a library under its
`test-support` feature is reported twice like production code. It is
told apart by its file: a path naming a module `test_support` or
`test_support_<name>` (this repo's spelling of the modules gated
`cfg(any(test, feature = "test-support"))`), except topo's
`test_support_impl`, which `debug_assertions` compiles into every
profile and is held as library code. Fixture calls are listed, not
held: a pin a fixture's last ulp can move is GREEN's
(`work/green/platform-dependent-test-pins-from-std-transcendentals-in-fixtures.md`).

WHAT IT CANNOT SEE: a dependency's own calls (clippy reads this
workspace's sources only; `nm -u` on the built rlibs reads them); a
call in a macro defined in another crate; code under a `cfg` the lint
job's build does not enable (`not(debug_assertions)`, `not(feature =
..)`, another target); a function the lists do not name (std's
unstable `gamma`, a new method).

`--check` exits 1 on a production call outside the home; `--selftest`
runs the rule on planted diagnostics.
"""
import collections
import json
import pathlib
import re
import sys

HOME = "crates/geom-core/src/real.rs"
CERT_GATE = "scripts/gates/certification-doors.sh"
LINT = "clippy::disallowed_methods"
CALLEE = re.compile(r"`((?:f64|f32|libm)::\w+)`")
FIXTURE = re.compile(r"/test_support(?:_\w+)?(?:\.rs|/)")
FIXTURE_EXCEPT = ("crates/topo/src/test_support_impl.rs",)


def is_fixture(file):
    return bool(FIXTURE.search(file)) and file not in FIXTURE_EXCEPT


def certification_files(path=CERT_GATE):
    """The certification files `certification-doors.sh` lists."""
    text = pathlib.Path(path).read_text()
    block = re.search(r"^CERT_IMPORTERS=\((.*?)^\)", text, re.S | re.M)
    if not block:
        raise SystemExit(f"system_libm_census: no CERT_IMPORTERS list in {path}")
    return {line.strip() for line in block.group(1).splitlines() if line.strip().startswith("crates/")}


def census(lines, cert_files=frozenset()):
    """(production calls `(file, line, col, callee)`, fixture calls,
    crate directories checked) from cargo's JSON lines."""
    seen = collections.Counter()
    crates = set()
    for line in lines:
        line = line.strip()
        if not line.startswith("{"):
            continue
        try:
            msg = json.loads(line)
        except json.JSONDecodeError:
            continue
        manifest = msg.get("manifest_path", "")
        selected = msg.get("reason") == "compiler-artifact" and msg.get("profile", {}).get("test")
        if selected and "/crates/" in manifest:
            crates.add("crates/" + manifest.split("/crates/")[1].split("/")[0] + "/")
        if msg.get("reason") != "compiler-message":
            continue
        diag = msg["message"]
        if (diag.get("code") or {}).get("code") != LINT:
            continue
        callee = CALLEE.search(diag.get("message", ""))
        if not callee:
            continue
        if msg["target"]["kind"][0] not in ("lib", "bin", "rlib", "cdylib", "proc-macro"):
            continue
        for span in diag["spans"]:
            if span["is_primary"]:
                seen[(span["file_name"], span["line_start"], span["column_start"], callee.group(1))] += 1
    production, fixture = [], []
    for at, times in sorted(seen.items()):
        file, _, _, callee = at
        if times < 2 or not file.startswith("crates/"):
            continue
        if callee.startswith("libm::") and (file == HOME or file in cert_files):
            continue
        (fixture if is_fixture(file) else production).append(at)
    return production, fixture, crates


def selftest():
    def message(file, line, callee, kind="lib"):
        return json.dumps({
            "reason": "compiler-message",
            "manifest_path": "/r/crates/geom/Cargo.toml",
            "target": {"kind": [kind]},
            "message": {"code": {"code": LINT}, "message": f"use of a disallowed method `{callee}`", "spans": [
                {"is_primary": True, "file_name": file, "line_start": line, "column_start": 5}]},
        })

    def twice(file, line, callee):
        return [message(file, line, callee)] * 2

    harness = json.dumps({"reason": "compiler-artifact", "manifest_path": "/r/crates/geom/Cargo.toml", "profile": {"test": True}})
    clean = [
        harness,
        *twice(HOME, 3, "libm::sin"),
        message("crates/geom/src/a.rs", 9, "f64::sin"),
        *[message("crates/geom/tests/t.rs", 4, "f64::hypot", "test")] * 2,
        *twice("crates/topo/src/test_support_fixtures.rs", 7, "f64::cos"),
        *twice("crates/sweep/src/test_support/keyed.rs", 7, "f64::tan"),
        *twice("crates/geom/src/a.rs", 11, "geom::Conic::frame"),
    ]
    cases = [
        ("a clean census: the home's libm trig, a test-only call, an integration test's, two fixtures' and another door's", clean, False),
        ("a production f64 trig call", [*clean, *twice("crates/geom/src/a.rs", 40, "f64::sin_cos")], True),
        ("a production hypot", [*clean, *twice("crates/topo/src/b.rs", 1, "f64::hypot")], True),
        ("a production f32 powf", [*clean, *twice("crates/viewer/src/theme.rs", 1, "f32::powf")], True),
        ("libm's trig outside the home", [*clean, *twice("crates/geom/src/a.rs", 2, "libm::atan2")], True),
        ("a std call in the home", [*clean, *twice(HOME, 9, "f64::hypot")], True),
        ("a call in test_support_impl", [*clean, *twice("crates/topo/src/test_support_impl.rs", 1, "f64::ln")], True),
        ("libm's trig in a certification file", [*clean, *twice("crates/geom-brep/src/cert.rs", 4, "libm::atan2")], False),
        ("std's trig in a certification file", [*clean, *twice("crates/geom-brep/src/cert.rs", 5, "f64::atan2")], True),
    ]
    for name, lines, red in cases:
        production, _, _ = census(lines, frozenset({"crates/geom-brep/src/cert.rs"}))
        if bool(production) != red:
            print(f"system_libm_census selftest: {name}: expected {'red' if red else 'green'}", file=sys.stderr)
            return 1
    print("system_libm_census selftest OK: passes the home's libm trig, test-only, integration-test and fixture calls and another door's diagnostic; fires on a production f64 trig call, hypot, f32 powf, libm trig outside the home, a std call in the home, a call in test_support_impl and std's trig in a certification file; passes libm's trig in a certification file")
    return 0


def main(argv):
    if "--selftest" in argv:
        return selftest()
    production, fixture, crates = census(sys.stdin, certification_files())
    if not crates:
        print("system_libm_census: no package in the diagnostics read, so nothing was counted, which is not a pass", file=sys.stderr)
        return 1
    held = [at for at in production if any(at[0].startswith(c) for c in crates)]
    for file, line, col, callee in held:
        print(f"{file}:{line}:{col}: {callee}")
    if held:
        print("ERROR: production code calls the system libm (above), against D9: trig at f64 is geom_core::Real's (`Real::sin(x)`), every other transcendental is the `libm` crate's (`libm::hypot(a, b)`)", file=sys.stderr)
        return 1
    by_file = collections.Counter(at[0] for at in fixture if any(at[0].startswith(c) for c in crates))
    print(f"system_libm_census OK: no production call into the system libm ({len(crates)} crates checked); "
          f"{sum(by_file.values())} in {len(by_file)} test-support fixture files, not held")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
