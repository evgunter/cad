import sys,subprocess
p='crates/topo/src/injective.rs'
M={
'M5_shift_wrong_dir': ('.map(|u| u + turns(turns_toward(u, self.toward))),', '.map(|u| u - turns(turns_toward(u, self.toward))),'),
'M6_lat_other_branch': ('Axis::V => geom::Azimuth::of(z, (x.powi(2) + y.powi(2)).sqrt()).about_middle(),', 'Axis::V => geom::Azimuth::of(z, (x.powi(2) + y.powi(2)).sqrt()).about_middle().map(|v| Interval::pi() - v),'),
'M7_no_rho_guard': ('if !(rho2.is_certified() && rho2.lo() > 0.0) {\n            return whole_line();', 'if false {\n            return whole_line();'),
'M8_no_width_sphere': ('Surface::Sphere { .. } => -FRAC_PI_2 < y.0 && y.1 < FRAC_PI_2 && x.1 - x.0 < TURN,', 'Surface::Sphere { .. } => -FRAC_PI_2 < y.0 && y.1 < FRAC_PI_2,'),
'M9_toward_wrong_end': ('let t = if o.ends[0] == c.vertex { t0 } else { t1 };', 'let t = if o.ends[0] == c.vertex { t1 } else { t0 };'),
'M10_le_pole': ('-FRAC_PI_2 < y.0 && y.1 < FRAC_PI_2 && x.1', '-FRAC_PI_2 <= y.0 && y.1 <= FRAC_PI_2 && x.1'),
'M11_U_rate_sign': ('Axis::U => (x * dy - y * dx) / rho2,', 'Axis::U => (y * dx - x * dy) / rho2,'),
'M12_lat_no_abs_rho': ('Axis::V => geom::Azimuth::of(z, (x.powi(2) + y.powi(2)).sqrt()).about_middle(),', 'Axis::V => geom::Azimuth::of(z, x).about_middle(),'),
}
name=sys.argv[1]; a,b=M[name]
s=open(p).read(); assert s.count(a)==1,(name,s.count(a)); open(p,'w').write(s.replace(a,b))
