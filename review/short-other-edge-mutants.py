import subprocess, sys, re
P='/home/user/rev/crates/topo/src/injective.rs'
orig=open(P).read()
M={
 # admit the far end for every curve corner (conic, run, curved O) AND on the run path's re-clear (M6+M7+M9)
 'Mall': [('''    let far = through
        .filter(|th| !th.conic && !th.corner.run)
        .and_then(|th| {
            let o = piece.boundary.edges.get(th.corner.other)?;
            straight(surface, o, th.corner.vertex)?;
            Some(far_end(o, th.corner.vertex))
        });''','''    let far = through
        .and_then(|th| {
            let o = piece.boundary.edges.get(th.corner.other)?;
            Some(far_end(o, th.corner.vertex))
        });'''),
   ('clear((rb.0.min(on.reach.lo()), rb.1.max(on.reach.hi())), None)?','clear((rb.0.min(on.reach.lo()), rb.1.max(on.reach.hi())), far)?')],
 # M6 + line_onward's `passes` dropped
 'M6p': [('clear((rb.0.min(on.reach.lo()), rb.1.max(on.reach.hi())), None)?','clear((rb.0.min(on.reach.lo()), rb.1.max(on.reach.hi())), far)?'),
   ('if !(passes && share.is_finite() && share >= 0.0) {','if !(share.is_finite() && share >= 0.0) { let _ = passes;')],
 # M6 + passes dropped + run path's `!beside.is_empty()` dropped
 'M6pb': [('clear((rb.0.min(on.reach.lo()), rb.1.max(on.reach.hi())), None)?','clear((rb.0.min(on.reach.lo()), rb.1.max(on.reach.hi())), far)?'),
   ('if !(passes && share.is_finite() && share >= 0.0) {','if !(share.is_finite() && share >= 0.0) { let _ = passes;'),
   ('if !beside.is_empty() || !apart(other.of((x, y)), &others, periodic(surface, other))','if { let _ = &beside; false } || !apart(other.of((x, y)), &others, periodic(surface, other))')],
 # the read edge's far end admitted too, in both line corners
 'M10': [('''        &[c.vertex, far_end(o, c.vertex)],
        band,
    )
    .ok_or(Unpresented::Local)?;''','''        &[c.vertex, far_end(o, c.vertex), far_end(e, c.vertex)],
        band,
    )
    .ok_or(Unpresented::Local)?;'''),
   ('''        &[c.vertex, far_end(o, c.vertex)],
    )
    .ok_or(Unpresented::Local)?;''','''        &[c.vertex, far_end(o, c.vertex), far_end(e, c.vertex)],
    )
    .ok_or(Unpresented::Local)?;''')],
 # one ulp on the wrong side
 'U1plane': [('|_, _, [_, v]| v.0 > 0.0,','|_, _, [_, v]| v.0.next_up() > 0.0,')],
 'U2within': [('(r0 <= c0 || lo > r0) && (r1 >= c1 || hi < r1)','(r0 <= c0 || lo.next_up() > r0) && (r1 >= c1 || hi.next_down() < r1)')],
 'U3graph': [('meeting.all(|l| if g.above { ell.0 > l.1 } else { ell.1 < l.0 })','meeting.all(|l| if g.above { ell.0.next_up() > l.1 } else { ell.1.next_down() < l.0 })')],
 # plane corner reads walls over the reach only where they meet R... check walls against y>0 only at the cell: drop the vertex widening (sanity): skip
}
names=sys.argv[1:] or list(M)
for n in names:
    s=orig
    for a,b in M[n]:
        assert s.count(a)==1,(n,a[:60],s.count(a))
        s=s.replace(a,b)
    open(P,'w').write(s)
    try:
        r=subprocess.run(['cargo','test','-p','topo','--lib','injective::','--','--test-threads=4'],cwd='/home/user/rev',capture_output=True,text=True,timeout=1500)
        out=r.stdout+r.stderr
        fails=re.findall(r'^test (\S+) \.\.\. FAILED',out,re.M)
        res=re.findall(r'test result: .*',out)
        errs=re.findall(r'^error(\[E\d+\])?: .*',out,re.M)
        print(f'== {n}: {res[-1] if res else "NO RESULT"} errs={errs[:3]}')
        for f in fails: print('   RED', f)
        sys.stdout.flush()
    finally:
        open(P,'w').write(orig)
