import sys,re
p='/home/user/cad/crates/topo/src/injective.rs'
s=open(p).read()
m=sys.argv[1]
if m=='M0':
    old="""    let gap = |g: &Interval| (g.lo() - b1).max(b0 - g.hi()).max(0.0);
    let (chosen, _) = reaches
        .iter()
        .enumerate()
        .min_by(|(_, g), (_, h)| gap(g).total_cmp(&gap(h)))?;"""
    new="""    let inside = |g: &Interval| g.lo() <= b1 && b0 <= g.hi();
    let (chosen, _) = reaches.iter().enumerate().find(|(_, g)| inside(g))?;"""
elif m=='M1':
    old="""        let local = if rb == (b0, b1) && cell == own {"""
    new="""        let local = if true {"""
elif m=='M2':
    old="""        if !apart(rb, &others, periodic(surface, other)) {"""
    new="""        if false && !apart(rb, &others, periodic(surface, other)) {"""
elif m=='M3':  # farthest run instead of nearest
    old=""".min_by(|(_, g), (_, h)| gap(g).total_cmp(&gap(h)))?;"""
    new=""".max_by(|(_, g), (_, h)| gap(g).total_cmp(&gap(h)))?;"""
elif m=='M4':  # last of ties
    old=""".min_by(|(_, g), (_, h)| gap(g).total_cmp(&gap(h)))?;"""
    new=""".rev().min_by(|(_, g), (_, h)| gap(g).total_cmp(&gap(h)))?;"""
assert s.count(old)==1,(m,s.count(old))
open(p,'w').write(s.replace(old,new))
