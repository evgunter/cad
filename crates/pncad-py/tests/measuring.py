"""The predicates the suite measures with.

A measurement states what it asks (`[tolerance.measure]`: there is no
default), so a test that reads a volume or an area as a number asks for
it at a stated resolution, and a test that decides something asks the
question itself.
"""

from pncad import Settle, m

#: The budget the suite's questions are asked within, in readings of the
#: measured surface: 2^16 buys a one-span rational face the round the
#: kernel's constant was calibrated on. A test whose subject is the budget
#: states its own.
BUDGET = 65536.0

#: The question the suite's numbers are read at: 1024·ε of mean boundary
#: displacement over the measured surface at the binding's ε of 1e-9 m,
#: within `BUDGET`. A test whose assertion needs another width states
#: that one.
PINNED = Settle.resolution(1.024e-6 * m).within(BUDGET)


def met(measurement):
    """`measurement`'s enclosure, where every face met its resolution:
    `MassMeasurement.met()`, which raises where the resolution went
    unmet, so a bracket that stopped short is a failure of the row,
    named with its stop."""
    return measurement.met()


def pinned(body):
    """`body`'s volume and area read as numbers at `PINNED`."""
    return met(body.mass_properties(PINNED))
