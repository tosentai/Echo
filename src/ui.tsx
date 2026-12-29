import { useEffect, useRef, type ReactNode } from "react";
import { motion } from "framer-motion";
import {
  X,
  History,
  Type,
  Link2,
  Image,
  Code2,
  Files,
  Palette,
  AtSign,
  Star,
  Layers,
  Settings2,
  Folder,
  Briefcase,
  Heart,
  Bookmark,
  Zap,
  Globe,
  FileText,
  Braces,
  Clipboard,
  Plus,
  Clock,
  Lock,
  PanelTop,
  Keyboard,
  ArrowUpDown,
  Paintbrush,
  Archive,
  Info,
  type LucideIcon,
} from "lucide-react";
import { useStore, call, notify } from "./store";
export const icons: Record<string, LucideIcon> = {
  all: Layers,
  text: Type,
  link: Link2,
  image: Image,
  code: Code2,
  file: Files,
  color: Palette,
  contact: AtSign,
  history: History,
  favorite: Star,
  queue: Layers,
  snippets: Braces,
  settings: Settings2,
  folders: Folder,
  work: Briefcase,
  heart: Heart,
  mark: Bookmark,
  flash: Zap,
  web: Globe,
  note: FileText,
  clipboard: Clipboard,
  add: Plus,
  clock: Clock,
  privacy: Lock,
  general: Settings2,
  integration: PanelTop,
  keys: Keyboard,
  sort: ArrowUpDown,
  appearance: Paintbrush,
  backup: Archive,
  about: Info,
};
export function Icon({ name, size = 17 }: { name: string; size?: number }) {
  let I = icons[name] || Folder;
  return <I size={size} />;
}
export function Btn({
  label,
  children,
  run,
  active = false,
  cls = "",
  disabled = false,
}: {
  label: string;
  children: ReactNode;
  run: () => unknown;
  active?: boolean;
  cls?: string;
  disabled?: boolean;
}) {
  const t = useStore((s) => s.t);
  return (
    <button
      type="button"
      aria-label={t(label)}
      title={t(label)}
      disabled={disabled}
      className={"btn " + cls + (active ? " active" : "")}
      onClick={run}
    >
      {children}
    </button>
  );
}
export function Modal({
  title,
  close,
  children,
  wide = false,
}: {
  title: string;
  close: () => void;
  children: ReactNode;
  wide?: boolean;
}) {
  const t = useStore((s) => s.t),
    ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    ref.current?.showModal();
    return () => ref.current?.close();
  }, []);
  return (
    <dialog
      ref={ref}
      className={wide ? "wide" : ""}
      onCancel={(e) => {
        e.preventDefault();
        close();
      }}
      onClick={(e) => {
        if (e.target === ref.current) close();
      }}
    >
      <motion.section
        initial={{ opacity: 0, y: 6 }}
        animate={{ opacity: 1, y: 0 }}
      >
        <header>
          <h2>{t(title)}</h2>
          <Btn label="close" run={close}>
            <X />
          </Btn>
        </header>
        {children}
      </motion.section>
    </dialog>
  );
}
export function Toggle({
  name,
  on,
  run,
  info,
}: {
  name: string;
  on: boolean;
  run: () => unknown;
  info?: string;
}) {
  const t = useStore((s) => s.t);
  return (
    <button className="field" role="switch" aria-checked={on} onClick={run}>
      <span>
        {t(name)}
        {info && <small>{info}</small>}
      </span>
      <i className={"switch " + (on ? "on" : "")} />
    </button>
  );
}
export function Choice({
  name,
  value,
  options,
  run,
}: {
  name: string;
  value: string | number;
  options: string[];
  run: (s: string) => unknown;
}) {
  const t = useStore((s) => s.t);
  return (
    <label className="field">
      <span>{t(name)}</span>
      <select value={value} onChange={(e) => run(e.target.value)}>
        {options.map((x) => (
          <option value={x} key={x}>
            {t(x)}
          </option>
        ))}
      </select>
    </label>
  );
}
export function Toast() {
  const { toast, t } = useStore();
  return toast ? (
    <div role="status" className="toast">
      {t(toast)}
      {toast === "removed" && (
        <button
          onClick={() => {
            void call("undo");
            notify("");
          }}
        >
          {t("undo")}
        </button>
      )}
    </div>
  ) : null;
}
export function Empty({
  icon,
  title,
  hint,
  children,
}: {
  icon: string;
  title: string;
  hint?: string;
  children?: ReactNode;
}) {
  const t = useStore((s) => s.t);
  return (
    <div className="empty">
      <div className="halo">
        <Icon name={icon} size={26} />
      </div>
      <h2>{t(title)}</h2>
      {hint && <p>{t(hint)}</p>}
      {children}
    </div>
  );
}
export function Status() {
  const { data: d, t } = useStore();
  return (
    <span className={"status " + (d?.paused || d?.private ? "inactive" : "")}>
      <i />
      {t(d?.private ? "private" : d?.paused ? "paused" : "tracking")}
    </span>
  );
}
