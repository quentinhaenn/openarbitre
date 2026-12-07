import react from '@vitejs/plugin-react'
import tailwindcss from '@tailwindcss/vite'
import { defineConfig } from 'vite'

// Build goes to ../dist (committed, served by `arbitre serve`). `npm run dev` proxies /api to a dev server.
export default defineConfig({
  plugins: [react(), tailwindcss()],
  build: {
    outDir: '../dist',
    emptyOutDir: true,
    // Unhashed names: a fixed file set lets the merge driver rebuild dist (ST-73).
    rollupOptions: {
      output: {
        entryFileNames: 'assets/[name].js',
        chunkFileNames: 'assets/[name].js',
        assetFileNames: 'assets/[name][extname]',
      },
    },
  },
  server: {
    port: 15173,
    proxy: {
      '/api': {
        target: 'http://127.0.0.1:18406',
        changeOrigin: true,
        // serve refuses a foreign Origin: drop what the proxy would add
        configure: (p) =>
          p.on('proxyReq', (r) => {
            r.removeHeader('origin')
            r.removeHeader('sec-fetch-site')
            r.removeHeader('referer')
          }),
      },
    },
  },
})
