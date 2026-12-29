import { useState } from "react";
import {
  Play,
  Square,
  SkipForward,
  RotateCcw,
  FolderPlus,
  Trash2,
  Layers,
  ClipboardPaste,
} from "lucide-react";
import { Btn, Modal, Choice } from "./ui";
import { call, output, settings, quick, useStore, notify } from "./store";
import type { Clip } from "./types";
import { Collection } from "./Organize";
export function QueueBar() {
  const { data, t } = useStore(),
    d = data!,
    p = d.prefs;
  const [modal, open] = useState(""),
    close = () => open("");
  const [sep, choose] = useState(p.separator || "newline"),
    [custom, setCustom] = useState(p.custom || "");
  const items = d.queue,
    ids = items.map((x) => x.id),
    reverse = p.mode === "reverse",
    i = reverse ? items.length - 1 : 0;
  async function all() {
    const separator = (
      { newline: "\r\n", space: " ", comma: ", ", tab: "\t", custom } as Record<
        string,
        string
      >
    )[sep];
    const rows = await Promise.all(
      items
        .filter((r) => r.kind !== "image")
        .map((r) => call<Clip>("detail", { id: r.id })),
    );
    if (!rows.length) {
      notify("format");
      return;
    }
    const text = (reverse ? rows.reverse() : rows)
      .map((x) => x.text)
      .join(separator);
    close();
    await output("", text, true);
  }
  return (
    <div className="queueBar">
      <div className="buttons">
        <button
          className={d.collect ? "record" : "primary"}
          onClick={() => call("action", { index: 1 })}
        >
          {d.collect ? <Square /> : <Play />}
          {t(d.collect ? "stopCollect" : "startCollect")}
        </button>
        <select
          aria-label={t("mode")}
          value={p.mode || "sequential"}
          onChange={(e) => settings({ mode: e.target.value })}
        >
          {["sequential", "reverse", "manualMode"].map((k) => (
            <option key={k} value={k}>
              {t(k)}
            </option>
          ))}
        </select>
        <div className="grow" />
        <Btn
          label="repeat"
          disabled={!d.previous}
          run={() =>
            call("queue", {
              ids: reverse ? [...ids, d.previous] : [d.previous, ...ids],
            })
          }
        >
          <RotateCcw />
        </Btn>
        <Btn
          label="skip"
          disabled={!ids.length}
          run={() => call("skip", { index: i })}
        >
          <SkipForward />
        </Btn>
        <Btn label="saveQueue" disabled={!ids.length} run={() => open("save")}>
          <FolderPlus />
        </Btn>
        <Btn
          label={quick ? "pasteAll" : "copyAll"}
          disabled={!ids.length}
          run={() => open("all")}
        >
          <ClipboardPaste />
          {!quick && t("copyAll")}
        </Btn>
        <Btn
          label="clear"
          disabled={!ids.length}
          run={() => call("queue", { ids: [] })}
        >
          <Trash2 />
        </Btn>
      </div>
      {items.length > 0 && (
        <div className="next">
          <b>
            {t("nextUp")} · {items.length}
          </b>
          <span>{items[i].text}</span>
          {d.ctrlQueue ? (
            <kbd title={t("ctrlQueueHint")}>Ctrl+V</kbd>
          ) : d.status.failed?.includes("next") ? (
            <button
              className="keyWarning"
              onClick={() => call("show", { page: "settings" })}
            >
              {t("queueKeyError")}
            </button>
          ) : (
            <kbd title={d.status.nextHook ? t("queueFallback") : t("next")}>
              {p.keys?.next || "Ctrl+Alt+V"}
            </kbd>
          )}
        </div>
      )}
      {modal === "save" && <Collection queue close={close} />}
      {modal === "all" && (
        <Modal title={quick ? "pasteAll" : "copyAll"} close={close}>
          <Choice
            name="separator"
            value={sep}
            options={["newline", "space", "comma", "tab", "custom"]}
            run={choose}
          />
          {sep === "custom" && (
            <input value={custom} onChange={(e) => setCustom(e.target.value)} />
          )}
          <button className="primary" onClick={all}>
            {t(quick ? "pasteAll" : "copyAll")}
          </button>
        </Modal>
      )}
    </div>
  );
}
export function Hud() {
  const { data, t } = useStore(),
    d = data!,
    q = d.queue,
    mode = d.prefs.mode || "sequential",
    item = q[mode === "reverse" ? q.length - 1 : 0];
  const toast = useStore((s) => s.toast);
  if (toast === "manual")
    return (
      <div className="hudBody">
        {t(d.ctrlQueue ? "ctrlQueueManual" : "manual")}
      </div>
    );
  return (
    <div className="hudBody">
      <div>
        <Layers />
        <strong>{t(mode)}</strong>
        {d.ctrlQueue && <kbd>Ctrl+V</kbd>}
        <b>
          {d.done} / {d.done + q.length}
        </b>
      </div>
      <span>{item?.text || t("collecting")}</span>
      <i
        style={{ width: (100 * d.done) / Math.max(1, d.done + q.length) + "%" }}
      />
    </div>
  );
}
