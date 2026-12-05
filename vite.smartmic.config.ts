import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import tailwindcss from '@tailwindcss/vite';
import { resolve } from 'node:path';

export default defineConfig({
    root: resolve(import.meta.dirname, 'src/smartmic'),
    plugins: [react(), tailwindcss()],
    build: {
        outDir: resolve(import.meta.dirname, 'src-tauri/resources/smartmic'),
        emptyOutDir: true,
        rollupOptions: {
            output: {
                entryFileNames: 'smartmic.js',
                assetFileNames: 'smartmic.[ext]',
            },
        },
    },
    resolve: {
        alias: {
            '@': resolve(import.meta.dirname, 'src'),
        },
    },
    base: './',
});
