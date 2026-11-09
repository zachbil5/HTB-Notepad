import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

// Tauri expects a fixed dev port and must not have the terminal cleared.
export default defineConfig({
  plugins: [svelte()],
  // `$lib/...` imports (the Svelte convention for the shared library folder).
  // A leading '/' is the project root in Vite.
  resolve: { alias: { $lib: '/src/lib' } },
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: '127.0.0.1',
    watch: { ignored: ['**/src-tauri/**'] },
  },
  build: {
    target: 'es2022',
    sourcemap: false,
  },
});
