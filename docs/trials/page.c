// A page fed by a native program: how long does a press take, there and back?
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <arpa/inet.h>
#include <netinet/tcp.h>
#include <sys/socket.h>
#include <stdint.h>
static uint32_t rol(uint32_t v,int b){return v<<b|v>>(32-b);}
static void sha1(const unsigned char*m,size_t n,unsigned char*o){uint32_t h[5]={0x67452301,0xEFCDAB89,0x98BADCFE,0x10325476,0xC3D2E1F0};unsigned char b[256]={0};memcpy(b,m,n);b[n]=0x80;size_t t=((n+8)/64+1)*64;uint64_t l=n*8;for(int i=0;i<8;i++)b[t-1-i]=l>>8*i;for(size_t k=0;k<t;k+=64){uint32_t w[80];for(int i=0;i<16;i++)w[i]=b[k+4*i]<<24|b[k+4*i+1]<<16|b[k+4*i+2]<<8|b[k+4*i+3];for(int i=16;i<80;i++)w[i]=rol(w[i-3]^w[i-8]^w[i-14]^w[i-16],1);uint32_t a=h[0],B=h[1],c=h[2],d=h[3],e=h[4];for(int i=0;i<80;i++){uint32_t f,q;if(i<20)f=(B&c)|(~B&d),q=0x5A827999;else if(i<40)f=B^c^d,q=0x6ED9EBA1;else if(i<60)f=(B&c)|(B&d)|(c&d),q=0x8F1BBCDC;else f=B^c^d,q=0xCA62C1D6;uint32_t T=rol(a,5)+f+e+q+w[i];e=d;d=c;c=rol(B,30);B=a;a=T;}h[0]+=a;h[1]+=B;h[2]+=c;h[3]+=d;h[4]+=e;}for(int i=0;i<20;i++)o[i]=h[i/4]>>(24-8*(i%4));}
static void b64(const unsigned char*s,int n,char*o){const char*t="ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";for(int i=0;i<n;i+=3){int v=s[i]<<16|(i+1<n?s[i+1]:0)<<8|(i+2<n?s[i+2]:0);*o++=t[v>>18];*o++=t[v>>12&63];*o++=i+1<n?t[v>>6&63]:'=';*o++=i+2<n?t[v&63]:'=';}*o=0;}
int main(){int s=socket(AF_INET,SOCK_STREAM,0),y=1;setsockopt(s,SOL_SOCKET,SO_REUSEADDR,&y,4);struct sockaddr_in a={.sin_family=AF_INET,.sin_port=htons(8123),.sin_addr.s_addr=htonl(INADDR_LOOPBACK)};bind(s,(void*)&a,sizeof a);listen(s,8);
for(;;){int c=accept(s,0,0);setsockopt(c,IPPROTO_TCP,TCP_NODELAY,&y,4);char r[8192];int n=read(c,r,8191);if(n<=0){close(c);continue;}r[n]=0;char*k=strstr(r,"Sec-WebSocket-Key: ");
if(!k){char*p="<!doctype html><title>t</title><p id=v>0</p>";dprintf(c,"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: %zu\r\nConnection: close\r\n\r\n%s",strlen(p),p);close(c);continue;}
k+=19;*strchr(k,'\r')=0;char q[128];snprintf(q,128,"%s258EAFA5-E914-47DA-95CA-C5AB0DC85B11",k);unsigned char d[20];sha1((void*)q,strlen(q),d);char e[40];b64(d,20,e);dprintf(c,"HTTP/1.1 101 x\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: %s\r\n\r\n",e);
long t=0;unsigned char f[256];while((n=read(c,f,256))>0){if((f[0]&15)==8)break;t++;char o[64];int m=snprintf(o+2,60,"[[\"value\",7,\"%ld\"]]",t);o[0]=(char)0x81;o[1]=m;write(c,o,m+2);}close(c);}}
