import type { Snip } from "./types.ts";
export function b64(bytes: Uint8Array) {
  let str = "";
  for (let i = 0; i < bytes.length; i += 32768)
    str += String.fromCharCode(...bytes.subarray(i, i + 32768));
  return btoa(str);
}
export const bytes = (s: string) =>
  Uint8Array.from(atob(s), (c) => c.charCodeAt(0));
export const transforms: Record<string, (s: string) => string> = {
  upper: (s) => s.toUpperCase(),
  lower: (s) => s.toLowerCase(),
  title: (s) =>
    s.toLowerCase().replace(/(^|[^\p{L}’'])\p{L}/gu, (x) => x.toUpperCase()),
  trim: (s) => s.trim().replace(/[ \t]+/g, " "),
  blank: (s) =>
    s
      .split(/\r?\n/)
      .filter((x) => x.trim())
      .join("\n"),
  list: (s) =>
    s
      .split(/\r?\n/)
      .map((x) => "• " + x)
      .join("\n"),
  unique: (s) => [...new Set(s.split(/\r?\n/))].join("\n"),
  sorted: (s) =>
    s
      .split(/\r?\n/)
      .sort((a, b) => a.localeCompare(b))
      .join("\n"),
  pretty: (s) => JSON.stringify(JSON.parse(s), null, 2),
  valid: (s) => {
    JSON.parse(s);
    return "✓ JSON";
  },
  minify: (s) => JSON.stringify(JSON.parse(s)),
  indent: (s) =>
    s.replace(/^(\t+|(?:  )+)/gm, (x) =>
      "    ".repeat(x[0] === "\t" ? x.length : x.length / 2),
    ),
  escape: (s) => JSON.stringify(s).slice(1, -1),
  "Base64 ↑": (s) => b64(new TextEncoder().encode(s)),
  "Base64 ↓": (s) => new TextDecoder("utf-8", { fatal: true }).decode(bytes(s)),
  domain: (s) => new URL(s).hostname,
  clean: (s) => {
    const u = new URL(s);
    for (const k of [...u.searchParams.keys()])
      if (
        /^(utm_.*|fbclid|gclid|dclid|msclkid|mc_[ce]id|igshid|ref_src|_hsenc)$/i.test(
          k,
        )
      )
        u.searchParams.delete(k);
    return u.href;
  },
  "URL ↑": encodeURIComponent,
  "URL ↓": decodeURIComponent,
  filename: (s) =>
    s
      .split(/\r?\n/)
      .map((p) => p.split(/[\\/]/).pop())
      .join("\n"),
  path: (s) => s,
};
export function colorInfo(s: string) {
  if (!CSS.supports("color", s.trim())) throw Error();
  const c = document.createElement("canvas").getContext("2d")!;
  c.fillStyle = s.trim();
  c.fillRect(0, 0, 1, 1);
  const [r, g, b, a] = c.getImageData(0, 0, 1, 1).data;
  const [x, y, z] = [r, g, b].map((n) => n / 255);
  const max = Math.max(x, y, z),
    min = Math.min(x, y, z),
    d = max - min,
    l = (max + min) / 2,
    sat = d ? d / (1 - Math.abs(2 * l - 1)) : 0;
  const h = d
    ? ((max === x
        ? (y - z) / d
        : max === y
          ? (z - x) / d + 2
          : (x - y) / d + 4) *
        60 +
        360) %
      360
    : 0;
  const hex =
    "#" +
    [r, g, b, ...(a === 255 ? [] : [a])]
      .map((n) => n.toString(16).padStart(2, "0"))
      .join("")
      .toUpperCase();
  const alpha = a === 255 ? "" : " / " + (a / 255).toFixed(3);
  function contrast(bg: number) {
    const [R, G, B] = [x, y, z]
      .map((v) => (v * a) / 255 + bg * (1 - a / 255))
      .map((t) => (t <= 0.04045 ? t / 12.92 : ((t + 0.055) / 1.055) ** 2.4));
    const lum = R * 0.2126 + G * 0.7152 + B * 0.0722;
    return (bg ? 1.05 / (lum + 0.05) : (lum + 0.05) / 0.05).toFixed(2) + ":1";
  }
  return {
    hex,
    rgb: "rgb(" + [r, g, b].join(" ") + alpha + ")",
    hsl:
      "hsl(" +
      Math.round(h) +
      " " +
      Math.round(sat * 100) +
      "% " +
      Math.round(l * 100) +
      "%" +
      alpha +
      ")",
    black: contrast(0),
    white: contrast(1),
  };
}
export function variables(s: Snip) {
  return [
    ...new Set(
      [...s.text.matchAll(/\[([\p{L}\d_]+)\]/gu)]
        .map((m) => m[1])
        .filter((k) => !["date", "time", "clipboard"].includes(k)),
    ),
  ];
}
export const fill = (s: Snip, values: Record<string, string>) =>
  s.text.replace(/\[([\p{L}\d_]+)\]/gu, (token, k) =>
    Object.hasOwn(values, k) ? values[k] : token,
  );
export function language(s: string) {
  return /^\s*[{[]/.test(s)
    ? "JSON"
    : /^\s*(def |from |import \w+\s*$)/m.test(s)
      ? "Python"
      : /\b(fn |let mut |impl )/.test(s)
        ? "Rust"
        : /^\s*select /i.test(s)
          ? "SQL"
          : /^\s*</.test(s)
            ? "HTML"
            : /\b(interface|type)\s/.test(s)
              ? "TypeScript"
              : "JavaScript";
}
export function reorder<T>(arr: T[], from: number, to: number) {
  const copy = [...arr];
  if (from >= 0 && to >= 0 && from < arr.length && to < arr.length)
    copy.splice(to, 0, ...copy.splice(from, 1));
  return copy;
}
