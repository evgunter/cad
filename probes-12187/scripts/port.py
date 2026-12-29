import re
p='/root/.local/share/cad-work/review-12187/cad/crates/topo/src/shell.rs'
s=open(p).read()
i=s.index('\nmod tests {'); t=s[i:s.index('/// REVIEW PROBE (12187)')]
names='''a_cut_beside_a_discs_crest_keeps_its_half_chord the_tilted_cut_reads_a_conic_at_its_roots a_piece_crossing_answers_past_a_piece_in_band axis_walls
the_tilted_read_takes_an_adjacent_pair_less_its_common_edge the_tilted_read_accepts_a_touch_only_at_a_shared_vertex corner_walls a_corner_on_the_line_counts_once_at_its_own_place
a_shallow_arc_at_a_corner_is_no_crossing only_a_band_deep_overlap_is_a_touch_at_the_corner an_arc_that_crosses_the_line_is_cut_beside_its_crossing
an_arc_that_meets_the_line_again_is_read_there covers_exactly arc_and_chord weighted_parabola the_spline_speed_bound_covers_a_strongly_rational_arc a_rational_spline_piece_is_read_in_its_control_ball
a_contact_on_the_line_is_read_from_either_side_in_either_order the_tilted_cut_reads_a_spline_on_its_carrier a_reversed_spline_wall_crossing_a_rectangle_refuses the_tilted_cut_reads_a_spiric_on_its_carrier'''.split()
out=[];rows=[]
for n in names:
    m=re.search(r'\n    (#\[test\]\n(?:    #\[.*\n)*    )?fn '+n+r'\b',t)
    assert m,n
    a=t.index('fn '+n,m.start()); e=t.index('\n    }\n',a)+7
    out.append('    '+t[a:e]);
    if '#[test]' in m[0]: rows.append(n)
use='\n'.join(re.findall(r'\n(    use [^;]*;)',t[:t.index('fn ')+4000])[:12])
print(use)
body='''
/// REVIEW PROBE: this file's own rows on the walls, callable outside a test build.
#[allow(missing_docs, clippy::all, clippy::disallowed_methods, unused)]
pub mod rv_rows {
    use super::*;
    use geom_core::Tol;
    type Corner = (u64, (f64, f64), Option<(f64, f64)>);
    const SHALLOW: f64 = 1e-3;
'''+'\n'.join(out)+'\n    pub fn all() -> Vec<(&\'static str, fn())> {\n        vec!['+', '.join(f'("{r}", {r} as fn())' for r in rows)+']\n    }\n}\n'
s+=body
s=s.replace('''            speed: match &self.spans {''','''            speed: match &self.spans {
                _ if rvm() == 21 => self.speed,''',1)
open(p,'w').write(s)
