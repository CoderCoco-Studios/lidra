target triple = "x86_64-unknown-linux-gnu"
; twice(n) and main, as if from shop.lid
define i64 @"Shop.twice"(i64 %n) !dbg !10 {
  %p = alloca i64
  store i64 %n, ptr %p, !dbg !13
  call void @llvm.dbg.declare(metadata ptr %p, metadata !12, metadata !DIExpression()), !dbg !13
  %r = add i64 %n, %n, !dbg !14
  %bad = icmp eq i64 %r, 42, !dbg !14
  br i1 %bad, label %b, label %o, !dbg !14
b:
  call void @abort(), !dbg !14
  unreachable
o:
  ret i64 %r, !dbg !15
}
define i32 @main() !dbg !20 {
  %a = call i64 @"Shop.twice"(i64 21), !dbg !21
  ret i32 0, !dbg !21
}
declare void @abort()
declare void @llvm.dbg.declare(metadata, metadata, metadata)
!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!2, !3}
!0 = distinct !DICompileUnit(language: DW_LANG_C11, file: !1, producer: "lidra", emissionKind: FullDebug)
!1 = !DIFile(filename: "shop.lid", directory: "/tmp/t")
!2 = !{i32 2, !"Debug Info Version", i32 3}
!3 = !{i32 7, !"Dwarf Version", i32 4}
!5 = !DIBasicType(name: "Int", size: 64, encoding: DW_ATE_signed)
!6 = !DISubroutineType(types: !7)
!7 = !{!5, !5}
!10 = distinct !DISubprogram(name: "twice", scope: !1, file: !1, line: 3, type: !6, unit: !0, spFlags: DISPFlagDefinition, retainedNodes: !11)
!11 = !{!12}
!12 = !DILocalVariable(name: "n", arg: 1, scope: !10, file: !1, line: 3, type: !5)
!13 = !DILocation(line: 3, scope: !10)
!14 = !DILocation(line: 4, column: 3, scope: !10)
!15 = !DILocation(line: 5, scope: !10)
!20 = distinct !DISubprogram(name: "main", scope: !1, file: !1, line: 8, type: !6, unit: !0, spFlags: DISPFlagDefinition, retainedNodes: !{})
!21 = !DILocation(line: 9, column: 3, scope: !20)
