import { create } from "zustand";
import type { Data, Prefs } from "./types";
import { translate } from "./locales";
export const api = (window as any).__TAURI__;
export const win = api.window.getCurrentWindow(),
  quick = win.label === "quick",
  hud = win.label === "hud";
export const call = <T = void>(
  op: string,
  args: Record<string, unknown> = {},
): Promise<T> => api.core.invoke("request", { request: { op, ...args } });
let timer: number;
export const useStore = create<{
  data?: Data;
  t: (k: string) => string;
  toast: string;
  page: string;
  folder: string;
  q: string;
  kind: string;
  sort: string;
  version: number;
}>(() => ({
  t: translate(),
  toast: "",
  page: "history",
  folder: "",
  q: "",
  kind: "all",
  sort: "new",
  version: 0,
}));
export const set = useStore.setState,
  get = useStore.getState;
export function notify(toast: string) {
  clearTimeout(timer);
  set({ toast });
  timer = window.setTimeout(
    () => set({ toast: "" }),
    toast === "removed" ? 5500 : 2800,
  );
}
export const navigate = (page: string, folder = "") =>
  set({ page, folder, q: "", kind: "all" });
let revision = 0;
export async function sync() {
  const id = ++revision,
    data = await call<Data>("state");
  if (id !== revision) return;
  const {
    language = "uk",
    theme = "dark",
    motion = true,
    dense,
    glass,
  } = data.prefs;
  document.documentElement.lang = language;
  document.documentElement.dataset.theme = theme;
  document.documentElement.className = [
    quick ? "quick" : hud ? "hud" : "main",
    motion ? "" : "still",
    dense ? "dense" : "",
    glass ? "glass" : "",
  ].join(" ");
  set((s) => ({ data, t: translate(language), version: s.version + 1 }));
}
export async function settings(p: Prefs) {
  const prefs = { ...get().data!.prefs, ...p };
  await call("settings", { prefs });
  await sync();
}
export function output(
  id = "",
  text?: string,
  plain = false,
  paste = quick,
  consume = false,
) {
  return call("output", { id, text, plain, paste, consume });
}
export const png = (s: string) => "data:image/png;base64," + s;
export const units = (n: number) =>
  new Intl.NumberFormat(get().data?.prefs.language || "uk", {
    style: "unit",
    unit: n < 1024 ? "byte" : n < 1048576 ? "kilobyte" : "megabyte",
    maximumFractionDigits: 1,
  }).format(n < 1024 ? n : n < 1048576 ? n / 1024 : n / 1048576);
export const date = (n: number) =>
  new Date(n).toLocaleString(get().data?.prefs.language || "uk", {
    dateStyle: "short",
    timeStyle: "short",
  });
export function age(n: number) {
  const m = Math.floor((Date.now() - n) / 60000);
  return m < 1
    ? get().t("now")
    : new Intl.RelativeTimeFormat(get().data?.prefs.language || "uk", {
        style: "narrow",
      }).format(
        m < 60 ? -m : m < 1440 ? -Math.floor(m / 60) : -Math.floor(m / 1440),
        m < 60 ? "minute" : m < 1440 ? "hour" : "day",
      );
}
window.addEventListener("unhandledrejection", (e) => {
  e.preventDefault();
  notify(typeof e.reason === "string" ? e.reason : "error");
});
