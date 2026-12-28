S='/tmp/claude-0/s/048966761900/scratchpad/'
G='crates/geom-brep/src/'
def ed(p,pairs):
    s=open(p).read()
    for a,b,*n in pairs:
        n=n[0] if n else 1
        assert s.count(a)>=1 and (n==0 or s.count(a)==n),(p,a,s.count(a)); s=s.replace(a,b,1 if n==0 else -1)
    open(p,'w').write(s)
big="geom_core::Lever::curvature_radius(section.semi_u().max(section.semi_v()))"
ed(G+'curvature_arm.rs',[("    Lever::curvature_radius(section.least())\n","    Lever::curvature_radius(if geom_core::ra_fault(45) { section.semi_u().max(section.semi_v()) } else { section.least() })\n")])
ed(G+'pair_section/cones.rs',[("=> crate::curvature_arm::section_arm(*section),","=> if geom_core::ra_fault(20) { "+big+" } else { crate::curvature_arm::section_arm(*section) },"),
 ("form.with_slack(slack)","form.with_slack(if geom_core::ra_fault(22) { T::zero() } else { slack })"),
 ("        Surface::Cylinder { frame, .. } | Surface::EllipticCylinder { frame, .. } => Some(*frame),","        Surface::EllipticCylinder { .. } if geom_core::ra_fault(28) => None,\n        Surface::Cylinder { frame, .. } | Surface::EllipticCylinder { frame, .. } => Some(*frame),")])
ed(G+'pair_section/elliptic_marched.rs',[("lever: crate::curvature_arm::section_arm(*section)","lever: (if geom_core::ra_fault(21) { "+big+" } else { crate::curvature_arm::section_arm(*section) })")])
ed(G+'pair_section/abreast.rs',[("    (c1 - c2).norm() +","    (if geom_core::ra_fault(7) { T::zero() } else { (c1 - c2).norm() }) +")])
ed(G+'pair_section/ruling.rs',[
("crate::implicit::elliptic_reach(twice.abs(),","crate::implicit::elliptic_reach(if geom_core::ra_fault(29) { twice.abs() * T::from_f64(4.0) } else { twice.abs() },"),
("twice.select_le_zero(T::zero() - reach, reach)","twice.select_le_zero(if geom_core::ra_fault(24) { reach } else { T::zero() - reach }, reach)"),
("            Err(Uncovered::Short(_)) => Err(Uncovered::Short(at)),","            Err(Uncovered::Short(_)) => Err(Uncovered::Short(at)),\n            Err(Uncovered::Missed(_)) if geom_core::ra_fault(43) => Err(Uncovered::Short(at)),"),
(".plus(qc.times(form(a, da)).neg())",".plus(if geom_core::ra_fault(73) { qc.times(form(a, da)).neg().scale(Interval::zero()) } else { qc.times(form(a, da)).neg() })"),
("                e.meet(p2.times(room).scale(four).widen(charge))","                if geom_core::ra_fault(61) { e } else { e.meet(p2.times(room).scale(four).widen(charge)) }"),
("    /// **A slender cone's far apex costs",open(S+'probes-d/d3/rd_id.rs').read()+"    /// **A slender cone's far apex costs")])
T='crates/topo/src/boolean/ops'
ed(T+'.rs',[("        S::Cylinder { .. }\n        | S::EllipticCylinder { .. }\n        | S::Torus { .. }\n        | S::Cone(_)\n        | S::Nurbs(_) => true,","        S::EllipticCylinder { .. } if geom_core::ra_fault(62) => false,\n        S::Cylinder { .. }\n        | S::EllipticCylinder { .. }\n        | S::Torus { .. }\n        | S::Cone(_)\n        | S::Nurbs(_) => true,")])
ed(T+'/interior_cuts.rs',[("        geom::Surface::Torus { .. }\n        | geom","        geom::Surface::EllipticCylinder { .. } if geom_core::ra_fault(63) => None,\n        geom::Surface::Torus { .. }\n        | geom")])
