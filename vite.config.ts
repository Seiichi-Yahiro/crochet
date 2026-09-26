import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import path from 'node:path';
import { defineConfig } from 'vite';
import wasm from 'vite-plugin-wasm';

export default defineConfig({
    plugins: [react(), tailwindcss(), wasm()],
    optimizeDeps: {
        exclude: ['crochet-rs'],
    },
    server: {
        watch: {
            ignored: ['**/crochet-rs/**', '!**/crochet-rs/pkg/**'],
        },
    },
    resolve: {
        alias: {
            'crochet-rs': path.resolve(import.meta.dirname, './crochet-rs/pkg'),
        },
    },
});
