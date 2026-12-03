<div align="center">

<img src="build/icon.png" alt="" width="96">

# PrimaPorts

**What's plugged into your PC, into which port, and how much power it draws. In real time.**

[Français](README.md) · **English**

[![Latest release](https://img.shields.io/github/v/release/SkyFrostYT/PrimaPorts?label=version&color=16a35a)](https://github.com/SkyFrostYT/PrimaPorts/releases/latest)
![Windows 10 / 11](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D4)
[![Downloads](https://img.shields.io/github/downloads/SkyFrostYT/PrimaPorts/total?label=downloads&color=444852)](https://github.com/SkyFrostYT/PrimaPorts/releases)

### [⬇ Download PrimaPorts for Windows](https://github.com/SkyFrostYT/PrimaPorts/releases/latest)

</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshot-en-dark.png">
  <img src="docs/screenshot-en-light.png" alt="PrimaPorts window: ports in use, connected devices, power and activity">
</picture>

## Why PrimaPorts?

Windows knows exactly what is plugged into your computer, but that information is scattered across
Device Manager, Bluetooth settings and power settings. PrimaPorts brings it all together in one clean
window: one glance tells you **which port is in use, by what, at what speed and at what power**.

## Features

- **PC ports**: every occupied port (USB‑A, USB‑C, HDMI, DisplayPort, audio jack, Ethernet, Bluetooth, power) with the device plugged into it.
- **Connected devices**: mice, keyboards, USB drives and disks, displays, headsets, phones… with the exact port, the negotiated speed (12 Mbit/s, 480 Mbit/s, 5 Gbit/s…) and the power each USB device requests.
- **Tips**: PrimaPorts flags a device running slower than it could (SSD on a USB 2 port, slow hub or cable) and suggests a faster free port, and a port asked for more power than it guarantees (unpowered hub full of drives).
- **PC map**: place each port once on the side of the PC where it is (drag and drop or keyboard); free and used ports are easy to spot, and tips say "on the right", "at the back"…
- **Your devices**: rename them ("Photo drive"), silence a chatty device, safely eject a USB drive from its details (PrimaPorts tells you which program is blocking, if any).
- **Bluetooth**: only devices that are actually connected are shown, with their battery level when they report it.
- **Power**: power drawn from the charger, battery charging rate, PC consumption measured on battery, battery capacity and voltage.
- **Real time**: a device appears as soon as it is plugged in and disappears as soon as it is removed. The activity log keeps track of every connection.
- **Unobtrusive**: closing the window sends it to the system tray. PrimaPorts keeps watching and shows a Windows notification for every connection.
- **Your style**: six ready-made styles (Prima, Office, Neon, Retro, Candy, Night) or fine-tuning: light, dark or automatic mode, 8 accent colors or any color, 4 ambiances, 4 icon packs (Outline, Duo, Colors, Emoji), 4 logos (also used for the tray icon), corners, density and font.
- **Bilingual**: English and French interface, following your Windows language or your own choice.
- **Lightweight**: a full scan takes about 0.4 seconds; the window is not redrawn while hidden.
- **Handy**: global shortcut to open PrimaPorts from anywhere (off by default), start with Windows, export to CSV, JSON or text, quick search (`Ctrl K`), light or dark theme, layout that adapts to your screen size.

<div align="center">
  <img src="docs/screenshot-en-details.png" alt="Device details: port in use, negotiated speed and requested power" width="88%">
  <br><sub>Device details: port, speed, power, identifiers.</sub>
</div>

<div align="center">
  <img src="docs/screenshot-en-customize.png" alt="Customize panel: ready-made styles, mode, accent color, ambiance" width="60%">
  <br><sub>The Customize panel: ready-made styles, colors, icon and logo packs.</sub>
</div>

## Installation

1. Download the [latest release](https://github.com/SkyFrostYT/PrimaPorts/releases/latest):
   - **`PrimaPorts-Setup-x.y.z.exe`**: installer, with Desktop and Start menu shortcuts (recommended);
   - **`PrimaPorts-x.y.z-portable.exe`**: no installation, just run it.
2. Run the file. Since the executable is not code-signed, Windows SmartScreen may show
   "Windows protected your PC": click **More info**, then **Run anyway**.

**Requirements:** Windows 10 or 11, 64-bit. No administrator rights needed.

## Usage

| Action | How |
| --- | --- |
| See a device's details | Click its row, or its port under *PC ports* |
| Set your charger's wattage | Power panel → *Set its wattage* |
| Measure your PC's consumption | Unplug the charger for about ten seconds |
| Switch between English and French | **FR / EN** button, top right |
| Change style, colors, icons or logo | Palette button, top right, or **…** menu → *Customize appearance* |
| Rename, silence notifications, eject | Device details (click its row) |
| Place ports on the PC map | "PC ports" → map button → *Arrange* |
| Notifications, tips, shortcut, startup | **…** menu → *Settings* (or `Ctrl ,`) |
| Export | **…** menu, top right |
| Rescan · Search · Zoom | `F5` · `Ctrl K` · `Ctrl +` / `Ctrl -` / `Ctrl 0` |
| Actually quit | Right-click the tray icon → *Quit* |

## Privacy

PrimaPorts runs **entirely offline**: no internet connection, no telemetry, no account.
The activity log and settings stay on your PC, in `%APPDATA%\PrimaPorts`.

Before sharing an export on a forum, tick **Anonymous exports** in the **…** menu: the PC name, serial numbers, MAC and Bluetooth addresses, Bluetooth device names (often "Firstname's iPhone"), volume names and the names you gave your devices are removed.

## How it works

- The device list is read directly from Windows (SetupAPI), in a single pass.
- Physical USB ports, their type (USB‑A or USB‑C), the negotiated speed and the declared power are read directly from the USB controllers, the same way Microsoft's USBView tool does.
- Windows reports every connection and every power change, and PrimaPorts updates the display immediately.
- The app is built with Electron; data collection relies on PowerShell and two small C# modules.
- The collector's code is stored inside the app archive, whose integrity Electron checks, and handed straight to PowerShell. If PrimaPorts' files have been modified, scanning is blocked.

## Good to know

- The power shown for a USB device is **the maximum it declares**, not a live measurement.
- Windows does not report the charger's wattage: you enter it once in the Power panel.
- On AC power, Windows only measures the battery charging rate, so the PC's consumption is **estimated** from measurements taken on battery.
- Only USB ports are known in advance. An HDMI, audio jack or Ethernet port only appears while it is in use.
- With a USB‑C to HDMI adapter, Windows often reports "DisplayPort".
- A display connected over USB‑C is linked to its port when Windows gives a hint (the display's USB hub, a "Billboard" device). Without any hint, it stays listed as "DisplayPort". Windows does not report the power exchanged over USB Power Delivery.
- Speed tips rely on what Windows knows about the device (read from its USB descriptors). Power tips compare the declared maximum with what a port guarantees (2.5 W on USB 2, 4.5 W on USB 3, 7.5 W on USB‑C): many ports supply more, hence the cautious wording.
- When in doubt, the JSON export (**…** menu) includes a `diagnostic` section with raw port and display data.

## Building from source

Requirements: [Node.js](https://nodejs.org) 20 or later.

```bash
npm install
npm start
```

To produce the installer and the portable version in `dist/`:

```bash
npm run dist
```

Tests (engine, anonymous exports, strings; plus a real scan on Windows):

```bash
npm test
```

On every push to GitHub, continuous integration (`.github/workflows/ci.yml`) runs the tests and the collector on Windows, then builds the installer and the portable version (downloadable from the *Actions* tab).

**Publishing a version**: bump `version` in `package.json`, then on GitHub *Releases* → *Draft a new release*, create a tag containing that number (e.g. `v1.3.0`) and publish. The `.github/workflows/release.yml` workflow builds the app from that tag and attaches the installer, the portable version and their SHA‑256 checksums to the release. For an already published release: *Actions* → *Release* → *Run workflow*.

| Folder / file | Purpose |
| --- | --- |
| `app/` | Electron app: window, tray icon, notifications, shortcut, collection engine, activity log and settings; `app/ports.js` links USB‑C displays to their port and computes per-port power and tips. |
| `ui/` | User interface (HTML, CSS, JavaScript); `ui/i18n.js` holds the English and French strings. |
| `collector/collect.ps1` | Inventory of plugged-in devices; language-neutral output, translated by the UI. |
| `collector/Devices.cs` | Native read of the Windows device list (SetupAPI) and USB drive ejection. |
| `collector/UsbTopology.cs` | Reads the USB controllers: ports, USB‑C, speed, power. |
| `collector/worker.ps1` · `watcher.ps1` | Long-running collector (it receives the code above from the app) and connection event listener. |
| `ui/privacy.js` | Anonymous exports. |
| `ui/style.js` | Customization: ready-made styles, colors, ambiances, icon and logo packs. |
| `test/` | Tests (`npm test`). |
| `build/` | Icons and the script that generates them (`python build/make-icons.py`). |
