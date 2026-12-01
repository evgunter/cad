import os,collections,sys
def load(d):
    out={}
    for f in os.listdir(d):
        t={}
        for l in open(os.path.join(d,f)):
            p,w,n=l.rstrip('\n').split('\t'); t[(p,w)]=int(n)
        out[f]=t
    return out
h,b=load('tally/head'),load('tally/base')
print("tests with a tally: head",len(h),"base",len(b),"only head",len(set(h)-set(b)),"only base",len(set(b)-set(h)))
for f in sorted(set(b)-set(h))[:10]: print("  only base:",f)
onlyh=sorted(set(h)-set(b))
print("  only head (sample):",onlyh[:12])
delta=collections.Counter(); tests=collections.defaultdict(set)
tot_h=collections.Counter(); tot_b=collections.Counter()
for f in set(h)&set(b):
    for k in set(h[f])|set(b[f]):
        d=h[f].get(k,0)-b[f].get(k,0)
        tot_h[k]+=h[f].get(k,0); tot_b[k]+=b[f].get(k,0)
        if d: delta[k]+=d; tests[k].add(f)
print("decisions over the common tests: head",sum(v for (p,w),v in tot_h.items() if w!='LoggedEscalation'),"base",sum(v for (p,w),v in tot_b.items() if w!='LoggedEscalation'))
print("classes (predicate, outcome) whose count differs in some common test:")
for k,d in sorted(delta.items(), key=lambda kv:-abs(kv[1])):
    print(f"  {k[0]:40s} {k[1]:17s} net {d:+9d}  in {len(tests[k]):5d} tests   (base total {tot_b[k]}, head total {tot_h[k]})")
# per-test: any class other than the expected ones that moved
expected={('dihedral_wedge','Zero'),('tangent_second_order','Zero'),('tangent_tube_margin','Zero'),('material_wedge_side','Zero'),('bool_rim_face_opposed','Zero'),('bool_touch_sheets_part','Zero'),('bool_rider_wall_side','Zero'),('bool_rider_wall_bend_across','Zero'),('pcurve_singular_turn','Zero')}
odd=collections.defaultdict(list)
for k in delta:
    if k in expected or k[0]=='reach_inversion': continue
    for f in sorted(tests[k]): odd[k].append((f,h[f].get(k,0)-b[f].get(k,0)))
print("classes outside the Zero re-reads and the backstop:",len(odd))
for k,v in sorted(odd.items()):
    print(" ",k,len(v),"tests; e.g.",v[:4])
print("\n== the nine decisions, their gates and straddle rows: totals over common tests (base -> head)")
nine=['dihedral_wedge','tangent_second_order','tangent_tube_margin','material_wedge_side','bool_rim_face_opposed','bool_touch_sheets_part','bool_rider_wall_side','bool_rider_wall_bend_across','pcurve_singular_turn','reach_inversion','dihedral_arm','dihedral_sign','material_cusp_side','pcurve_singular_sheet','bool_rider_wall_coplanar','gradient_alignment_lever','tangent_gap_orientation']
for p in sorted(set(k[0] for k in list(tot_h)+list(tot_b))):
    if p in nine or 'straddle' in p:
        for w in ['Positive','Negative','Zero','Undecided','LoggedEscalation']:
            a,c=tot_b.get((p,w),0),tot_h.get((p,w),0)
            if a or c: print(f"  {p:34s} {w:17s} {a:10d} -> {c:10d}  ({c-a:+d}; differs in {len(tests.get((p,w),()))} tests)")
print("\n== every Undecided / LoggedEscalation class that differs, with its tests")
for k in sorted(delta):
    if k[1] in('Undecided','LoggedEscalation'):
        print(" ",k,delta[k],sorted(tests[k])[:6])
print("\n== tests carrying the negative nets (suspected time- or seed-bounded)")
neg=collections.Counter()
for k,d in delta.items():
    for f in tests[k]:
        if h[f].get(k,0)<b[f].get(k,0): neg[f]+=1
for f,n in neg.most_common(30): print(f"  {n:4d} classes fell in {f}")
