import re,sys,collections
# for each cell of a pair whose x or y piece holds a vertex and whose near set is at it: state by vertex
pat=re.compile(r'PAIR FaceKey\((\w+)\) FaceKey\((\w+)\) u\((.*?), (.*?)\)v\((.*?), (.*?)\) u\((.*?), (.*?)\)v\((.*?), (.*?)\) E\[(.*?)\] V\[(.*?)\] \| lv \[(.*?)\] \[(.*?)\] \| (.*?) \| (.*?) \| => (.*)')
f,A,B=sys.argv[1:4]; J=sys.argv[4].split(',')
def state(s): return re.sub(r'\(.*','',s)
tot=collections.Counter(); per=collections.defaultdict(collections.Counter); small={}
ends=collections.Counter(); deep=[]
for l in open(f):
    m=pat.match(l)
    if not m or {m[1],m[2]}!={A,B}: continue
    g=m.groups(); cells=[tuple(map(float,g[2:6])),tuple(map(float,g[6:10]))]
    near=set(re.findall(r'VertexKey\((\w+)\)',m[12])); 
    tot[re.sub(r'(Vertex|Edge)Key','',m[17])[:60]]+=1
    for side in (0,1):
        loc=re.findall(r'VertexKey\((\w+)\)',m[13+side])
        c=cells[side]; a=max(c[1]-c[0],c[3]-c[2])
        for v in loc:
            if v in near and v in J:
                k=(g[side],v,'alone' if len(loc)==1 else 'more')
                per[k][state(m[15+side])]+=1
                small[k]=min(small.get(k,9),a)
    both=max(cells[0][1]-cells[0][0],cells[0][3]-cells[0][2],cells[1][1]-cells[1][0],cells[1][3]-cells[1][2])
    deep.append((both,l))
print(f,'pairs read',sum(tot.values())); 
for k,v in tot.most_common(12): print('  ',v,k)
for k in sorted(per): print('  held',k,dict(per[k]),'smallest cell side',small[k])
deep.sort(key=lambda t:t[0]); print('  smallest:',deep[0][1][:420] if deep else None)
