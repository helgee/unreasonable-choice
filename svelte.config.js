import adapter from '@sveltejs/adapter-static';
import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';

/** @type {import('@sveltejs/kit').Config} */
const config = {
	// script: true -> TypeScript is transpiled by esbuild rather than Svelte's built-in
	// stripping, which mangles optional params (e.g. in @threlte/extras' Wireframe).
	preprocess: vitePreprocess({ script: true }),
	kit: {
		// Static build so the deck can be served offline as a fallback.
		adapter: adapter({ fallback: 'index.html' })
	},
	compilerOptions: {
		runes: true,
		experimental: {
			async: true
		}
	}
};

export default config;
