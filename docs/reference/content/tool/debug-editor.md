---
title: Debugging in an editor
summary: How to debug a Lidra program from VS Code, Zed, Neovim or a JetBrains IDE, with settings to copy and what an editor may ask for.
---

An editor debugs a Lidra program through `lidra debug --editor`. You set a breakpoint in a `.lid` file and start the debugger with the editor's own key. The program stops at the line, and the editor shows its variables as Lidra writes them. A list opens to its items, a map to its entries, and a record to its fields.

Each time you start, Lidra checks the file, runs the tests that a change could affect and builds the program, as [`lidra debug`](debug.md) does. If there is a problem, the program does not start, and Lidra's message is in the editor's debug console.

## What you need

- Lidra, [installed](../start/install.md).
- GDB 14 or later, or LLDB 18 or later. On Linux Lidra looks for GDB first, and elsewhere for LLDB.
- The settings for your editor, from one of the sections below.

## VS Code

VS Code starts a debugger only through an extension. Install **LLDB DAP**, by the LLVM project (`llvm-vs-code-extensions.lldb-dap`), which can start any debugger.

Put this in `.vscode/launch.json`:

```json
{
  "version": "0.2.0",
  "configurations": [
    {
      "name": "Debug this Lidra file",
      "type": "lldb-dap",
      "request": "launch",
      "program": "${file}",
      "debugAdapterExecutable": "${env:HOME}/.local/bin/lidra",
      "debugAdapterArgs": ["debug", "--editor"],
      "internalConsoleOptions": "neverOpen",
      "windows": {
        "debugAdapterExecutable": "${env:LOCALAPPDATA}\\Programs\\lidra\\lidra.exe"
      }
    }
  ]
}
```

And this in `.vscode/settings.json`, since VS Code allows breakpoints only in languages that an extension names:

```json
{
  "debug.allowBreakpointsEverywhere": true
}
```

Open a `.lid` file, press F9 on a line and F5 to start.

The extension wants the whole path of `lidra`. The one above is where the installer puts it. `internalConsoleOptions` keeps the debug console from covering the terminal, where a program asks its questions.

## Zed

Zed needs no extension. Put this in `.zed/debug.json`:

```json
[
  {
    "label": "Debug this Lidra file",
    "adapter": "GDB",
    "request": "launch",
    "program": "$ZED_FILE",
    "gdb_path": "lidra",
    "gdb_args": ["debug", "--editor", "-i=dap"]
  }
]
```

Press F9 on a line, then F4, and choose the name. The adapter is called `GDB` in Zed whichever debugger Lidra uses.

## Neovim

Install the plugin [nvim-dap](https://codeberg.org/mfussenegger/nvim-dap), and add this to your configuration:

```lua
vim.filetype.add({ extension = { lid = "lidra" } })

local dap = require("dap")
dap.adapters.lidra = {
  type = "executable",
  command = "lidra",
  args = { "debug", "--editor" },
}
dap.configurations.lidra = {
  {
    type = "lidra",
    request = "launch",
    name = "Debug this Lidra file",
    program = "${file}",
  },
}
```

`:DapToggleBreakpoint` sets a breakpoint, and `:DapContinue` starts the program and lets it go on.

## JetBrains IDEs

From version 2025.3, install the plugin **LSP4IJ**, by Red Hat. The free features of the IDE are enough. Then add a run configuration:

1. Choose **Run > Edit Configurations**, press **+** and choose **Debug Adapter Protocol**.
2. Beside **Debug adapter**, press **New**. Under **Server**, give the name `Lidra` and the command `lidra debug --editor`.
3. Under **Mappings**, add `*.lid` to the file name patterns, and press **OK**.
4. Give the run configuration a name, such as `Debug this Lidra file`, and press **OK**.

Open a `.lid` file, click beside a line's number to set a breakpoint, and press the **Debug** button. The launch parameters that the plugin fills in fit Lidra, and start the file that is open.

A program that asks a question does so in the **Terminal** tool window, which does not open by itself. The call stack marks the functions below `main` as `<invalid frame>`: they belong to Lidra's runtime and have no `.lid` file.

## What a launch may hold

Each editor's configuration may add these beside `program`:

| Name | Meaning |
| --- | --- |
| `program` | The `.lid` file with `main`, or one that imports it. Required |
| `args` | A list of words for the program, which reads them as `settings.words` |
| `cwd` | The folder that the program runs in |
| `env` | Environment variables to add, by name. `LIDRA_ON` says [where an app opens](../platforms/overview.md) |
| `stopOnEntry` | `true` stops at the first line of `main` |

To always start the same program, name its file in `program` in place of the file that is open.

## The program's terminal

A program whose `main` takes a `system.Terminal` runs in the editor's own terminal, where you answer its questions. So does an app that is shown in the terminal. What any other program prints goes to the debug console.

On Windows, and in an editor without a terminal, everything goes to the debug console, and a question gets no answer.

## Limits

- The editor's restart ends the session and starts a new one, so the program is built again and holds your last change.
- What you type to be worked out, and the condition of a breakpoint, is in the language of GDB or LLDB. Names of variables, their parts, and sums of whole numbers work.
- An opened value shows its first 1,000 parts.
- A number, `Decimal` or `Bool` that is not there yet shows as `0` or `false`. Other values say that they are not there.
- An editor can start a program, and cannot join one that already runs.

## See also

- [lidra debug](debug.md)
- [lidra run](run.md)
- [Install Lidra](../start/install.md)
- [Environment variables and files](environment.md)
