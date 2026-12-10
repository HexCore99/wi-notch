# wi-notch

wi-notch is a desktop overlay for Windows 11 that puts the clock, media controls, notifications, and timers in a compact notch at the top of your display. Hover over it to open your controls.

[Download for Windows](https://github.com/HexCore99/wi-notch/releases/latest) · [Features](#features) · [Build from source](#build-from-source)

![Switching between the Music, Prayer Times, and Pomodoro views in wi-notch](docs/demos/gif/page-navigation.gif)

## Install and run

**Requires Windows 11 x64.** The download is a portable, unsigned executable.

1. Download the file ending in `-windows-x64.exe`. [Latest release](https://github.com/HexCore99/wi-notch/releases/latest)
2. Open the downloaded `.exe` to start wi-notch.
3. Hover over the notch. Use the side arrows to switch pages, the date to open the calendar, and the gear to open Settings.

If Windows reports a missing `VCRUNTIME140.dll`, install the Microsoft Visual C++ Redistributable for x64 and open wi-notch again. [Microsoft runtime downloads](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist#latest-supported-redistributable-version)

To close wi-notch, end the `wi-notch.exe` process in Task Manager. Settings are saved in `%LOCALAPPDATA%\wi-notch\settings.json`.

### Update wi-notch

In an official portable build with the updater, the notch shows a banner when a new stable release is available. Click it to open **Settings → Update**, or use **Check for updates** there at any time. **Download and update** verifies the download, replaces the executable in its current location, and restarts wi-notch. You can keep using the app while the file downloads.

If your build has no **Update** section, download the latest portable executable, close wi-notch, and replace your existing copy. Your settings carry over. [Latest release](https://github.com/HexCore99/wi-notch/releases/latest)

### Enable Windows notifications

Open the bell, select **Enable Windows notifications** if prompted, and allow access in the Windows dialog. Availability depends on your Windows build and privacy settings. You can manage access in **Windows Settings → Privacy & security → Notifications**.

wi-notch keeps notification text in memory. For supported browsers, it reads Windows notification history to open an individual notification.

## Features

- **Clock and calendar.** Check the time and date at a glance, then click the date to browse months. [Calendar demo](docs/demos/calendar.mp4)
- **Media and volume.** See album art and playback progress for supported Windows media sessions. Turn on **Sync visualizer** to make the bars react to audio, and use the volume overlay to see level and mute changes. [Music controls](docs/demos/music-controls.mp4) · [Synced visualizer](docs/demos/visualizer-synced.mp4) · [Volume overlay](docs/demos/volume-hud.mp4)
- **Notification center.** See incoming previews and unread indicators, open the source app from a card, or dismiss cards individually. **Clear all** dismisses notifications from Windows Notification Center and fades out the cards in wi-notch. [Notification center demo](docs/demos/notification-center.mp4)
- **Pomodoro.** Work in 25-minute sessions with progress dots, 5-minute breaks, and a 15-minute break after every fourth round. Name your sessions and choose what to start next at each prompt. [Break progress](docs/demos/pomodoro-break-progress.mp4) · [End-of-session prompts](docs/demos/pomodoro-reminder.mp4)
- **Prayer times.** Search for a city offline, see the current prayer period, and enable reminders 10 minutes before prayer or at its start. Dhaka is the default city. Times use the Karachi method and Hanafi Asr. [Prayer times](docs/demos/prayer-times.mp4) · [Prayer reminders](docs/demos/prayer-reminders.mp4)
- **Customization.** Reorder or hide pages in **Settings → General → Page order**. Adjust the display, vertical position, background, corners, expand and shrink durations, and alert sounds. [Page order](docs/demos/page-order-settings.mp4) · [Appearance](docs/demos/appearance-preview.mp4) · [Animation settings](docs/demos/animation-settings.mp4)

[Browse all demo videos and GIFs](docs/demos)

## Build from source

### Prerequisites

- Windows 11 x64 and Git.
- Stable Rust with the `x86_64-pc-windows-msvc` toolchain. [Install Rust](https://rust-lang.org/tools/install/)
- Visual Studio or Visual Studio Build Tools with **Desktop development with C++**, including the Windows SDK. [Rust MSVC setup guide](https://rust-lang.github.io/rustup/installation/windows-msvc.html)

### Compile and test

In PowerShell, clone the repository and build with the versions pinned in `Cargo.lock`.

```powershell
git clone https://github.com/HexCore99/wi-notch.git
cd wi-notch
cargo test --locked
cargo build --release --locked
.\target\release\wi-notch.exe
```

### Run the development package

For development with Windows notification access, enable **Developer Mode** before the first registration. Close any running copy of wi-notch, then run the following from the repository root. [Microsoft’s Developer Mode instructions](https://learn.microsoft.com/en-us/windows/advanced-settings/developer-mode)

```powershell
cargo run --locked
```

The Cargo runner registers and opens **wi-notch (Development)**. Use the bell to approve notification access, which Windows remembers for that development app. [Development packaging guide](packaging/README.md)

The application uses the community-published `gpui-pre` snapshot of Zed and its matching Windows platform support. [GPUI snapshot](https://crates.io/crates/gpui-pre/0.3.15)

## Feedback

If you encounter a problem, include the wi-notch version, your Windows version, and steps to reproduce it. [GitHub Issues](https://github.com/HexCore99/wi-notch/issues)

## Credits

- The bundled city data adapts the GeoNames `cities15000`, `admin1CodesASCII`, and `countryInfo` datasets. [GeoNames downloads](https://download.geonames.org/export/dump/) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)
- Selected icons come from Bootstrap Icons. [Icon license](assets/icons/LICENSE)
