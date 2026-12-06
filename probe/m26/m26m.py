import re,collections,sys
T='/root/.local/share/cad-work/boxfinish-m4/tr22/'; tag=sys.argv[1]
def spans(s): return tuple((float(a),float(b)) for a,b in re.findall(r'=\[([^,\]]+),([^\]]+)\]',s))
box={}
for l in open(T+tag+'.tsv',errors='replace'):
    if l.startswith('NOTE\tLEAF\t'):
        p=l.split('\t'); box[p[2]]=spans(p[3])
enc={}; aff={}; mem=collections.defaultdict(list)
for l in open(T+tag+'.m20',errors='replace'):
    p=l.rstrip('\n').split('\t')
    if p[0]=='MEAS':
        m=re.search(r'lo: ([^,]+), hi: ([^,]+),',p[3]); 
        if not m or p[1] not in box or not re.search(r'\|l\d+$',p[1]): continue
        d=p[1].rsplit('|',1)[0]; enc[(d,box[p[1]],p[2])]=(float(m.group(1)),float(m.group(2)),re.search(r'dim: (\w+)',p[3]).group(1),p[1])
    elif p[0]=='MEASA':
        m=re.search(r'SymId\((\d+)\)',p[2])
        if len(p)>=6 and p[3] in('Positive','Negative','Zero','Undecided','Straddle') or len(p)>=6:
            try: aff[(p[1],m.group(1))]=(p[3],int(p[4]),float(p[5]),float(p[6]))
            except (ValueError,IndexError): aff[(p[1],m.group(1))]=(p[3],0,float('nan'),float('nan'))
        else: aff[(p[1],m.group(1) if m else '')]=(p[3] if len(p)>3 else '?',0,float('nan'),float('nan'))
    elif p[0]=='MEASF':
        m=re.search(r'value: ([^,]+),',p[4])
        if m: mem[(p[1],spans(p[2]),p[3])].append(float(m.group(1)))
sym={}
for l in open(T+tag+'.m20',errors='replace'):
    if l.startswith('MEAS\t'):
        p=l.split('\t'); m=re.search(r'SymId\((\d+)\)',p[3])
        if m: sym[p[1]+'|'+p[2]]=m.group(1)
rows=[]
for k,(lo,hi,dim,ctx) in enc.items():
    ms=mem.get(k)
    if not ms: continue
    a=aff.get((ctx,sym.get(ctx+'|'+k[2],'')))
    rows.append((k[0],k[2],dim,max(h-l for l,h in k[1]),lo,hi,min(ms),max(ms),len(ms),a))
print('measure nodes on leaves',len(enc),'with member replays',len(rows),'affine lines',len(aff))
out=0; rat=[]; arat=[]
for d,n,dim,w,lo,hi,mn,mx,c,a in rows:
    if mn<lo or mx>hi: out+=1
    sp=mx-mn; r=(hi-lo)/sp if sp>0 else float('inf'); rat.append(r)
    ar=None
    if a and a[2]==a[2]: ar=(a[3]-a[2])/sp if sp>0 else float('inf'); arat.append((ar,r))
    if '-v' in sys.argv: print('%-70s n%s %s boxw %.3g | enclosure [%.12g, %.12g] w %.3g | members [%.12g, %.12g] spread %.3g (n=%d) | ratio %.3g | affine %s'%(d[-70:],n[:4],dim,w,lo,hi,hi-lo,mn,mx,sp,c,r,(a and '%s fl%d w %.3g ratio %.3g'%(a[0],a[1],a[3]-a[2],ar if ar else float('nan')))))
fin=sorted(x for x in rat if x!=float('inf'))
print('members outside the enclosure:',out,'| leaves whose members all agree (spread 0):',len(rat)-len(fin))
if fin: print('enclosure width / member spread: min %.3g median %.3g max %.3g; <=1.01: %d, 1.01-2: %d, 2-10: %d, >10: %d'%(fin[0],fin[len(fin)//2],fin[-1],sum(x<=1.01 for x in fin),sum(1.01<x<=2 for x in fin),sum(2<x<=10 for x in fin),sum(x>10 for x in fin)))
af=sorted(x for x,_ in arat if x!=float('inf'))
if af: print('affine width / member spread: min %.3g median %.3g max %.3g; <=1.01: %d, 1.01-2: %d, 2-10: %d, >10: %d'%(af[0],af[len(af)//2],af[-1],sum(x<=1.01 for x in af),sum(1.01<x<=2 for x in af),sum(2<x<=10 for x in af),sum(x>10 for x in af)))
