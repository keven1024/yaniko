import react, { reactCompilerPreset } from '@vitejs/plugin-react'
import babel from '@rolldown/plugin-babel'
import { defineConfig } from 'vite'
import tailwindcss from '@tailwindcss/vite'
import { fileURLToPath, URL } from 'node:url'

function isViteRequest(pathname: string) {
  return (
    pathname === '/' ||
    pathname.startsWith('/@') ||
    pathname.startsWith('/src/') ||
    pathname.startsWith('/node_modules/') ||
    pathname.startsWith('/assets/') ||
    pathname === '/logo.webp' ||
    pathname === '/logo.png' ||
    pathname === '/favicon.svg'
  )
}

// https://vite.dev/config/
export default defineConfig({
  define: {
    __APP_VERSION__: JSON.stringify(process.env.APP_VERSION || 'dev'),
  },
  plugins: [
    react(),
    babel({ presets: [reactCompilerPreset()] }),
    tailwindcss()
  ],
  resolve: {
    alias: {
      '@': fileURLToPath(new URL('./src', import.meta.url)),
    },
  },
  server: {
    port: 5100,
    proxy: {
      '^/(?!$|\\?).*': {
        target: 'http://127.0.0.1:5101',
        changeOrigin: true,
        ws: true,
        bypass: (req) => {
          const pathname = (req.url ?? '').split('?')[0]
          return isViteRequest(pathname) ? req.url : undefined
        },
      },
    },
  },
})
