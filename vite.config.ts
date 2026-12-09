import { fileURLToPath, URL } from 'node:url';
import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

export default defineConfig({
  root: 'web',
  plugins: [
    react(),
    {
      name: 'draft-page',
      configureServer(server) {
        server.middlewares.use((req, _res, next) => {
          if (req.url) {
            req.url = req.url.replace(/^\/vgc-draft\/?(?=\?|$)/, '/draft.html');
          }
          next();
        });
      },
    },
  ],
  server: {
    host: '127.0.0.1',
    port: 5173,
    strictPort: true,
    proxy: { '/api': 'http://127.0.0.1:8787' },
  },
  build: {
    outDir: 'dist',
    emptyOutDir: true,
    rolldownOptions: {
      input: {
        vgc: fileURLToPath(new URL('./web/index.html', import.meta.url)),
        draft: fileURLToPath(new URL('./web/draft.html', import.meta.url)),
      },
    },
  },
});
