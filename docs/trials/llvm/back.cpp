// Trial: the part of the tool that would sit on LLVM.
#include "llvm/IR/LLVMContext.h"
#include "llvm/IR/Module.h"
#include "llvm/IR/Verifier.h"
#include "llvm/IRReader/IRReader.h"
#include "llvm/Support/SourceMgr.h"
#include "llvm/Support/TargetSelect.h"
#include "llvm/Support/CommandLine.h"
#include "llvm/MC/TargetRegistry.h"
#include "llvm/Target/TargetMachine.h"
#include "llvm/TargetParser/Host.h"
#include "llvm/Passes/PassBuilder.h"
#include "llvm/IR/LegacyPassManager.h"
#include "llvm/Linker/Linker.h"
#include "llvm/Bitcode/BitcodeWriter.h"
#include "lld/Common/Driver.h"
#include <chrono>
#include <regex>
#include "llvm/Passes/PassPlugin.h"
#include "llvm/Bitcode/BitcodeReader.h"
#include "llvm/Transforms/Utils/Cloning.h"
using namespace llvm;
llvm::PassPluginLibraryInfo getPollyPluginInfo() { return {LLVM_PLUGIN_API_VERSION, "none", "0", [](PassBuilder &) {}}; }
LLD_HAS_DRIVER(elf) LLD_HAS_DRIVER(macho) LLD_HAS_DRIVER(coff) LLD_HAS_DRIVER(wasm)
static auto t0 = std::chrono::steady_clock::now();
static void lap(const char *w) { auto n = std::chrono::steady_clock::now(); errs() << w << " " << std::chrono::duration<double, std::milli>(n - t0).count() << " ms\n"; t0 = std::chrono::steady_clock::now(); }
static void obj(Module &M, OptimizationLevel L, const char *out) {
  std::string e; auto tr = M.getTargetTriple(); auto T = TargetRegistry::lookupTarget(tr, e); if (!T) report_fatal_error(e.c_str());
  std::unique_ptr<TargetMachine> TM(T->createTargetMachine(tr, tr.find("wasm") == 0 ? "" : "x86-64", "", {}, Reloc::PIC_, std::nullopt, L == OptimizationLevel::O0 ? CodeGenOptLevel::None : L == OptimizationLevel::O2 ? CodeGenOptLevel::Default : CodeGenOptLevel::Less));
  M.setDataLayout(TM->createDataLayout());
  PassBuilder PB(TM.get()); LoopAnalysisManager la; FunctionAnalysisManager fa; CGSCCAnalysisManager ca; ModuleAnalysisManager ma;
  PB.registerModuleAnalyses(ma); PB.registerCGSCCAnalyses(ca); PB.registerFunctionAnalyses(fa); PB.registerLoopAnalyses(la); PB.crossRegisterProxies(la, fa, ca, ma);
  auto P = L == OptimizationLevel::O0 ? PB.buildO0DefaultPipeline(L) : PB.buildPerModuleDefaultPipeline(L); P.run(M, ma); lap("  passes");
  std::error_code ec; raw_fd_ostream o(out, ec); legacy::PassManager pm; TM->addPassesToEmitFile(pm, o, nullptr, CodeGenFileType::ObjectFile); pm.run(M); o.flush(); lap("  machine code");
}
int main(int c, char **v) {
  LLVMInitializeX86TargetInfo(); LLVMInitializeX86Target(); LLVMInitializeX86TargetMC(); LLVMInitializeX86AsmParser(); LLVMInitializeX86AsmPrinter(); LLVMInitializeAArch64TargetInfo(); LLVMInitializeAArch64Target(); LLVMInitializeAArch64TargetMC(); LLVMInitializeAArch64AsmParser(); LLVMInitializeAArch64AsmPrinter(); LLVMInitializeWebAssemblyTargetInfo(); LLVMInitializeWebAssemblyTarget(); LLVMInitializeWebAssemblyTargetMC(); LLVMInitializeWebAssemblyAsmParser(); LLVMInitializeWebAssemblyAsmPrinter(); lap("start");
  std::string what = v[1]; LLVMContext C; SMDiagnostic d;
  if (what == "link") { std::vector<const char *> a(v + 2, v + c); auto r = lld::lldMain(a, outs(), errs(), {{lld::Gnu, &lld::elf::link}, {lld::Darwin, &lld::macho::link}, {lld::WinLink, &lld::coff::link}, {lld::Wasm, &lld::wasm::link}}); lap("link"); return r.retCode; }
  auto M = parseIRFile(v[2], d, C); if (!M) { d.print("back", errs()); return 1; } lap("read");
  if (what == "obj") { obj(*M, atoi(v[4]) == 2 ? OptimizationLevel::O2 : atoi(v[4]) ? OptimizationLevel::O1 : OptimizationLevel::O0, v[3]); return 0; }
  if (what == "split") { // in, pattern, user.bc, ready.bc, inline size
    std::regex own(v[3]); unsigned small = atoi(v[6]);
    for (auto &G : M->global_objects()) if (G.hasLocalLinkage()) { if (!G.hasName()) G.setName("anon"); G.setLinkage(GlobalValue::ExternalLinkage); G.setVisibility(GlobalValue::HiddenVisibility); }
    std::error_code ec; auto isown = [&](StringRef n) { return std::regex_search(n.str(), own) || n == "main" || n == "whole_program"; };
    std::string bc; { raw_string_ostream s(bc); WriteBitcodeToFile(*M, s); }
    auto other = cantFail(parseBitcodeFile(MemoryBufferRef(bc, "ready"), C));
    unsigned nu = 0, nr = 0, ni = 0;
    for (auto &F : *M) if (!F.isDeclaration()) { if (isown(F.getName())) nu++; else if (F.getInstructionCount() <= small && !F.hasFnAttribute(Attribute::NoInline)) { F.setLinkage(GlobalValue::AvailableExternallyLinkage); ni++; } else F.deleteBody(); }
    for (auto &G : M->globals()) if (G.hasInitializer() && !isown(G.getName())) { if (G.isConstant()) G.setLinkage(GlobalValue::AvailableExternallyLinkage); else { G.setInitializer(nullptr); G.setLinkage(GlobalValue::ExternalLinkage);} }
    for (auto &F : *other) if (!F.isDeclaration()) { if (isown(F.getName())) F.deleteBody(); else nr++; }
    for (auto &G : other->globals()) if (G.hasInitializer() && isown(G.getName())) { G.setInitializer(nullptr); G.setLinkage(GlobalValue::ExternalLinkage); }
    raw_fd_ostream a(v[4], ec), b(v[5], ec); WriteBitcodeToFile(*M, a); WriteBitcodeToFile(*other, b);
    errs() << "own " << nu << " ready " << nr << " inlinable " << ni << "\n"; }
}
