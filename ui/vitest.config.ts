import { fileURLToPath } from 'node:url'
import { defineConfig } from 'vitest/config'

const here = (path: string) => fileURLToPath(new URL(path, import.meta.url))

export default defineConfig({
  oxc: { jsx: { runtime: 'automatic', development: false, importSource: '@a-cloud/ui' } },
  resolve: {
    alias: [
      { find: /^@a-cloud\/ui$/, replacement: here('src/index.ts') },
      { find: /^@a-cloud\/ui\/(.*)$/, replacement: `${here('src')}/$1.ts` },
      { find: /^vitest$/, replacement: here('node_modules/vitest/dist/index.js') },
    ],
  },
  server: { fs: { allow: ['..'] } },
  test: { dir: '..', include: ['ui/test/**/*.test.ts', 'templates/plugin/page/**/*.test.ts'], testTimeout: 60000 },
})
