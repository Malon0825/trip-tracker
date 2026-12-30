import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";
export default defineConfig({ root: "app", publicDir: "public", plugins: [svelte()], clearScreen: false, server: { port: 5173, strictPort: true, proxy: { "/api": `http://127.0.0.1:${process.env.API ?? 8790}`, "/photos": `http://127.0.0.1:${process.env.API ?? 8790}` } }, build: { outDir: "../dist", emptyOutDir: true, target: "chrome80", cssTarget: "chrome80", chunkSizeWarningLimit: 2000 } });
