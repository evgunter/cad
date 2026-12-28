"""Writes the solids of two of `gen_prism.py`'s files as one file to stdout: the first, then the second."""

import re
import sys

a, b = (open(f).read() for f in sys.argv[1:3])
ha, da = a.split("DATA;\n", 1)
_, db = b.split("DATA;\n", 1)
n = max(map(int, re.findall(r"^#(\d+) =", da, re.M)))
cut = db[: re.search(r"^#\d+ = MANIFOLD.*\n", db, re.M).end()]
cut = re.sub(r"#(\d+)", lambda m: "#%d" % (int(m[1]) + n), cut)
brep = re.findall(r"^#(\d+) = MANIFOLD", cut, re.M)[0]
own = re.search(r"^#(\d+) = MANIFOLD", da, re.M)[1]
da = re.sub(
    r"(ADVANCED_BREP_SHAPE_REPRESENTATION\('', \([^)]*?)#%s\)" % own,
    r"\1#%s, #%s)" % (own, brep),
    da,
)
i = da.index("ENDSEC;")
print(ha + "DATA;\n" + da[:i] + cut + da[i:], end="")
