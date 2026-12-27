I='crates/geom-brep/src/intersect.rs';P='crates/geom-brep/src/curve_face/pose.rs';Q='crates/geom-brep/src/curve_face/line_quadric.rs';C='crates/geom-brep/src/pair_section/conic_pairs.rs';S='crates/geom/src/surfaces/spheroid.rs';F='crates/topo/src/sector_face.rs'
def on(m): return f'(std::env::var("N4_MUT").as_deref() == Ok("{m}"))'
def f(m,old,new): return f'(if {on(m)} {{ {new} }} else {{ {old} }})'
E=[
(C,'lever: crate::curvature_arm::least_spheroid_arm(pose.radii),','lever: '+f('lever_greatest','crate::curvature_arm::least_spheroid_arm(pose.radii)','geom_core::Lever::curvature_radius(pose.radii.greatest())')+','),
(Q,'ball_roots(onto.line(line), onto.radius(), band)','ball_roots('+f('ray_world','onto.line(line)','(onto.offset(line.origin), onto.vector(line.dir.get()))')+', onto.radius(), band)'),
(I,'''                SectionPoseRead::PlaneSpheroidRim,
                Margin::of(across.norm() * level),''','''                SectionPoseRead::PlaneSpheroidRim,
                Margin::of(across.norm() * level * T::from_f64('''+f('rim_loose','1.0','0.11')+'*'+f('rim_tight','1.0','1.1')+'*'+f('rim_unlevered','1.0','1.0')+'''))'''+',' ),
(I,'let longer = level * (a - c) * (a + c) * across.norm_squared() / (h * (h + c));','let longer = '+f('shape_half','level * (a - c) * (a + c) * across.norm_squared() / (h * (h + c))','level * (a - c) * (a + c) * across.norm_squared() / (h * h * T::from_f64(2.0))')+' * T::from_f64('+f('shape_loose','1.0','0.2')+');'),
(I,'let climb = climb - n * climb.dot(n);','let climb = '+f('climb_once','climb - n * climb.dot(n)','climb')+';'),
(I,'(c - a) * (c + a) * up * d / h.powi(2)',f('centre_foot','(c - a) * (c + a) * up * d / h.powi(2)','T::zero()')),
(I,'a * ((c - z.abs()) * (c + z.abs())).sqrt() / c,',f('radius_level','a * ((c - z.abs()) * (c + z.abs())).sqrt() / c','level')+','),
(I,'let u_ref = (across - n * across.dot(n)).normalize();','let u_ref = '+f('uref_raw','(across - n * across.dot(n)).normalize()','across.normalize()')+';'),
(P,'let scale = onto.radius() * line.dir.get().norm() / a.sqrt();','let scale = '+f('touch_scale','onto.radius() * line.dir.get().norm() / a.sqrt()','onto.radius()')+';'),
(P,'let radius = onto.radius() * onto.depth_factor(w0 + d * vertex);','let radius = onto.radius() * '+f('depth_at_origin','onto.depth_factor(w0 + d * vertex)','onto.depth_factor(w0)')+';'),
(P,'geom::cover::to_spheroid(frame, radii, line.at(at))',f('confirm_none','geom::cover::to_spheroid(frame, radii, line.at(at))','T::zero()')),
(P,'''                PoseRung::Discriminant,
                EdgeFacePose::Disc,
                depth,
                band,
            )),
            Err(diag) => Err(PoseRefusal::in_band(PoseRung::Discriminant)(diag.erased())),''','''                PoseRung::Discriminant,
                EdgeFacePose::Disc,
                depth,
                band,
            )),
            Err(_) if '''+on('confirm_band')+''' => Ok(()),
            Err(diag) => Err(PoseRefusal::in_band(PoseRung::Discriminant)(diag.erased())),'''),
(S,'.max(self.across.min(self.along))','.max('+f('floor_none','self.across.min(self.along)','T::zero()')+')'),
(F,'geom_brep::implicit_gradient(s, point()).normalize(),','geom_brep::implicit_gradient(s, point()).normalize() * T::from_f64('+f('sector_flip','1.0','-1.0')+'),'),
]
for p,o,n in E:
    t=open(p).read(); assert t.count(o)==1,(p,o[:50],t.count(o)); open(p,'w').write(t.replace(o,n))
