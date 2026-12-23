import pickle,sys
R=pickle.load(open('/tmp/selection-form-A/ref.pkl','rb'))
print(len(R),'T wrong',sum(r[3][6]=='T' and r[7]<10*r[0]-16*r[5] for r in R),'E>10',sum(r[3][6]=='E' and r[7]>10*r[0] for r in R),'E gap<e',sum(r[3][6]=='E' and r[4]<r[0] for r in R))
b=[r for r in R if r[3][6]=='Z' and r[7]>r[0]+16*r[5]]; print('Z wrong',len(b),[(r[2],round(r[4]/r[0],2),round(r[7]/r[0],3),round((r[7]-r[0])/r[5],1)) for r in b][:8])
