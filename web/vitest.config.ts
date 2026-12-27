import { svelte } from '@sveltejs/vite-plugin-svelte'
import { svelteTesting } from '@testing-library/svelte/vite'
import { defineConfig } from 'vitest/config'

process.env.TZ = 'America/New_York'

export default defineConfig({
  plugins: [svelte(), svelteTesting()],
  test: { environment: 'jsdom' },
})
