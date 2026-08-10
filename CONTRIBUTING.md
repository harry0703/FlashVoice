# Contributing to FlashVoice

Thank you for improving FlashVoice. These guidelines keep changes reviewable, testable, and maintainable.

## Before you start

1. Open an issue before implementing a large feature or behavior change.
2. Report vulnerabilities privately according to [SECURITY.md](SECURITY.md).
3. Keep each pull request focused on one goal and avoid unrelated refactoring.

## Development workflow

```bash
pnpm install --frozen-lockfile
pnpm dev:tauri
```

Run the relevant quality checks before submitting:

```bash
pnpm version:check
pnpm lint
pnpm type-check
pnpm test
pnpm build
pnpm rust:fmt:check
pnpm rust:clippy
pnpm rust:test
```

`pnpm check` runs the primary static checks. If `cargo-deny` is installed, also run `cargo deny check advisories licenses sources`. For platform-specific changes, state the operating system, version, and manual verification performed.

## Code standards

- Prefer simple designs, clear ownership, and reusable shared logic.
- Write comments and developer-facing text in clear English. Comments should explain intent, constraints, or non-obvious trade-offs rather than repeat the code.
- Add useful logs at model download, audio-device, transcription, network, and file-system boundaries. Never log audio, transcription content, API keys, tokens, or other private data.
- Test user-visible behavior and important boundaries. If automation is impractical, document manual verification in the pull request.
- Do not commit models, build artifacts, personal configuration, signing material, or binaries without verified provenance and licensing.

## Commits and pull requests

Use Conventional Commits, for example:

```text
feat(dictation): support custom vocabulary
fix(audio): preserve recording after device changes
```

Pull requests should explain the motivation, verification, affected areas, and include screenshots or recordings for interface changes. By contributing, you agree to license your contribution under Apache-2.0.
