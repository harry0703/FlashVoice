<p align="center">
  <img src="public/logo.svg" width="112" height="112" alt="FlashVoice application icon">
</p>

<h1 align="center">FlashVoice</h1>

<p align="center">
  Real-time voice typing with private, offline speech recognition.
</p>

<p align="center">
  <a href="README.md">简体中文</a> | English
</p>

<p align="center">
  <a href="https://github.com/harry0703/FlashVoice/releases"><img alt="Latest GitHub release" src="https://img.shields.io/github/v/release/harry0703/FlashVoice"></a>
  <a href="LICENSE"><img alt="Apache 2.0 license" src="https://img.shields.io/badge/license-Apache--2.0-blue.svg"></a>
  <img alt="Requires macOS 14.2 or later" src="https://img.shields.io/badge/macOS-14.2%2B-black">
  <img alt="Supports Windows 10 and 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4">
</p>

FlashVoice is a desktop dictation app for macOS and Windows. SenseVoice converts speech to text locally and in real time. Place the cursor in any text field, press a global shortcut, and FlashVoice types as you speak. Optional AI proofreading can add punctuation, polish your wording, and correct recognition errors.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://assets.flashvoices.com/images/screenshots/en/dark-01-dictation.jpg">
    <source media="(prefers-color-scheme: light)" srcset="https://assets.flashvoices.com/images/screenshots/en/light-01-dictation.jpg">
    <img src="https://assets.flashvoices.com/images/screenshots/en/light-01-dictation.jpg" width="900" alt="FlashVoice dictation screen with transcription history">
  </picture>
</p>

## Highlights

- **Type anywhere**: Dictate directly into chats, documents, browsers, editors, and other applications
- **On-device recognition**: Transcribe with SenseVoice without uploading your recordings
- **Two dictation modes**: Choose push-to-talk or hands-free continuous dictation
- **File transcription**: Convert local audio and video files into text or subtitles
- **Multiple audio sources**: Record from your microphone or system audio
- **AI proofreading**: Refine recognition results with cloud LLMs or local models such as Ollama
- **Practical tools**: Use custom vocabulary, transcription history, and multilingual input

## Screenshots

<table>
  <tr>
    <td width="50%" align="center" valign="top">
      <strong>Type anywhere</strong><br>
      Dictate directly into documents, chats, browsers, and other applications.<br><br>
      <a href="https://assets.flashvoices.com/images/screenshots/en/light-00-typing.jpg">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="https://assets.flashvoices.com/images/screenshots/en/dark-00-typing.jpg">
          <source media="(prefers-color-scheme: light)" srcset="https://assets.flashvoices.com/images/screenshots/en/light-00-typing.jpg">
          <img src="https://assets.flashvoices.com/images/screenshots/en/light-00-typing.jpg" alt="Using FlashVoice to dictate directly into a document">
        </picture>
      </a>
    </td>
    <td width="50%" align="center" valign="top">
      <strong>Offline file transcription</strong><br>
      Transcribe local audio and video files directly on your device.<br><br>
      <a href="https://assets.flashvoices.com/images/screenshots/en/light-02-transcribe.jpg">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="https://assets.flashvoices.com/images/screenshots/en/dark-02-transcribe.jpg">
          <source media="(prefers-color-scheme: light)" srcset="https://assets.flashvoices.com/images/screenshots/en/light-02-transcribe.jpg">
          <img src="https://assets.flashvoices.com/images/screenshots/en/light-02-transcribe.jpg" alt="Transcribing local audio and video files with FlashVoice">
        </picture>
      </a>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center" valign="top">
      <strong>Local speech models</strong><br>
      Choose a recognition language and an on-device SenseVoice model.<br><br>
      <a href="https://assets.flashvoices.com/images/screenshots/en/light-03-settings-transcribe.jpg">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="https://assets.flashvoices.com/images/screenshots/en/dark-03-settings-transcribe.jpg">
          <source media="(prefers-color-scheme: light)" srcset="https://assets.flashvoices.com/images/screenshots/en/light-03-settings-transcribe.jpg">
          <img src="https://assets.flashvoices.com/images/screenshots/en/light-03-settings-transcribe.jpg" alt="FlashVoice transcription language and SenseVoice model settings">
        </picture>
      </a>
    </td>
    <td width="50%" align="center" valign="top">
      <strong>AI proofreading</strong><br>
      Optionally proofread recognized text with a large language model.<br><br>
      <a href="https://assets.flashvoices.com/images/screenshots/en/light-04-settings-ai.jpg">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="https://assets.flashvoices.com/images/screenshots/en/dark-04-settings-ai.jpg">
          <source media="(prefers-color-scheme: light)" srcset="https://assets.flashvoices.com/images/screenshots/en/light-04-settings-ai.jpg">
          <img src="https://assets.flashvoices.com/images/screenshots/en/light-04-settings-ai.jpg" alt="FlashVoice AI proofreading and language model settings">
        </picture>
      </a>
    </td>
  </tr>
</table>

## Download and install

Download the latest version from [GitHub Releases](https://github.com/harry0703/FlashVoice/releases/latest):

- **macOS 14.2 or later**: Download the `.dmg`, open it, and drag FlashVoice into your Applications folder. The universal package supports both Apple silicon and Intel Macs.
- **Windows 10 or 11 (x64)**: Download the `.exe` and follow the setup wizard.

> The speech recognition model is downloaded on demand when you first launch FlashVoice and is not included in the installer.

## Getting started

1. Install and open FlashVoice.
2. Choose and download a speech recognition model based on your computer's performance. The balanced model works well on most computers, while the high-accuracy model requires more memory and processing power.
   - Balanced (Medium): ~228 MB
   - High Accuracy (Large): ~894 MB
3. Follow the onboarding guide to grant microphone permission. On macOS, accessibility permission is also required to type into other applications.
4. Set a global shortcut for push-to-talk or hands-free dictation.
5. Place the cursor in any text field, press the shortcut, and start speaking.

## AI proofreading (optional)

Configure a model provider under **Settings → AI Proofreading** to automatically improve punctuation, correct recognition errors, and polish the resulting text. FlashVoice supports popular cloud providers, local Ollama models, and custom OpenAI-compatible services.

AI proofreading is not required for dictation. Without it, FlashVoice simply uses the local speech recognition result.

## Privacy and offline use

FlashVoice performs speech recognition and file transcription locally on your device.

Your audio and video files stay on your device and are never uploaded for transcription. Once the model is downloaded, the core features continue to work without an internet connection.

No ads. No behavioral tracking. Your content stays under your control.

AI proofreading is entirely optional. Text is sent to your chosen provider only when you enable a cloud model. With a local model such as Ollama, the entire workflow can stay on your device.

## Build from source

Install Node.js 22, pnpm 11.10, Rust 1.88, and the [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/) for your platform:

```bash
git clone https://github.com/harry0703/FlashVoice.git
cd FlashVoice
pnpm install --frozen-lockfile
pnpm dev:tauri
```

See the [contributing guide](CONTRIBUTING.md) for the development workflow, code standards, and testing requirements.

## Contributing

Issues and pull requests are welcome. Use [GitHub Issues](https://github.com/harry0703/FlashVoice/issues/new/choose) to report a problem or suggest an improvement. Before contributing code, read the [contributing guide](CONTRIBUTING.md) and [Code of Conduct](CODE_OF_CONDUCT.md).

Report security vulnerabilities privately by following the instructions in [SECURITY.md](SECURITY.md).

## License

FlashVoice source code is licensed under the [Apache License 2.0](LICENSE). The bundled Silero VAD asset uses the MIT License. SenseVoice model files and the token vocabulary are governed by the FunASR Model Open Source License Agreement. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for source references, checksums, and complete license terms.

## Acknowledgements

FlashVoice is built with [SenseVoice](https://github.com/QwenAudio/SenseVoice), [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx), [Tauri](https://tauri.app/), [Vue](https://vuejs.org/), and the other open-source projects listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
