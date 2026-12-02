// Copy IBM Plex woff2 (latin) from @fontsource into static/fonts with the names tokens.css expects.
import { copyFileSync, mkdirSync } from 'node:fs';
const map = {
  'IBMPlexSans-Regular.woff2': '@fontsource/ibm-plex-sans/files/ibm-plex-sans-latin-400-normal.woff2',
  'IBMPlexSans-SemiBold.woff2': '@fontsource/ibm-plex-sans/files/ibm-plex-sans-latin-600-normal.woff2',
  'IBMPlexMono-Regular.woff2': '@fontsource/ibm-plex-mono/files/ibm-plex-mono-latin-400-normal.woff2',
  'IBMPlexMono-SemiBold.woff2': '@fontsource/ibm-plex-mono/files/ibm-plex-mono-latin-600-normal.woff2',
  'IBMPlexSerif-SemiBold.woff2': '@fontsource/ibm-plex-serif/files/ibm-plex-serif-latin-600-normal.woff2'
};
mkdirSync('static/fonts', { recursive: true });
for (const [dst, src] of Object.entries(map)) copyFileSync(`node_modules/${src}`, `static/fonts/${dst}`);
console.log(`fonts: ${Object.keys(map).length} files`);
