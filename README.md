# Murmure

A privacy-first, open-source speech-to-text application that runs entirely on your machine, powered by a neural network via NVIDIA’s [Parakeet TDT 0.6B v3 model](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3) for fast, local transcription. Murmure turns your voice into text with no internet connection and zero data collection, and supports 25 European languages.

Learn more on the [official website](https://murmure.al1x-ai.com/) | [Documentation](https://docs.murmure.app)

![demo](public/murmure-demo.webp)

## Features

- **Privacy First**: All processing happens locally on your device. No data ever leaves your computer.
- **No Telemetry**: Zero tracking, zero analytics. Your data stays yours, always.
- **Open Source**: Free and open source software. Inspect, modify, and contribute.
- **Powered by [Parakeet TDT 0.6B v3](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3)**: NVIDIA’s latest state-of-the-art speech recognition model runs entirely on-device for fast, low-latency transcription.
- **Multilingual**: Supports 25 languages!

<details>
<summary>List of supported languages</summary>
Bulgarian (bg), Croatian (hr), Czech (cs), Danish (da), Dutch (nl), English (en), Estonian (et), Finnish (fi), French (fr), German (de), Greek (el), Hungarian (hu), Italian (it), Latvian (lv), Lithuanian (lt), Maltese (mt), Polish (pl), Portuguese (pt), Romanian (ro), Slovak (sk), Slovenian (sl), Spanish (es), Swedish (sv), Russian (ru), Ukrainian (uk)
</details>

## Usage

Murmure provides a clean and focused speech-to-text experience.
Once launched, simply start recording your voice. The text appears instantly, processed directly on your computer.

Typical use cases include:

- Dictating to any AI prompt (Cursor, ChatGPT, Mistral, Claude code, etc.)
- Writing notes hands-free
- Capturing creative ideas or dictation
- Post processing with a local LLM to translate, fix grammar, etc.

Because all computation is local, no network connection is required.

## Installation

### Windows (Official)

> [!IMPORTANT]
> Murmure requires **Windows 10 or later**. Older versions (such as Windows 8.1) are not supported and may result in missing system libraries (e.g. `dxcore.dll`).

Multiple installation methods are available:

- Using a `.msi` or `setup.exe` file:
    1. Go to the [release](https://github.com/Kieirra/murmure/releases) page and download the latest Murmure_x64.msi (or Murmure_x64-setup.exe).
    2. Run the installer and follow the setup wizard.

- Via WinGet:
    1. Open the `Console` app via the Windows start menu.
    2. Inside the console, paste `winget install Kieirra.Murmure` and follow the instructions. (`--scope user` will be available in the future)

> [!IMPORTANT]
> Murmure requires the [Microsoft Visual C++ Redistributable](https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist) to work on Windows. This package is present on most computers, but if you encounter the error message `The code execution cannot proceed because MSVCP140.dll was not found. Reinstalling the program may fix this problem.`, download and install the package from the official page or use this direct download link: [https://aka.ms/vc14/vc_redist.x64.exe](https://aka.ms/vc14/vc_redist.x64.exe)

> ⚠️ Antivirus Notice : Some users reported that Kaspersky may block Murmure. If needed, please add Murmure as an exclusion in your antivirus settings.

### Linux (Official)

> [!NOTE]
> **Wayland**: Two shortcut modes are available. KDE Plasma 6, Hyprland, and Sway use the `xdg-desktop-portal` GlobalShortcuts portal with no manual setup. GNOME defaults to CLI mode: you must configure a custom OS shortcut before using Murmure, and Push-to-talk is not available. See the [Linux installation guide](https://docs.murmure.app/getting-started/linux/) and the [shortcut configuration guide](https://docs.murmure.app/configure-shortcuts-on-linux/).

Multiple installation methods are available:

- Quick install via terminal (Debian-based distributions):

    ```sh
    curl -fsSL https://raw.githubusercontent.com/Kieirra/murmure/main/install.sh | sh
    ```

- Using a `.deb` file (Debian-based distributions):
    1. Go to the [release](https://github.com/Kieirra/murmure/releases) page and download the latest `Murmure_amd64.deb`.
    2. Install it: `sudo dpkg -i Murmure_amd64.deb`

- Using an AppImage:
    1. Download `Murmure_amd64.AppImage` from the [release](https://github.com/Kieirra/murmure/releases) page.
    2. Make it executable: `chmod +x Murmure_amd64.AppImage`
    3. Run the AppImage.

### MacOS (Official)

1. Download **Murmure_aarch64_darwin.dmg** from the [release](https://github.com/Kieirra/murmure/releases) page
2. Drag Murmure to the Applications folder, then open it from there.
3. Murmure should ask for permissions to access your microphone and accessibility.
4. Restart Murmure for the permissions to take effect.

> [!IMPORTANT]
> **Updating Murmure on macOS from 1.6.0:** If you experience issues with Murmure and the shortcuts are not working, please do this exactly in this order, (and "Remove" means not only un-toggling but really removing completely Murmure from the list) :

1. Remove Murmure from System Settings → Privacy & Security → Accessibility.
2. Remove Murmure from System Settings → Privacy & Security → Input monitoring.
3. Install the last version
4. Launch Murmure.
5. Re-grant the Accessibility
6. Re-grant the Input monitoring permission
7. Restart Murmure.

it should work. It's a bit painful but you will not do it again with the next version, it's because 1.6.0 have the same name but is not detected as the same application... so macos is lost.

### MacOS - Intel (Official)

1. Download **Murmure_x86_64_darwin.dmg** from the [release](https://github.com/Kieirra/murmure/releases) page
2. Drag Murmure to the Applications folder, then open it from there.
3. Murmure should ask for permissions to access your microphone and accessibility.
4. Restart Murmure for the permissions to take effect.

The same upgrade note from 1.6.0 applies. See the MacOS section above.

## CLI Import (1.8.0)

Murmure supports importing a `.murmure` configuration file via the command line (`murmure import config.murmure`), useful for mass deployment or sharing settings across machines. A `--strategy merge` option is available to keep existing settings. See the [CLI documentation](https://docs.murmure.app/features/cli/) for details.

## Changelog

See [CHANGELOG.md](./CHANGELOG.md).

## 🗺️ Roadmap

- [x] fix(stats): Reset the monthly statistics on the calendar month instead of 30 day cycles from the first launch https://github.com/Kieirra/murmure/issues/505
- [x] fix(voice-mode): The voice mode stops listening after the computer wakes from sleep and only comes back after turning it off and on https://github.com/Kieirra/murmure/issues/509
- [x] feat(shortcuts): Support F21 to F24 keys in shortcuts https://github.com/Kieirra/murmure/issues/506
- [x] fix(shortcuts): The voice mode toggle shortcut (ctrl+shift+0) does not keep the voice mode off, it turns back on by itself https://github.com/Kieirra/murmure/issues/512
- [x] fix(llm): Cancelling the LLM prompt mode or the command mode only hides the overlay, the request keeps running, blocks new requests and still writes its result at the cursor
- [x] fix(windows): Investigate why the first words are lost on some laptops, the overlay shows immediately but the recording seems to start with a delay
- [x] fix(macos): Best effort to stop the Direct text insertion mode from writing parts of the sentence in the wrong order https://github.com/Kieirra/murmure/issues/508
- [x] feat(logs): rework logs verbose level
- [x] chore(deps): Update dependencies to fix security vulnerabilities
- [x] fix(linux): Upgrade Tauri to 2.12 to fix the minimize, maximize and close buttons on Wayland https://github.com/Kieirra/murmure/issues/502
- [x] chore(deps): Upgrade ONNX Runtime to 1.31 on every platform, macOS Intel included, so dependencies and Rust are no longer locked to old versions
- [x] feat(theme): Add a light theme and a System option that follows the OS theme https://github.com/Kieirra/murmure/issues/348
- [x] fix(linux): Keep the recording overlay fully drawn with WebKitGTK 2.54 and later
- [x] fix(macos): Paste and copy with the right key on Dvorak, Bépo and other keyboard layouts
- [x] fix(linux): Give the tray icon a stable ID so desktops remember its settings
- [x] fix(overlay): Translate the cancel button and the microphone and partial transcription errors
- [x] fix(transcription): Do not paste a transcription that only contains punctuation
- [x] fix(windows): Block the browser menu on the overlay and the reload and print shortcuts in the main window
- [x] fix(macos): Show the overlay on the screen of the cursor with Retina and external displays
- [x] feat(updater): Setting to turn off the update check on launch
- [x] feat(insertion): Optional Enter or Ctrl+Enter after the dictated text is inserted
- [x] feat(shortcuts): Hybrid record mode, the new default, hold for push to talk, press briefly to toggle
- [x] fix(formatting): Smart rules only replace whole words, a rule no longer changes the middle of a longer word
- [x] feat(overlay): Warn when the microphone only sends silence
- [x] feat(windows): Warn when Windows blocks the paste into an app running as administrator, and keep the text in the clipboard
- [x] fix(audio): Restore the volume of apps whose sound stopped during the dictation, and restore the right output device on Windows and macOS
- [x] feat(i18n): Interface in German, Spanish, Italian, Portuguese and Polish
- [x] feat(prompt-mode): Set the reasoning effort sent to an OpenAI-compatible server, thanks to @DeLuke84 for the contribution https://github.com/Kieirra/murmure/issues/520
- [x] fix(audio): Keep the microphone open a little after the end of the dictation so the last syllable is no longer cut
- [x] fix(packaging): Sign the inner murmure.exe on Windows, not only the installers, so it runs under Smart App Control https://github.com/Kieirra/murmure/issues/428
- [x] fix(linux): Give the memory freed after a transcription back to the system, to lower the memory footprint https://github.com/Kieirra/murmure/issues/530
- [x] fix(linux): Install gtk-layer-shell with the Arch package and hide the overlay by default when it is missing, so the overlay no longer takes the focus on Wayland

### Backlog

- [ ] fix(settings): Do not overwrite the settings with the defaults when the settings file cannot be read https://github.com/Kieirra/murmure/issues/494
- [ ] feat(updater): Opt-in setting to subscribe to beta (pre-release) updates
- [ ] (under consideration) feat(draft): Draft Mode to review and edit a transcription before writing (medical use case)
- [ ] fix(linux): Give each user their own recordings folder, so recording works for every user on a shared machine https://github.com/Kieirra/murmure/issues/531
- [ ] (under consideration) feat(model): Lighter model to reduce the memory footprint https://github.com/Kieirra/murmure/issues/530
- [ ] feat(admin): Policy file that IT can deploy (for example by GPO) to set, lock and hide settings and features, with the same keys as the user settings file, the policy wins key by key https://github.com/Kieirra/murmure/discussions/193
- [ ] feat(admin): Custom logo in the policy file, Murmure stays visible in the About page https://github.com/Kieirra/murmure/discussions/193
- [ ] docs(admin): Deployment page for IT administrators (MSI, CLI import, policy file, Smart Speech Mic behind a reverse proxy), linked from murmure.app and this README
- [ ] (contribution expected) feat(windows): Support the buttons of the Philips SpeechMike SMP3700 https://github.com/Kieirra/murmure/discussions/193

## Contributing

See [CONTRIBUTING.md](./CONTRIBUTING.md).

Reporting issues is done [on GitHub](https://github.com/Kieirra/murmure/issues/new).

### Privacy Policy

See [PRIVACY_POLICY.md](./PRIVACY_POLICY.md).

## Sponsors

<table>
  <tr>
    <td><img src="https://signpath.org/assets/favicon-50x50.png" alt="SignPath" width="40"></td>
    <td>Free code signing on Windows provided by <a href="https://about.signpath.io/">SignPath.io</a>, certificate by <a href="https://signpath.org/">SignPath Foundation</a></td>
  </tr>
</table>

## Support Development

If you like Murmure and want to support its development: [Support on Tipeee](https://fr.tipeee.com/murmure-al1x-ai/)

## License

Murmure is free and open source, released under the GNU AGPL v3 License.
You can inspect, modify, and redistribute it freely as long as derivative works remain open source.

## Acknowledgments

- Thanks to NVIDIA for releasing the model [Parakeet TDT 0.6B v3](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3)
- Thanks to Moondream for the fine-tuned model [parakeet-ultra](https://huggingface.co/moondream/parakeet-ultra), and to [@thiswillbeyourgithub](https://github.com/thiswillbeyourgithub) for its [int8 ONNX export](https://huggingface.co/Olicorne/parakeet-tdt-0.6b-v3-ultra-onnx), the model shipped with Murmure. These models are released under the [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) license
- [Tauri](https://github.com/tauri-apps/tauri) for being an amazing tool
- The open‑source community for their tools and libraries.
