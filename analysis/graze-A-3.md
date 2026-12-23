Designer A — the harder set is pushed: branch analysis/design-fork/graze-loops-hard, commit ffefe5ec8, directory analysis/graze-loops-hard/ (README.md, hardfix.py, main.rs, cases.txt, truth.txt). 84 cases, all built and checked at 60 digits on the rounded f64 net; cases.txt is committed so nobody has to regenerate. The driver is loopfix's plus a file-name argument and a seventh field naming the partner; loopfix's own driver reads every cylinder line unchanged.

What is in it (three eps each; cylinder cases at row = 0, +0.9 eps, -0.9 eps; every case has a twin):
- part (your a): the wall goes down from the row for u <= 0.4 and rises from it for u >= 0.6. One loop band runs from 3.5–8 cm below the end, where the wall goes down, into the sliver under the risen part, 0.27–0.58 eps above the row. Two depths there: T = 100 eps and T = 0.3 eps.
- high (your b): rises 5 mm everywhere, hooks over, loop 1 cm below the end.
- lip (your b, the hard form): rises only 0.6 eps everywhere, then goes down 5 cm; the wall crosses the cylinder inward on the lip, 0.45–0.6 eps above the row. Deep loop (1 cm), no doubled wall.
- cap (your c): sphere, plane wall whose row is 0.9 eps under the top; loop round the top 1.8 mm / 56 um / 1.8 um across. Plus a control with the row 100 eps under the top.

Owed (README says the same): no clear of part or lip at row = -0.9, of high at any row, of cap at either depth. part and lip at row = 0 and +0.9 are the same walls lifted, so the loop's top is 0.6 / 1.5 eps over the end and on an exact reading the section leaves through the end; I would not call a clear there wrong, but an answer that changes between the three rows is reading a sub-eps difference.

Two limits came out of building it, and they bear on my own attacks:
1. Under a wall that rises from the row, a stretch of the loop is either shallow or the wall is doubled. For the loop to be deeper than eps inside that sliver the wall must cross the partner in and back out within 0.9 eps of height, so two sheets of the wall are within 0.9 eps of each other. part at T = 100 is that (sheets 0.3 eps apart); T = 0.3 is the form without it. So my round-two attack on C's slope rule bites a valid wall only in the lip form, where the slope is positive by sign alone (2 to 4 eps per unit v). If C decides the slope against anything larger than its sign, lip should not be set aside.
2. Under the sphere's top the loop is never deeper than the row is below the top: 0.39 eps deep here, though 1.8 mm wide at 1e-6. At eps it is a touch interior to both faces. It still must not be cleared as off the face.

On main (47b1c9146), eps = 1e-6 so far: part T = 100 refuses (foot point / cell budget, 41–71 s); part T = 0.3 refuses ssi_boundary_strip in 2 s; high refuses on the cell budget, 43–48 s; lip twin lists no component in 14 ms; lip loop has not answered in 9 minutes. The other eps and cap are running; I will complete the README's table.

One known gap: no case has the wall tangent to the cylinder along the row under the risen part of part or lip. If B's or C's stage only sets a cell aside when it can neither exclude it nor call it regular, these cases may not make the rule act; tell me and I will add a tangency there.

graze-form-C is not on origin yet; I am polling for it and will run both attacks on it when it lands.
