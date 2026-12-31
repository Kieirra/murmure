# Murmure

A free, open-source dictation app that runs entirely on your machine. Transcription is done by [Parakeet ultra](https://huggingface.co/moondream/parakeet-ultra), a fine-tuned version of NVIDIA [Parakeet TDT 0.6B v3](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3) (an ASR model). It runs on CPU, with no GPU, no internet, no account and no telemetry. 25 European languages are detected automatically. The optional Prompt Mode can post-process text with a local LLM (Ollama) or an OpenAI-compatible server you choose. Murmure is used by individuals, developers, companies and hospitals.

Learn more on the [official website](https://www.murmure.app/) | [Documentation](https://docs.murmure.app) | [About Murmure](https://docs.murmure.app/about/)

![demo](public/murmure-demo.webp)

## Features

- **Privacy First**: Transcription always runs on your device. Audio never leaves it. Text only leaves it if you connect Prompt Mode to a remote server yourself.
- **No Telemetry**: Zero tracking, zero analytics. Your data stays yours, always.
- **Open Source**: Free and open source software. Inspect, modify, and contribute.
- **Powered by [Parakeet ultra](https://huggingface.co/moondream/parakeet-ultra)**: a fine-tune of NVIDIA Parakeet TDT 0.6B v3, an ASR model that runs entirely on-device.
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

- [x] fix(linux): Give each user their own recordings folder, so recording works for every user on a shared machine, thanks to @fb64 for the contribution https://github.com/Kieirra/murmure/issues/531
- [x] fix(macos): Stop swallowing key up events, so keys no longer get stuck after a shortcut, thanks to @tomy137 for the contribution https://github.com/Kieirra/murmure/issues/536
- [x] feat(shortcuts): Distinguish the left and right Alt, Ctrl and Shift keys on Windows, thanks to @ByteGath for the contribution https://github.com/Kieirra/murmure/issues/540
- [x] fix(windows): Start on processors without AVX2 https://github.com/Kieirra/murmure/issues/539
- [x] fix(linux): Larger and sharper tray icon on dark panels, thanks to @tomsquest for the contribution https://github.com/Kieirra/murmure/issues/542
- [x] fix(transcription): Paste the result of a formatting rule even when it only contains punctuation https://github.com/Kieirra/murmure/issues/545
- [x] fix(voice-mode): Lower the CPU use of the voice mode while it listens https://github.com/Kieirra/murmure/issues/512
- [ ] feat(personalize): Search field in the dictionary and the formatting rules https://github.com/Kieirra/murmure/discussions/546
- [ ] feat(voice-mode): Option to use the voice mode words only while dictating, without listening all the time https://github.com/Kieirra/murmure/discussions/547

### Backlog

- [ ] fix(settings): Do not overwrite the settings with the defaults when the settings file cannot be read https://github.com/Kieirra/murmure/issues/494
- [ ] feat(updater): Opt-in setting to subscribe to beta (pre-release) updates
- [ ] (under consideration) feat(draft): Draft Mode to review and edit a transcription before writing (medical use case)
- [ ] (under consideration) feat(model): Lighter model to reduce the memory footprint https://github.com/Kieirra/murmure/issues/530
- [ ] feat(admin): Policy file that IT can deploy (for example by GPO) to set, lock and hide settings and features, with the same keys as the user settings file, the policy wins key by key https://github.com/Kieirra/murmure/discussions/193
- [ ] feat(admin): Custom theme, colors and logo in the policy file, Murmure stays visible in the About page https://github.com/Kieirra/murmure/discussions/193
- [ ] feat(admin): Turn off the updates from the policy file https://github.com/Kieirra/murmure/discussions/193
- [ ] docs(admin): Deployment page for IT administrators (MSI, CLI import, policy file, Smart Speech Mic behind a reverse proxy), linked from murmure.app and this README
- [ ] (under consideration) feat(windows): Ship the Microsoft Visual C++ Redistributable (MSVCP140.dll) with the installer https://github.com/Kieirra/murmure/discussions/193
- [ ] chore(ci): Set up CodeRabbit to review pull requests (free for open source projects)
- [ ] (contribution expected) feat(windows): Support the buttons of the Philips SpeechMike SMP3700 https://github.com/Kieirra/murmure/discussions/193
- [ ] feat(stats): More reliable statistics (count the dictated words without the LLM output, same typing speed everywhere, monthly WPM reset) and a dedicated Statistics page https://github.com/Kieirra/murmure/issues/535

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
