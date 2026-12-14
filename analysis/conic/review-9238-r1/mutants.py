# REVIEW-9238 mutant runner: one textual mutant at a time over pcurve_cache.rs (head + inert probe hooks), run against the lane's kill set at both eps.
import subprocess, sys, os, shutil
SRC='/home/user/cad/crates/geom-brep/src/pcurve_cache.rs'
PRISTINE=os.path.expanduser('~/.local/share/cad-work/review-9238/mut/pristine.rs')
if not os.path.exists(PRISTINE): shutil.copy(SRC, PRISTINE)
base=open(PRISTINE).read()
i0=base.index('fn first_degree_sup<T: Real>'); i1=base.index('/// **A spiric image\'s copies of its carrier')
v0=base.index('fn first_degree_sup_vec<T: Real>'); v1=base.index('/// **Check 4 on a plane for a conic')
def region(lo,hi,old,new,count=1):
    seg=base[lo:hi]; assert seg.count(old)>=1, old
    return base[:lo]+seg.replace(old,new,count)+base[hi:]
M={
 'M1_mean_only': lambda: region(i0,i1,'let (b_own, b_mean) = (bound(own), bound(mean));','let (b_own, b_mean) = (bound(mean), bound(mean));'),
 'M2_own_only': lambda: region(i0,i1,'let (b_own, b_mean) = (bound(own), bound(mean));','let (b_own, b_mean) = (bound(own), bound(own));'),
 'M3_mean_is_vertex': lambda: region(i0,i1,'let mean = sin_a * (v_v + v.at(t0 + T::pi())) * half;','let mean = sin_a * v_v;'),
 'M4_no_slope_charge': lambda: region(i0,i1,'b_own.min(b_mean) + (cos_a.abs() + sin_a.abs()) * slope.abs() * w','b_own.min(b_mean)'),
 'M5_short_cancelling': lambda: region(i0,i1,'let short = (one - beta).powi(2) / (one + bb);','let short = one - ecc;'),
 'M6_half_H': lambda: region(i0,i1,'first_degree_sup_vec(miss, w) +','first_degree_sup_vec(miss, w) * half +'),
 'M7_half_R': lambda: region(i0,i1,'first_degree_sup([rem(0), rem(1), rem(2)], w) +','first_degree_sup([rem(0), rem(1), rem(2)], w) * half +'),
 'X1_greater_split': lambda: region(i0,i1,'b_own.min(b_mean)','b_own.max(b_mean)'),
 'X2_no_drift': lambda: region(i0,i1,'first_degree_sup([rem(0), rem(1), rem(2)], w) + drift(big_a)','first_degree_sup([rem(0), rem(1), rem(2)], w)'),
 'X3_middle_is_start': lambda: region(i0,i1,'let m = (s0 + s1) * half;','let m = s0;'),
 'X4_half_width': lambda: region(i0,i1,'let w = (s1 - s0).abs() * half;','let w = (s1 - s0).abs() * half * half;'),
 'X5_no_bend_scalar': lambda: region(i0,i1,'d[2].abs() * bend','d[2].abs() * T::zero()'),
 'X5v_no_bend_vec': lambda: region(v0,v1,'d[2].norm() * bend','d[2].norm() * T::zero()'),
 'X6_no_reach_scalar': lambda: region(i0,i1,'d[1].abs() * reach','d[1].abs() * T::zero()'),
 'X6v_no_reach_vec': lambda: region(v0,v1,'d[1].norm() * reach','d[1].norm() * T::zero()'),
 'X7_turn_no_amplitude': lambda: region(i0,i1,'(d[0] + d[2]).abs() + (d[1].powi(2) + d[2].powi(2)).sqrt()','(d[0] + d[2]).abs()'),
 'X7v_turn_no_amplitude_vec': lambda: region(v0,v1,'(d[0] + d[2]).norm() + harmonic_sup(d[2], d[1])','(d[0] + d[2]).norm()'),
 'X8_along_jet_no_second': lambda: region(i0,i1,'[j[0].value, j[1].value, j[2].value]','[j[0].value, j[1].value, T::zero()]'),
 'X8b_along_jet_no_first': lambda: region(i0,i1,'[j[0].value, j[1].value, j[2].value]','[j[0].value, T::zero(), j[2].value]'),
 'X9_free_jet_no_l': lambda: region(i0,i1,'b * k - a * s + l,','b * k - a * s,'),
 'X10_R_no_vertex_radial': lambda: region(i0,i1,'sin_a * vj[i] - at_vertex + big_a * ecc * cos_less_one[i]','sin_a * vj[i] + big_a * ecc * cos_less_one[i]'),
 'X11_d1_no_root': lambda: region(i0,i1,'d1 * (big_a * root * sin_e[i])','d1 * (big_a * sin_e[i])'),
 'X12_R_no_ecc_term': lambda: region(i0,i1,'sin_a * vj[i] - at_vertex + big_a * ecc * cos_less_one[i]','sin_a * vj[i] - at_vertex'),
 'X13_reach_unclamped': lambda: region(i0,i1,'let reach = w.min(T::pi() * half).sin();','let reach = w.sin();'),
 'X13v_reach_unclamped_vec': lambda: region(v0,v1,'let reach = w.min(T::pi() * half).sin();','let reach = w.sin();'),
 'X14_bend_unclamped': lambda: region(i0,i1,'let bend = (w.min(T::pi()) * half).sin().powi(2) * T::from_f64(2.0);','let bend = (w * half).sin().powi(2) * T::from_f64(2.0);'),
 'X15_local_only_scalar': lambda: region(i0,i1,'    local.min(turn)\n}\n\n/// A free or a conic','    local\n}\n\n/// A free or a conic'),
 'X15v_local_only_vec': lambda: region(v0,v1,'local.min(turn)','local'),
 'X16_turn_only_scalar': lambda: region(i0,i1,'    local.min(turn)\n}\n\n/// A free or a conic','    turn\n}\n\n/// A free or a conic'),
 'X16v_turn_only_vec': lambda: region(v0,v1,'local.min(turn)','turn'),
 'X17_lever_no_A': lambda: base.replace('let lever = |a_len: T| (sin_a * v_sup).max(a_len.abs());','let lever = |a_len: T| { let _ = a_len; sin_a * v_sup };',1),
 'X18_mint_ecc_centre_form': lambda: base.replace('let ecc = T::one() - r_v.dot(ra) / ra.dot(ra);','let ecc = (T::zero() - (r_v - ra).dot(ra)) / ra.dot(ra);',1),
 'X19_H_no_vertex_term': lambda: region(i0,i1,'let at_vertex = if i == 0 { d0 * c } else { d0 * T::zero() };','let at_vertex = d0 * T::zero();'),
 'X20_cos_less_one_plain': lambda: region(i0,i1,'let bent = T::zero() - two * (phi * half).sin().powi(2);','let bent = cp - one;'),
}
names=sys.argv[1:] or list(M)
FILT='test(/focal|pcurve_cone_section|a_far_sections_chart_image|flat_cone/) and not test(/review_9238/)'
for n in names:
    src=M[n](); assert src!=base, n
    open(SRC,'w').write(src)
    out=[]
    for eps in ['1e-9','1e-12']:
        env=dict(os.environ, CAD_FUZZ_EFFORT='3', CAD_TOLERANCE_EPS=eps)
        r=subprocess.run(['cargo','nextest','run','--profile','ci','-p','geom-brep','--ignore-default-filter','-j','2','--no-fail-fast','-E',FILT],cwd='/home/user/cad',env=env,capture_output=True,text=True)
        txt=r.stdout+r.stderr
        if 'error: could not compile' in txt or 'error[' in txt:
            out.append((eps,'BUILD-ERROR',[l for l in txt.splitlines() if l.startswith('error')][:3])); break
        fails=sorted(set(l.split()[-1] for l in txt.splitlines() if l.strip().startswith('FAIL')))
        summ=[l.strip() for l in txt.splitlines() if 'Summary' in l]
        out.append((eps,'KILLED' if fails else 'SURVIVED',fails,summ))
    open(SRC,'w').write(base)
    print(n,out,flush=True)
