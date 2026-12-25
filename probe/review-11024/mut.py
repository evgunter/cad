import sys
m=sys.argv[1]; p='crates/profile/src/seg.rs'; v='crates/profile/src/validate.rs'
def sub(f,a,b):
    s=open(f).read(); assert s.count(a)==1,(m,s.count(a)); open(f,'w').write(s.replace(a,b))
if m=='gap-on-record': sub(p,'        unshown.note(&read);\n        read.shows_positive()','        let shown = read.shows_positive();\n        let _ = read.rests();\n        shown')
if m=='screen-never-rests': sub(p,'            let _ = self.unshown.rests();\n','')
if m=='sides-never-rest': sub(p,'    let _ = undecided.rests();\n','')
if m=='sides-rest-early': sub(p,'    if separated(&on_1) || separated(&on_2) {','    let _ = undecided.rests();\n    if separated(&on_1) || separated(&on_2) {')
if m=='drop-everything': sub(v,'match seg::pair_contacts(s1, s2, shared_end, band)? {','match geom_core::k_stats::Wanting::reading("m", || seg::pair_contacts(s1, s2, shared_end, band)).0? {')
if m=='no-line-arc-screen': sub(p,'        arc_clear_of_carrier(line, arc, g, foot, band) || segment_clear_of_circle(line, g, tc, band)\n    });','        false\n    });')
if m=='screen-on-record-arcs': sub(p,'        Self { clear, unshown }\n    }\n\n','        let _ = unshown.rests();\n        Self { clear, unshown }\n    }\n\n')
