import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";
import { resolve } from "path";

// Served from GitHub Pages at /shivir/.
export default defineConfig({
  base: "/shivir/",
  plugins: [react(), tailwindcss()],
  resolve: { alias: { "@": resolve(__dirname, "src") } },
  server: { port: 1430, strictPort: true },
});
