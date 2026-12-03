import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

export default defineConfig({
	plugins: [sveltekit()],
	// The public site's dev server uses 5173; the API allows CORS from localhost:5174.
	server: { port: 5174, strictPort: true }
});
