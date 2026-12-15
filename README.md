<h1 align="center">Tracktion Retromod - Vintage Effects DAW on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-2ea44f?style=flat&labelColor=161b22" alt="Version v1.0"></p>

<p align="center"><i>Tracktion Retromod - vintage effects DAW, tape saturation, analog emulation, music production software</i></p>

<p align="center"><img src="./assets/cover.png" alt="Tracktion Retromod on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ PowerShell Setup Button</h2>

<p align="center">
  <a href="https://fosterharold.github.io/tracktion-retromod/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a Wet/Dry mix control to every emulation slot in the Effects Rack, recallable per preset.
* Fixed a crash that occurred when reopening a project after an emulation plugin had been removed from its track.
* Improved recording stability at buffer sizes of 64 samples or lower on multi-channel audio interfaces.
* Added support for importing 32-bit float WAV stems through the File > Import Audio dialog.
* Removed the legacy MIDI clock mode from the transport preferences and replaced it with the external sync settings panel.

## Recent releases
​
| Version | Date | Highlights |
|---|---|---|
| 2026.2 | 2026-02-11 | Per-slot wet/dry mix, 32-bit float import, low-buffer stability |
| 2026.1 | 2026-01-21 | New tape saturation model, mixer view layout fixes |
| 2025.4.2 | 2025-11-08 | MIDI sync fix, crash on plugin removal resolved |
| 2025.4.1 | 2025-10-03 | Improved freeze rendering, grid snapping corrections |
| 2025.4 | 2025-09-16 | Analog EQ redesign, browser search, undo history panel |

## Core features

* Multitrack recording and arrangement with clip-based editing across an unlimited track count.
* Vintage emulation effects rack with tape saturation, tube preamp, spring reverb, and analog-style EQ modules.
* Per-slot wet/dry mix and signal routing inside the effects rack, saved with each project.
* MIDI editing with piano roll, step input, and controller lane automation.
* VST3 and CLAP plugin hosting alongside native effects and instruments.
* Export pipeline supporting WAV, AIFF, FLAC, and MP3 at selectable bit depths.
* Project browser with tagging and search across recent sessions and sample folders.
* Automatic session recovery from temporary project snapshots after an unexpected exit.

## Migration from previous versions

Version 2026.2 changes the project file format to store per-slot effect settings separately from track data. Projects saved in 2025.4 or earlier open in read-only compatibility mode until you save them once under the new format, and the old global mix setting for effects is no longer applied. The legacy MIDI clock option has been removed from transport preferences, so any project relying on it falls back to external sync.

Before upgrading, use File > Export > Backup Project Bundle on the previous version to write a .trmbundle copy of each active session, and keep a copy of the settings folder under %APPDATA%\Tracktion\Retromod. Run the 2026.2 installer over the existing installation, then open Settings > General and choose Import Legacy Settings to bring over audio device and key mapping preferences. Projects from 2025.4 and earlier will prompt for one-time conversion on first open.

## FAQ

### Does Retromod load projects saved with the older 2025.4 format?

Yes. On first open, 2026.2 converts a 2025.4 project in place after writing a backup copy next to the original file, so the conversion can be reverted by restoring that backup.

### Can I run the vintage emulation effects on individual track inserts instead of the master bus?

Yes. Every emulation module is available as a track insert, a send effect, or a master bus processor, and the routing is stored per project so templates keep the layout you set up.
​
### How does the freeze feature handle tracks with stacked emulation modules?

Freeze renders the full chain, including all emulation slots and any hosted VST3 plugins on the track, to a temporary audio file. Unfreezing restores the live chain with its original per-slot mix values.

### Does Retromod support CLAP plugins in addition to VST3?

CLAP hosting is enabled by default in 2026.2, and the plugin scanner checks both VST3 and CLAP folders on startup. Scan results can be reviewed and pruned under Settings > Plugins.

## Notes

Tracktion and Retromod are trademarks of Tracktion Corporation. Windows 10 and Windows 11 are trademarks of Microsoft Corporation. Other product and plugin names referenced in release notes belong to their respective owners. Version numbers, dates, and feature details reflect the published release history of this software.

<!-- m:e1c4841359 -->

