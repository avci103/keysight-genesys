<h1 align="center">Keysight Genesys - RF Circuit Synthesis and Simulation on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-ff8c00?style=flat" alt="Version 2026"></p>

<p align="center"><i>Keysight Genesys - RF circuit synthesis, filter design software, oscillator synthesis, phased array analysis</i></p>

<p align="center"><img src="./assets/cover.png" alt="Keysight Genesys on Windows, reference page banner" width="100%"></p>

<h2 align="center">Setup on Windows 10/11</h2>

<p align="center">
  <a href="https://avci103.github.io/keysight-genesys/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Keysight Genesys

Keysight Genesys is a Windows desktop CAD suite from Keysight Technologies for RF and microwave circuit synthesis and simulation. It combines filter and oscillator synthesis, phased array analysis, and schematic capture with linear and harmonic-balance engines in one environment.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Dual-core 2 GHz | Quad-core 3 GHz or faster |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11 capable, 1 GB VRAM | Dedicated GPU, 4 GB VRAM |
| Storage | 10 GB free space | 30 GB SSD |
| License | Node-locked or floating license server | Floating license with network reachability |

## Recipes

### Recipe 1: Synthesize a Chebyshev low-pass filter

Generate a lumped LC low-pass prototype from target specs instead of hand-solving g-values.

1. Open **File > New > Filter** and choose the Lowpass tab.
2. Set response to Chebyshev, enter passband edge, ripple in dB, and stopband attenuation.
3. Click **Synthesize** to view the g-values and resulting schematic.
4. Push the design to a schematic via **Design > Create Schematic**.

**Gotcha:** Entering a stopband frequency below the passband edge silently returns an invalid prototype, so check the units and ordering first.

### Recipe 2: Run a linear S-parameter sweep on a schematic

Verify match and insertion loss across band on any schematic you have drawn.

1. Open the schematic and add an **S-Parameter** analysis from the Analyses menu.
2. Set start, stop, and step frequency and choose the ports to sweep.
3. Click **Simulate** and open the resulting graph in the workspace.
4. Add markers at your band edges to read S11 and S21 directly.

**Gotcha:** Ports must be explicitly numbered and terminated, or the sweep returns all-reflection garbage with no warning.

### Recipe 3: Design a dielectric resonator oscillator

Synthesize an oscillator around a specified resonator and transistor.

1. Open **File > New > Oscillator** and select the DRO topology.
2. Enter resonator frequency, loaded Q, and device model from the library.
3. Run **Synthesize** and inspect the predicted phase noise plot.
4. Tune the coupling values and re-synthesize until startup gain margin is positive.

**Gotcha:** Phase noise predictions depend on the loaded Q you enter, not the unloaded Q of the resonator datasheet.

### Recipe 4: Build and analyze a phased array aperture

Model element spacing, taper, and scan angle for an array pattern.

1. Open **File > New > Phased Array** and set the element type and count.
2. Enter element spacing in wavelengths and the amplitude taper (uniform, Taylor, or custom).
3. Set scan angle and click **Analyze** to compute the array factor.
4. Inspect sidelobe level and grating lobe positions on the polar plot.

**Gotcha:** Spacing above one half wavelength at the highest frequency produces grating lobes that no taper can suppress.

### Recipe 5: Export a schematic to layout or EM simulation
​
Move a synthesized circuit into physical or electromagnetic verification.

1. Open the synthesized schematic and run **Design > Export**.
2. Choose the target format (layout or EM netlist) and map library models to footprints.
3. Assign substrate layers in the stackup editor before export.
4. Open the exported file in the layout or EM tool and verify port placement.

**Gotcha:** Models without an assigned footprint are dropped silently during export, leaving an incomplete netlist.
​
### Recipe 6: Sweep a parameter with tuning and optimization

Find component values that meet a spec without manual iteration.

1. Right-click a component value and choose **Tune** to add it to the tuner.
2. Set min, max, and step for each tuned variable.
3. Open the optimizer, pick goals such as S11 below -15 dB, and select an algorithm.
4. Run optimization and accept the result back into the schematic.

**Gotcha:** Goals referenced to the wrong frequency range will optimize perfectly at a band you do not care about.

## FAQ

### Can Genesys import Touchstone files for device models?

Yes. Use the S-parameter model in the parts library and point it at a .s2p or .snp file. Interpolation and port ordering are set in the model properties dialog.

### Does Genesys share schematics with PathWave ADS?

Genesys schematics can be exported to ADS-compatible netlists and workspace formats. Expect to re-map library models after transfer, since part libraries differ between the two products.

### How does licensing work for offline or air-gapped machines?

Node-locked licenses activate locally, while floating licenses require a reachable license server. For isolated machines, request an offline activation file from Keysight support.

### Can I script simulations instead of clicking through the GUI?

Genesys exposes a scripting interface through its API for automating synthesis, sweeps, and optimization. Scripts run inside the application and can write results to file for batch runs.
​
## Notes

Keysight Genesys is a trademark of Keysight Technologies. This page is an independent guide and is not affiliated with or endorsed by Keysight. Menu names and dialogs referenced here reflect current releases and may differ across versions.

<!-- m:739c0c020f -->
