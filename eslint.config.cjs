const pluginVue = require('eslint-plugin-vue');
const { defineConfigWithVueTs, vueTsConfigs } = require('@vue/eslint-config-typescript');
const skipFormatting = require('@vue/eslint-config-prettier/skip-formatting');
const security = require('eslint-plugin-security');

/** @type {import('eslint').Linter.Config[]} */
module.exports = defineConfigWithVueTs(
  {
    name: 'app/files-to-ignore',
    ignores: [
      '**/ci/**',
      '**/dist/**',
      '**/dist-ssr/**',
      '**/coverage/**',
      '**/test-results/**',
      '*.config.*',
      '**/node_modules/**',
      '**/target/**',
      '**/build/**',
      '**/.git/**',
      '**/.vscode/**',
      '**/.idea/**',
      '**/public/**',
      '**/*.d.ts',
      '**/auto-imports.d.ts',
      '**/components.d.ts',
      '**/env.d.ts',
      '**/pnpm-lock.yaml',
      '**/package-lock.json',
      // Ignore generated Tauri files.
      '**/src-tauri/target/**',
      '**/src-tauri/binaries/**',
      // Ignore all generated bindings.
      '**/src-tauri/plugins/**',
      // Ignore React-specific files because this project uses Vue.
      '**/src-react/**',
      '**/src/components/ui/**',
    ],
  },

  ...pluginVue.configs['flat/recommended'],
  vueTsConfigs.recommended,

  {
    name: 'app/rules',
    files: ['**/*.{ts,mts,tsx,vue}'],
    rules: {
      'no-var': 'error',
      'no-console': process.env.NODE_ENV === 'production' ? 'warn' : 'off',
      'no-debugger': process.env.NODE_ENV === 'production' ? 'warn' : 'off',
      'comma-dangle': ['error', 'only-multiline'],
      // 'id-length': [2, { exceptions: ['i', 'j', 'e', 'z', '_', 'x', 'y', 'a', 'b', 'r', 't', 'm', 'v'] }],
      '@typescript-eslint/no-unused-vars': [
        'error',
        {
          args: 'all',
          argsIgnorePattern: '^_',
          caughtErrors: 'all',
          caughtErrorsIgnorePattern: '^_',
          destructuredArrayIgnorePattern: '^_',
          varsIgnorePattern: '^_',
          ignoreRestSiblings: true,
        },
      ],
      // Keep <script> first, followed by <template> and <style>.
      'vue/block-order': [
        'error',
        {
          order: ['script', 'template', 'style'],
        },
      ],
      // Relax security rules that produce excessive false positives in this desktop application.
      'security/detect-object-injection': 'off',
      'security/detect-non-literal-regexp': 'off',
      'security/detect-unsafe-regex': 'off',
      'vue/no-v-html': 'off',
      // Allow require() in configuration files.
      '@typescript-eslint/no-require-imports': 'off',
      // Relax selected Vue rules.
      'vue/multi-word-component-names': 'off',
      'vue/require-default-prop': 'warn',
      'vue/attributes-order': 'warn',
      // Allow explicit any where external APIs cannot provide a narrower type.
      '@typescript-eslint/no-explicit-any': 'off',
      // Allow @ts-nocheck in generated files.
      '@typescript-eslint/ban-ts-comment': 'warn',
      // Allow expression statements used by framework APIs.
      '@typescript-eslint/no-unused-expressions': 'off',
      // Allow aliases for this.
      '@typescript-eslint/no-this-alias': 'warn',
      // Allow broad function types required by framework declarations.
      '@typescript-eslint/no-unsafe-function-type': 'warn',
    },
  },

  {
    files: ['tests/unit/**/*'],
    ...require('@vitest/eslint-plugin').configs.recommended,
  },

  {
    name: 'app/node-tools',
    files: ['scripts/**/*.{js,cjs,mjs}', 'tests/node/**/*.js'],
    languageOptions: {
      ecmaVersion: 'latest',
      sourceType: 'module',
      globals: {
        __dirname: 'readonly',
        console: 'readonly',
        module: 'readonly',
        process: 'readonly',
        require: 'readonly',
      },
    },
    plugins: {
      security,
    },
    rules: {
      ...security.configs.recommended.rules,
      'no-undef': 'error',
      'no-unused-vars': ['error', { argsIgnorePattern: '^_' }],
      'no-var': 'error',
      'prefer-const': 'error',
      // Version tooling and binding generators access a fixed set of files resolved from the repository root.
      'security/detect-non-literal-fs-filename': 'off',
    },
  },

  {
    name: 'app/node-commonjs-tools',
    files: ['scripts/**/*.cjs'],
    rules: {
      '@typescript-eslint/no-require-imports': 'off',
    },
  },

  // Relax rules for configuration files.
  {
    files: ['*.config.{js,ts,cjs,mjs}', '**/*.config.{js,ts,cjs,mjs}'],
    rules: {
      '@typescript-eslint/no-require-imports': 'off',
      'security/detect-non-literal-fs-filename': 'off',
    },
  },

  // Relax rules for generated files.
  {
    files: ['**/bindings.gen.ts', '**/index.ts'],
    rules: {
      '@typescript-eslint/ban-ts-comment': 'off',
      '@typescript-eslint/no-explicit-any': 'off',
      '@typescript-eslint/no-unused-vars': 'off',
      'id-length': 'off',
    },
  },

  skipFormatting,

  // Configure security-plugin exceptions.
  {
    ...security.configs.recommended,
    rules: {
      ...security.configs.recommended.rules,
      'security/detect-object-injection': 'off', // This rule produces too many false positives for typed maps.
      'security/detect-non-literal-fs-filename': 'off',
      'security/detect-non-literal-regexp': 'off',
      'security/detect-unsafe-regex': 'off',
    },
  }
);
