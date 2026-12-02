import adapter from '@sveltejs/adapter-static';
import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';

export default {
  preprocess: vitePreprocess(),
  kit: {
    // SPA: console-api serves index.html for every path, the app routes by hostname.
    adapter: adapter({ pages: process.env.WEB_OUT ?? 'build', assets: process.env.WEB_OUT ?? 'build', fallback: 'index.html', strict: false }),
    alias: { $design: '../design' }
  }
};
