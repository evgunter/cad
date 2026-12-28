"""Plants one fault at a time in a worktree of the PR and runs the quadrature's rows."""
import subprocess,sys,os
R=os.environ.get('RV_R','/home/user/rv-w/'); Q='crates/geom-brep/src/props/quad/'; C=Q+'curve.rs'; T=Q+'trimmed.rs'
M=[
('second-order terms of the swept area dropped',C,'e_v * var_u + e_u * var_v + (e_v * var_e_u + e_u * var_e_v) * half','{ let _ = (var_e_u, var_e_v, half); e_v * var_u + e_u * var_v }'),
('arc left out of the box that holds the swept area',T,'bu = Interval::hull(bu, pt(u));\n                    bv = Interval::hull(bv, pt(v));','let _ = (u, v, &mut bu, &mut bv);'),
('anything under 1e-6 called rounding',C,'rounding: beside <= SETTLED * all','rounding: beside <= 1e-6 * all'),
('lune of a chord-read cell not charged',T,'.fold(0.0, |sum, (_, c)| sum + c.lune_f);','.fold(0.0, |sum, (_, c)| sum + 0.0 * c.lune_f);'),
('lune said not to narrow',T,'(self.beside + lunes, self.narrows + lunes)','(self.beside + lunes, self.narrows)'),
('a backward piece keeps its arc forward',T,'self.arc = self.arc.map(Arc::reversed);',''),
('arc read at its own ends, not the walk\'s',T,'let arc = piece.arc.as_ref()?.between(c.a, c.b);','let arc = piece.arc.clone()?;'),
('arcs cost nothing in a round',T,'(0, W_ARC * images * (IMAGE_INIT_PIECES << round))','(0, 0 * W_ARC * images * (IMAGE_INIT_PIECES << round))'),
('reading over a part of the box: reach a thousandth',T,'let reach = certified_hi(pt(col_f) * pt(v_reach));','let reach = 1e-3 * certified_hi(pt(col_f) * pt(v_reach));'),
('piece brackets\' widths dropped from the bound',C,'x - c[0]\n','pt(mid(x - c[0]))\n'),
('weight not asked positive',C,'(w.0[0].is_certified() && certified_lo(w.0[0]) > 0.0)','(w.0[0].is_certified())'),
('the last u span read for every one',C,'let cell = self.column(i)?.get(j)?;','let cell = self.column(if i + 1 < self.cells.len() { i } else { 0 })?.get(j)?;'),
('the swept area at the arc\'s middle f',T,'let beside = arc.beside * chart.flux(over.0, over.1).mag();','let beside = arc.beside * mid(chart.flux(over.0, over.1)).abs();'),
]
env=dict(os.environ,CARGO_TARGET_DIR=os.environ.get('RV_T','/home/user/rv-mut'),CARGO_PROFILE_DEV_DEBUG='0',CARGO_INCREMENTAL='0',CARGO_BUILD_JOBS='2',CAD_TOLERANCE_EPS='1e-9')
def run(name):
    b=subprocess.run(['cargo','test','-q','--no-run','-p','geom-brep','--lib'],cwd=R,env=env,capture_output=True,text=True)
    if b.returncode: print('FAULT',name,'| BUILD',[l for l in b.stderr.splitlines() if l.startswith('error')][:3],flush=True); return
    t=subprocess.run(['cargo','test','-q','-p','geom-brep','--lib','--','props::quad::curve','props::quad::trimmed::arc_rows','rational_arm','lune','knots','--test-threads=2'],cwd=R,env=env,capture_output=True,text=True)
    red=sorted({l.split()[0].replace('props::quad::','') for l in t.stdout.splitlines() if l.startswith('    ') and '::' in l and len(l.split())==1})
    print('FAULT',name,'| red',len(red),red[:6],[l for l in t.stdout.splitlines() if 'test result' in l][:1],flush=True)
sel=sys.argv[1:]
if not sel or 'base' in sel: run('none')
for n,(name,f,a,b) in enumerate(M):
    if sel and str(n) not in sel: continue
    s=open(R+f).read()
    if s.count(a)<1: print('FAULT',name,'NOT FOUND',flush=True); continue
    open(R+f,'w').write(s.replace(a,b,1))
    try: run(name)
    finally: open(R+f,'w').write(s)
