<h1 align="center">Audiomodern Riffer 3 - Generative MIDI Pattern Generator for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-ff8c00?style=flat&labelColor=1f2328" alt="Release 2026"></p>

<p align="center"><i>Audiomodern Riffer 3 - generative MIDI sequencer, riff library, articulation controls, MIDI pattern generator</i></p>

<p align="center"><img src="./assets/cover.png" alt="Audiomodern Riffer 3 on Windows, reference page banner" width="100%"></p>

<h2 align="center">▶️ Setup Assistant</h2>

<p align="center">
  <a href="https://owlstackpatch.github.io/audiomodern-riffer-3/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added per-note articulation lanes to the Riffer Editor so pitch bend, velocity offset, and gate length can be drawn independently for every step.
* Improved pattern export speed, cutting MIDI and `.riff` file writes to under a second for dense 16-bar riffs.
* Fixed a crash when dragging multiple MIDI clips from the Riffer Library while the host transport was in loop mode.
* Added a rebuild-cache button in Settings > Library that re-indexes the riff library after adding custom folders.
* Updated the bundled MIDI engine to the current Windows Multimedia timer path for lower jitter on high-refresh USB interfaces.
​
## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 3.2.1 | 2026-02-18 | Articulation lanes, faster MIDI export, loop crash fix |
| 3.2.0 | 2026-01-27 | Per-note velocity offsets, library re-index, timer engine bump |
| 3.1.2 | 2025-12-09 | Gate length editing, CPU fix on 96+ step patterns, UI scaling |
| 3.1.0 | 2025-11-04 | Custom riff folders, chord lock mode, preset search |
| 3.0.5 | 2025-10-16 | Hotfix for host sync drift, retrigger bug on stutter mode |

## Core features

* Generates randomized MIDI patterns from the built-in riff library or from scratch, with seed and dice controls.
* Runs as a VST3, CLAP, or standalone MIDI generator and syncs to host tempo.
* Exposes per-note articulation controls for pitch, velocity, gate length, and articulation curve.
* Sends MIDI to any armed track or routes to channels for multi-instrument riffs.
* Includes pattern length, step count, and key/scale constraints for riff generation.
* Supports drag-and-drop MIDI export to DAW timelines and to `.mid` files.
* Stores user riffs in the library with editable tags and search.

## Migration from previous versions

Version 3 changes the library layout: riff files now live under `Documents\Audiomodern\Riffer 3\Riffs` instead of the old `AppData\Roaming\Riffer` folder, and the preset format is `.riff` rather than `.rfr`. The legacy `.rfr` reader still loads on first launch, but saved edits are written in the new format and the old folder is left untouched. Projects referencing the previous path need a re-scan after upgrade.

Before upgrading, back up the `AppData\Roaming\Riffer` folder and export any project-critical riffs via File > Export MIDI. After installing 3.2.1, open Settings > Library and run Import Legacy Riffs to pull the old folder into the new location, then re-point any DAW shortcuts that referenced the old preset path. The import can be re-run safely if the first scan was interrupted.

## FAQ
​
### Can Riffer 3 output MIDI to more than one track at once?

Yes, each channel in a pattern can be routed to a separate DAW track, so a single riff can drive drums, bass, and melody simultaneously.

### What happens to my saved riffs after updating to 3.2.1?

They remain in the library, provided the legacy import has been run at least once; riffs saved in the old `.rfr` format are converted to `.riff` on import.

### Does Riffer 3 work with DAWs that do not host VST3?

The standalone app outputs MIDI over a virtual loopback device, so non-VST3 hosts can still receive patterns through that port.

### How do the articulation lanes interact with host tempo changes?

Articulation curves scale with tempo, and step positions re-snap on transport restart, so edits made at a static tempo follow the host.

## Notes

Audiomodern and Riffer are trademarks of Audiomodern. Windows is a trademark of Microsoft. Version numbers and dates reflect published release notes; feature behavior may vary across DAW hosts.

<!-- m:6b03c605d4 -->
