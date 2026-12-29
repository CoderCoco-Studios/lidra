/* What Lidra would generate for three imports: each C input is checked against the header by Clang itself. */
#include <sqlite3.h>
#include <zlib.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define SAME(e,t) _Static_assert(__builtin_types_compatible_p(__typeof__(e),t),"the header says something else")
/* fn sqlite3_open(filename: Text, out ppDb: Db) fails unless 0 */
static int open_(const char*f,sqlite3**out){SAME(sqlite3_open(0,0),int);return sqlite3_open(f,out);}
/* fn sqlite3_prepare_v2(db: Db, zSql: Text, nByte = -1, out ppStmt: Statement, pzTail = None) fails unless 0 */
static int prep(sqlite3*d,const char*q,sqlite3_stmt**o){return sqlite3_prepare_v2(d,q,-1,o,NULL);}
/* fn compress(out dest: Bytes, destLen = room, source: Bytes, sourceLen = source.count) fails unless 0 */
static int comp(uint64_t room,const uint8_t*s,uint64_t n,uint8_t**out,uint64_t*used){SAME(compress(0,0,0,0),int);*out=malloc(room);uLongf l=room;int r=compress(*out,&l,s,n);*used=l;return r;}
int main(){sqlite3*d;sqlite3_stmt*s;printf("%d ",open_(":memory:",&d));
 sqlite3_exec(d,"create table n(t text)",0,0,0);prep(d,"insert into n values(?)",&s);
 printf("bind %d ",sqlite3_bind_text(s,1,"héllo 👋",-1,SQLITE_TRANSIENT));printf("step %d ",sqlite3_step(s));sqlite3_finalize(s);
 prep(d,"select t from n",&s);printf("step %d %s ",sqlite3_step(s),sqlite3_column_text(s,0));sqlite3_finalize(s);printf("bad %d %s\n",prep(d,"selec",&s),sqlite3_errmsg(d));
 uint8_t*o;uint64_t u;char b[1000];memset(b,'a',1000);int r=comp(1100,(uint8_t*)b,1000,&o,&u);printf("compress %d used %llu; room too small: ",r,(unsigned long long)u);printf("%d\n",comp(3,(uint8_t*)b,1000,&o,&u));
 printf("open missing %d; handle still made: %d\n",open_("/no/dir/x",&d),d!=NULL);}
