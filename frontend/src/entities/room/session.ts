const lastKey = "muzloto.last";
const attemptKey = "muzloto.attempt";
const browserKey = "muzloto.browser";
const sessionKey = (code: string) => "muzloto.session." + code;

function randomHex(bytes: number) {
  return Array.from(crypto.getRandomValues(new Uint8Array(bytes)), (byte) =>
    byte.toString(16).padStart(2, "0"),
  ).join("");
}

export function browserId() {
  const id = localStorage.getItem(browserKey) ?? randomHex(16);
  localStorage.setItem(browserKey, id);
  return id;
}

export function attempt(code: string, name: string) {
  const signature = JSON.stringify([code, name]);
  const saved = sessionStorage.getItem(attemptKey)?.split(":");
  if (saved?.slice(2).join(":") === signature) return { token: saved[0], requestId: saved[1] };
  const token = randomHex(32);
  const requestId = randomHex(16);
  sessionStorage.setItem(attemptKey, [token, requestId, signature].join(":"));
  return { token, requestId };
}

export function saveSession(code: string, token: string) {
  localStorage.setItem(sessionKey(code), token);
  localStorage.setItem(lastKey, code);
  sessionStorage.removeItem(attemptKey);
}

export function loadSession(code: string) {
  const token = localStorage.getItem(sessionKey(code));
  return token ? { code, token } : null;
}

export function lastRoom() {
  const code = localStorage.getItem(lastKey);
  return code && loadSession(code) ? code : null;
}

export function forgetSession(code: string, token: string) {
  if (loadSession(code)?.token !== token) return;
  localStorage.removeItem(sessionKey(code));
  if (localStorage.getItem(lastKey) === code) localStorage.removeItem(lastKey);
}
