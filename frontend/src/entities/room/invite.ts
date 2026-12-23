export function parseInvite(pathname: string) {
  return /^\/join\/(\d{6})\/?$/.exec(pathname)?.[1] ?? null;
}

export function inviteUrl(origin: string, code: string) {
  return new URL("/join/" + code, origin).href;
}
