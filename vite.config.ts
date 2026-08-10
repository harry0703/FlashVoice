import tailwind from '@tailwindcss/vite'
import vue from '@vitejs/plugin-vue'
import { fileURLToPath, URL } from 'node:url'
import AutoImport from 'unplugin-auto-import/vite'
import Components from 'unplugin-vue-components/vite'
import MotionResolver from 'motion-v/resolver'
import { defineConfig } from 'vite'
import tsconfigPaths from 'vite-tsconfig-paths'
import { version as pkgVersion } from './package.json'

const HOST = process.env.TAURI_DEV_HOST
const PLATFORM = process.env.TAURI_ENV_PLATFORM
// Use dedicated development ports so FlashVoice does not conflict with projects that use Tauri's default port 1420.
// Keep HMR on the adjacent port to make remote-device and firewall configuration predictable.
const DEV_PORT = 1422
const HMR_PORT = 1423
process.env.VITE_APP_VERSION = pkgVersion

// https://vitejs.dev/config/
export default defineConfig({
  plugins: [
    tailwind(),
    tsconfigPaths(),
    vue(),
    AutoImport({
      imports: ['vue', 'vue-router', 'pinia'],
      dts: 'auto-imports.d.ts',
      vueTemplate: true,
    }),
    Components({
      dts: 'components.d.ts',
      resolvers: [MotionResolver()],
    }),
  ],
  resolve: {
    alias: {
      '@': fileURLToPath(new URL('./src', import.meta.url)),
      '@tauri-listener': fileURLToPath(new URL('./src-tauri/plugins/listener/js', import.meta.url)),
      '@tauri-windows': fileURLToPath(new URL('./src-tauri/plugins/windows/js', import.meta.url)),
      '@tauri-misc': fileURLToPath(new URL('./src-tauri/plugins/misc/js', import.meta.url)),
      '@tauri-permissions': fileURLToPath(new URL('./src-tauri/plugins/permissions/js', import.meta.url)),
      '@tauri-keyhook': fileURLToPath(new URL('./src-tauri/plugins/keyhook/js', import.meta.url)),
      '@tauri-textinject': fileURLToPath(new URL('./src-tauri/plugins/textinject/js', import.meta.url)),
      '@tauri-transcriber': fileURLToPath(new URL('./src-tauri/plugins/transcriber/js', import.meta.url)),
      '@tauri-trayv2': fileURLToPath(new URL('./src-tauri/plugins/trayv2/js', import.meta.url)),
      '@assets': fileURLToPath(new URL('./src/assets', import.meta.url)),
    },
  },
  css: {
    preprocessorMaxWorkers: true,
  },

  clearScreen: false,
  envPrefix: ['VITE_', 'TAURI_'],
  server: {
    port: DEV_PORT,
    strictPort: true,
    host: HOST || false,
    hmr: HOST
      ? {
          protocol: 'ws',
          host: HOST,
          port: HMR_PORT,
        }
      : undefined,
    watch: {
      ignored: ['**/src-tauri/**'],
    },
  },
  build: {
    outDir: './dist',
    // Windows uses the evergreen WebView2 runtime. The macOS deployment target is 14.2, which ships WebKit 17.2.
    // Both runtimes support top-level await, so an additional transform would only widen the compatibility surface
    // for unsupported browsers such as Safari 13. See https://v2.tauri.app/reference/webview-versions/.
    target: PLATFORM == 'windows' ? 'chrome105' : 'safari17.2',
    minify: !process.env.TAURI_DEBUG ? 'esbuild' : false,
    emptyOutDir: true,
    chunkSizeWarningLimit: 1024,
    sourcemap: !!process.env.TAURI_ENV_DEBUG,
    rollupOptions: {
      onwarn(warning, warn) {
        // VueUse 14.3 contains two misplaced PURE annotations. Rollup safely removes them without changing semantics.
        // Filter only this known dependency warning and preserve every other build warning.
        if (warning.code === 'INVALID_ANNOTATION' && warning.id?.includes('/@vueuse/core/')) return
        warn(warning)
      },
    },
  },
})
