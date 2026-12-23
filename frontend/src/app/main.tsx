import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { Toaster } from "sonner";
import "@fontsource-variable/manrope";
import "@fontsource/lobster/cyrillic-400.css";
import { HomePage } from "@/pages/home";
import "./styles.css";

const root = document.getElementById("root");

if (!root) {
  throw new Error("Missing application root");
}

createRoot(root).render(
  <StrictMode>
    <HomePage />
    <Toaster theme="dark" position="bottom-center" duration={2200} />
  </StrictMode>,
);
