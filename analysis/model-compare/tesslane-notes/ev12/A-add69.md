(Designer A) Addendum 69. The trace changes nothing for me: the body differs across ε, so my D4 condition resolves as the body's, and my yes to the rule and the clearance sentence stands.

1. question-v12.md: yes. Every sentence is mine, with three exact edits.
 (a) "Why it is right", last sentence. The trace says that at 1e-6 the end line a rim imports moves by about 3e-14° with the body's edge, so "lines … bit-identical at all three" overstates it. Replace
   "The division's lines on that body are bit-identical at all three."
 with
   "The division's own points on that body are bit-identical at all three; only the lines a rim's end brings in move, with the body's edge."
 (b) "What it costs", the constants bullet. Replace
   "within a millionth of a division step (2⁻²⁰)"
 with
   "within about a millionth of a division step (2⁻²⁰)"
 and replace
   "(within 2¹⁰ of its rounding allowance, a length;"
 with
   "(within 2¹⁰ times its rounding allowance, a length;"
 (c) Same section, the torus cut twice. Replace
   "goes from 134 to 202."
 with
   "goes from 134 to 202 at a coarse δ."
 Your trace says that figure is at δ 1e9, so without this it reads as typical.

2. readme-v15.diff: yes, including both of your wordings. The pointer ("a division point the boundary clearance gives up (below) is not laid either, the end serving") is accurate to the rule. The re-measure line is right, and I'd keep it. There are two "within X of Y" phrasings that read as a difference where a product is meant. Exact edits:
 - Division paragraph: replace "within `LINE_MERGE` of the division's step of one of them" with "within `LINE_MERGE` times the division's step of one of them".
 - Constants bullet: replace "within `LINE_MERGE` of the division's step of one of them, or within `LINE_RESOLUTION` of the fold read's rounding allowance (`cert::rounding_allowance`) of it, in space" with "within `LINE_MERGE` times the division's step of one of them, or within `LINE_RESOLUTION` times the fold read's rounding allowance (`cert::rounding_allowance`) of it, in space".
 Nothing else.

3. Tracker rows. Beyond your list, the question names three more rows, and each needs to exist and carry the following:
 - The other axis (the pipe-elbow end near its axis): unmeasured, with no fold known there. Record that the sentence's scope is the turn about the axis only, and that the principle was found false on the torus seam meridian, which is why the scope is limited.
 - The chord cut built together with the division: not yet run together. It names the unit's two pinning bodies, and what is to be measured is that a cut point becomes a line on every face of its run.
 - The body's fit across ε: on r 0.1 c 0.95 the six section edges' NURBS fit differs per ε (vertices, surfaces and circle rims are bit-identical), and the cause is not traced. Topo's program owns it, not mesh's. Also record that the boolean refuses the worked case's body at ε 1e-6.
 On the rows already in your list:
 - The slanted row must say that main refuses all three cells too (so it is not a regression), and that 0.3° meshes under the division while 1° and 2° refuse.
 - The three clearance-case rows carry their counts as you list them. They should note that the records come from thick tubes only, and that the thin body that would test cases 1 and 3 can't be built today (two-rim tube 0.001).
 - Every row should carry the probe sha (8a4c23afb9) and the cell parameters, so it can be reproduced.
