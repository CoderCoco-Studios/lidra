#include <algorithm>
#include <chrono>
#include <cstdio>
#include <vector>
#include <random>
struct R{long key;long pad[5];}; struct S{long key;int at;};
template<class F>double t(F f){double b=9e9;for(int i=0;i<5;i++){double x=f();b=std::min(b,x);}return b;}
template<class T>void go(const char*n,long kinds){std::mt19937_64 r(1);std::vector<T>v(1000000);for(auto&x:v)x.key=r()%kinds;
auto c=[](const T&a,const T&b){return a.key<b.key;};
auto m=[&](bool s){return t([&]{auto w=v;auto a=std::chrono::steady_clock::now();if(s)std::stable_sort(w.begin(),w.end(),c);else std::sort(w.begin(),w.end(),c);return std::chrono::duration<double>(std::chrono::steady_clock::now()-a).count()*1000;});};
printf("%s kinds %ld: stable %.0f ms, unstable %.0f ms\n",n,kinds,m(true),m(false));}
int main(){go<S>("16 bytes",1l<<60);go<S>("16 bytes",100);go<R>("48 bytes",1l<<60);go<R>("48 bytes",100);}
