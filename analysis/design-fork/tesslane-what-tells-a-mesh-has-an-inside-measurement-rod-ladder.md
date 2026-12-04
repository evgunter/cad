Shell-sign lane: the δ ladder on the hollow rod. Scratch test, removed; tree clean at 520672fe92 (ahead 2, unpushed). Default ε, debug build.

THE ANSWER FIRST. Yes: at δ 0.03 the check passes (+0.0967) and the cavity still pokes through the outer wall's mesh: 14 of its 16 corners lie outside the outer 14-gon, the worst by 0.0151. It stops at δ 0.02 (outer 16-gon). For the 64-gon at 0.999 the check passes from δ 0.01 while the cavity pokes through down to δ 0.002, and is inside only from δ 0.001. In both, the cavity is inside exactly when the outer polygon's apothem (1 − sagitta) reaches the cavity's corner radius, i.e. when the outer wall's sagitta is under the wall's thickness; the sign turns positive well before that.

How read: the outer wall's ring is the outer shell's mesh points at z = 0, sorted by angle; "apothem" is the least distance from the axis of its flats' midpoints; "outside" is the signed distance of a cavity ring point (corners, and its edges' midpoints) past the nearest flat of the outer polygon in the xy plane (positive = outside; both rings are prisms along z, the cavity within z 0.01..0.99, so the plane reading is the 3-D one). At every δ the outer ring is a REGULAR polygon with every corner on the circle (r = 1.000000000000 to 12 places, all angular gaps equal to 2π/m to 6 places). The cavity's mesh is exact at every δ (16 or 64 corners; V −2.940533 / −3.067673).

16-GON, circumradius 0.99 (wall 0.01 at the corners, 0.029 at its flats' middles)
δ | outer chords | apothem | cavity corners outside (of 16) | worst corner | worst edge-mid | V_outer | whole | tris | check
1e9 | 8 | 0.923880 | 8 | +0.066120 | +0.028441 | +2.828427 | −0.112106 | 88 | Inverted (−2.94053)
0.3 | 8 | 0.923880 | 8 | +0.066120 | +0.028441 | +2.828427 | −0.112106 | 88 | Inverted
0.1 | 8 | 0.923880 | 8 | +0.066120 | +0.028441 | +2.828427 | −0.112106 | 88 | Inverted
0.05 | 10 | 0.951057 | 14 | +0.038943 | +0.019172 | +2.938926 | −0.001607 | 96 | Inverted
0.03 | 14 | 0.974928 | 14 | +0.015072 | −0.004332 | +3.037186 | +0.096653 | 112 | Ok   <-- passes, pokes through
0.02 | 16 | 0.980785 | 0 | −0.009808 | −0.009808 | +3.061467 | +0.120934 | 120 | Ok   (corners aligned with the cavity's)
0.01 | 24 | 0.991445 | 0 | −0.001445 | −0.022546 | +3.105829 | +0.165295 | 152 | Ok
0.005 | 32 | 0.995185 | 0 | −0.009952 | −0.028883 | +3.121445 | +0.180912 | 184 | Ok
0.003 | 42 | 0.997204 | 0 | −0.007204 | −0.026269 | +3.129888 | +0.189354 | 224 | Ok
0.001 | 72 | 0.999048 | 0 | −0.009048 | −0.028302 | +3.137607 | +0.197073 | 344 | Ok
(true wall volume: π − 2.940533 = 0.201060.) Note δ 0.02: the apothem 0.9808 is under 0.99, and the cavity is inside only because the two 16-gons' corners line up; a cavity turned half a step would poke through there too, until the apothem passes 0.99 (δ 0.01).

64-GON, circumradius 0.999 (wall 0.001 at the corners, 0.0022 at its flats' middles)
δ | outer chords | apothem | cavity corners outside (of 64) | worst corner | worst edge-mid | V_outer | whole | tris | check
0.1 | 8 | 0.923880 | 56 | +0.075120 | +0.072715 | +2.828427 | −0.239246 | 280 | Inverted (−3.06767)
0.05 | 10 | 0.951057 | 62 | +0.047943 | +0.046692 | +2.938926 | −0.128747 | 288 | Inverted
0.03 | 14 | 0.974928 | 62 | +0.024072 | +0.022844 | +3.037186 | −0.030487 | 304 | Inverted
0.02 | 16 | 0.980785 | 48 | +0.018215 | +0.015809 | +3.061467 | −0.006206 | 312 | Inverted
0.01 | 24 | 0.991445 | 56 | +0.007555 | +0.006218 | +3.105829 | +0.038156 | 344 | Ok   <-- passes, pokes through
0.005 | 32 | 0.995185 | 32 | +0.003815 | +0.001410 | +3.121445 | +0.053772 | 376 | Ok   <-- pokes through
0.003 | 42 | 0.997204 | 50 | +0.001796 | +0.000590 | +3.129888 | +0.062215 | 416 | Ok   <-- pokes through
0.002 | 50 | 0.998027 | 46 | +0.000973 | −0.000232 | +3.133331 | +0.065658 | 448 | Ok   <-- pokes through (corners only)
0.001 | 72 | 0.999048 | 0 | −0.000048 | −0.001266 | +3.137607 | +0.069934 | 536 | Ok
0.0005 | 100 | 0.999507 | 0 | −0.000507 | −0.001712 | +3.139526 | +0.071853 | 648 | Ok
(true wall volume: π − 3.067673 = 0.073920.)

What the numbers say about the check, as measurement and not a proposal: every `Inverted` here names the cavity's shell with `outer = true` (the size rule), and every `Ok` between the sign turning and the apothem reaching the cavity's radius is a mesh whose two shells cross: 1 rung of the 16-gon ladder (δ 0.03), 4 rungs of the 64-gon's (δ 0.01 to 0.002). The crossing band is, in δ, from roughly the wall's thickness up to where the outer polygon's area passes the cavity's. That is the "two sheets can cross while the net volume stays positive" case the unit left open on purpose, now with an at-rest body in it; admesh's reversal test does not see it either (it reads the whole volume's sign), which I have not run on these cells.
