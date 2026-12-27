import subprocess,sys,os,re
W='/root/.local/share/cad-work/ovoid/rev-n4'; N='/tmp/claude-0/s/931986972901/scratchpad/n4'
os.chdir(W)
I='crates/geom-brep/src/intersect.rs';P='crates/geom-brep/src/curve_face/pose.rs';Q='crates/geom-brep/src/curve_face/line_quadric.rs';C='crates/geom-brep/src/pair_section/conic_pairs.rs';S='crates/geom/src/surfaces/spheroid.rs'
M={
'j_lever_at_call_site':(C,'crate::curvature_arm::least_spheroid_arm(pose.radii)','geom_core::Lever::curvature_radius(pose.radii.greatest())'),
's_ray_image_in_world':(Q,'ball_roots(onto.line(line), onto.radius(), band)','ball_roots((onto.offset(line.origin), onto.vector(line.dir.get())), onto.radius(), band)'),
'u_parallel_through_the_band':(I,'''                SectionPoseRead::PlaneSpheroidRim,
                Margin::of(across.norm() * level),''','''                SectionPoseRead::PlaneSpheroidRim,
                Margin::of(across.norm() * level * T::from_f64(0.11)),'''),
'u2_aslant_from_half_eps':(I,'''                SectionPoseRead::PlaneSpheroidRim,
                Margin::of(across.norm() * level),''','''                SectionPoseRead::PlaneSpheroidRim,
                Margin::of(across.norm() * level * T::from_f64(1.1)),'''),
't_shape_halved':(I,'across.norm_squared() / (h * (h + c))','across.norm_squared() / (h * h * T::from_f64(2.0))'),
'd_one_projection':(I,'let climb = climb - n * climb.dot(n);','')
,
'v_radius_at_offset':(I,'a * ((c - z.abs()) * (c + z.abs())).sqrt() / c','level'),
'w_touch_scale_least':(P,'let scale = onto.radius() * line.dir.get().norm() / a.sqrt();','let scale = onto.radius();'),
'x_undecided_scale':(P,'''                line_spheroid_read(line, (frame, radii), band).pose''','''                line_spheroid_read(line, (frame, radii), band).pose'''),
'y_depth_on_image_only_in_miss':(S,'.max(self.across.min(self.along))','.max(T::one())'),
'z_confirm_at_shift':(P,'line.at(at)','line.at(at + scale)'),
}
for name in sys.argv[1:]:
    f,a,b=M[name]; t=open(f).read(); assert t.count(a)==1,(name,t.count(a))
    open(f,'w').write(t.replace(a,b))
    try:
        r=subprocess.run(f'. {N}/env.sh; local-scripts/with-build-slot.sh --express 600 -- cargo test --no-run -p geom-brep --test all',shell=True,capture_output=True,text=True,executable='/bin/bash')
        m=re.search(r'tests/all.rs \((.*)\)',r.stderr)
        if not m: print(name,'BUILD',r.stderr[-600:],flush=True); continue
        for e in ('1e-9','1e-6','1.37e-12'):
            r=subprocess.run([m.group(1),'spheroid','carrier_resolution','route','section'],env=dict(os.environ,CAD_TOLERANCE_EPS=e),capture_output=True,text=True,cwd=W+'/crates/geom-brep')
            fails=re.findall(r'^test (\S+) \.\.\. FAILED',r.stdout,re.M); print(name,e,re.findall(r'\d+ passed; \d+ failed',r.stdout),fails[:4],flush=True)
    finally: open(f,'w').write(t)
