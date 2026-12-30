"""Takes this directory's counts again from `results.tsv.xz`: a line for each set.

`python3 count.py`, from any directory. "Gained" is right on the branch and
refused on main, or never reached there, an operand of it having refused
("before"). "Lost" is the other way, and "wrong" a wrong volume on either side.
"""

import collections
import lzma
import pathlib


def right(said):
    """Whether an answer is a body of the right volume, or rightly none."""
    return said.startswith(("right", "V", "Ok(Empty)", "0"))


sets = {}
tally = None
path = pathlib.Path(__file__).with_name("results.tsv.xz")
for line in lzma.open(path, "rt"):
    if line.startswith("== "):
        tally = sets[line[3:].split(":")[0]] = collections.Counter()
        continue
    _, main, branch = line.rstrip("\n").split("\t")
    branch = main if branch == "=" else branch
    tally["results"] += 1
    tally["gained"] += main.startswith(("refused", "before")) and right(branch)
    tally["lost"] += right(main) and not right(branch)
    tally["wrong"] += main.startswith("WRONG") or branch.startswith("WRONG")
    tally["other"] += not right(main) and main != branch and not right(branch)
for name, tally in sets.items():
    print(name, *(f"{k} {tally[k]}" for k in ("results", "gained", "lost", "wrong", "other")))
