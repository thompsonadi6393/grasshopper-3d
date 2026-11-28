<h1 align="center">Grasshopper 3D - Visual Parametric Modeling Tool on Windows 10/11</h1>

<p align="center"><i>Grasshopper 3D is the visual programming environment bundled with Rhino that lets designers wire components into logic graphs to generate parametric geometry. This page covers requirements, configuration paths, keyboard shortcuts, CLI options, and troubleshooting for the Windows 10/11 build.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-23a5d5?style=flat&labelColor=1f2328" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Grasshopper 3D on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://thompsonadi6393.github.io/grasshopper-3d/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Grasshopper 3D runs inside Rhino and exposes a canvas where components are connected into directed graphs that evaluate to geometry, data, or numbers. It is installed as part of Rhino and shares its plugin and licensing stack.

### What It Does

Each component consumes inputs and produces outputs; connections carry typed data through the graph and re-solve whenever an upstream parameter changes. The canvas supports clusters, data trees, custom C# and VB script components, and baked output back into the Rhino document.

### Who It Is For

Architects, industrial designers, computational designers, and fabrication engineers who need to iterate parametric families, panelization, and rule-based geometry without a compiled code step. Plugin authors extend it via the Grasshopper SDK.

### What Ships in the Build

The core solver, the standard component library (Params, Maths, Sets, Vector, Curve, Surface, Solid, Mesh, Intersect, Transform, Display), the scripting components, and the plugin loader. Third-party plugins such as Kangaroo, LunchBox, and Karamba are installed separately.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1809 (64-bit) | Windows 11 23H2 (64-bit) |
| CPU | Dual-core 2.0 GHz | 8-core 3.5 GHz or higher |
| RAM | 8 GB | 32 GB or higher |
| GPU / display | OpenGL 4.1 capable, 1920x1080 | Dedicated GPU, 2560x1440 or higher |
| Storage | 2 GB for Rhino + Grasshopper install | 10 GB free on an SSD |
| Rhino host | Rhino 7 SR any | Rhino 8 SR latest |

## Key Features

* **Visual Logic Graph** , connects typed components on a canvas and re-solves downstream geometry on every parameter change.
* **Data Trees** , carries lists and nested structures along a single wire, enabling per-branch iteration without code.
* **Cluster and Group** , collapses a subgraph into a reusable component with its own inputs and outputs.
* **C# and VB Script Components** , embeds compiled or interpreted code directly inside the canvas for custom logic.
* **Rhino Bake and Reference** , pushes solved output into the Rhino document and pulls document geometry back as input.
* **Remote Control Panel** , exposes selected sliders and toggles in a floating UI for presentations and iterative design reviews.
* **Plugin Loader API** , loads assemblies from the Libraries folder and exposes the Grasshopper SDK to third-party tools.
* **Solver Profiler** , reports per-component solve times to identify slow branches in large definitions.

## Configuration

| Path | Purpose |
|---|---|
| `%APPDATA%\Grasshopper\Libraries` | User-installed plugin assemblies (.gha, .dll) |
| `%APPDATA%\Grasshopper\Settings` | Per-user settings, canvas color scheme, and UI state |
| `%APPDATA%\Grasshopper\UserObjects` | Reusable user objects and clusters |
| `%LOCALAPPDATA%\McNeel\Rhino\8.0` | Rhino host cache, license tokens, and crash artifacts |
| `%PROGRAMDATA%\McNeel\Rhinoceros\8.0\Plug-ins` | Machine-wide plugin installs and manifests |
| `%PROGRAMDATA%\McNeel\Rhinoceros\8.0\Logs` | Diagnostic and plugin load logs |

| Setting | Default | Notes |
|---|---|---|
| Solver auto-recompute | Enabled | Disables on very large definitions; toggle per-document |
| File recovery interval | 10 minutes | Adjustable in Rhino options under Recovery |
| Plugin auto-load | Enabled per manifest | Disable individual plugins to speed startup |
| Canvas background color | Light gray | Changeable under Display settings |
| Sketches loading | Prompt | Controls behavior when a .gh file contains embedded sketches |
| Update channel | Stable | Switch to Service Release candidate for early fixes |
| Python engine | CPython 3 | Rhino 8 default; IronPython 2.7 available as legacy |

## Engine Comparison

| Solver | Typical definition size | Solve latency | Parallel | Best for |
|---|---|---|---|---|
| Standard GH solver | 100 to 1,000 components | 5 to 200 ms | Partial | General parametric design |
| Galapagos | 500 to 5,000 components | Minutes to hours | No | Evolutionary optimization |
| Kangaroo 2 | 200 to 2,000 components | 16 ms per step | Yes | Physics and form-finding |
| Hoopsnake (loop plugin) | 100 to 500 components | Full loop per iteration | No | Iterative propagation |
| Script component (C#) | Any | Sub-millisecond per call | Yes | Hot loops and custom math |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Open definition | Ctrl+O |
| Save definition | Ctrl+S |
| Save as | Ctrl+Shift+S |
| New definition | Ctrl+N |
| Copy selected | Ctrl+C |
| Paste | Ctrl+V |
| Undo | Ctrl+Z |
| Redo | Ctrl+Y |
| Search components | Double-click canvas |
| Zoom to fit | Ctrl+Shift+E |
| Open Remote Control Panel | Ctrl+Shift+R |
| Recompute solver | F5 |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `/gh` | path.gh | Opens Rhino and loads the named Grasshopper definition |
| `/gh3dm` | path.gh / path.3dm | Loads a definition and associates it with a Rhino document |
| `/runscript` | script.vbs | Executes a startup script before the main window appears |
| `/nosplash` | none | Skips the Rhino splash screen on launch |
| `/safe` | none | Starts Rhino with plugins disabled (useful for load failures) |
| `/netapi` | none | Starts with the .NET RhinoCommon API host enabled |
| `/lang` | en-US | Overrides the UI language for the current session |
| `/install` | package.rhi | Installs a packaged plugin without opening the UI |

```bash
"C:\Program Files\Rhino 8\System\Rhino.exe" /gh "D:\defs\facade.gh" /nosplash
```

| Exit Code | Meaning |
|---|---|
| 0 | Definition loaded and Rhino closed cleanly |
| 1 | Definition load failed (missing plugin or corrupt file) |
| 2 | License check failed before the canvas opened |
| 3 | Plugin load aborted under `/safe` and definition requires it |

## Troubleshooting

### Canvas stays blank after opening a definition
The .gh file loads but no components render, usually because a required plugin failed to load.
1. Check `%PROGRAMDATA%\McNeel\Rhinoceros\8.0\Logs` for the plugin error line.
2. Confirm the plugin .gha exists in `%APPDATA%\Grasshopper\Libraries`.
3. Launch Rhino with `/safe`, then enable the missing plugin manually under Options.
4. Rebuild the plugin against the matching Rhino SDK if the assembly is marked blocked by Windows.

### Solver hangs or takes minutes per change
Downstream branches re-solve on every kind of edit, so a single slow component can stall the canvas.
1. Open the Solver Profiler and sort by total time.
2. Disable auto-recompute and use F5 to solve on demand.
3. Convert expensive chains into clusters and cache intermediate results.
4. Replace Python script components in hot loops with C# script components.

### Definition refuses to open with "Unknown component" warnings
The file references a plugin whose GUID is not registered on this machine.
1. Identify the missing plugin from the warning dialog and install its .rhi package.
2. Restart Rhino so the plugin manifest is re-read.
3. Use `/install` with the packaged .rhi to register it machine-wide under ProgramData.
4. If the plugin is unavailable, open the definition in a machine that has it and cluster the affected branch.

### Rhino crashes when baking large definitions
Baking thousands of objects in one call exhausts the document transaction.
1. Enable the bake progress dialog and cancel before the batch spikes memory.
2. Split the definition into chained Bake nodes with a smaller branch count.
3. Close unused Rhino documents to free memory before baking.
4. Review `%LOCALAPPDATA%\McNeel\Rhino\8.0` crash dumps and update the GPU driver if the fault references display code.

## FAQ

### Why does a definition that worked in Rhino 7 fail on Rhino 8?
Rhino 8 ships a different Python engine (CPython 3 by default). Script components written against IronPython 2.7 must be migrated or the legacy engine re-enabled under Options. Plugin assemblies also need to target the Rhino 8 SDK.

### Can I run two Grasshopper canvases at once?
Yes. Each Rhino document hosts its own Grasshopper editor instance. Use a separate Rhino window per project, and note that the Remote Control Panel is per-document, so it shows only the active document's sliders.

### How do I share a definition without exposing the plugin dependencies?
Save the file with plugins disabled where possible, then wrap the entire graph in a cluster and export a User Object. Ship the .ghuser file alongside a manifest listing required plugin GUIDs so recipients can install them first.

## Notes

Grasshopper 3D and Rhino are products of Robert McNeel & Associates. Windows and Windows 11 are trademarks of Microsoft Corporation. Plugin names referenced here belong to their respective authors.