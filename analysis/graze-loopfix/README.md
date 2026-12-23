# Loops beside a shared tangent rim

Nineteen spline walls tangent to a cylinder all along its face's end rim, each
with a closed loop of the section inside both faces, and nineteen twins with
none. `loopfix.py` (needs mpmath; 10 to 15 minutes for all, or one pose by its
number) builds the nets, checks each loop or twin of the rounded net at 60
digits, and writes `cases.all.txt`. Poses 19 to 21 are the control: a wall that
leaves the rim at slope 0.1.

`main.rs` is the driver: a standalone crate outside the workspace (edition 2024,
an empty `[workspace]` table, path dependencies on geom, geom-core and
geom-brep, dev profile at opt-level 1). Run it where `cases.all.txt` is, one
line a process, with `CAD_TOLERANCE_EPS` set to the line's second tab field:
`loopfix K`, K from 0.

On main every tangent case, loop or twin, refuses on the cell budget in 45 to
60 seconds. The control's loop is listed, and its twin's section is open.

No answer may clear one of the nineteen loops at the case's ε. Clearing a twin
is worth having and is not owed.
