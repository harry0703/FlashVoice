# FlashVoice internationalization

FlashVoice uses a lightweight JSON-based internationalization layer with reactive locale switching.

## Features

- JSON translation dictionaries
- Reactive locale switching
- Nested keys such as `settings.title`
- Named interpolation such as `Hello {name}`
- Configuration-store integration
- TypeScript locale types

## Use in Vue components

```vue
<script setup lang="ts">
import { useI18n } from '@/lib/i18n';

const { t, setLocale } = useI18n();
</script>

<template>
  <h1>{{ t('settings.title').value }}</h1>
  <p>{{ t('common.hello', { name: 'World' }).value }}</p>
  <button @click="setLocale('en')">English</button>
  <button @click="setLocale('zh')">简体中文</button>
</template>
```

## Use in services

```ts
import { I18nService } from '@/lib/i18n';

const title = I18nService.t('settings.title');
const greeting = I18nService.t('common.greeting', { user: 'John' });
await I18nService.setLocale('en');
```

## Add translations

Add the same nested key to each dictionary in `src/lib/i18n/locales/`. English is the source language for new
developer-facing examples and documentation; localized values should remain natural in their target language.

```json
{
  "user": {
    "profile": "Profile",
    "settings": "Settings"
  }
}
```

## Supported locales

- `en` — English
- `zh` — Simplified Chinese
- `tw` — Traditional Chinese
- `ja` — Japanese

## Public API

The `useI18n()` composable exposes `t`, `setLocale`, `getCurrentLocale`, `hasTranslation`, and
`getSupportedLocales`. The `I18nService` class exposes equivalent non-component methods.

## Add a locale

1. Extend `SupportedLocale` in `types.ts`.
2. Add the JSON dictionary under `locales/`.
3. Add the locale to `SUPPORTED_LOCALES`, `LOCALE_NAMES`, and `LOCALE_OS_MAP`.
4. Verify that every required key exists and that system-locale parsing selects the expected fallback.
