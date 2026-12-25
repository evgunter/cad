Probes of the two arcs' run (`crates/geom-brep/src/curve_pair/arcs_run.rs`). Copy the
directory out, or beside main, and point `Cargo.toml` at the tree to read.

- `off`: a second ellipse shifted along the minor axis within the zero, ends apart or overlapping at the fast vertex.
- `one`, `joint`: two runs, one at the slow vertex and one at the fast; a joint with a gap at the slow one.
- `draw <eps> <seed> <n> <exact|near|thin|nearasp>`: draws in both orders against the true overlap. `cmp.py` compares two trees' output.
  An arc set thousands of turns away (a wide band) is past the oracle's copies and prints FALSE-RUN.
- `boxes <eps> <seed> <seconds> <circ|ell>`: boxes against their members' answers and records. POINT-OUT is the point's
  enclosure wider than an arc, and not a member's own point outside it.
- `boxes2 <eps> <seed> <seconds> <ival|sym> <ell|circ|wide>`: carriers apart within the band, moved, resized or turned, over a box.
- `seam`: one pair turned by the box at `f64`, `Interval` and `Sym<Interval>`; at ±0.3 the `Interval` box names a run no member has.
- `symscan <seed> <seconds>`: the same over `Sym<Interval>`, arcs apart at both ends.
- `boxes2 .. <vast|vastell|wideell>`: boxes past half a turn. `symscan <seed> <seconds> <from> <to>`: widths drawn between the two. `axis`: circles about as small as the zero.
