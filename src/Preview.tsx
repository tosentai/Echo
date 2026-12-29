import { useState } from "react";
import {
  Star,
  Pin,
  Copy,
  ClipboardPaste,
  Layers,
  Trash2,
  SlidersHorizontal,
  ExternalLink,
  FolderOpen,
  Maximize2,
  Tag,
  Download,
} from "lucide-react";
import { motion } from "framer-motion";
import {
  call,
  output,
  png,
  notify,
  get,
  quick,
  useStore,
  date,
  units,
} from "./store";
import { Btn, Icon, Modal } from "./ui";
import { transforms, colorInfo, language } from "./transformations";
import type { Clip, Row } from "./types";
export const edit = (id: string, change: Partial<Clip>) =>
  call("edit", { id, change });
export async function remove(id: string) {
  await call("remove", { id });
  notify("removed");
}
export async function enqueue(id: string) {
  await call("queue", { ids: [...get().data!.queue.map((x) => x.id), id] });
  notify("added");
}
export function Title({ c }: { c: Row }) {
  const t = useStore((s) => s.t);
  return (
    <span className={"glyph " + c.kind} title={t(c.kind)}>
      {c.kind === "color" && CSS.supports("color", c.text.trim()) ? (
        <i style={{ backgroundColor: c.text.trim() }} />
      ) : (
        <Icon name={c.kind} />
      )}
    </span>
  );
}
function Code({ text }: { text: string }) {
  return (
    <pre className="syntax">
      {text
        .slice(0, 20000)
        .split(
          /("(?:[^"\\]|\\.)*"|'[^'\n]*'|\/\/[^\n]*|\b(?:const|function|return|import|export|let|if|else|class|from|true|false|null|async|await|def|fn|pub|\d+)\b)/g,
        )
        .map((x, i) =>
          i % 2 ? (
            <span
              key={i}
              className={
                x.startsWith("/")
                  ? "comment"
                  : /^["']/.test(x)
                    ? "literal"
                    : "keyword"
              }
            >
              {x}
            </span>
          ) : (
            x
          ),
        )}
      {text.length > 20000 ? "…" : ""}
    </pre>
  );
}
function Color({ text }: { text: string }) {
  const t = useStore((s) => s.t);
  try {
    const info = colorInfo(text);
    return (
      <>
        <div className="swatch" style={{ backgroundColor: info.hex }} />
        {[info.hex, info.rgb, info.hsl].map((v) => (
          <button
            key={v}
            className="colorline"
            onClick={() => output("", v, false, false)}
          >
            {v}
            <Copy size={14} />
          </button>
        ))}
        <small>{t("contrast")}</small>
        <div className="contrast">
          <span style={{ color: info.hex }}>{info.black}</span>
          <span style={{ color: info.hex }}>{info.white}</span>
        </div>
      </>
    );
  } catch {
    return <pre>{text}</pre>;
  }
}
async function imageAction(id: string, ext: string) {
  const src = png(await call<string>("picture", { id }));
  let bytes = src.split(",")[1];
  if (ext !== "png") {
    const img = new Image();
    img.src = src;
    await img.decode();
    const el = document.createElement("canvas");
    el.width = img.width;
    el.height = img.height;
    const ctx = el.getContext("2d")!;
    if (ext === "jpg") {
      ctx.fillStyle = "white";
      ctx.fillRect(0, 0, el.width, el.height);
    }
    ctx.drawImage(img, 0, 0);
    bytes = el
      .toDataURL(ext === "jpg" ? "image/jpeg" : "image/webp", 0.94)
      .split(",")[1];
  }
  if (await call<boolean>("save", { ext, bytes })) notify("saved");
}
export function Actions({ c, close }: { c: Clip; close: () => void }) {
  const { t, data: d } = useStore();
  const [tags, setTags] = useState(c.tags.join(", ")),
    [key, pick] = useState(""),
    [full, zoom] = useState(""),
    [confirm, ask] = useState(false);
  const keys =
    c.kind === "image"
      ? []
      : c.kind === "file"
        ? ["path", "filename"]
        : c.kind === "link"
          ? ["clean", "domain", "URL ↑", "URL ↓"]
          : [
              "upper",
              "lower",
              "title",
              "trim",
              "blank",
              "list",
              "unique",
              "sorted",
              "pretty",
              "valid",
              "minify",
              "indent",
              "escape",
              "Base64 ↑",
              "Base64 ↓",
              "URL ↑",
              "URL ↓",
            ];
  let result = c.text,
    error = false;
  try {
    if (key) result = transforms[key](c.text);
  } catch {
    error = true;
    result = t("format");
  }
  const run = (f: () => unknown) => {
    close();
    f();
  };
  if (full)
    return (
      <Modal title="full" close={() => zoom("")} wide>
        <div className="original">
          <img src={full} />
        </div>
      </Modal>
    );
  return (
    <Modal title="actions" close={close} wide>
      <div className="buttons">
        <Btn
          label="favorite"
          run={() => run(() => edit(c.id, { favorite: !c.favorite }))}
          active={c.favorite}
        >
          <Star />
        </Btn>
        <Btn
          label={c.pinned ? "unpin" : "pin"}
          run={() => run(() => edit(c.id, { pinned: !c.pinned }))}
          active={c.pinned}
        >
          <Pin />
        </Btn>
        <Btn label="addQueue" run={() => run(() => enqueue(c.id))}>
          <Layers />
          {t("addQueue")}
        </Btn>
        <Btn label="plain" run={() => run(() => output(c.id, undefined, true))}>
          <ClipboardPaste />
          {t("plain")}
        </Btn>
        <Btn label="delete" cls="danger" run={() => run(() => remove(c.id))}>
          <Trash2 />
        </Btn>
      </div>
      {["link", "file"].includes(c.kind) && (
        <div className="buttons">
          <button
            onClick={() =>
              c.kind === "file" && !confirm
                ? ask(true)
                : run(() => call("open", { id: c.id, folder: false }))
            }
          >
            <ExternalLink />
            {t(confirm ? "confirm" : "open")}
          </button>
          {c.kind === "file" && (
            <button
              onClick={() =>
                run(() => call("open", { id: c.id, folder: true }))
              }
            >
              <FolderOpen />
              {t("reveal")}
            </button>
          )}
        </div>
      )}
      {c.kind === "image" ? (
        <div className="buttons">
          <button
            onClick={async () =>
              zoom(png(await call<string>("picture", { id: c.id })))
            }
          >
            <Maximize2 />
            {t("full")}
          </button>
          {!quick &&
            ["png", "jpg", "webp"].map((ext) => (
              <button key={ext} onClick={() => imageAction(c.id, ext)}>
                <Download />
                {ext.toUpperCase()}
              </button>
            ))}
        </div>
      ) : (
        <>
          <div className="buttons">
            <select
              aria-label={t("actions")}
              value={key}
              onChange={(e) => pick(e.target.value)}
            >
              <option value="">{t("preview")}</option>
              {keys.map((k) => (
                <option key={k} value={k}>
                  {t(k)}
                </option>
              ))}
            </select>
            <small>
              {t("words")} {result.trim().split(/\s+/).filter(Boolean).length} ·{" "}
              {t("chars")} {[...result].length}
            </small>
          </div>
          <pre className="result">{result.slice(0, 5000)}</pre>
          <div className="buttons">
            <button
              className="primary"
              disabled={error || key === "valid"}
              onClick={() => run(() => output(c.id, result, false, false))}
            >
              <Copy />
              {t("copy")}
            </button>
            {quick && (
              <button
                disabled={error || key === "valid"}
                onClick={() => run(() => output(c.id, result))}
              >
                {t("paste")}
              </button>
            )}
          </div>
        </>
      )}
      <div className="tagEdit">
        <Tag />
        <input
          aria-label={t("tags")}
          value={tags}
          placeholder={t("tags")}
          onChange={(e) => setTags(e.target.value)}
        />
        <button
          onClick={() =>
            run(() =>
              edit(c.id, {
                tags: [
                  ...new Set(
                    tags
                      .split(",")
                      .map((x) => x.trim())
                      .filter(Boolean),
                  ),
                ],
              }),
            )
          }
        >
          {t("save")}
        </button>
      </div>
      {d!.folders.length > 0 && (
        <div className="buttons">
          {d!.folders.map((f) => (
            <button
              key={f.id}
              className={c.folders.includes(f.id) ? "active" : ""}
              onClick={() =>
                run(() =>
                  edit(c.id, {
                    folders: c.folders.includes(f.id)
                      ? c.folders.filter((id) => id !== f.id)
                      : [...c.folders, f.id],
                  }),
                )
              }
            >
              <Icon name={f.icon} />
              {f.name}
            </button>
          ))}
        </div>
      )}
    </Modal>
  );
}
export function Preview({
  c,
  actions,
  queue = false,
}: {
  c: Clip;
  actions: () => void;
  queue?: boolean;
}) {
  const { t, data } = useStore();
  const title =
    c.kind === "code" ? language(c.text) : c.rich ? t("rich") : t(c.kind);
  return (
    <motion.aside
      key={c.id}
      className="preview"
      initial={{ opacity: 0.5, y: 3 }}
      animate={{ opacity: 1, y: 0 }}
    >
      <div className="previewTop">
        {c.fileIcon ? (
          <img src={png(c.fileIcon)} width="20" />
        ) : (
          <Title c={c} />
        )}
        <strong>{title}</strong>
        <div className="grow" />
        <Btn
          label={c.pinned ? "unpin" : "pin"}
          active={c.pinned}
          run={() => edit(c.id, { pinned: !c.pinned })}
        >
          <Pin />
        </Btn>
        <Btn
          label={c.favorite ? "unfavorite" : "favorite"}
          active={c.favorite}
          run={() => edit(c.id, { favorite: !c.favorite })}
        >
          <motion.span
            key={+c.favorite}
            initial={{ scale: 0.6 }}
            animate={{ scale: 1 }}
          >
            <Star fill={c.favorite ? "currentColor" : "none"} />
          </motion.span>
        </Btn>
      </div>
      <div className="content">
        {c.kind === "image" ? (
          <button className="picture" onClick={actions}>
            <img src={png(c.thumb)} />
          </button>
        ) : c.kind === "color" ? (
          <Color text={c.text} />
        ) : c.kind === "code" ? (
          <Code text={c.text} />
        ) : (
          <>
            {c.kind === "link" && <h2>{c.text.split("/")[2]}</h2>}
            <pre className={c.kind === "link" ? "accent" : ""}>{c.text}</pre>
          </>
        )}
      </div>
      <div className="meta">
        {(c.tags.length > 0 || c.folders.length > 0) && (
          <div className="tags">
            {c.tags.map((x) => (
              <span key={x}>#{x}</span>
            ))}
            {data!.folders
              .filter((f) => c.folders.includes(f.id))
              .map((f) => (
                <span style={{ color: f.color }} key={f.id}>
                  {f.name}
                </span>
              ))}
          </div>
        )}
        {c.app && (
          <div>
            {t("source")}
            <span>
              {c.icon && <img src={png(c.icon)} />}
              {c.app.replace(/\.exe$/i, "")}
            </span>
          </div>
        )}
        <div>
          {t("copiedAt")}
          <span>{date(c.time)}</span>
        </div>
        <div>
          {t("sizeLabel")}
          <span>
            {c.dimensions} {units(c.size)}
          </span>
        </div>
        {!quick && (
          <div>
            {t("times")}
            <span>{c.uses}</span>
          </div>
        )}
      </div>
      <div className="previewFoot">
        <button
          className="primary"
          onClick={() => output(c.id, undefined, false, quick, queue && quick)}
        >
          {quick ? <ClipboardPaste /> : <Copy />}
          {t(quick ? "paste" : "copy")}
          <kbd>↵</kbd>
        </button>
        {!queue && (
          <Btn label="addQueue" run={() => enqueue(c.id)}>
            <Layers />
          </Btn>
        )}
        <Btn run={actions} label="actions">
          <SlidersHorizontal />
          {!quick && t("actions")}
        </Btn>
      </div>
    </motion.aside>
  );
}
