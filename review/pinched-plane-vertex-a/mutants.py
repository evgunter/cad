import sys
p='crates/topo/src/injective.rs'
M={
 # M1 typing back to Local (sectors' own stuck)
 'M1':[("let stuck = || Unpresented::Structural(Stuck::at(vtx));","let stuck = || Unpresented::Local;")],
 # M2 a sector dropped (first visit only)
 'M2':[("            .into_iter()\n            .map(|(arrive, leave)| pieces(arrive, leave, vtx))","            .into_iter()\n            .take(1)\n            .map(|(arrive, leave)| pieces(arrive, leave, vtx))")],
 # M3 pieces() takes 2
 'M3':[("Self::Sectors(ps) => ps.iter().collect(),","Self::Sectors(ps) => ps.iter().take(2).collect(),")],
 # M4 each cone's zero from the corner's other edge
 'M4':[("let first = cone(a, &zero(e1, (v1, w1)))?;\n        let second = cone(bv, &zero(e2, (v2, w2)))?;","let first = cone(a, &zero(e2, (v2, w2)))?;\n        let second = cone(bv, &zero(e1, (v1, w1)))?;")],
 # M5 visits paired across
 'M5':[(".map(|(arrive, leave)| pieces(arrive, leave, vtx))",".enumerate().map(|(k, (arrive, _))| pieces(arrive, visits_c[1 - k].1, vtx))"),
       ("        let read: Vec<_> = visits\n","        let visits_c = visits.clone();\n        let read: Vec<_> = visits\n")],
 # M6 Sectors read as its first piece only
 'M6':[("Self::Sectors(ps) => ps.iter().collect(),","Self::Sectors(ps) => ps.iter().take(1).collect(),")],
 # M7 Sectors as one piece over the cell (the hull), zero none
 'M7':[("            _ => Presentation::Sectors(sectors),","            _ => Presentation::Of(Box::new(Presented { surface: piece.surface, map: Map::Chart, x: piece.u, y: piece.v, zero: Zero::None, corner: false, cache: Cache::default() })),")],
 # M8 the >4 arm back to Local
 'M8':[("Some(v) if at(v) > 4 => Err(Unpresented::Structural(Stuck::at(v))),","Some(v) if at(v) > 4 => Err(Unpresented::Local),")],
 # M9 drop the 'cell holds only v' guard
 'M9':[("Some(v) if edges.len() == 4 && piece.local.vertices == [v] => sectors(v),","Some(v) if edges.len() == 4 => sectors(v),")],
}
s=open(p).read()
for m in sys.argv[1:]:
    for a,b in M[m]:
        assert s.count(a)==1,(m,a)
        s=s.replace(a,b)
open(p,'w').write(s)
