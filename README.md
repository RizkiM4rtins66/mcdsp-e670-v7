<h1 align="center">Mcdsp E670 V7 - Dynamics and Tone Shaping Plugin for Windows 10/11</h1>

<p align="center"><i>Mcdsp E670 V7 is a modeling processor for Windows 10/11 that combines compression and equalization for tracking and mixdown work. This page documents requirements, configuration paths, engine modes, and command-line behavior for producers, mixers, and mastering engineers.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0a65c2?style=flat&labelColor=161b22" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Mcdsp E670 V7 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rizkim4rtins66.github.io/mcdsp-e670-v7/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Mcdsp E670 V7 is a VST3/AAX processor that pairs a program-dependent compressor with a proportional EQ section, intended for vocals, drum buses, and full mix chains. It supports up to 192 kHz operation and stores per-instance state inside the host project.

### What It Does

The compressor section applies soft-knee gain reduction with adjustable attack, release, and ratio, while the tone section offers selectable high and low shelving plus a sweepable mid band. Both sections run in a single oversampled path so peaks are caught before the tone stage colors the signal.

### Who It Is For

Tracking engineers use it inline for vocal and drum capture, mix engineers place it on buses for glue and character, and mastering engineers run low-ratio instances for peak taming. It assumes familiarity with gain staging and sidechain routing.

### What Ships in the Build

The installer delivers the 64-bit VST3 and AAX plugins, a standalone configuration utility, presets in the vendor library format, and a command-line helper for validation and headless preset rendering. 32-bit hosts are not supported.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 (64-bit) |
| CPU | 4-core x86-64, SSE4.2 | 8-core x86-64, AVX2 |
| RAM | 8 GB | 16 GB |
| Display | 1280x800, 100% scaling | 1920x1080, 125% scaling |
| Storage | 500 MB free on system drive | 2 GB free SSD |
| Host | VST3 or AAX 64-bit host | Host with sidechain and offline bounce support |

## Key Features

* **Program-Dependent Compression** , applies gain reduction that adapts ratio and release to incoming transient density.
* **Proportional Tone Section** , places high shelf, low shelf, and sweepable mid filters after the detector so EQ changes do not alter compression behavior.
* **Oversampled Signal Path** , runs the internal chain at 2x or 4x to reduce aliasing on dense material.
* **Sidechain and External Key Input** , accepts an auxiliary bus for ducking from a separate track.
* **Mix and Output Trim** , blends dry and processed signal and compensates output level without touching host faders.
* **Preset A/B Compare** , stores two full parameter states per instance for quick auditioning.
* **Offline Render Support** , processes faster than realtime during host bounce with identical output.

## Configuration

| Path | Purpose |
|------|---------|
| `%PROGRAMDATA%\McDSP\E670V7\` | Vendor preset library and factory impulse data |
| `%APPDATA%\McDSP\E670V7\settings.json` | Per-user plugin settings and UI state |
| `%LOCALAPPDATA%\McDSP\E670V7\logs\` | Runtime and validation logs |
| `%LOCALAPPDATA%\McDSP\E670V7\cache\` | Oversampling filter cache and preset thumbnails |
| `%APPDATA%\McDSP\E670V7\keybinds.xml` | User-defined shortcut overrides |
| `%PROGRAMDATA%\McDSP\Licenses\` | Machine activation records |

| Setting | Default | Notes |
|---------|---------|-------|
| Oversampling | 2x | Options: 1x, 2x, 4x. 4x raises CPU use on dense sessions. |
| UI Scale | Auto | Follows Windows scaling; can be forced via settings.json. |
| Auto-Update Channel | Stable | Switch to Beta for pre-release builds. |
| Log Level | Info | Set to Debug when filing a support report. |
| Telemetry | Off | Opt-in only; sends crash signatures. |
| Sidechain Source | Internal | Change to External to key from a bus. |
| Preset Directory | `%PROGRAMDATA%\McDSP\E670V7\` | Point to a shared library for multi-user setups. |

## Engine Comparison

| Mode | Max Sample Rate | CPU % (8-core, 48 kHz session) | Latency (samples) | When to Pick |
|------|-----------------|-------------------------------|-------------------|--------------|
| Native 1x | 192 kHz | 3.1 | 0 | Maximum instance count, tracking low-latency |
| Native 2x | 192 kHz | 5.8 | 0 | Default for mixing and bus work |
| Native 4x | 96 kHz | 11.4 | 0 | Mastering and dense harmonic content |
| Offline Render | 192 kHz | n/a | n/a | Bounce and freeze, uses 4x by default |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Bypass plugin | `Ctrl+B` |
| Reset all parameters | `Ctrl+Shift+R` |
| A/B compare toggle | `Ctrl+Tab` |
| Copy A to B | `Ctrl+Shift+Tab` |
| Save preset | `Ctrl+S` |
| Load preset browser | `Ctrl+P` |
| Toggle oversampling | `Ctrl+O` |
| Toggle sidechain listen | `Ctrl+L` |
| Enter numeric value | Double-click any knob |
| Reset single knob | `Ctrl+Click` knob |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--validate` | `<plugin-path>` | Verifies VST3/AAX bundle integrity and reports version. |
| `--render` | `<preset> <input.wav> <output.wav>` | Offline-renders audio through a saved preset. |
| `--list-presets` | none | Prints installed presets with tags. |
| `--import` | `<file.vstpreset>` | Imports a vendor preset into the user library. |
| `--log-level` | `info\|debug\|trace` | Sets logging verbosity for the helper process. |
| `--oversample` | `1\|2\|4` | Overrides oversampling for headless renders. |
| `--license-status` | none | Prints activation state and machine ID. |

```
e670ctl --render "Vocal Glue.vstpreset" in.wav out.wav --oversample 4
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Success |
| 1 | Invalid argument or preset not found |
| 2 | Host or plugin load failure |
| 3 | License not active |

## Troubleshooting

### Plugin Not Detected by Host

The host scans but does not list Mcdsp E670 V7 in its plugin browser.

1. Confirm the VST3 bundle exists at `C:\Program Files\Common Files\VST3\McDSP\E670 V7.vst3`.
2. Run `e670ctl --validate "C:\Program Files\Common Files\VST3\McDSP\E670 V7.vst3"` and check the reported version.
3. Clear the host plugin cache and rescan with the plugin directory explicitly added.
4. If the host runs 32-bit, install the 64-bit host build; 32-bit is unsupported.

### Crackling or Dropouts During Playback

Audio stutters when several instances are active on a busy session.

1. Lower oversampling to 2x or 1x on bus and master instances.
2. Raise the host buffer size to 256 or 512 samples during mixdown.
3. Freeze or render inactive Mcdsp E670 V7 instances.
4. Check `%LOCALAPPDATA%\McDSP\E670V7\logs\` for CPU warnings and peak counts.

### License Activation Fails

The plugin loads but runs in demo mode after activation.

1. Run `e670ctl --license-status` to confirm whether the machine record is present.
2. Verify `%PROGRAMDATA%\McDSP\Licenses\` is readable by the current user.
3. Re-run activation with the host and helper closed.
4. If the machine ID changed after a hardware swap, reissue activation through the vendor portal.

### UI Renders Too Small or Blurry

The plugin window is unreadable on high-DPI displays.

1. Set Windows display scaling to 100% or 125%, then restart the host.
2. Open `%APPDATA%\McDSP\E670V7\settings.json` and check the `uiScale` field.
3. Force a fixed scale (1.0, 1.25, 1.5) and relaunch the host.
4. If blur persists, disable the host's own DPI override for the plugin.

## FAQ

### Does Mcdsp E670 V7 run in offline bounce faster than realtime?

Yes. The helper and the plugin both process offline with 4x oversampling by default, so a full mix can render substantially faster than playback length on an 8-core CPU.

### Can I share presets between users on the same workstation?

Yes. Point each user's `presetDirectory` setting at a shared folder under `%PROGRAMDATA%\McDSP\E670V7\` so the library resolves identically for every account on the machine.

### What happens to my settings when I upgrade from an earlier release?

The installer migrates `settings.json` and `keybinds.xml` in place and keeps the previous preset library intact. Roll back by restoring the backup copy the installer writes to `%LOCALAPPDATA%\McDSP\E670V7\backup\`.

## Notes

McDSP and E670 are trademarks of their respective owner. This page documents the Windows 10/11 build only. Preset formats and activation behavior are defined by the vendor and may change between releases.