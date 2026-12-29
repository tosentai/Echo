import { useState, useEffect } from "react";
import {
  Pencil,
  Trash2,
  Plus,
  Braces,
  ArrowRight,
  Copy,
  Check,
} from "lucide-react";
import { Btn, Icon, Modal, Empty } from "./ui";
import { call, notify, useStore, navigate, quick, output } from "./store";
import { fill, variables } from "./transformations";
import type { Folder, Snip } from "./types";
const palette = [
  "#A78BFA",
  "#6EA7FF",
  "#48C6A2",
  "#F3B45B",
  "#F07990",
  "#BB8BF4",
];
export function Collection({
  folder,
  close,
  queue = false,
}: {
  folder?: Folder;
  close: () => void;
  queue?: boolean;
}) {
  const { data: d, t } = useStore();
  const [f, update] = useState<Folder>(
    folder || {
      name: "",
      color: palette[0],
      icon: "folders",
      id: crypto.randomUUID(),
    },
  );
  const [del, confirm] = useState(false);
  async function save(remove = false) {
    const folders = d!.folders.filter((x) => x.id !== f.id);
    if (!remove) folders.push({ ...f, name: f.name.trim() });
    await call("folders", { folders });
    if (queue) await call("saveQueue", { folder: f.id });
    close();
    if (!queue) navigate(remove ? "history" : "folders", remove ? "" : f.id);
  }
  return (
    <Modal
      title={queue ? "saveQueue" : folder ? "edit" : "newFolder"}
      close={close}
    >
      <input
        autoFocus
        placeholder={t("name")}
        maxLength={48}
        value={f.name}
        onChange={(e) => update({ ...f, name: e.target.value })}
        onKeyDown={(e) => {
          if (e.key === "Enter" && f.name.trim()) void save();
        }}
      />
      <div className="buttons">
        {palette.map((c) => (
          <button
            key={c}
            aria-label={c}
            className="dot"
            style={{ background: c }}
            onClick={() => update({ ...f, color: c })}
          >
            {c === f.color && <Check />}
          </button>
        ))}
      </div>
      <div className="buttons">
        {[
          "folders",
          "work",
          "heart",
          "mark",
          "flash",
          "web",
          "note",
          "code",
        ].map((k) => (
          <Btn
            key={k}
            label={k}
            active={f.icon === k}
            run={() => update({ ...f, icon: k })}
          >
            <Icon name={k} />
          </Btn>
        ))}
      </div>
      <footer>
        {folder && (
          <button
            className="danger"
            onClick={() => (del ? save(true) : confirm(true))}
          >
            {t(del ? "confirm" : "delete")}
          </button>
        )}
        <div className="grow" />
        <button
          className="primary"
          disabled={!f.name.trim()}
          onClick={() => save()}
        >
          {t("save")}
        </button>
      </footer>
    </Modal>
  );
}
const blank: Snip = {
  id: "",
  name: "",
  category: "",
  tags: "",
  text: "",
  shortcut: "",
};
export function Snippets() {
  const { data, t, q } = useStore(),
    [editor, open] = useState<Snip>(),
    [selected, select] = useState<Snip>(),
    [values, change] = useState<Record<string, string>>({}),
    [confirm, ask] = useState(false),
    [index, pick] = useState(0);
  const items = data!.snippets.filter((x) =>
    [x.name, x.text, x.category, x.shortcut, x.tags].some((v) =>
      v?.toLowerCase().includes(q.toLowerCase()),
    ),
  );
  const close = () => {
    open(undefined);
    select(undefined);
    ask(false);
  };
  async function save(del = false) {
    const list = data!.snippets.filter((x) => x.id !== editor!.id);
    if (!del)
      list.unshift({ ...editor!, id: editor!.id || crypto.randomUUID() });
    await call("snippets", { snippets: list });
    close();
    notify("saved");
  }
  async function use(s: Snip) {
    const now = new Date(),
      locale = data!.prefs.language || "uk";
    change({
      date: now.toLocaleDateString(locale),
      time: now.toLocaleTimeString(locale, {
        hour: "2-digit",
        minute: "2-digit",
      }),
      clipboard: s.text.includes("[clipboard]")
        ? await call<string>("clipboard")
        : "",
    });
    select(s);
  }
  useEffect(() => pick(0), [q]);
  useEffect(() => {
    function key(e: KeyboardEvent) {
      if (
        document.querySelector("dialog[open]") ||
        document.activeElement?.tagName === "BUTTON"
      )
        return;
      if (e.key === "Enter" && items[index]) {
        e.preventDefault();
        void use(items[index]);
      }
      if (["ArrowDown", "ArrowUp"].includes(e.key)) {
        e.preventDefault();
        pick((i) =>
          Math.min(
            items.length - 1,
            Math.max(0, i + (e.key === "ArrowDown" ? 1 : -1)),
          ),
        );
      }
    }
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  });
  return (
    <div className="snips">
      <div className="buttons">
        <button className="primary" onClick={() => open(blank)}>
          <Plus />
          {t("newSnip")}
        </button>
      </div>
      {items.length === 0 ? (
        <Empty
          icon="snippets"
          title={q ? "noResults" : "snippets"}
          hint={q ? "refine" : "emptySnip"}
        />
      ) : (
        items.map((s, i) => (
          <div
            className={"snippet " + (i === index ? "selected" : "")}
            key={s.id}
          >
            <button onClick={() => use(s)} onFocus={() => pick(i)}>
              <Braces />
              <div>
                <strong>{s.name}</strong>
                <small>{s.text}</small>
              </div>
              <span>{s.category}</span>
              {s.shortcut && <kbd>{s.shortcut}</kbd>}
              <ArrowRight />
            </button>
            <Btn label="edit" run={() => open(s)}>
              <Pencil />
            </Btn>
          </div>
        ))
      )}
      {editor && (
        <Modal title={editor.id ? "edit" : "newSnip"} close={close}>
          <div className="formGrid">
            {(["name", "shortcut", "category", "tags"] as const).map((k) => (
              <label key={k}>
                {t(k)}
                <input
                  value={editor[k]}
                  onChange={(e) => open({ ...editor, [k]: e.target.value })}
                />
              </label>
            ))}
          </div>
          <textarea
            aria-label={t("text")}
            value={editor.text}
            onChange={(e) => open({ ...editor, text: e.target.value })}
          />
          <small>{t("variables")} · [name] [date] [time] [clipboard]</small>
          <footer>
            {editor.id && (
              <button
                className="danger"
                onClick={() => (confirm ? save(true) : ask(true))}
              >
                <Trash2 />
                {t(confirm ? "confirm" : "delete")}
              </button>
            )}
            <div className="grow" />
            <button
              className="primary"
              disabled={!editor.name.trim() || !editor.text}
              onClick={() => save()}
            >
              {t("save")}
            </button>
          </footer>
        </Modal>
      )}
      {selected && (
        <Modal title={selected.name} close={close}>
          <form
            onSubmit={(e) => {
              e.preventDefault();
              void output("", fill(selected, values));
              close();
            }}
          >
            {variables(selected).map((k) => (
              <label key={k}>
                {k}
                <input
                  autoFocus
                  required
                  value={values[k] || ""}
                  onChange={(e) => change({ ...values, [k]: e.target.value })}
                />
              </label>
            ))}
            <pre className="result">{fill(selected, values)}</pre>
            <button className="primary">
              <Copy />
              {t(quick ? "paste" : "copy")}
            </button>
          </form>
        </Modal>
      )}
    </div>
  );
}
