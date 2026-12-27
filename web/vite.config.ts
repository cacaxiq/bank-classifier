import react from '@vitejs/plugin-react';
import { defineConfig } from 'vitest/config';

export default defineConfig({
  plugins: [react()],
  build: {
    // The content security policy allows only files of the product's own
    // origin: nothing may be inlined as a `data:` address or a script.
    assetsInlineLimit: 0,
    modulePreload: { polyfill: false },
  },
  test: {
    environment: 'jsdom',
    include: ['src/**/*.test.{ts,tsx}', 'e2e/**/*.test.mjs', 'eslint.config.test.mjs'],
    setupFiles: ['./test-setup.mjs'],
    restoreMocks: true,
    // The tests of the tokens read the style sheets.
    css: true,
    coverage: {
      provider: 'v8',
      include: ['src/**/*.{ts,tsx}'],
      exclude: ['src/**/*.test.{ts,tsx}', 'src/**/*.d.ts', 'src/api/schema.gen.ts'],
      reporter: ['text'],
      thresholds: { lines: 80 },
    },
  },
});
