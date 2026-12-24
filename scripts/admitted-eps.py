#!/usr/bin/env python3
"""Stop a test run whose CAD_TOLERANCE_EPS the kernel would refuse.

The kernel falls back to its default ε where the variable holds one it
refuses, so a suite started there passes at an ε nobody asked for. nextest
runs this once before the tests of every run (`.config/nextest.toml`,
`scripts.setup.admitted-eps`), and a failure here ends the run.

The least ε is `.config/least-eps`; geom-core's `tolerance` tests hold that
number to the kernel's own least ε.

Not covered: `cargo test`, pncad-py's Python tests and the demos, which do
not start from that file.
"""

import math
import os
import re
import sys
from pathlib import Path

VAR = "CAD_TOLERANCE_EPS"
LEAST = Path(__file__).resolve().parent.parent / ".config" / "least-eps"
# What Rust's `f64` parse reads as a finite number. Python's `float` reads
# more (`1_0`, ` 1 `), and the kernel refuses those.
NUMBER = re.compile(r"[+-]?([0-9]+\.?[0-9]*|\.[0-9]+)([eE][+-]?[0-9]+)?")


def refusal(raw: str | None, least: str) -> str | None:
    """Why a run at `raw` stops, or None where it goes on."""
    if raw is None:
        return None
    if NUMBER.fullmatch(raw) and float(least) <= float(raw) < math.inf:
        return None
    return (
        f"{VAR}={raw!r} is not a tolerance the tests run at: it must be a number "
        f"no lower than {least}, the least ε (.config/least-eps)"
    )


if __name__ == "__main__":
    why = refusal(os.environ.get(VAR), LEAST.read_text().strip())
    if why:
        sys.exit(why)
