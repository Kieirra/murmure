# Transcription Issues

## Wrong Words or Wrong Language

Some words are wrong, or a passage comes out in a language other than the one you speak.

### Why This Happens

Parakeet detects the language automatically from the audio. With very poor audio (strong noise, very low volume, bad microphone), any ASR model makes more mistakes. In rare cases, a passage can come out in another language.

### Diagnostic Steps

**Step 1: Test your microphone**

Record yourself with another app (Audacity, your OS voice recorder) and listen back. If the audio is noisy, muffled, or quiet, that's the problem.

**Step 2: Check the correct microphone is selected**

Go to **Settings** > **System** > **Microphone**. If set to "Automatic", try selecting your specific microphone manually.

**Step 3: Increase microphone volume**

Open your OS sound settings and increase the input volume for your microphone.

**Step 4: Reduce background noise**

Close windows, mute other audio sources, and move away from fans or air conditioning.

### Microphones Known to Cause Issues

- Laptop built-in microphones (especially in noisy environments)
- DJI Mini wireless microphones
- Cheap USB microphones without noise cancellation
- Virtual microphones that add processing (check if the raw microphone works better)

## Transcription Cuts Off Early

### In Push-to-Talk Mode

Make sure you're holding the shortcut for the entire duration you want to record. Releasing the key stops the recording.

### In Voice-Activated Mode

Voice mode stops recording when the volume drops below the silence threshold. If your microphone volume is too low, it triggers early cutoff.

**Fix**: Increase your microphone volume in your OS sound settings, or adjust the silence timeout in Voice Mode settings (default: 1.5 seconds).

## Transcription Error: "ORT Error"

This error from the ONNX Runtime can have several causes:

| Error Variant                                          | Cause                       | Fix                                                   |
| ------------------------------------------------------ | --------------------------- | ----------------------------------------------------- |
| "Non-zero status code returned while running Pad node" | Audio too short (0 samples) | Recording stopped instantly - check shortcut behavior |
| ORT error on start                                     | Model files corrupted       | Reinstall Murmure                                     |
| ORT error on Linux                                     | Wayland permission issues   | Switch to X11                                         |

## Empty or No Transcription

- Check that your microphone is not muted
- Check that the correct microphone is selected in Settings
- Try recording with another app to verify your mic works
- On macOS, verify microphone permission is granted (System Settings > Privacy & Security > Microphone)

## Poor Quality for Specific Languages

Parakeet's accuracy varies by language. French, English, German, and Swedish have the highest accuracy. Greek and some smaller languages have noticeably lower accuracy.

There is no language selector. The language is detected automatically. The [Dictionary](../features/dictionary.md) helps with specific words.
