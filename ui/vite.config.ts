import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
export default defineConfig({ plugins: [react()], build: { outDir: 'dist', assetsInlineLimit: 0, target: ['es2021', 'safari15'] }, server: { port: 5199 } });
