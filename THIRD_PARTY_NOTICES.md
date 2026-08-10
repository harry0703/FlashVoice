# Third-Party Notices

FlashVoice uses open-source dependencies and includes a small number of third-party source and model assets. Exact dependency versions are recorded in `Cargo.lock` and `pnpm-lock.yaml`.

| Component                   | Location or source                                 | License                          |
| --------------------------- | -------------------------------------------------- | -------------------------------- |
| esaxx-rs                    | `src-tauri/vendor/esaxx-rs`                        | Apache-2.0                       |
| Silero VAD ONNX             | `src-tauri/crates/stt-assets/assets`               | MIT                              |
| SenseVoice token vocabulary | `src-tauri/crates/stt-assets/assets`               | FunASR Model Open Source License |
| SenseVoice model weights    | Downloaded at runtime from the pinned source below | FunASR Model Open Source License |

Upstream sources:

- esaxx-rs: <https://github.com/Narsil/esaxx-rs>
- Silero VAD: <https://github.com/snakers4/silero-vad>
- SenseVoice: <https://github.com/QwenAudio/SenseVoice>
- FunASR model license: <https://github.com/modelscope/FunASR/blob/main/MODEL_LICENSE>

Model files are pinned to Hugging Face dataset commit [`c8829f7`](https://huggingface.co/datasets/LiamHarper/collections/tree/c8829f7648ba0626a3d15becf380a34f47e91d3e/models). FlashVoice verifies these SHA-256 digests after download:

- `sense-voice-large.onnx`: `977016bd9c79f9eb343430b5cc305e07ab64d5212dff41b0dcfa1694bee9a8cb`
- `sense-voice-medium.onnx`: `c71f0ce00bec95b07744e116345e33d8cbbe08cef896382cf907bf4b51a2cd51`

Complete license texts are retained in:

- `third_party/licenses/SILERO_VAD_LICENSE.txt`
- `third_party/licenses/FUNASR_MODEL_LICENSE.txt`

Copyright remains with the respective authors. Contributors adding or updating embedded code, models, fonts, or binaries must document their source, version, license, and required notices.
