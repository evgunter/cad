# pncad — Python bindings

The same kernel as the Rust library, from a Python script: build exact
solids, check them, measure them, mesh them, and export STEP and STL.

`pncad` is a placeholder until the project has a name (Q9). It is not on
PyPI.

## Install

With `maturin` in a virtualenv:

```console
$ python3 -m venv .venv && . .venv/bin/activate
$ pip install maturin
$ maturin develop -m crates/pncad-py/Cargo.toml --features extension-module
```

Without `pip`, the test runner builds the module and leaves it where
Python can import it:

```console
$ ./crates/pncad-py/run-python-tests.sh          # builds, stages, runs the tests
$ PYTHONPATH=target/python-stage python3 crates/pncad-py/examples/bracket.py
```

One wheel for each platform serves CPython 3.8 and later. The bindings
compute in `f64`, and do not offer the kernel's other scalars.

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

An outline with rounds or arcs is written as a path. Each state of the
path is a class that has only the steps allowed next:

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

You never write where the rounded corner is. You give the two directions
that would have met there, and the arc is fitted between them. A step
that makes no sense, such as a fillet at the very start, is a method
that does not exist.

`examples/bracket.py` goes all the way: it builds a part, checks and
measures it, exports it as STEP, and reads the file back.

## What you are talking to

**Python writes the same document as the GUI.** You insert nodes that
say what to build, `evaluate` the document, and read the results. So a
script's model can be saved, reopened, edited and undone like any other.
The rule for this layer is Ev's (PR 5742, 2026-10-26): "the python
facade should never have code that's not just calling the rust facade".
So a Python door writes no default value that the kernel owns. A test,
`signature_defaults::no_door_defaults_a_value_the_kernel_owns`, checks
that. *Not yet*: four doors of the store still write one
(`work/pydoor/python-write-doors-default-missing-the-kernel-requires.md`).

The guide says more of each of these:

- **Quantities have units.** `25 * mm` is a `Length`. Mixing dimensions
  raises `QuantityOpMismatch`.
- **`evaluate` never raises because a node failed.** Ask
  `ev.succeeded(node)`. Reading a node that failed raises
  `EvaluationError`, and `through` names the earlier node that caused
  it. A node that ran out of allowed work says so on `capped`, and
  `evaluate(doc, work_factor=...)` allows more. What the answers
  needed of it is `ev.needed_work_factor()`.
- **A refusal is an exception with attributes**, so you never parse its
  message. Each is a `PncadError`. Most name the refusal in one word on
  one attribute, usually `variant`, `reason` or `kind`. `Body.validate`
  and its kin can report several failures at once, so a
  `ValidationError` carries a list, `findings`, with one entry for each.
- **The payload is on attributes too**, and each is `None` where the
  refusal has nothing for it. So you can read one without first asking
  which refusal you have. `StepImportError` keeps the entity and the
  line of the file in its message.

## Documentation

- `docs/GUIDE.md` is the guide. Python starts at §1.3, and a whole part
  is built in §2.8.
- `docs/guide/fail-loud.md`: reading a refusal.
- `docs/guide/meshing.md`: what a `Mesh` holds, and how to check one.
- `docs/guide/north-star-audit.md`: **what cannot be built from Python
  yet**.
- `pncad.pyi`: every class and method. It is checked against the
  compiled module by `tests/test_stubs.py`, and its types by
  `tests/test_ty.py`.

## Tests

```console
$ ./crates/pncad-py/run-python-tests.sh [python-binary]
```

This also runs every Python block in the guide, straight from its
Markdown. The runner is `run_suite.py`, which CI uses too. It spreads
the tests over the machine's cores and prints the slowest.

## License

MIT OR Apache-2.0.
