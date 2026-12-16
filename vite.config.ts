import { fileURLToPath } from 'node:url';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';

const entry = (file: string) => fileURLToPath(new URL(file, import.meta.url));

// Tauri 2: a fixed port (tauri.conf.json devUrl), no console clearing (cargo messages).
// Three windows = three entries (docs/contract.md chapter 7): main, notifications over the game, bubble.
export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: { port: 5173, strictPort: true },
  preview: { port: 4173, strictPort: true },
  build: {
    target: 'es2023',
    rolldownOptions: {
      input: {
        main: entry('./index.html'),
        popup: entry('./popup.html'),
        bubble: entry('./bubble.html'),
      },
    },
  },
});
