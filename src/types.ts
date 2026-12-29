export const types = [
  "all",
  "text",
  "link",
  "image",
  "code",
  "file",
  "color",
  "contact",
];
export const defaults = {
  quick: "Ctrl+Shift+V",
  collect: "Ctrl+Alt+C",
  next: "Ctrl+Alt+V",
  skip: "Ctrl+Alt+S",
  queue: "Ctrl+Alt+Q",
  main: "Ctrl+Alt+E",
  pause: "Ctrl+Alt+P",
  private: "Ctrl+Alt+I",
};
export type Kind = string;
export type Row = {
  id: string;
  kind: Kind;
  time: number;
  app: string;
  icon: string;
  text: string;
  favorite: boolean;
  pinned: boolean;
  uses: number;
};
export type Clip = Row & {
  tags: string[];
  folders: string[];
  fileIcon?: string;
  paths: string[];
  dimensions: string;
  size: number;
  thumb: string;
  rich: boolean;
};
export type Folder = { name: string; id: string; color: string; icon: string };
export type Snip = {
  name: string;
  id: string;
  text: string;
  tags: string;
  shortcut: string;
  category: string;
};
export type Prefs = {
  ready?: boolean;
  keys?: Record<string, string>;
  language?: string;
  disabled?: string[];
  [key: string]: any;
};
export type Data = {
  prefs: Prefs;
  folders: Folder[];
  snippets: Snip[];
  count: number;
  queue: Row[];
  done: number;
  previous: string;
  paused: boolean;
  private: boolean;
  collect: boolean;
  ctrlQueue: boolean;
  status: {
    failed?: string[];
    tray?: boolean;
    backup?: boolean;
    nextHook?: boolean;
    listen?: boolean;
    mode?: string;
  };
  startup: boolean;
  fts: boolean;
  bytes: number;
};
