import react from "@vitejs/plugin-react";
import { defineConfig, loadEnv } from "vite";

export default defineConfig(({ mode }) => ({
  plugins: [react()],
  resolve: {
    tsconfigPaths: true,
  },
  server: {
    proxy: {
      "/api/": loadEnv(mode, ".", "MUZLOTO_").MUZLOTO_ENVOY_URL ?? "http://127.0.0.1:8080",
    },
  },
}));
