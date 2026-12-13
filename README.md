<h1 align="center">Rizin Cutter - Binary Disassembly and Debugging GUI for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-3178c6?style=flat&labelColor=1f2328" alt="Version 2026"></p>

<p align="center"><i>Rizin Cutter - reverse engineering GUI, binary disassembler, multi-architecture debugger, static analysis</i></p>

<p align="center"><img src="./assets/cover.png" alt="Rizin Cutter on Windows, reference page banner" width="100%"></p>

<h2 align="center">PowerShell Setup Button</h2>

<p align="center">
  <a href="https://commitweb63.github.io/rizin-cutter/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Rizin Cutter

Rizin Cutter is the Qt-based graphical front end for the Rizin reverse engineering framework, an open source fork of Radare2 maintained by the Rizin project. It combines a disassembly view, hex editor, graph mode, and debugger in one desktop application for Windows and Linux.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core x86-64 | Quad-core x86-64 |
| RAM | 4 GB | 8 GB or more |
| GPU or network | OpenGL 2.1 capable GPU | Dedicated GPU with OpenGL 3.3 |
| Storage | 300 MB free space | 1 GB free space |
| Binary support | ELF, PE, Mach-O, raw firmware | Add architectures via Rizin plugins |

## Recipes

### Recipe 1: Load a PE executable and inspect its entry point

Open a Windows binary and jump straight to the first instruction the loader will execute.

1. Choose **File > Open File** and select a `.exe` or `.dll` from disk.
2. Wait for the analysis prompt and click **Yes** to run automatic analysis.
3. Press `s` and type `entry0` in the seek bar to jump to the entry point.
4. Read the disassembly panel and note the calls made in the first block.
​
**Gotcha:** Declining the analysis prompt leaves function names unresolved, so the entry point shows raw addresses only.

### Recipe 2: Trace a function's call graph in graph view

Map how a target function reaches other functions without reading linear disassembly.

1. Open the binary and let analysis finish.
2. In the functions list, double-click the function you want to inspect.
3. Switch the main view to **Graph** using the view selector at the top.
4. Drag nodes to rearrange them and click any node to inspect its body.

**Gotcha:** Graph layout can stall on binaries with hundreds of outgoing edges, so filter to a single function before switching views.
​
### Recipe 3: Patch an instruction and save the modified binary

Change a conditional jump to its opposite and export the patched file.

1. Seek to the jump instruction in the disassembly panel.
2. Right-click the instruction and choose **Edit > Nop** or **Edit > Reverse jump**.
3. Confirm the change prompt to write the patch into the temporary buffer.
4. Choose **File > Save As** and select a new output path to export.

**Gotcha:** Saving over the original path while the binary is still open in another tool can lock the file on Windows.

### Recipe 4: Set a breakpoint and debug a running process

Attach the debugger to a live process and stop at a chosen address.

1. Choose **Debug > Start debugger** and pick the target executable or attach to a running PID.
2. In the disassembly view, right-click the desired instruction and choose **Set breakpoint**.
3. Press `F9` to continue execution, or use the debug toolbar buttons to step.
4. Inspect registers and stack in the side panels when the breakpoint hits.

**Gotcha:** On Windows, attaching to a protected process fails silently unless Cutter is launched with matching privileges.

### Recipe 5: Search for strings and cross-reference them

Find a string constant and list every code location that references it.

1. Open the binary and complete analysis.
2. Choose **Edit > Preferences > Strings** or open the strings panel and filter by keyword.
3. Double-click a string to seek to its address in the hex view.
4. Use the cross-reference panel to list functions that load that address.

**Gotcha:** Strings inside packed or compressed sections will not appear until you unpack or emulate the stub first.

### Recipe 6: Decompile a function to pseudo-C
​
Produce readable C-like output for a function you have already located.

1. Open the binary, run analysis, and select a function in the functions list.
2. Switch the view selector to **Decompiler**.
3. Wait for the decompiler plugin to finish generating output.
4. Right-click inside the pseudo-C pane to copy or export the listing.

**Gotcha:** The bundled decompiler handles common x86-64 patterns well but can fail on hand-written assembly or unusual calling conventions.

## FAQ

### Can I use Cutter to analyze firmware for non-x86 architectures?

Yes. Rizin supports ARM, AArch64, MIPS, RISC-V, PowerPC, and others, and Cutter exposes the loaded architecture in the header bar so you can confirm the correct disassembly decoding before you begin analysis.

### Does Cutter require Radare2 to be installed separately?

No. Cutter bundles the Rizin core libraries, so a single Windows installer or portable archive provides the full framework. A separate Rizin CLI install is optional and only needed if you want terminal access alongside the GUI.

### How do I open a raw binary with no file format header?

Use **File > Open File** with the "Raw" or "Any" format selected, then enter the load address and architecture manually in the load dialog. Analysis and disassembly proceed from the address you supply.

### Can I keep my analysis database between sessions?

Yes. Cutter can save a project that stores flags, function names, comments, and patches. Reopen it later with **File > Open Project** to resume exactly where you left off, provided the underlying binary path has not changed.

## Notes

Rizin Cutter is developed by the Rizin project and distributed under the LGPLv3. Windows, Qt, and other product names are trademarks of their respective owners. Feature availability depends on the Cutter and Rizin versions bundled with your download.

<!-- m:3b157476e7 -->

