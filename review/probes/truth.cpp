// Review probe: the true area inside the feet and the flux of gen.py's faces,
// with their rates, by forward-mode duals over __float128 (113 bits).
// Each edge X(t) is the conic itself. Its foot on the spheroid is Newton's.
//   area = -loop of (W(s) -+ W(1)) dphi + n * 4 pi W(1)        (Stokes on the spheroid)
//   flux = C . (half loop of X x dX) + kappa * (the same with W(s) = s) + the strip
// A loop that is open as a number moves is closed by the chord between ends.
#include <quadmath.h>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include <vector>
#include <iostream>
#include <sstream>
#include <functional>
using Q=__float128; using namespace std;
int S=0; const int MX=24;
struct D{Q v; Q d[MX]; D(Q x=0):v(x){for(int i=0;i<S;i++)d[i]=0;}};
#define F(i) for(int i=0;i<S;i++)
static D operator+(const D&a,const D&b){D r;r.v=a.v+b.v;F(i)r.d[i]=a.d[i]+b.d[i];return r;}
static D operator-(const D&a,const D&b){D r;r.v=a.v-b.v;F(i)r.d[i]=a.d[i]-b.d[i];return r;}
static D operator-(const D&a){return D(0)-a;}
static D operator*(const D&a,const D&b){D r;r.v=a.v*b.v;F(i)r.d[i]=a.d[i]*b.v+a.v*b.d[i];return r;}
static D operator/(const D&a,const D&b){D r;r.v=a.v/b.v;F(i)r.d[i]=(a.d[i]-r.v*b.d[i])/b.v;return r;}
static D un(const D&a,Q v,Q s){D r;r.v=v;F(i)r.d[i]=s*a.d[i];return r;}
static D sq(const D&a){return a*a;}
static D Sqrt(const D&a){Q r=sqrtq(a.v);return un(a,r,.5Q/r);}
static D Sin(const D&a){return un(a,sinq(a.v),cosq(a.v));}
static D Cos(const D&a){return un(a,cosq(a.v),-sinq(a.v));}
static D Asinh(const D&a){return un(a,asinhq(a.v),1/sqrtq(1+a.v*a.v));}
static D Asin(const D&a){return un(a,asinq(a.v),1/sqrtq(1-a.v*a.v));}
struct V{D x,y,z;};
static V operator+(const V&a,const V&b){return{a.x+b.x,a.y+b.y,a.z+b.z};}
static V operator-(const V&a,const V&b){return{a.x-b.x,a.y-b.y,a.z-b.z};}
static V operator*(const V&a,const D&s){return{a.x*s,a.y*s,a.z*s};}
static D dot(const V&a,const V&b){return a.x*b.x+a.y*b.y+a.z*b.z;}
static V cross(const V&a,const V&b){return{a.y*b.z-a.z*b.y,a.z*b.x-a.x*b.z,a.x*b.y-a.y*b.x};}
static V unit(const V&a){return a*(D(1)/Sqrt(dot(a,a)));}
struct Fr{V u,v,w;};
static Fr frame(const V&w0,const V&u0){V w=unit(w0);V u=unit(u0-w*dot(u0,w));return{u,cross(w,u),w};}
vector<Q> gx,gw; 
static void gauss(int n,vector<Q>&x,vector<Q>&w){x.resize(n);w.resize(n);for(int i=0;i<n;i++){Q z=cosq(M_PIq*(i+.75Q)/(n+.5Q)),p1,p2,pp;for(int k=0;k<60;k++){p1=1;p2=0;for(int j=0;j<n;j++){Q p3=p2;p2=p1;p1=((2*j+1)*z*p2-j*p3)/(j+1);}pp=n*(z*p1-p2)/(z*z-1);Q dz=p1/pp;z-=dz;if(fabsq(dz)<1e-33Q)break;}x[i]=z;w[i]=2/((1-z*z)*pp*pp);}}
vector<Q> hx,hw;
// W(s), the integral from 0 to s of sqrt(k^2 (1-s^2) + s^2)
static D Wf(const D&k,const D&s){D k2=sq(k);D m=D(1)-k2;if(fabsq(m.v)<.05Q){D r(0);for(size_t i=0;i<hx.size();i++){D z=s*D((hx[i]+1)/2);D z2=sq(z);r=r+Sqrt(k2*(D(1)-z2)+z2)*D(hw[i]/2);}return r*s;}
 D w=Sqrt(k2*(D(1)-sq(s))+sq(s));D q=Sqrt(m.v>0?m:-m);D a=q*s/k;return (s*w+k2/q*(m.v>0?Asinh(a):Asin(a)))*D(.5Q);}
struct Ctx{D kap,W1;Q pole;};
struct R{D a,f,s;V va;}; // area form, sphere area form, strip, vector area
static R add(const R&p,const R&q){return{p.a+q.a,p.f+q.f,p.s+q.s,p.va+q.va};}
static R scl(const R&p,Q q){D c(q);return{p.a*c,p.f*c,p.s*c,p.va*c};}
static R form(const Ctx&c,const V&X,const V&Xt){
  D k2=sq(c.kap),rho2=sq(X.x)+sq(X.y);
  Q t=0,r2=rho2.v,z2=X.z.v*X.z.v,K=k2.v;
  for(int i=0;i<60;i++){Q A=1+t,B=K+t;Q g=r2/(A*A)+z2*K/(B*B)-1;Q gt=-2*(r2/(A*A*A)+z2*K/(B*B*B));Q dt=g/gt;t-=dt;if(fabsq(dt)<1e-33Q*(1+fabsq(t)))break;}
  D T(t);{D A=D(1)+T,B=k2+T;D g=rho2/sq(A)+sq(X.z)*k2/sq(B)-D(1);D gt=D(-2)*(rho2/(sq(A)*A)+sq(X.z)*k2/(sq(B)*B));T=T-g/gt;}
  D A=D(1)+T,B=k2+T;D gt=D(-2)*(rho2/(sq(A)*A)+sq(X.z)*k2/(sq(B)*B));
  D Tt=-(D(2)*(X.x*Xt.x+X.y*Xt.y)/sq(A)+D(2)*X.z*Xt.z*k2/sq(B))/gt;
  V Y{X.x/A,X.y/A,X.z*k2/B};
  V Yt{(Xt.x-Y.x*Tt)/A,(Xt.y-Y.y*Tt)/A,(Xt.z*k2-Y.z*Tt)/B};
  D s=Y.z/c.kap; D dphi=(X.x*Xt.y-X.y*Xt.x)/rho2;
  V Del=X-Y,Dt=Xt-Yt;
  R r;r.a=(Wf(c.kap,s)-c.W1*D(c.pole))*dphi;r.f=(s-D(c.pole))*dphi;
  r.s=-(dot(Y,cross(Yt,Del))+dot(Y,cross(Dt,Del))*D(.5Q));
  r.va=cross(X,Xt)*D(.5Q);return r;}
using Fn=function<R(Q)>;
static R panel(const Fn&f,Q a,Q b){R r=scl(f((a+b)/2+(b-a)/2*gx[0]),gw[0]);for(size_t i=1;i<gx.size();i++)r=add(r,scl(f((a+b)/2+(b-a)/2*gx[i]),gw[i]));return scl(r,(b-a)/2);}
static Q gap(const R&p,const R&q){Q m=0;auto h=[&](const D&a,const D&b,Q w){Q s=max((Q)1,fabsq(a.v));m=max(m,w*fabsq(a.v-b.v)/s);F(i)m=max(m,w*fabsq(a.d[i]-b.d[i])/max((Q)1,fabsq(a.d[i])));};h(p.a,q.a,1);h(p.f,q.f,1);h(p.s,q.s,1);return m;}
Q worst; int fdk=-1;Q fdh=0; // self check: differences along a seed
static R adapt(const Fn&f,Q a,Q b,const R&w,int d){Q m=(a+b)/2;R l=panel(f,a,m),r=panel(f,m,b);R s=add(l,r);Q g=gap(w,s);if(g<1e-21Q||d>45){worst=max(worst,g);return s;}return add(adapt(f,a,m,l,d+1),adapt(f,m,b,r,d+1));}
static R integrate(const Fn&f,Q a,Q b){return adapt(f,a,b,panel(f,a,b),0);}
static double hex(const string&s){unsigned long long u=strtoull(s.c_str(),0,16);double x;memcpy(&x,&u,8);return x;}
static void pq(Q x){char b[64];quadmath_snprintf(b,64,"%.30Qe",x);printf(" %s",b);}
struct E{bool fwd,ell;};
int main(int n,char**av){gauss(20,gx,gw);gauss(40,hx,hw);
 string line,id,ls;bool sense=true,own=false;vector<vector<E>>L;vector<double>x,wd;vector<vector<double>>sd;
 auto run=[&](int corner){ if(x.empty())return; S=sd.size(); if(S>MX)abort();
  vector<D>N(x.size());for(size_t i=0;i<x.size();i++){double v=x[i];if(wd[i]!=0){ // a member of the box: an end, by the corner's bits
      unsigned h=(unsigned)(i*2654435761u)>>7; bool up=corner==1?true:corner==2?false:((h*(corner+7))>>3)&1; if(corner) v=up?v+wd[i]:v-wd[i];}
      N[i]=D((Q)v);if(fdk>=0)N[i].v+=fdh*sd[fdk][i];F(k)N[i].d[k]=sd[k][i];}
  auto vec=[&](int i){return V{N[i],N[i+1],N[i+2]};};
  V C=vec(0);Fr fr=frame(vec(3),vec(6));D a=N[9],c=N[10];Ctx cx;cx.kap=c/a;cx.W1=Wf(cx.kap,D(1));
  auto loc=[&](const V&p){V q=p*(D(1)/a);return V{dot(q,fr.u),dot(q,fr.v),dot(q,fr.w)};};
  struct Ed{V o,p,q;D t0,t1;bool f;V v;};vector<vector<Ed>>ed;int at=11;Q least[2]={9,9};
  for(auto&lp:L){ed.emplace_back();for(auto&e:lp){Fr g=frame(vec(at+3),vec(at+6));Ed d;d.o=loc(vec(at)-C);d.p=loc(g.u*N[at+9]);d.q=loc(g.v*N[at+(e.ell?10:9)]);d.t0=N[at+11];d.t1=N[at+12];d.f=e.fwd;at+=13;if(own){d.v=loc(vec(at)-C);at+=3;}
    for(int k=0;k<=400;k++){Q t=d.t0.v+(d.t1.v-d.t0.v)*k/400;Q X=d.o.x.v+d.p.x.v*cosq(t)+d.q.x.v*sinq(t),Y=d.o.y.v+d.p.y.v*cosq(t)+d.q.y.v*sinq(t),Z=d.o.z.v+d.p.z.v*cosq(t)+d.q.z.v*sinq(t);Q r=sqrtq(X*X+Y*Y);int s=Z>0?0:1;least[s]=min(least[s],r);}
    ed.back().push_back(d);}}
  // the form is singular at the pole that it is not written for
  cx.pole=least[1]>=least[0]?1:-1; worst=0;
  R tot{D(0),D(0),D(0),V{D(0),D(0),D(0)}};
  auto pt=[&](const Ed&d,const D&t){return d.o+d.p*Cos(t)+d.q*Sin(t);};
  for(auto&lp:ed)for(size_t i=0;i<lp.size();i++){const Ed&d=lp[i],&nx=lp[(i+1)%lp.size()];
    D span=d.t1-d.t0;
    Fn f=[&](Q l){D t=d.t0+span*D(l);D s=Sin(t),co=Cos(t);V X=d.o+d.p*co+d.q*s;V Xt=(d.q*co-d.p*s)*span;return form(cx,X,Xt);};
    R r=integrate(f,0,1);tot=add(tot,d.f?r:scl(r,-1));
    V p=pt(d,d.f?d.t1:d.t0),q=pt(nx,nx.f?nx.t0:nx.t1);
    auto join=[&](const V&p,const V&q){V ch=q-p;Fn g=[&](Q l){return form(cx,p+ch*D(l),ch);};tot=add(tot,panel(g,0,1));};
    if(own){join(p,nx.v);join(nx.v,q);}else join(p,q);}
  // the region is left of the loops about the chart's normal where the sense is
  D A=-tot.a,A0=-tot.f;if(!sense){A=-A;A0=-A0;}
  D whole=cx.W1*D(4*M_PIq);int guard=0;while(A.v<0&&guard++<9){A=A+whole;A0=A0+D(4*M_PIq);}while(A.v>whole.v&&guard++<9){A=A-whole;A0=A0-D(4*M_PIq);}
  D sg(sense?1:-1);V va{tot.va.x,tot.va.y,tot.va.z};
  // back to the world's axes
  V w=fr.u*va.x+fr.v*va.y+fr.w*va.z;
  D a2=sq(a);D area=A*a2;D flux=dot(C,w)*a2+(sg*A0*cx.kap+tot.s)*a2*a;
  if(fdk>=0){printf("%s fd%d %d",id.c_str(),fdk,fdh>0?1:fdh<0?-1:0);pq(area.v);pq(flux.v);pq(area.d[fdk]);pq(flux.d[fdk]);puts("");return;}
  printf("%s %d",id.c_str(),corner);pq(worst);pq(least[cx.pole>0?1:0]);pq(area.v);pq(flux.v);F(k)pq(area.d[k]);F(k)pq(flux.d[k]);puts("");};
 int corners=n>1?atoi(av[1]):1; auto flush=[&]{bool bx=false;for(double w:wd)bx|=w!=0;if(corners==0){if(!x.empty())for(size_t k=0;k<sd.size();k++){fdk=k;for(int j=-1;j<2;j++){fdh=j*1e-12Q;run(0);}}}else for(int c=0;c<(bx?corners:1);c++)run(c);x.clear();sd.clear();fflush(stdout);};
 while(getline(cin,line)){stringstream s(line);string k;s>>k;if(k=="case"){flush();L.clear();string a,b;s>>id>>a>>b;sense=a=="1";own=b=="2";string l;while(s>>l){L.emplace_back();stringstream q(l);string e;while(getline(q,e,','))L.back().push_back({e.back()=='+',e[0]=='E'});}}
  else if(k=="x"){string t;while(s>>t)x.push_back(hex(t));}else if(k=="w"){wd.clear();string t;while(s>>t)wd.push_back(hex(t));}
  else if(k=="s"){sd.emplace_back();string t;while(s>>t)sd.back().push_back(hex(t));}}
 flush();}
