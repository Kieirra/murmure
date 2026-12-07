# Beta Testing

Thank you for joining the Murmure beta program! Your feedback is invaluable to make the application rock-solid before its official release.

## How to Get the Beta

Download the file that matches your system:

- **Windows**: [Murmure_x64-setup.exe](https://github.com/Kieirra/murmure/releases/download/2.1.0/Murmure_x64-setup.exe) or [Murmure_x64.msi](https://github.com/Kieirra/murmure/releases/download/2.1.0/Murmure_x64.msi)
- **macOS**: [Apple Silicon](https://github.com/Kieirra/murmure/releases/download/2.1.0/Murmure_aarch64_darwin.dmg) or [Intel](https://github.com/Kieirra/murmure/releases/download/2.1.0/Murmure_x86_64_darwin.dmg)
- **Linux**: [.deb](https://github.com/Kieirra/murmure/releases/download/2.1.0/Murmure_amd64.deb) (Debian, Ubuntu), [.rpm](https://github.com/Kieirra/murmure/releases/download/2.1.0/Murmure_amd64.rpm) (Fedora), [AppImage](https://github.com/Kieirra/murmure/releases/download/2.1.0/Murmure_amd64.AppImage) or [.pkg.tar.zst](https://github.com/Kieirra/murmure/releases/download/2.1.0/Murmure_amd64.pkg.tar.zst) (Arch, CachyOS)

Then install it like a normal version, see the install guide for [Windows](getting-started/windows.md), [macOS](getting-started/macos.md) or [Linux](getting-started/linux.md). All files are also on the [2.1.0 pre-release page](https://github.com/Kieirra/murmure/releases/tag/2.1.0).

## Test Plan

Do what you can, even one box helps. Start with the four essentials, they take about five minutes. Then share your feedback in the [beta conversation](https://github.com/Kieirra/murmure/discussions/529), even if everything works.

### The essentials

- [ ] Dictate a few sentences like you normally do, and check the text lands correctly and is accurate. Stop the dictation right after your last word, and check the last word is not cut
- [ ] Windows, macOS and Linux X11: in Settings > System, set **Record mode** to **Hybrid (hold or press)**. Hold the shortcut for a short dictation, then press it briefly to start a dictation and press it again to stop
- [ ] In Settings > System, try each **Theme** (System, Dark, Light), and tell us if something is hard to read
- [ ] If you updated from an older version, check that your settings, shortcuts and dictionary are still there

### If you have more time

- [ ] In Settings > System, set **Auto-send after dictation** to **Enter**, dictate in a chat app, and check the message is sent
- [ ] If you speak German, Spanish, Italian, Portuguese or Polish, switch the interface to it in Settings > System, and tell us what sounds wrong
- [ ] Mute your microphone, start a dictation, and check the overlay shows **Mic muted or blocked**
- [ ] If you use Prompt Mode or Command Mode, cancel a request while it runs, and check that nothing is written afterwards and that the next request works
- [ ] If you use Prompt Mode with an OpenAI-compatible server, try the new **Reasoning** setting
- [ ] If you use Voice Mode, put the computer to sleep, wake it up, and check Voice Mode still listens. Then turn it off with its shortcut and check it stays off
- [ ] If you use the volume reduction, play some music, dictate, and check the volume comes back at the end
- [ ] If you have a Stream Deck or another device with F21 to F24 keys, use one of these keys as a shortcut

### Only the line matching your setup

- [ ] Windows: if Smart App Control is on, install the beta and check Murmure starts. `Get-AuthenticodeSignature "$env:LOCALAPPDATA\murmure\murmure.exe"` should say `Valid` (setup.exe install)
- [ ] Windows: dictate into an app started as administrator, and check the overlay shows **Admin app, press Ctrl+V** and the text is in the clipboard
- [ ] Windows laptop: start a dictation and speak right away, and check the first words are there
- [ ] macOS: with a Dvorak, Bépo or other layout, check copy and paste use the right key
- [ ] macOS with an external display: dictate with the cursor on each screen, and check the overlay shows on the screen of the cursor
- [ ] Linux Wayland: check the minimize, maximize and close buttons of the window work
- [ ] Linux: change a setting of the Murmure tray icon in your desktop, restart Murmure, and check the setting is kept

## Reporting Bugs

No need to open a GitHub issue, just reply in the [beta announcement conversation](https://github.com/Kieirra/murmure/discussions/529). Tell us what broke and on which OS, that is already enough.

If you can, add the steps to reproduce it and the log file (enable debug mode in Settings > System, then reproduce the bug).

Thank you for your contribution!

## What's New in 2.1

### New

- Light theme, and a System option that follows the theme of your OS. Choose it in Settings > System > **Theme**. The overlay always stays dark
- New **Hybrid** record mode, the new default on Windows, macOS and Linux X11: hold the shortcut for push to talk, or press it briefly to keep recording hands-free
- Interface in German, Spanish, Italian, Portuguese and Polish
- **Auto-send after dictation**: Murmure can press Enter or Ctrl+Enter right after the text is inserted
- **Check for updates on launch** can be turned off
- The overlay warns when the microphone only sends silence
- Prompt Mode: set the reasoning effort sent to an OpenAI-compatible server, thanks to @DeLuke84
- F21 to F24 keys can be used in shortcuts

### Fixes

- The last syllable is no longer cut at the end of a dictation
- Cancelling Prompt Mode or Command Mode now stops the request, and its result is no longer written afterwards
- Smart rules only replace whole words, a rule no longer changes the middle of a longer word
- A transcription that only contains punctuation is no longer pasted
- The volume of apps whose sound stopped during the dictation is restored, and so is the right output device on Windows and macOS
- The overlay buttons and the microphone errors are translated
- Voice Mode keeps listening after the computer wakes from sleep, and its shortcut keeps it off
- Monthly statistics reset on the calendar month

### Windows

- The murmure.exe installed by the setup.exe and the .msi is now signed, so it runs under Smart App Control
- Murmure warns when Windows blocks the paste into an app running as administrator, and keeps the text in the clipboard
- The first words are no longer lost on some laptops
- The browser menu and the reload and print shortcuts are blocked

### macOS

- Paste and copy use the right key with Dvorak, Bépo and other layouts
- The overlay shows on the screen of the cursor with Retina and external displays
- Best effort to keep the Direct insertion mode text in the right order

### Linux

- The minimize, maximize and close buttons work on Wayland
- The recording overlay is fully drawn with WebKitGTK 2.54 and later
- The tray icon has a stable ID, so desktops remember its settings

### Other

- ONNX Runtime 1.31 on every platform, and updated dependencies with security fixes
- Reworked log levels
