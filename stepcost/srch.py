import re,sys
from collections import Counter
# refining loops (by reading): function@file
S='''climb_tube@certify narrowest_proving@certify node_ends@certify cube_ends@certify at@certify chain_hulls@certify refine_by_certificate@refine fit_minimum@refine march@march settle_with@march newton_refine@march crossing_cube@ssi finish_r3@ssi explore@contact walk_loop@chart_singularity certify@chart_singularity path@carrier_image follow@carrier_image build@carrier_image crossing@laps between_seams@laps every_scalar@cross narrowed@line_patch closed@line_patch walk@line_patch first_clear@parted run_beside@beside search@nets walk_pieces@carrier_distance over@cells monotone_over@ruling branch_side@ruling passes@ruling winds_about@ruling touch_enclosure@pcurve_cache read@pcurve_cache hull_past@projected axis_cuts@projected part_stretches@speed read_from@spline_incidence distance@aslant told_turns@rotational torus_face@rotational settled@taylor wall_touch@wall_touch project_from_seed@projection nearest@nearest_on invert_within@inversion nearest_from@nearest columns_at@stand spans_within@screw_fit read@edge_wedge halve@edge_wedge walk_from@edge_wedge tangent_table_at@contact_verify cut_to_sense@stretches part_at_changes@crease_run round_the_turn@elliptic_gap in_slabs@elliptic_gap beside@turn stays_off_the_old_plane@offset_derive closing_off@side stands_clear@side carrier_walk@spline_region none_within@spline_region by_feet@part_distance leave@part_distance winding@injective wall_told@injective copy_misses@injective walk_from_vertex@injective ray_parity_as@chain_parity intersection_pieces@chart_region clearance@reach inside_bound@reach curve_in_core@reach past_line@clearance cut_counting@shell least_way@.* solve_corners@replace_face taken_over@trace extent_sup@extent'''.split()
P=[(k,re.compile(r'(?:^|<|::)(?:%s)(?:::)?(?:\{[^<@]*)?@%s\.rs'%(k.split('@')[0],k.split('@')[1]))) for k in S]
c=Counter();t=al=0;un=0
for l in open(sys.argv[1]):
    n,op,ou,inn,s=l.rstrip('\n').split('\t');n=int(n);al+=n
    if ou!='-':continue
    t+=n; hit=[k for k,r in P if r.search(s)]
    if hit:
        un+=n
        for k in set(hit): c[k]+=n
print(sys.argv[1],t,'in a refining loop',un,f'{un/t:.1%} of it, {un/al:.2%} of all')
for k,n in c.most_common(22): print(f'   {n/t:6.2%} {k}')
