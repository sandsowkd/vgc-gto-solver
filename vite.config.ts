import { readFileSync } from 'node:fs';
import { fileURLToPath, URL } from 'node:url';
import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

export default defineConfig({
  root: 'web',
  plugins: [
    react(),
    {
      name: 'workspace-loading',
      transformIndexHtml: {
        order: 'pre',
        handler() {
          return [
            {
              tag: 'script',
              children: "document.documentElement.setAttribute('data-workspace-loading', '');",
              injectTo: 'head-prepend',
            },
            {
              tag: 'style',
              children: readFileSync(new URL('./web/src/loading.css', import.meta.url), 'utf8'),
              injectTo: 'head',
            },
            {
              tag: 'div',
              attrs: { id: 'workspace-loading', class: 'workspace-screen', role: 'status' },
              children: [
                { tag: 'span', attrs: { class: 'loading-ball', 'aria-hidden': 'true' } },
                { tag: 'p', children: 'Loading Pokémon Champions…' },
              ],
              injectTo: 'body-prepend',
            },
          ];
        },
      },
    },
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
