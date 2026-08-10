# Security Policy

## Supported versions

Security fixes target the latest release. Older releases may not receive separate patches, so first confirm that the issue reproduces on the latest version.

## Reporting a vulnerability

Use GitHub **Private vulnerability reporting**. Do not open a public issue or disclose vulnerability details or credentials in discussions, logs, or screenshots.

Include the affected version, operating system and architecture, minimal reproduction steps or a proof of concept, expected impact, known exploitation conditions, and any suggested mitigation. Maintainers will acknowledge the report as soon as practical and share material progress during the investigation.

## Credential handling

API keys, signing certificates, updater private keys, and service tokens must be supplied through local environment variables or GitHub Actions secrets. If a credential is committed, revoke and rotate it immediately and remove it from Git history. Deleting it only from the latest commit does not resolve the exposure.
