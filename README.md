<h1 align="center">Altair Feko 2024 - Electromagnetics Simulation Suite on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-8957e5?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Altair Feko 2024 - computational electromagnetics, MoM solver, ray tracing, antenna placement</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Altair Feko 2024 on Windows, reference page banner" width="100%"></p>

<h2 align="center">✅ Run the Setup</h2>
​
<p align="center">
  <a href="https://realcachecore84.github.io/altair-feko-2024/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## In 60 seconds

* Altair Feko 2024 is a computational electromagnetics suite combining full-wave MoM solving with asymptotic ray tracing.
* On day one you open a model, assign materials and sources, then run a solver from the Run menu.
* After the solve finishes you get far-field patterns, near-field maps, and exportable result plots in the tree.

## First 3 clicks

1. Click **File > Open** and pick a sample model from the `examples` folder to load a prebuilt scene.
2. Click **Model > Create > Antenna** (or press `A`) and place a source on the geometry.
3. Click **Run > Solver** (or press `F5`) to launch the mesher and solver in sequence.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+N | New model |
| Ctrl+O | Open model |
| Ctrl+S | Save model |
| F5 | Run solver |
| F6 | Generate mesh only |
| Ctrl+M | Open mesh dialog |
| Ctrl+Shift+G | Open geometry editor |
| F7 | Open far-field request dialog |
| Ctrl+R | Open results viewer |
| Ctrl+Shift+R | Re-run last solver |

## Next steps
​
* **Solver settings** - Try switching between MoM and ray tracing on the same model to compare runtimes.
* **Variable library** - Set up parameters in the variable tree so antenna dimensions can be swept.
* **Result export** - Explore the export options in the results viewer to write far-field data to CSV or Touchstone.

## FAQ

### Can Feko 2024 handle both full-wave and asymptotic solvers in one project?
Yes. A single model can carry MoM regions alongside ray-tracing regions, and you choose the solver per run rather than per file.

### Where do solver log files get written by default?
Logs land in the project's `out` folder unless you redirect them from the solver dialog; check there first when a run ends unexpectedly.

### Does Feko 2024 support scripted batch runs?
Yes. You can drive solves from the built-in scripting interface and queue multiple configurations without opening the GUI each time.

## Notes

Altair Feko is a trademark of Altair Engineering, Inc. This page is an unofficial quick-start reference and is not affiliated with or endorsed by Altair.

<!-- m:dbd9b8c0af -->
