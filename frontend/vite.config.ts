import react from "@vitejs/plugin-react";
import { defineConfig, loadEnv } from "vite";
import { VitePWA } from "vite-plugin-pwa";

export default defineConfig(({ mode }) => ({
  plugins: [
    react(),
    VitePWA({
      injectRegister: "script-defer",
      manifest: {
        id: "/",
        name: "Музлото",
        short_name: "Музлото",
        description: "Музыкальное лото для компании в три тура",
        lang: "ru",
        start_url: "/",
        scope: "/",
        display: "standalone",
        background_color: "#101f36",
        theme_color: "#101f36",
        icons: [
          { src: "/icon-192.png", sizes: "192x192", type: "image/png" },
          { src: "/icon-512.png", sizes: "512x512", type: "image/png" },
          { src: "/icon-512.png", sizes: "512x512", type: "image/png", purpose: "maskable" },
        ],
      },
      workbox: {
        globPatterns: ["**/*.{html,js,css,woff2,woff,jpg,png,svg,pdf}"],
        navigateFallbackAllowlist: [/^\/$/, /^\/join\/\d{6}$/],
      },
    }),
  ],
  resolve: {
    tsconfigPaths: true,
  },
  server: {
    proxy: {
      "/api/": loadEnv(mode, ".", "MUZLOTO_").MUZLOTO_ENVOY_URL ?? "http://127.0.0.1:8080",
    },
  },
}));
