import re,sys,math
t=open(sys.argv[1]).read().split('DATA;')[1]
E={}
for m in re.finditer(r'#(\d+)\s*=\s*(.*?);\s*\n',t,re.S):
    E[int(m[1])]=m[2].replace('\n','')
def name(i): return re.match(r'\(?\s*([A-Z_0-9]+)',E[i])[1]
def refs(i): return [int(x) for x in re.findall(r'#(\d+)',E[i])]
def nums(i): return [float(x) for x in re.findall(r'[-+]?\d+\.\d*(?:[eE][-+]?\d+)?',E[i])]
v={};
for i in E:
  if name(i)=='ADVANCED_FACE':
    rs=refs(i); s=rs[-1]
    print('FACE',i,name(s),E[s],[E[r] for r in refs(s)])
    for r in refs(s):
      for q in refs(r): print('     ',E[q])
    for b in rs[:-1]:
      for oe in refs(refs(b)[0]):
        e=refs(oe)[0]; a,b2,c=refs(e)
        print('   ',b,'edge',e,name(c),'v',a,b2, '.F.' in E[oe])
        for x in (a,b2): v.setdefault(x,set()).add(i)
for x in v: print('V',x,nums(refs(x)[0]),sorted(v[x]))
for i in E:
  if 'UNCERTAINTY' in E[i]: print(E[i])
