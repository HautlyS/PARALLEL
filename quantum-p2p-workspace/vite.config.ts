import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import wasm from 'vite-plugin-wasm'
import topLevelAwait from 'vite-plugin-top-level-await'
import { fileURLToPath, URL } from 'node:url'

// Check if building for web (browser-only) or Tauri (desktop)
const isWebBuild = process.env.VITE_BUILD_TARGET === 'web'

export default defineConfig({
  plugins: [
    vue(),
    // WASM support - enabled for both web builds and dev mode
    wasm(),
    topLevelAwait(),
  ],
  clearScreen: false,
  server: {
    host: '0.0.0.0', // Listen on all network interfaces
    port: 5174,
    strictPort: false,
    // Headers for cross-device P2P
    headers: {
      // Allow cross-origin for WebRTC/WebSocket
      'Access-Control-Allow-Origin': '*',
      // Note: COOP/COEP disabled for cross-device compatibility
      // Enable these only if you need SharedArrayBuffer for WASM
      // 'Cross-Origin-Opener-Policy': 'same-origin',
      // 'Cross-Origin-Embedder-Policy': 'require-corp',
    },
  },
  publicDir: 'public',
  resolve: {
    alias: {
      '@': fileURLToPath(new URL('./src', import.meta.url)),
    },
  },
  envPrefix: ['VITE_', 'TAURI_'],
  define: {
    // Only set web target if explicitly building for web
    'import.meta.env.VITE_BUILD_TARGET': JSON.stringify(isWebBuild ? 'web' : 'tauri'),
  },
  build: {
    target: ['es2021', 'chrome100', 'safari13'],
    minify: !process.env.TAURI_DEBUG ? 'esbuild' : false,
    sourcemap: !!process.env.TAURI_DEBUG,
    // Output to dist-web only for explicit web builds, otherwise dist for Tauri
    outDir: isWebBuild ? 'dist-web' : 'dist',
    rollupOptions: {
      output: {
        manualChunks: isWebBuild
          ? {
              'vue-vendor': ['vue', 'vue-router', 'pinia'],
            }
          : undefined,
      },
    },
  },
})
