const blocked = new Set([
  "javascript:",
  "data:",
  "file:",
  "blob:",
  "intent:",
  "vbscript:",
]);
export async function invoke(input) {
  const { op, mode, url, window: target } = JSON.parse(input);
  const supported = ["default", "external"].includes(mode);
  if (op === "supports") return JSON.stringify(supported);
  if (op === "close" || op === "canClose") return "false";
  const protocol = new URL(url).protocol;
  if (!supported || blocked.has(protocol)) return "false";
  if (op === "can") return JSON.stringify(["http:", "https:", "mailto:", "tel:", "sms:"].includes(protocol));
  if (op === "open") {
    const safari = /Safari\//.test(navigator.userAgent) &&
      !/Chrome\/|Chromium\/|CriOS\/|FxiOS\/|Edg[iA]?\/|OPiOS\/|Android/.test(navigator.userAgent);
    const top = safari && ["tel:", "mailto:", "sms:"].includes(protocol);
    window.open(url, target || (top ? "_top" : "_blank"), "noopener,noreferrer");
  }
  return "true";
}
