# About Murmure

## What Murmure is

Murmure is a free, open-source dictation app. It runs entirely on your machine. You press a shortcut, you speak, and the text is inserted in the application you are using.

## Speech recognition model

Transcription is done by Parakeet ultra. It is an ASR model, a fine-tune by Moondream of NVIDIA Parakeet TDT 0.6B v3. Murmure ships the int8 export by @thiswillbeyourgithub. The model is released under CC BY 4.0.

It runs on CPU. No GPU is needed.

## Languages

Murmure supports 25 European languages. The language is detected automatically from the audio. See the full list in [Transcription](features/transcription.md).

## Privacy

- Transcription always runs on your device.
- Audio is deleted after transcription.
- The last 5 transcriptions are kept in RAM by default. Saving them to disk is an option and is off by default.
- There is no account and no telemetry.
- Transcriptions are not written in the logs, except at the Trace log level, which you turn on yourself.
- Prompt Mode is optional and off by default. It sends text only to the Ollama or OpenAI-compatible server you choose.

## Platforms

Murmure is available on Windows, macOS and Linux. See [Quick Start](getting-started/windows.md).

## Optional extensions

- [Prompt Mode](features/llm-connect.md) post-processes the text with a local LLM (Ollama) or an OpenAI-compatible server.
- [Voice Mode](features/voice-mode.md) starts Murmure with your voice.
- [Smart Speech Mic](features/smart-speech-mic.md) uses your phone as a microphone.
- [Local API](features/api.md) lets other applications send audio files to Murmure.
- [CLI](features/cli.md) controls Murmure from the command line and transcribes WAV files.

## Who uses it

Individuals, developers, companies and hospitals.

## Deployment

On Windows, Murmure can be installed silently with the MSI package. On every platform, `murmure import` applies a shared configuration file. See [CLI](features/cli.md).

## What Murmure does not do

- Meeting transcription or speaker identification (diarization)
- Mobile app
- Web version
- Language selector

## License

Murmure is released under the GNU AGPL v3. It is free and has no business model. The speech recognition model is released under CC BY 4.0.
