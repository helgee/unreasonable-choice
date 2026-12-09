import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';
import tailwindcss from '@tailwindcss/vite';
import wasm from 'vite-plugin-wasm';

export default defineConfig({
	plugins: [tailwindcss(), wasm(), sveltekit()],
	optimizeDeps: {
		// wasm-pack output must not be pre-bundled, or the .wasm URL breaks.
		exclude: ['talk-wasm']
	},
	server: {
		fs: { allow: ['wasm/pkg'] }
	}
});
