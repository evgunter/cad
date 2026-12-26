import re,sys
root=sys.argv[1]
def sub(f,old,new,n=1):
    p=f"{root}/{f}"; s=open(p).read()
    assert s.count(old)>=1,(f,old,s.count(old))
    if n==1: assert s.count(old)==1,(f,old,s.count(old))
    open(p,"w").write(s.replace(old,new))
M='std::env::var("MUT").is_ok_and(|m| m == "%s")'
# profile
sub("crates/profile/src/structure.rs","    if depth.is_multiple_of(2) {","    if (%s && depth == 0) || (!%s && depth.is_multiple_of(2)) {"%(M%"P1",M%"P1"))
sub("crates/profile/src/structure.rs","            .filter(|&&j| depth(j) == Some(around.len() - 1));","            .filter(|&&j| if %s { depth(j) == Some(0) } else { depth(j) == Some(around.len() - 1) });"%(M%"P2"))
sub("crates/profile/src/validate.rs","        (self.validate(tol).err()).map(|refused| refused.renumbered(|i| at[i]))","        (self.validate(tol).err()).map(|refused| refused.renumbered(|i| if %s { i } else { at[i] }))"%(M%"P3"))
sub("crates/profile/src/validate.rs","            let role = role_at(within[li].len());","            let role = if %s { if li == 0 { LoopRole::Outer } else { LoopRole::Hole } } else { role_at(within[li].len()) };"%(M%"P4"))
sub("crates/profile/src/validate.rs","                    within[i].push(j);","                    if !(%s && loop_segs[i].len() == 1) { within[i].push(j); }"%(M%"P5"))
# sweep
sub("crates/sweep/src/revolve/mod.rs","            let holes = region.holes().iter().map(|hole| (hole, reverse && !full));","            let holes = region.holes().iter().map(|hole| (hole, reverse && (%s || !full)));"%(M%"S1"))
sub("crates/sweep/src/revolve/full.rs","            let (cavity, grafted) = insert_pocket(body, solid, hole, origin)?;","            let into = if %s { body.solids().next().map_or(solid, |s| s.0) } else { solid };\n            let (cavity, grafted) = insert_pocket(body, into, hole, origin)?;"%(M%"S2"))
sub("crates/sweep/src/skin.rs","        [region] => Ok(region),","        [region] => Ok(region),\n        [region, ..] if %s => Ok(region),"%(M%"S3"))
sub("crates/sweep/src/revolve/partial.rs","            let joint = section_centre(loops[region.outer]);","            let joint = section_centre(loops[if %s { 0 } else { region.outer }]);"%(M%"S4"))
sub("crates/sweep/src/revolve/full.rs","                loop_index: li,\n                gap,\n            };","                loop_index: if %s { 0 } else { li },\n                gap,\n            };"%(M%"S5"))
sub("crates/sweep/src/swept.rs","            let (ring, ring_vertex) = plant_hole_ring(body, anchor, points[li][0], tol)?;","            let (ring, ring_vertex) = plant_hole_ring(body, if %s { hes[0][0] } else { anchor }, points[li][0], tol)?;"%(M%"S6"))
sub("crates/sweep/src/revolve/full.rs","                if classes[li].verts.iter().any(|v| v.pinned) {","                if !%s && classes[li].verts.iter().any(|v| v.pinned) {"%(M%"S7"))
sub("crates/sweep/src/path_sweep.rs","    for sheet in &lamina.sheets {","    for sheet in lamina.sheets.iter().take(if %s { 1 } else { usize::MAX }) {"%(M%"S8"))
sub("crates/sweep/src/skin.rs","            regions: several.len(),","            regions: several.len() + usize::from(%s),"%(M%"S9"))
# editor
sub("crates/editor-core/src/eval/anchor.rs","                member: at.member_of_step(0).clone(),\n            });","                member: if %s { Vec::new() } else { at.member_of_step(0).clone() },\n            });"%(M%"E1"))
sub("crates/editor-core/src/program.rs","            partition.openings.extend(ids.first());","            if %s { partition.openings.extend(ids.iter()); } else { partition.openings.extend(ids.first()); }"%(M%"E2"))
sub("crates/editor-core/src/eval/mod.rs","            h.write_tag(cap(*c));\n            region(h, r);","            h.write_tag(cap(*c));\n            if !%s { region(h, r); }"%(M%"E3"))
sub("crates/editor-core/src/eval/mod.rs","        RoleSeg::RevolveCap(m, r) => {\n            h.write_tag(mer(*m));\n            region(h, r);","        RoleSeg::RevolveCap(m, r) => {\n            h.write_tag(mer(*m));\n            if !%s { region(h, r); }"%(M%"E4"))
sub("crates/editor-core/src/names/words.rs","    if by.lacks(feature) {\n        return Sentence::from(\"\");","    if %s || by.lacks(feature) {\n        return Sentence::from(\"\");"%(M%"E5"))
sub("crates/editor-core/src/refactor.rs","            RegionRef::Drawn { step, member } => RegionRef::Drawn {\n                step: self.step(step)?,","            RegionRef::Drawn { step, member } => RegionRef::Drawn {\n                step: if %s { step } else { self.step(step)? },"%(M%"E6"))
sub("crates/editor-core/src/names/role.rs","        if let RegionRef::Drawn { member, .. } = &mut r {\n            self.indices(member)?;","        if let RegionRef::Drawn { member, .. } = &mut r && !%s {\n            self.indices(member)?;"%(M%"E7"))
sub("crates/editor-core/src/names/emit_sweep.rs","                let role = |end| RoleSeg::RevolveCap(end, region_at(pieces, r.loops.outer));","                let role = |end| RoleSeg::RevolveCap(if %s { MeridianEnd::Start } else { end }, region_at(pieces, r.loops.outer));"%(M%"E8"))
sub("crates/editor-core/src/names/words.rs","    if member.is_empty() {\n        sentence!(\" over \", lp)","    if member.is_empty() || %s {\n        sentence!(\" over \", lp)"%(M%"E9"))
sub("crates/editor-core/src/names/emit_sweep.rs","    for r in &built.regions {\n        for (end, face) in [(CapEnd::End, r.end_cap), (CapEnd::Start, r.start_cap)] {","    for r in &built.regions {\n        for (end, face) in if %s { [(CapEnd::Start, r.end_cap), (CapEnd::End, r.start_cap)] } else { [(CapEnd::End, r.end_cap), (CapEnd::Start, r.start_cap)] } {"%(M%"E10"))
