export async function copyText(text: string) {
  if (navigator.clipboard) return navigator.clipboard.writeText(text);

  // Local Wi-Fi testing over HTTP can lack the async Clipboard API.
  const input = document.createElement("textarea");
  input.readOnly = true;
  input.value = text;
  input.style.cssText = "position:fixed;top:0;opacity:0;pointer-events:none";
  const previous = document.activeElement;
  const container = previous?.closest("dialog") ?? document.body;
  container.append(input);
  try {
    input.select();
    if (!document.execCommand("copy")) throw new Error("Copy failed");
  } finally {
    input.remove();
    if (previous instanceof HTMLElement) previous.focus({ preventScroll: true });
  }
}
