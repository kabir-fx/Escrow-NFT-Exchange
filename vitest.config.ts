import { defineConfig } from 'vitest/config'

export default defineConfig({
  test: {
    environment: 'node',
    globals: true,
    silent: false,
    reporters: ['verbose'],
    include: ['tests/**/*.ts'], // Explicitly include your test files
    outputFile: {
      // This ensures console output is captured
    }
  },
})
