// The part of the tool that sits on LLVM and its linker. It runs in a process of its own, so
// that the tool outlives a mistake here.
#include "lld/Common/Driver.h"
#include "llvm/IR/LLVMContext.h"
#include "llvm/IR/LegacyPassManager.h"
#include "llvm/IR/Module.h"
#include "llvm/IR/Verifier.h"
#include "llvm/IRReader/IRReader.h"
#include "llvm/MC/TargetRegistry.h"
#include "llvm/Passes/PassBuilder.h"
#include "llvm/Support/CommandLine.h"
#include "llvm/Support/MemoryBuffer.h"
#include "llvm/Support/SourceMgr.h"
#include "llvm/Support/TargetSelect.h"
#include "llvm/Support/raw_ostream.h"
#include "llvm/Target/TargetMachine.h"
#include "llvm/WindowsManifest/WindowsManifestMerger.h"
#include <mutex>
using namespace llvm;

LLD_HAS_DRIVER(elf)
LLD_HAS_DRIVER(macho)
LLD_HAS_DRIVER(mingw)
LLD_HAS_DRIVER(wasm)

// The linkers start every processor that LLVM was built with. Those that Lidra does not
// build for start nothing. `build.rs` lists them.
#define OTHER(name)                                                                                                    \
  extern "C" void LLVMInitialize##name##TargetInfo() {}                                                                \
  extern "C" void LLVMInitialize##name##Target() {}                                                                    \
  extern "C" void LLVMInitialize##name##TargetMC() {}                                                                  \
  extern "C" void LLVMInitialize##name##AsmParser() {}                                                                 \
  extern "C" void LLVMInitialize##name##AsmPrinter() {}
OTHERS

// Lidra's programs for Windows have no manifests to merge, which would take an XML library.
namespace llvm::windows_manifest {
class WindowsManifestMerger::WindowsManifestMergerImpl {};
WindowsManifestMerger::WindowsManifestMerger() {}
WindowsManifestMerger::~WindowsManifestMerger() {}
Error WindowsManifestMerger::merge(MemoryBufferRef) { return Error::success(); }
std::unique_ptr<MemoryBuffer> WindowsManifestMerger::getMergedManifest() { return nullptr; }
bool isAvailable() { return false; }
} // namespace llvm::windows_manifest

static void start() {
#define TARGET(name)                                                                                                   \
  LLVMInitialize##name##TargetInfo(), LLVMInitialize##name##Target(), LLVMInitialize##name##TargetMC(),               \
      LLVMInitialize##name##AsmParser(), LLVMInitialize##name##AsmPrinter()
  TARGET(X86);
  TARGET(AArch64);
  TARGET(WebAssembly);
}

/// Turns a program in LLVM's form into machine code. The higher `speed`, from 0 to 2, the
/// longer it takes here and the shorter when it runs. Several can be under way at once.
extern "C" int lidra_machine_code(const char *program, const char *to, int speed) {
  static std::once_flag started;
  std::call_once(started, start);
  LLVMContext context;
  SMDiagnostic trouble;
  auto module = parseIRFile(program, trouble, context);
  if (!module) return trouble.print("lidra", errs()), 1;
  if (verifyModule(*module, &errs())) return 1;
  std::string why;
  const Triple &system = module->getTargetTriple();
  const Target *target = TargetRegistry::lookupTarget(system, why);
  if (!target) return errs() << why << "\n", 1;
  TargetOptions options;
  options.FunctionSections = options.DataSections = true;
  options.AllowFPOpFusion = FPOpFusion::Strict;
  if (system.isWasm()) {
    // A jump out of many calls is an exception there, as in the runtime.
    const char *words[] = {"lidra", "-wasm-enable-sjlj"};
    cl::ParseCommandLineOptions(2, words);
    options.ExceptionModel = ExceptionHandling::Wasm;
  }
  CodeGenOptLevel efforts[] = {CodeGenOptLevel::None, CodeGenOptLevel::Less, CodeGenOptLevel::Default};
  OptimizationLevel levels[] = {OptimizationLevel::O0, OptimizationLevel::O1, OptimizationLevel::O2};
  std::unique_ptr<TargetMachine> machine(target->createTargetMachine(system, "", "", options, system.isWasm() ? Reloc::Static : Reloc::PIC_, std::nullopt, efforts[speed]));
  module->setDataLayout(machine->createDataLayout());
  LoopAnalysisManager loops;
  FunctionAnalysisManager functions;
  CGSCCAnalysisManager calls;
  ModuleAnalysisManager modules;
  PassBuilder passes(machine.get());
  passes.registerModuleAnalyses(modules);
  passes.registerCGSCCAnalyses(calls);
  passes.registerFunctionAnalyses(functions);
  passes.registerLoopAnalyses(loops);
  passes.crossRegisterProxies(loops, functions, calls, modules);
  auto all = speed ? passes.buildPerModuleDefaultPipeline(levels[speed]) : passes.buildO0DefaultPipeline(levels[0]);
  all.run(*module, modules);
  std::error_code wrong;
  raw_fd_ostream out(to, wrong);
  if (wrong) return errs() << wrong.message() << "\n", 1;
  legacy::PassManager writes;
  if (machine->addPassesToEmitFile(writes, out, nullptr, CodeGenFileType::ObjectFile)) return errs() << "LLVM cannot write for this system\n", 1;
  writes.run(*module);
  out.close();
  return out.has_error();
}

/// Links as `ld.lld`, `ld64.lld` or `wasm-ld` would, by the first word.
extern "C" int lidra_link(int count, const char *const *words) {
  ArrayRef<const char *> given(words, count);
  return lld::lldMain(given, outs(), errs(), {{lld::Gnu, &lld::elf::link}, {lld::Darwin, &lld::macho::link}, {lld::MinGW, &lld::mingw::link}, {lld::Wasm, &lld::wasm::link}}).retCode;
}
