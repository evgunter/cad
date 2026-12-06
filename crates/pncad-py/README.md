# pncad — Python bindings

Python bindings for the `pncad` B-rep CAD kernel: author exact solids,
validate them, measure them, tessellate and cross-check the mesh, export
STEP and STL — headless, from a script.

`pncad` is a **placeholder name** (design question Q9); the crate, the
module and the docs get renamed together when the project is named.
Nothing is published to PyPI.

## Install

With `maturin` in a virtualenv:

```console
$ python3 -m venv .venv && . .venv/bin/activate
$ pip install maturin
$ maturin develop -m crates/pncad-py/Cargo.toml --features extension-module
```

Without `pip` — build the cdylib and stage it, which is what this
repo's own runner does:

```console
$ ./crates/pncad-py/run-python-tests.sh          # builds, stages, runs the tests
$ PYTHONPATH=target/python-stage python3 crates/pncad-py/examples/bracket.py
```

Wheels are abi3 (`py38`), so one wheel per platform serves every CPython
from 3.8. The bindings are f64-only; the kernel's certified interval and
dual-number lanes are not bound.

## A first model

```python
from pncad import Doc, Formula, Node, evaluate, mm, Settle, m

doc = Doc()
profile = doc.insert(
    Node.polygon([
        (Formula.length_in(0, mm), Formula.length_in(0, mm)),
        (Formula.length_in(80, mm), Formula.length_in(0, mm)),
        (Formula.length_in(80, mm), Formula.length_in(40, mm)),
        (Formula.length_in(0, mm), Formula.length_in(40, mm)),
    ])
)
plate = doc.insert(Node.extrude(profile, Formula.length_in(8, mm)))

body = evaluate(doc).value(plate).body()
body.validate()
print(f"{body.mass_properties(Settle.resolution(1e-6 * m).within(4096.0)).met().volume:.3e} m^3")      # 2.560e-05 m^3
```

Rounds and arcs are the PATHS lattice, where each state of the tip is
its own class exposing only its legal continuations:

```python
from pncad import Doc, Formula, Node, Open, Start, evaluate, mm

rounded = (
    Open.at((0 * mm, 0 * mm))
    .line_to((40 * mm, 0 * mm))   # sharp corner here, arriving east
    .toward(0.0, 1.0)             # departure ray: north
    .fillet(6 * mm)               # round where that ray meets the next
    .toward(-1.0, 0.0)            # arrival ray: west
    .to((0 * mm, 30 * mm))        # the authored far vertex
    .line_to(Start)
)
doc = Doc()
plate = doc.insert(Node.extrude(doc.insert(Node.profile(rounded)), Formula.length_in(8, mm)))
assert evaluate(doc).succeeded(plate)
```

The rounded corner is never authored: you give the two rays that would
have met there and the arc is fitted to their virtual intersection,
trimming both. Off-lattice moves — a second director, `.tangent()` on a
point with no incoming leg, a leading `.fillet` — are not methods that
refuse; they are methods that do not exist.

`examples/bracket.py` is the full journey — build, evaluate, validate,
measure, export STEP, and re-import the result to prove it round-trips.

## What you are talking to

Python speaks the kernel's **document layer**, not a second
kernel-bypassing API. You insert nodes describing what to build,
`evaluate` the document, and read typed values out. The document layer
is the single API surface shared with the GUI, macro recording and
headless tests, so a Python script is a recipe that persists, replays
and undoes. `Doc.save()` / `load()` round-trip bit-identically.

Three things to expect, all treated at length in the guide:

- **Typed quantities.** `25 * mm` is a `Length`, not a float. Mixing
  dimensions raises `QuantityOpMismatch` with `op`, `left`, `right`.
- **`evaluate` is total** — it never raises. Every node either has a
  value or has failed; ask with `ev.succeeded(node)`. Reading a failed
  node raises `EvaluationError`, and a node poisoned by an upstream
  failure names the culprit in `through`.
- **The kernel refuses rather than guesses.** Faces whose margin
  decides them on one surface glue; a coincidence the margin cannot
  decide fails loudly, and the refusal carries its own recourse (move
  the geometry, or the tolerance its margin gives). Refusals are
  exceptions carrying attributes, never prose to parse — all of them
  subclass `PncadError`. A refusal's discriminant is one word on one
  attribute, with a single stated exception: `Body.validate*` is the
  one door that reports MANY failures in one raise, so `ValidationError`
  carries `findings`, a sequence of `ValidationFinding`s, one per
  failure. The door's own shape is the whole argument for it; nothing
  else on the surface is shaped that way.
- **Every arm's payload is an attribute**, present on every arm of the
  class and `None` where that arm does not carry one — so `getattr`
  never raises and a caller reads the payload without first branching
  on the discriminant. Each door projects it from ONE exhaustive
  match with no wildcard, so a kernel arm added without a payload
  stops the bindings compiling. Where an arm wraps a refusal of
  another layer, that refusal's own word rides on `inner_variant` and
  its payload stays the inner door's surface. Two doors are still
  tag-plus-prose, each with its reason at the site: `PathError` waits
  on a kernel-side discriminant its tag map currently hand-writes, and
  `StepImportError`'s twenty-one arms are all reachable with their
  entity id and line in the message.

## Where the code behind a door lives

Every door here calls `pncad`, and does nothing else (Ev, PR 5742).
The binding converts arguments, projects refusals into exceptions,
maps tags to words and changes representation. It does not choose a
default, assemble a pose, `Mate` or `Node` beyond what the caller
wrote, apply a convention, or stitch several `pncad` calls into a
gesture. Each of those goes into `pncad`, or the crate beneath it that
owns the concept, as one door that Python, the viewer and a Rust
caller all reach. Where a door is missing, add it there and call it
from here. A default belongs in the kernel's constructor or `Default`,
not in a `#[pyo3(signature = ...)]` value. A docstring teaches the
`pncad` door that holds a convention; it does not teach the convention
in its place.

## Documentation

- `docs/GUIDE.md` — the guide. §1.3 is the Python quickstart, §2.8 the
  canonical journey.
- `docs/guide/fail-loud.md` — the refusal vocabulary, with executed
  Python examples.
- `docs/guide/meshing.md` — what a `Mesh` carries across, and how a
  caller re-derives closure and volume from it.
- `docs/guide/north-star-audit.md` — **what is not bound yet**, gap by
  gap. Read this before assuming a feature exists.
- `pncad.pyi` — the stubs, checked against the compiled module by
  `tests/test_stubs.py` name for name, and by `ty` for signatures in
  `tests/test_ty.py`, where the lattice's illegal states are pinned as
  type errors. The runtime checks live once at the Rust boundary.

## Tests

```console
$ ./crates/pncad-py/run-python-tests.sh [python-binary]
```

Covers the document surface, quantities, stub drift, D9 bit-identical
replay, persistence and STEP round-trips, the mesh door and its STL
exports, plus every Python block in the guide (`tests/test_guide.py`
reads the Markdown directly, so the documentation cannot rot).

The runner is `run_suite.py`, which ci.yml's and nightly.yml's `python
suite` jobs call against the installed wheel. It discovers what
`unittest discover` would and runs it across worker processes
(`--jobs`, one per core by default): a class with a `setUpClass` stays
whole in one worker, and every other test is scheduled on its own. It
then prints the slowest tests, units and modules.

## License

MIT OR Apache-2.0.
