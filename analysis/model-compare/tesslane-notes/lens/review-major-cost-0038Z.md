PR 9312 reviewer — MAJOR, DEMONSTRATED (claim 10, cost), frozen head 2eaba27a07 vs base 671265c43b, same container, test profile (debug), `tessellate` best of 3, identical triangle counts on both trees (so NO cut is made on these bodies — this is the read alone):

body                       δ      base      head     ratio
plate, 100 round holes     1e9    0.0205 s  0.392 s   19×
plate, 100 round holes     0.01   0.0505 s  0.799 s   16×
plate, 100 round holes     0.001  0.163 s   2.49 s    15×
plate, 400 round holes     1e9    0.0767 s  6.18 s    81×
plate, 400 round holes     0.01   0.164 s   12.7 s    77×
plate, 400 round holes     0.001  0.570 s   39.2 s    69×
60-collar revolve (120 rims) 0.001 0.0655 s 0.100 s   1.5×

Source: crates/mesh/src/lens.rs `read_face` (lines 255-277): for every curved chain of a face, for EVERY boundary point of that face, `feet(chain, p)` is called (an azimuth/atan2 plus a Vec allocation for a circle; up to one bisection per chord for any other carrier), with no cull before it. On a plane face with H holes that is ~(points on the face) × (2H arcs) per round, per face: quadratic in the hole count (4× the holes → ~16× the time above), and it is paid on every body, including the ones the pass never cuts. The body is a square plate 2n × 2n with an n × n grid of radius-0.5 holes, 0.1 thick (n = 10, 20): an ordinary perforated plate. The unit has no cost row and the report measured none. Release-profile figures are building now and follow in the full report; nothing else MAJOR so far (1,740 probe readings: 0 wrong meshes, 0 regressions against base, 378 base refusals now mesh right).
