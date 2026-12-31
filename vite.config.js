import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'

// HTK - 0396241674 - 2026-11-09
export default defineConfig({
  // The Rust application is served directly from public/. Keep the React build separate.
  publicDir: false,
  plugins: [react()],
})
