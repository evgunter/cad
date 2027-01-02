import re,collections,sys
def ld(n):
    d={}
    for l in open(n):
        m=re.match(r'(\d+) (.*)',l.rstrip()); d[int(m[1])]=m[2]
    return d
def sm(v,c):
    if 'PANIC'==v: return v
    al=re.search(r'alike (\w+)',v)[1]; s=v.split(f'| {c} ')[1].split(' | iv')[0]
    return al+' '+' '.join(s.split()[:3 if 'PARTS members' in s else 2 if 'closed' in s else 1])
for f in sys.argv[1:]:
  a,b=ld(f'main.{f}.txt'),ld(f'head.{f}.txt')
  for c in('sym','iv'):
    C=collections.Counter(); ex=collections.defaultdict(list)
    for k in sorted(set(a)&set(b)): q=(sm(a[k],c),sm(b[k],c)); C[q]+=1; ex[q].append(k)
    print(f,c,len(a),len(b))
    for k,v in C.most_common(): print('  ',v,k,ex[k][:6])
