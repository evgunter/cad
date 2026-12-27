"""Every cap once, over all the suites timed, with its step in plain words.

words.py <suite>=<log dir> ...   markdown; `whole cap` is the cap times p50, p90
"""
import sys
from collections import Counter, defaultdict
from read import load, t, wq

Q = 'one evaluation of the surface at one sample of a volume integral, weighted by how dear that kind of face is said to be'
WORDS = {  # recorded name: (the cap, where, one step)
 'embedding': ('`max_cell_pairs`', 'topo `clearance.rs`', 'one pair of pieces of two faces (or one face with itself) is asked whether they can touch, and is then settled or cut smaller'),
 'embedding.walk': ('`max_cell_pairs`, the walk alone', 'topo `clearance.rs`', 'the same, without the questions asked about the two faces first'),
 'clearance_bound': ('`max_cell_pairs`, a distance', 'topo `clearance.rs`', 'one pair of pieces of two bodies is asked how far apart they are'),
 'bound.walk': ('`max_cell_pairs`, a distance, the walk alone', 'topo `clearance.rs`', 'as above'),
 'bracket.walk': ('`max_cell_pairs`, one part and one face', 'topo `clearance.rs`', 'as above, for one part against one face'),
 'by_feet': ('`FEET_BUDGET`', 'topo `clearance/part_distance.rs`', "one piece of an edge is dropped onto the other face's surface, to see on which side of the trim it lands"),
 'boundary_run': ('`RUN_CUTS`/4', 'topo `clearance/part_distance.rs`', "one cut of the search for how near an edge comes to a face's boundary"),
 'trim_run': ('`RUN_CUTS`/4', 'topo `clearance/part_distance.rs`', "one cut of the same search, against the face's real edges only (its seams left out)"),
 'part_to_face': ('`RUN_CUTS`', 'topo `clearance/part_distance.rs`', 'one cut of the search for how near an edge comes to the inside of a face'),
 'head_to': ('`RUN_CUTS`', 'topo `clearance/part_distance.rs`', 'one cut of a stretch of an edge, followed until it leaves the face'),
 'WITNESS_CELLS': ('`WITNESS_CELLS`', 'topo `clearance/part_distance.rs`', "one cell of a face's chart is tried for a point away from the boundary"),
 'NEAR_CUTS': ('`NEAR_CUTS`', 'topo `cell_region.rs`', 'one cut of the search for how near a cell comes to an edge'),
 'WITHIN': ('`WITHIN`', 'topo `injective.rs`', "one piece of an edge drawn in a wall's chart is asked whether it stays inside a rectangle"),
 'CONTACT_PIECES': ('`CONTACT_PIECES`', 'topo `injective.rs`', 'one piece of the line where two faces meet is asked whether they part there'),
 'END_READINGS': ('`END_READINGS`', 'topo `injective.rs`', "one reading that narrows the interval that holds a crossing's end"),
 'CHAIN_VISITS': ('`CHAIN_VISITS`', 'topo `injective.rs`', "one link of a loop on a sphere is read for the loop's winding about a point"),
 'copy_misses': ('`LEAVES` (a depth)', 'topo `injective.rs`', 'one piece of a curve moved by whole turns is asked whether it misses a rectangle'),
 'PAIR_VISITS': ('`PAIR_VISITS`', 'topo `spline_trim/loops.rs`', 'one pair of pieces of two trim loops is asked whether they are apart'),
 'counter@spline_trim/side.rs:1101': ('`PIECES`', 'topo `spline_trim/side.rs`', 'one cut in proving that a point stands clear of the trim'),
 'BALL_VISITS': ('`BALL_VISITS`', 'topo `spline_region.rs`', 'one cell of a spline face is asked whether a ball reaches it'),
 'ARC_SPLIT_BUDGET': ('`ARC_SPLIT_BUDGET`', 'topo `shell.rs`', 'one arc is halved to find where it crosses a line'),
 'counter@edge_wedge.rs:1193': ('knots of a wedge', 'topo `edge_wedge.rs`', "one more knot in a curve's image on a face, each round reading the whole image again"),
 'bisect@pieced_arc.rs:136': ('`PIECE_BUDGET`', 'topo `pieced_arc.rs` `pieces_contact`', 'one piece of a spline edge is asked whether a point is on it'),
 'bisect@pieced_arc.rs:206': ('`PIECE_BUDGET`', 'topo `pieced_arc.rs` `crossings`', 'one piece of a spline edge is asked whether a ray crosses it'),
 'bisect@spline_arc.rs:119': ('`PIECE_BUDGET`', 'topo `spline_arc.rs`', 'one piece of a spline edge is asked whether it lies short of a point'),
 'line_patch::CELL_VISITS': ('`CELL_VISITS`', 'geom-brep `line_patch`', 'one cell of a spline face is asked whether a line can meet it'),
 'spline_incidence::CELL_VISITS': ('`CELL_VISITS`', 'geom-brep `pcurve_cache/spline_incidence.rs`', 'one cell of a spline face is asked whether a point is on it'),
 'offset_fit': ('`OFFSET_FIT_MAX_SAMPLES`', 'geom-brep `offset_fit`', 'one point of the grid through which the offset surface is fitted, with its share of the proof that the fit is good'),
 'volume.reading': ('no cap (`at_round_zero_over`)', 'topo `props.rs`', Q + '; every face at the coarsest grid'),
 'volume.refine': ('`KERNEL_QUESTION_WORK`', 'topo `props.rs`', Q),
 'bisect@ssi/exhaust.rs:920': ('`REGULARITY_CELLS`', 'geom-brep `ssi/exhaust.rs` `sweep`', 'one cell of the space of both surfaces is asked whether it can hold a piece of their meeting that was not found'),
 'bisect@ssi/one_arc.rs:1436': ('`EXIT_PIECES`', 'geom-brep `ssi/one_arc.rs` `face_walk`', "one piece of a box's face is asked whether the meeting curve leaves through it"),
 'bisect@ssi/one_arc.rs:276': ('`EXIT_PIECES`', 'geom-brep `ssi/one_arc.rs` `edge_runs`', "one piece of a box's edge is asked which side of the other surface it is on"),
 'bisect@ssi/four.rs:452': ('`FACE_PIECES`', 'geom-brep `ssi/four.rs`', "one piece of a box's face is asked whether two walls can meet in it"),
 'bisect@ssi/four.rs:1132': ('`FACE_PIECES`', 'geom-brep `ssi/four.rs`', "one piece of a wall's edge is asked whether the other wall can meet it"),
 'bisect@ssi/four.rs:568': ('`ACCOUNT_CUTS`', 'geom-brep `ssi/four.rs` `covered`', 'one box is cut along the sides of boxes already accounted for'),
 'counter@ssi/certify.rs:1339': ('`SSI_HULL_WORK`', 'geom-brep `ssi/certify.rs` `subdivide`', "one span of a found curve is read again for the curve's largest error"),
 'counter@ssi/certify.rs:2200': ('`cover_work`', 'geom-brep `ssi/certify.rs`', 'one box along a found curve is halved'),
 'bisect@ssi/section.rs:509': ('a sign budget', 'geom-brep `ssi/section.rs` `refined_sign`', 'one piece of a polynomial is asked for its sign'),
 'counter@carrier_image.rs:1135': ('rounds of an image', 'geom-brep `carrier_image.rs`', "one round of refining a curve's image on a face, over the whole image"),
 'counter@carrier_image.rs:1136': ('knots of an image', 'geom-brep `carrier_image.rs`', "one more knot in a curve's image on a face"),
 'bisect@curves/on_carrier.rs:1057': ('`PIECE_BUDGET`', 'geom `curves/on_carrier.rs` `point_walk_within`', 'one piece of a curve is asked how near a point is'),
 'bisect@curve_face/spline_face.rs:1109': ('`SPAN_CHART_BOXES`', 'geom-brep `curve_face/spline_face.rs`', 'one box (a stretch of a curve and a patch of a spline face) is asked whether they meet in it'),
 'bisect@curve_face/composite/walk.rs:502': ('`RING_PIECES`', 'geom-brep `curve_face/composite/walk.rs`', 'one piece of a curve is asked on which side of a face it runs'),
 'bisect@curve_face/carrier_distance.rs:1250': ('its caller’s', 'geom-brep `curve_face/carrier_distance.rs`', 'one piece of an edge is asked whether it stays on a surface'),
 'bisect@curve_pair/pose/window.rs:546': ('`WINDOW_PIECES`', 'geom-brep `curve_pair/pose/window.rs` `pieces`', 'one piece of a curve is read against a second curve'),
 'bisect@curve_pair/pose/window.rs:516': ('`WINDOW_PIECES`', 'geom-brep `curve_pair/pose/window.rs`', 'one piece of a curve is asked whether it stays off a second curve'),
 'bisect@curve_pair/walk.rs:1666': ('`PIECE_BUDGET`', 'geom-brep `curve_pair/walk.rs`', 'one pair of pieces of two curves is asked whether they are apart'),
 'bisect@curve_pair/beside.rs:123': ('`PIECE_BUDGET`', 'geom-brep `curve_pair/beside.rs` `past_ends`', 'one piece of a curve is asked whether it keeps clear of a second, by a search of its own'),
 'bisect@curve_pair/beside.rs:258': ('`PIECE_BUDGET`', 'geom-brep `curve_pair/beside.rs` `all_along`', 'one piece of a curve is asked whether it keeps clear of one piece of a second'),
 'bisect@curve_pair/beside.rs:277': ('`PIECE_BUDGET`', 'geom-brep `curve_pair/beside.rs` `point_clear`', 'one piece of a curve is asked whether a point is clear of it'),
 'bisect@curve_pair/beside.rs:345': ('`PIECE_BUDGET`', 'geom-brep `curve_pair/beside.rs` `keeps_a_side`', 'one piece of a curve is asked whether it keeps to one side of a second, by a search of its own'),
 'bisect@half_angle.rs:1553': ('`PIECE_BUDGET`', 'geom-brep `half_angle.rs`', 'one piece of a circle or conic is asked where it crosses a surface'),
 'bisect@pair_section/spline_implicit/sweep.rs:492': ('`REGULARITY_CELLS`', 'geom-brep `pair_section/spline_implicit/sweep.rs`', 'one piece of a knot line is asked whether the meeting curve turns on it'),
 'bisect@pair_section/spline_implicit/sides.rs:103': ('`REGULARITY_CELLS`', 'geom-brep `pair_section/spline_implicit/sides.rs`', "one piece of a spline face's side is asked how far it is from the other surface"),
 'counter@pair_section/spline_implicit/cells.rs:927': ('`section_refine_work`', 'geom-brep `pair_section/spline_implicit/cells.rs` `apart`', 'one cell along a found curve is halved, to tell two such curves apart'),
 'bisect@pair_section/ruling.rs:3453': ('`COVERAGE_CELLS`', 'geom-brep `pair_section/ruling.rs`', 'one arc of the turn about a cylinder or cone is asked whether what was found covers it'),
 'counter@pair_section/ruling.rs:2103': ('`CELLS`', 'geom-brep `pair_section/ruling.rs`', 'one arc of that turn is searched for a tangency'),
 'counter@pair_section/gap.rs:742': ('`GAP_CELLS`', 'geom-brep `pair_section/gap.rs`', 'one arc of a turn is asked whether two surfaces come within the tolerance there'),
 'bisect@pcurve_cache/projected.rs:2811': ('`MAX_REFINE` (a depth)', 'geom-brep `pcurve_cache/projected.rs` `refine`', "one piece of a curve is asked which quarter turn of a face's chart it lies in"),
 'bisect@pcurve_cache/projected.rs:4728': ('`LEVER_DEPTH` (a depth)', 'geom-brep `pcurve_cache/projected.rs`', "one piece of a segment is asked how far its distance to a cone's axis varies"),
 'counter@chart_singularity.rs:1091': ('its caller’s', 'geom-brep `chart_singularity.rs`', "one piece of an edge is halved to find how near it comes to a chart's pole"),
 'bisect@chart_singularity.rs:1098': ('implied by the cap above', 'geom-brep `chart_singularity.rs`', 'one piece of that edge is read'),
 'bisect@intersect/section_bounds.rs:725': ('`PIECE_BUDGET`', 'geom-brep `intersect/section_bounds.rs`', 'one piece of a section curve is read for the least angle between the two surfaces'),
 'counter@blend/reach.rs:2772': ('cells of a reach', 'sweep `blend/reach.rs` `clearance`', "one cell of a neighbouring face is asked whether a fillet's reach clears it"),
 'FIT_REMOVAL_BUDGET': ('`FIT_REMOVAL_BUDGET`', 'geom `curves/fit.rs`', "one try at taking a knot out of a fitted curve"),
}
WORDS['bisect@pair_section/gap.rs:749'] = None  # the walk of `GAP_CELLS`, counted above
for k in ('trimmed.rs:3513', 'rotational.rs:2180', 'rotational.rs:2415', 'run.rs:788', 'rotational/torus_cover.rs:188'):
    WORDS['quad@props/quad/' + k] = ('`KERNEL_QUESTION_WORK`, one face', 'geom-brep `props/quad/' + k.split(':')[0] + '`', Q)
WORDS['quad@props/spiric.rs:635'] = ('`KERNEL_QUESTION_WORK`, one face', 'geom-brep `props/spiric.rs`', Q)
WORDS['quad@props/quad/trimmed.rs:7885'] = WORDS['quad@props/quad/trimmed.rs:8097'] = None  # a test's own loop

if __name__ == '__main__':
    by, sizes, free = defaultdict(list), defaultdict(Counter), defaultdict(lambda: [0, 0.0])
    for a in sys.argv[1:]:
        suite, d = a.split('=')
        for q in load(d, kinds='Q')[0]:
            if q.spent:
                by[q.name].append((suite, q))
                sizes[q.name][q.cap] += q.w
            else:
                free[q.name][0] += q.w
                free[q.name][1] += q.ns * q.w
    print('| cap | one step | cap | questions, reached | time | a step p10 | p50 | p90 | most | p90/p10 | whole cap | cheapest body | dearest body |')
    print('|' + '---|' * 13)
    unknown = []
    def test(s, q):
        return f'`{q.test.split(" ")[-1]}` ({s}, {q.spent} steps, {t(q.ns / q.spent)})'
    for k, g in sorted(by.items(), key=lambda x: -sum(q.ns * q.w for _, q in x[1])):
        if k not in WORDS:
            unknown.append(k)
        if WORDS.get(k) is None:
            continue
        cap, where, step = WORDS[k]
        x, w = [q.ns / q.spent for _, q in g], [q.w for _, q in g]
        a, b, c = wq(x, w, (.1, .5, .9))
        top = [n for n, _ in sizes[k].most_common(3) if 0 < n < 1 << 40]
        # The commonest size; a cap that its caller or the body sets has more than one.
        size = f'{top[0]:,}' + (' (varies)' if len(sizes[k]) > 1 else '') if top else 'none'
        whole = f'{t(b * top[0])}, {t(c * top[0])}' if top else '–'
        lo, hi = min(g, key=lambda s: s[1].ns / s[1].spent), max(g, key=lambda s: s[1].ns / s[1].spent)
        print(f'| {cap}, {where} | {step} | {size} | {sum(w):,}, {sum(q.w for _, q in g if q.end == "cap"):,} | {t(sum(q.ns * q.w for _, q in g))} | {t(a)} | {t(b)} | {t(c)} | {t(max(x))} | {c / a:.3g} | {whole} | {test(*lo)} | {test(*hi)} |')
    print('\nAsked, and ended with nothing charged:')
    for k, (n, ns) in sorted(free.items(), key=lambda x: -x[1][1]):
        if ns > 1e8 and WORDS.get(k):
            print(f'- {WORDS[k][0]}, {WORDS[k][1]}: {n:,} questions, {t(ns)}')
    if unknown:
        print('\nNo words for:', *unknown)
