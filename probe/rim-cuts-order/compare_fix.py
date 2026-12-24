import re,collections,os
O='/home/user/out/'
def L(f): return {l.split()[1]:l.strip() for l in open(f) if l.startswith('POSE')}
def P(l):
    out=[]
    for x in l.split(' | ')[1:]:
        d,u=x.split(' => '); out.append((re.findall(r'\((\w+, \w+)\):(\w+(?:\(\w+\))?)',d),re.sub(r'Some\("Some\(\\"(.*?)\\"\)"\)',r'\1',u)))
    return out
door=collections.Counter(); un=collections.Counter(); ex={}; n=0; left=was=0; newb=[]
for g in ['1e-9','1e-6','1.37e-12','more']:
  for p in (range(2) if g!='more' else range(2,6)):
    b,h,f=[L(f'{O}{t}.{g}.{p}') for t in ('base','head','fix')]
    assert b.keys()==f.keys()==h.keys(),(g,p,len(b),len(f))
    for k in b:
        n+=1
        for o,(x,y,z) in enumerate(zip(P(b[k]),P(h[k]),P(f[k]))):
            assert [i[0] for i in x[0]]==[i[0] for i in z[0]]
            for i,j,m in zip(x[0],y[0],z[0]):
                if i[1]=='Junction'!=j[1]: was+=1; left+=m[1]!='Junction'
                if i[1]!=m[1]: key=(i[0],i[1],m[1]); door[key]+=1; ex.setdefault(key,(g,k,o,b[k][:60]))
            if x[1]!=z[1]:
                un[(x[1],z[1])]+=1
                if x[1].startswith('built') or z[1].startswith('built'): newb.append((g,k,o,x,z))
print('poses',n,'lost on old head',was,'still lost',left)
for k,v in door.most_common(): print(v,k,ex[k])
print('UNION'); 
for k,v in un.most_common(14): print(v,k)
print('built changes',newb)
