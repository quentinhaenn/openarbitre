import react from '@vitejs/plugin-react'
import tailwindcss from '@tailwindcss/vite'
import { defineConfig } from 'vite'

// /api -> temporary arbitre serve (port 18406); headers it would refuse are dropped
export default defineConfig({
  plugins: [react(), tailwindcss()],
  server: {
    port: 15173,
    proxy: {
      '/api': {
        target: 'http://127.0.0.1:18406',
        changeOrigin: true,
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
