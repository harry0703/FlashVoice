<p align="center">
  <img src="public/logo.svg" width="112" height="112" alt="FlashVoice 应用图标">
</p>

<h1 align="center">FlashVoice</h1>

<p align="center">
  实时语音输入，本地离线识别，高效又私密。
</p>

<p align="center">
  简体中文 | <a href="README.en.md">English</a>
</p>

<p align="center">
  <a href="https://github.com/harry0703/FlashVoice/releases"><img alt="GitHub 最新版本" src="https://img.shields.io/github/v/release/harry0703/FlashVoice"></a>
  <a href="LICENSE"><img alt="Apache 2.0 许可证" src="https://img.shields.io/badge/license-Apache--2.0-blue.svg"></a>
  <img alt="需要 macOS 14.2 或更高版本" src="https://img.shields.io/badge/macOS-14.2%2B-black">
  <img alt="支持 Windows 10 和 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4">
</p>

FlashVoice 是一款适用于 macOS 和 Windows 的桌面语音输入工具，基于 SenseVoice 在本地实时将语音转换为文字。将光标放在任意文本输入框中，按下全局快捷键即可开始说话并自动输入；还可以选择启用 AI 校对，进一步修正标点、措辞和识别错误。

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://assets.flashvoices.com/images/screenshots/zh/dark-01-dictation.jpg">
    <source media="(prefers-color-scheme: light)" srcset="https://assets.flashvoices.com/images/screenshots/zh/light-01-dictation.jpg">
    <img src="https://assets.flashvoices.com/images/screenshots/zh/light-01-dictation.jpg" width="900" alt="FlashVoice 语音输入主界面与转写历史">
  </picture>
</p>

## 功能亮点

- **随处输入**：在聊天、文档、浏览器和编辑器等应用的输入框中直接使用语音输入
- **本地识别**：基于 SenseVoice 在设备端完成语音识别，无需上传任何录音数据
- **两种输入方式**：支持按住说话和免按键连续语音输入
- **文件转写**：将本地音频或视频文件转换为文字或字幕
- **多种录音来源**：支持麦克风和系统音频
- **AI 校对**：可选用云端大模型服务或 Ollama 等本地模型优化识别结果
- **实用工具**：支持自定义词典、转写历史和多语言输入

## 界面预览

<table>
  <tr>
    <td width="50%" align="center" valign="top">
      <strong>随处语音输入</strong><br>
      在文档、聊天和浏览器等应用中直接说话输入。<br><br>
      <a href="https://assets.flashvoices.com/images/screenshots/zh/light-00-typing.jpg">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="https://assets.flashvoices.com/images/screenshots/zh/dark-00-typing.jpg">
          <source media="(prefers-color-scheme: light)" srcset="https://assets.flashvoices.com/images/screenshots/zh/light-00-typing.jpg">
          <img src="https://assets.flashvoices.com/images/screenshots/zh/light-00-typing.jpg" alt="使用 FlashVoice 在文档中实时进行语音输入">
        </picture>
      </a>
    </td>
    <td width="50%" align="center" valign="top">
      <strong>离线文件转写</strong><br>
      在设备端转写本地音频或视频文件。<br><br>
      <a href="https://assets.flashvoices.com/images/screenshots/zh/light-02-transcribe.jpg">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="https://assets.flashvoices.com/images/screenshots/zh/dark-02-transcribe.jpg">
          <source media="(prefers-color-scheme: light)" srcset="https://assets.flashvoices.com/images/screenshots/zh/light-02-transcribe.jpg">
          <img src="https://assets.flashvoices.com/images/screenshots/zh/light-02-transcribe.jpg" alt="FlashVoice 离线音频和视频文件转写">
        </picture>
      </a>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center" valign="top">
      <strong>本地模型</strong><br>
      选择识别语言和本地 SenseVoice 模型。<br><br>
      <a href="https://assets.flashvoices.com/images/screenshots/zh/light-03-settings-transcribe.jpg">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="https://assets.flashvoices.com/images/screenshots/zh/dark-03-settings-transcribe.jpg">
          <source media="(prefers-color-scheme: light)" srcset="https://assets.flashvoices.com/images/screenshots/zh/light-03-settings-transcribe.jpg">
          <img src="https://assets.flashvoices.com/images/screenshots/zh/light-03-settings-transcribe.jpg" alt="FlashVoice 转写语言与 SenseVoice 模型设置">
        </picture>
      </a>
    </td>
    <td width="50%" align="center" valign="top">
      <strong>AI 自动校对</strong><br>
      使用可选的大语言模型自动校对文本。<br><br>
      <a href="https://assets.flashvoices.com/images/screenshots/zh/light-04-settings-ai.jpg">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="https://assets.flashvoices.com/images/screenshots/zh/dark-04-settings-ai.jpg">
          <source media="(prefers-color-scheme: light)" srcset="https://assets.flashvoices.com/images/screenshots/zh/light-04-settings-ai.jpg">
          <img src="https://assets.flashvoices.com/images/screenshots/zh/light-04-settings-ai.jpg" alt="FlashVoice AI 自动校对与大语言模型设置">
        </picture>
      </a>
    </td>
  </tr>
</table>

## 下载与安装

前往 [GitHub Releases](https://github.com/harry0703/FlashVoice/releases/latest) 下载最新版本：

- **macOS 14.2 或更高版本**：下载 `.dmg` 文件，打开后将 FlashVoice 拖入“应用程序”文件夹。安装包同时支持 Apple 芯片和 Intel Mac。
- **Windows 10 或 11（x64）**：下载 `.exe` 文件，然后按照安装向导完成安装。

> 语音识别模型会在 **首次启动时** 按需下载，不包含在安装包中。

## 首次使用

1. 安装并打开 FlashVoice。
2. 根据电脑性能选择并下载语音识别模型。均衡模型适合大多数电脑，高精度模型需要更多内存和计算资源。
   - medium 均衡模型：~228 MB
   - large 高精度模型：~894 MB
3. 按照引导授予麦克风权限；如需自动将文字输入其他应用，还需要授予辅助功能权限。
4. 设置“按住说话”或“自由说”的全局快捷键。
5. 将光标放入任意文本输入框，按下快捷键并开始说话。

## AI 校对（可选）

在 **设置 → AI 校对** 中配置模型服务后，FlashVoice 可以自动整理标点、修正识别错误并优化表达。支持常用云端模型服务、Ollama 本地模型以及自定义 OpenAI 兼容服务。

AI 校对并不是使用语音输入的必要条件。未配置时，FlashVoice 会直接使用本地语音识别结果。

## 隐私与离线使用

FlashVoice 在你的设备上本地完成语音识别和文件转写。

音频、视频文件无需上传，模型下载完成后，即使断网也能正常使用。

没有广告，没有行为追踪，你的内容始终由你掌控。

AI 校对完全可选。只有主动启用云端模型时，待校对文本才会发送给你选择的服务商；使用 Ollama 等本地模型，整个处理过程都可以留在本机。

## 从源码构建

请先安装 Node.js 22、pnpm 11.10、Rust 1.88，以及当前平台所需的 [Tauri 2 环境依赖](https://v2.tauri.app/start/prerequisites/)：

```bash
git clone https://github.com/harry0703/FlashVoice.git
cd FlashVoice
pnpm install --frozen-lockfile
pnpm dev:tauri
```

开发流程、代码规范和测试要求请参阅 [贡献指南](CONTRIBUTING.md)。

## 参与贡献

欢迎提交 Issue 和 Pull Request。报告问题或提出建议时，请使用 [GitHub Issues](https://github.com/harry0703/FlashVoice/issues/new/choose)。参与开发前，请阅读 [贡献指南](CONTRIBUTING.md) 和 [社区行为准则](CODE_OF_CONDUCT.md)。

发现安全漏洞时，请按照 [SECURITY.md](SECURITY.md) 中的说明进行私密报告。

## 许可证

FlashVoice 源代码基于 [Apache License 2.0](LICENSE) 发布。内置的 Silero VAD 资源使用 MIT License。SenseVoice 模型文件和 Token 词表受 FunASR 模型开源协议约束。有关源码引用、校验和与完整许可条款，请参阅 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。

## 致谢

FlashVoice 基于 [SenseVoice](https://github.com/QwenAudio/SenseVoice)、[sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx)、[Tauri](https://tauri.app/)、[Vue](https://vuejs.org/) 以及 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) 中列出的其他开源项目构建。
