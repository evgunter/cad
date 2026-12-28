"""no-question work by exclusive category: cat.py stacks.txt [outer-regex]"""
import sys,re
from collections import Counter
C=[('wall speeds (speed_sup/chart_speeds)',r'speed_sup@|chart_speeds'),
('march',r'\bmarch::march|<march@|march@march|newton_refine|settle_with|trace_points'),
('refine/halve/fit of a branch',r'fit_minimum|halve_spans|refine_by_certificate[^<]*@refine'),
('tube ladder (climb_tube/one_rung/limb_three)',r'climb_tube|one_rung|limb_three|narrowest_proving'),
('node ends/cubes',r'node_ends|cube_ends|tangency_in|crossing_cube'),
('Hermite/branches/ends',r'branches@ends|through_seed|closed_loops'),
('hull/first subdivide',r'subdivide'),
('carrier image',r'carrier_image'),
('foot/projection',r'project_from_seed|invert_within|nearest'),
('structural_via (rest)',r'structural_via'),
('face_flux/volume',r'face_flux|mass_prop|rederive'),
('offset fit doors',r'offset_fit'),
('embedded',r'embedded|clearance'),
('boolean pipeline',r'boolean'),
('splitting',r'splitting'),]
flt=sys.argv[2] if len(sys.argv)>2 else '-'
cn=Counter(); rest=Counter(); tot=allt=0; roots={}
for l in open(sys.argv[1]):
    n,op,ou,inn,s=l.rstrip('\n').split('\t'); n=int(n); allt+=n
    if not re.fullmatch(flt,ou): continue
    tot+=n
    for name,r in C:
        if re.search(r,s): cn[name]+=n; break
    else:
        fr=[x for x in s.split('<') if not re.search(r'@(lib|local|option|iterator|map|mod|interval|arith|steplog|function|ops|once|try_trait|drain|spec_\w+|k_stats|unwind_safe|panicking|panic|lifecycle|unix|boxed|backtrace|closure|adapters|result|range|iter|sym)\.rs|\?\?',x)]
        rest[' < '.join(x.split('::')[-1][-50:] for x in fr[:9])]+=n
print(f'{tot} of {allt} samples: {tot/allt:.1%}')
for k,n in cn.most_common(): print(f'{n/tot:6.1%} of it, {n/allt:6.2%} of all  {k}')
print(f'{sum(rest.values())/tot:6.1%} rest'); 
for k,n in rest.most_common(14): print(f'   {n/tot:6.2%} {k}')
