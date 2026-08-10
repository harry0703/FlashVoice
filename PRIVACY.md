# Privacy Notice

FlashVoice is local-first and does not include analytics, advertising trackers, device fingerprinting, or silent telemetry.

## Local processing and storage

- Microphone and system audio are captured locally, and SenseVoice speech recognition runs on the device.
- The **Save recordings** setting controls whether audio is retained. Recordings, transcription history, settings, models, and logs are stored in the operating system's application-data directory for FlashVoice.
- AI provider keys and settings are currently stored in a local configuration file and are not additionally protected by the operating-system keychain. Do not keep long-lived credentials on shared or untrusted devices.
- Logs help diagnose startup, audio-device, model-download, and transcription-state failures. They should not contain audio, transcript text, or API keys. Review logs for personal file paths before sharing them.

## Network access

- Speech models are downloaded from `flashvoices.com` on first use.
- FlashVoice contacts `flashvoices.com` to check for signed updates.
- When AI proofreading is enabled, recognized text and the required prompt are sent to the selected OpenAI, Anthropic, Google Gemini, Ollama, or compatible endpoint. The provider's own policy governs its processing.
- Local services such as Ollama may use `localhost` or `127.0.0.1` endpoints.

## File access

FlashVoice has persistent access to its own application-data directory. Other audio or video files are authorized only after the user selects them in the system dialog or explicitly drops them into the application. Authorized paths may be stored locally so history and playback remain available after restart.

## Deleting data

Recordings and transcription entries can be deleted in the application. For complete removal, quit FlashVoice and delete its application-data directory; uninstalling the application may not remove that directory. Rotate or delete provider API keys separately to revoke remote access.

Report privacy or security concerns privately according to [SECURITY.md](SECURITY.md). Do not attach audio, transcript text, secrets, or unredacted logs to public issues.
