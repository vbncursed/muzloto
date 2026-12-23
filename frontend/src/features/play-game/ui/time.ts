export function clock(seconds = 0) {
  return Math.floor(seconds / 60) + ":" + String(seconds % 60).padStart(2, "0");
}
