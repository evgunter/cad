import sys
p='/home/user/cad/crates/topo/src/injective.rs'
M={
 'M1_wedge_advances_true': ("""    if !wedge_advances(piece, c, band) {
                return Some(Err(Unpresented::Structural(Stuck::at(c.vertex))));
            }""", """    if false && !wedge_advances(piece, c, band) {
                return Some(Err(Unpresented::Structural(Stuck::at(c.vertex))));
            }"""),
 'M2_walls_run_no_turn_guard': ("""            .is_some_and(|(_, span)| span_width(*span) < TURN)
}""", """            .is_some_and(|(_, span)| span_width(*span) < TURN || true)
}"""),
 'M4_onward_others_apart_dropped': ("""if !beside.is_empty() || !apart(other.of((x, y)), &others, periodic(surface, other))""", """if !beside.is_empty() || (others.is_empty() && !apart(other.of((x, y)), &others, periodic(surface, other)))"""),
 'M5_onward_later_pieces_unchecked': ("""            Some(_) if i == 0 => return Err(Unpresented::Structural(Stuck::at(th.corner.vertex))),
            _ => return Err(Unpresented::Local),""", """            Some(_) if i == 0 => return Err(Unpresented::Structural(Stuck::at(th.corner.vertex))),
            _ if i > 0 => {}
            _ => return Err(Unpresented::Local),"""),
 'M6_apart_copies_zero_only': ("""    let copies: &[f64] = if periodic { &[-1.0, 0.0, 1.0] } else { &[0.0] };""", """    let copies: &[f64] = if periodic { &[0.0] } else { &[0.0] };"""),
 'M7_wedge_reads_without_walls_run': ("""                    && walls_run(s, e, o)
                {
                    return Some(Reading::Wedge);""", """                {
                    return Some(Reading::Wedge);"""),
 'M8_runs_on_walls_any_torus': ("""                        .is_some_and(|e| walls_run(surface, e, o));""", """                        .is_some_and(|e| walls_run(surface, e, o)) || matches!(surface, Surface::Torus { .. });"""),
}
name=sys.argv[1]; mode=sys.argv[2]
s=open(p).read()
a,b=M[name]
if mode=='apply':
    assert s.count(a)==1, (name, s.count(a)); s=s.replace(a,b)
else:
    assert s.count(b)==1; s=s.replace(b,a)
open(p,'w').write(s)
