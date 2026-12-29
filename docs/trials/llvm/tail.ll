define tailcc i64 @even(i64 %n) {
  %z = icmp eq i64 %n, 0
  br i1 %z, label %y, label %m
y:
  ret i64 1
m:
  %k = sub i64 %n, 1
  %r = musttail call tailcc i64 @odd(i64 %k)
  ret i64 %r
}
define tailcc i64 @odd(i64 %n) {
  %z = icmp eq i64 %n, 0
  br i1 %z, label %y, label %m
y:
  ret i64 0
m:
  %k = sub i64 %n, 1
  %r = musttail call tailcc i64 @even(i64 %k)
  ret i64 %r
}
define i64 @start() {
  %r = call tailcc i64 @even(i64 100000000)
  ret i64 %r
}
