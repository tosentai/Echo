import { createRoot } from "react-dom/client";
import { useEffect, useState } from "react";
import { MotionConfig, motion } from "framer-motion";
import {
  X,
  Minus,
  Square,
  Plus,
  ArrowUpDown,
  Search,
  Settings2,
  PanelsTopLeft,
  Pause,
  Play,
  MoreHorizontal,
  ChevronRight,
  LockKeyhole,
  Filter,
  ClipboardList,
} from "lucide-react";
import {
  api,
  win,
  quick,
  hud,
  call,
  useStore,
  navigate,
  notify,
  get,
  set,
  sync,
  units,
} from "./store";
import { Btn, Icon, Toast, Status, Modal } from "./ui";
import { Hud } from "./Queue";
import { Collection, Snippets } from "./Organize";
import { History } from "./History";
import { Settings } from "./Settings";
import { defaults, type Folder, type Clip } from "./types";
import { edit } from "./Preview";
import "./style.css";
function Frame() {
  const t = useStore((s) => s.t);
  return (
    <div className="frame" data-tauri-drag-region>
      <div className="brand" data-tauri-drag-region>
        <img src="/echo.svg" draggable={false} />
        Echo
      </div>
      <div className="grow h-full" data-tauri-drag-region />
      <Btn label="minimize" run={() => win.minimize()}>
        <Minus />
      </Btn>
      <Btn label="maximize" run={() => win.toggleMaximize()}>
        <Square size={13} />
      </Btn>
      <Btn cls="exit" label="close" run={() => win.close()}>
        <X />
      </Btn>
    </div>
  );
}
function Sidebar() {
  const { data, t, page, folder } = useStore(),
    d = data!;
  const [modal, open] = useState<Folder | boolean>(false);
  return (
    <nav className="sidebar">
      {["history", "favorite", "snippets", "queue"].map((k) => (
        <Btn key={k} label={k} active={page === k} run={() => navigate(k)}>
          <Icon name={k} />
          {t(k)}
          <div className="grow" />
          {(k === "history" || k === "queue") && (
            <small>{k === "history" ? d.count : d.queue.length}</small>
          )}
        </Btn>
      ))}
      <div className="sep" />
      <div className="navLabel">
        {t("folders")}
        <Btn label="newFolder" run={() => open(true)}>
          <Plus />
        </Btn>
      </div>
      <div className="folderList">
        {d.folders.map((f) => (
          <div
            key={f.id}
            className={"folder " + (folder === f.id ? "active" : "")}
            onDragOver={(e) => {
              e.preventDefault();
              e.currentTarget.classList.add("over");
            }}
            onDragLeave={(e) => e.currentTarget.classList.remove("over")}
            onDrop={async (e) => {
              e.preventDefault();
              e.currentTarget.classList.remove("over");
              const id = e.dataTransfer.getData("clip");
              if (!id) return;
              const c = await call<Clip>("detail", { id });
              await edit(id, { folders: [...new Set([...c.folders, f.id])] });
              notify("saved");
            }}
            onContextMenu={(e) => {
              e.preventDefault();
              open(f);
            }}
          >
            <button onClick={() => navigate("folders", f.id)}>
              <span style={{ color: f.color }}>
                <Icon name={f.icon} />
              </span>
              <span>{f.name}</span>
            </button>
            <Btn label="edit" run={() => open(f)}>
              <MoreHorizontal />
            </Btn>
          </div>
        ))}
        {!d.folders.length && (
          <button className="newFolder" onClick={() => open(true)}>
            <Plus />
            {t("newFolder")}
          </button>
        )}
      </div>
      <div className="grow" />
      <Btn
        label="settings"
        active={page === "settings"}
        run={() => navigate("settings")}
      >
        <Settings2 />
        {t("settings")}
      </Btn>
      <div className="sep" />
      <div className="track">
        <Status />
        <Btn
          label={d.paused ? "resume" : "pause"}
          run={() => call("action", { index: 6 })}
        >
          {d.paused ? <Play /> : <Pause />}
        </Btn>
      </div>
      {modal && (
        <Collection
          folder={typeof modal === "object" ? modal : undefined}
          close={() => open(false)}
        />
      )}
    </nav>
  );
}
function Toolbar() {
  const { data, t, page, folder, q, sort } = useStore(),
    [filters, toggle] = useState(false);
  const search = page !== "queue" && page !== "settings";
  return (
    <>
      <div className="toolbar" data-tauri-drag-region>
        {!quick && (
          <h2>{data!.folders.find((f) => f.id === folder)?.name || t(page)}</h2>
        )}
        {search ? (
          <div className="search">
            <Search />
            <input
              autoFocus
              id="query"
              aria-label={t("search")}
              placeholder={t(page === "snippets" ? "snippets" : "search")}
              value={q}
              onChange={(e) => set({ q: e.target.value })}
            />
            {q ? (
              <Btn label="clear" run={() => set({ q: "" })}>
                <X />
              </Btn>
            ) : (
              !quick && <kbd>Ctrl F</kbd>
            )}
          </div>
        ) : (
          <div className="grow" data-tauri-drag-region />
        )}
        {search && page !== "snippets" && (
          <>
            <Btn label="filters" run={() => toggle(true)}>
              <Filter />
            </Btn>
            <label className="sort" title={t("sort")}>
              <ArrowUpDown />
              <select
                aria-label={t("sort")}
                value={sort}
                onChange={(e) => set({ sort: e.target.value })}
              >
                {["new", "old", "uses"].map((k) => (
                  <option key={k} value={k}>
                    {t(k)}
                  </option>
                ))}
              </select>
            </label>
          </>
        )}
        {quick ? (
          <>
            <Btn label="main" run={() => call("show", { page: "main" })}>
              <PanelsTopLeft />
            </Btn>
            <Btn label="close" run={() => win.hide()}>
              <X />
            </Btn>
          </>
        ) : (
          page !== "settings" && (
            <Btn
              cls="shortcut"
              label="quick"
              run={() => call("show", { page: "quick" })}
            >
              <ClipboardList />
              {data!.prefs.replace && data!.status.mode !== "failed"
                ? "Win + V"
                : data!.status.backup
                  ? defaults.quick
                  : data!.prefs.keys?.quick || defaults.quick}
            </Btn>
          )
        )}
      </div>
      {quick && (
        <div className="tabs">
          {["history", "favorite", "snippets", "queue"].map((k) => (
            <Btn label={k} key={k} active={page === k} run={() => navigate(k)}>
              <Icon name={k} size={15} />
              {t(k)}
              {k === "queue" && data!.queue.length
                ? " " + data!.queue.length
                : ""}
            </Btn>
          ))}
        </div>
      )}
      {filters && (
        <Modal title="filters" close={() => toggle(false)}>
          <div className="buttons">
            {[
              "type:link",
              "type:image",
              "type:code",
              "app:chrome",
              "app:vscode",
              "tag:work",
              "folder:prompts",
              "date:today",
              "date:yesterday",
              "is:favorite",
              "is:pinned",
            ].map((s) => (
              <button
                key={s}
                onClick={() => {
                  set({ q: (q + " " + s).trim() + " " });
                  toggle(false);
                  requestAnimationFrame(() =>
                    document.querySelector<HTMLInputElement>("#query")?.focus(),
                  );
                }}
              >
                {s}
              </button>
            ))}
          </div>
        </Modal>
      )}
    </>
  );
}
function App() {
  const { data, t, page } = useStore();
  const [cycle, update] = useState(0);
  useEffect(() => {
    void sync();
    void api.event.listen("changed", sync);
    void api.event.listen("notice", (e: any) => notify(e.payload));
    void api.event.listen("reset", () => navigate("history"));
    void api.event.listen("open", (e: any) => {
      navigate(
        e.payload === "quick" || e.payload === "main" ? "history" : e.payload,
      );
      update((i) => i + 1);
      setTimeout(() => document.getElementById("query")?.focus(), 25);
    });
    function key(e: KeyboardEvent) {
      if (document.querySelector("dialog[open]")) return;
      if (e.key === "Escape" && quick) {
        e.preventDefault();
        const close = () => win.hide();
        if (get().data?.prefs.motion === false) close();
        else {
          document.body.classList.add("closing");
          setTimeout(() => {
            close();
            document.body.classList.remove("closing");
          }, 100);
        }
      }
      if (e.ctrlKey && e.code === "KeyF") {
        e.preventDefault();
        document.querySelector<HTMLInputElement>("#query")?.select();
      }
      if (e.ctrlKey && e.code === "Tab") {
        e.preventDefault();
        const pages = ["history", "favorite", "snippets", "queue"];
        navigate(pages[(pages.indexOf(get().page) + 1) % 4]);
      }
    }
    window.addEventListener("keydown", key);
    window.addEventListener("contextmenu", (e) => {
      if (!["INPUT", "TEXTAREA"].includes((e.target as Element).tagName))
        e.preventDefault();
    });
  }, []);
  if (!data)
    return (
      <div className="loading">
        <img src="/echo.svg" />
        <Toast />
      </div>
    );
  if (hud) return <Hud />;
  const intro = !quick && !data.prefs.ready;
  return (
    <MotionConfig
      transition={{
        duration:
          data.prefs.motion === false ||
          window.matchMedia("(prefers-reduced-motion: reduce)").matches
            ? 0
            : 0.15,
        ease: "easeOut",
      }}
      reducedMotion={data.prefs.motion === false ? "always" : "user"}
    >
      <motion.main
        key={cycle}
        initial={{ opacity: 0, scale: quick ? 0.984 : 1 }}
        animate={{ opacity: 1, scale: 1 }}
      >
        {!quick && <Frame />}
        {intro ? (
          <Settings intro />
        ) : (
          <div className="workspace">
            {!quick && <Sidebar />}
            <div className="workspaceBody">
              <Toolbar />
              {data.status.tray === false && (
                <div className="warning">{t("trayError")}</div>
              )}
              {data.status.listen === false && (
                <div className="warning">{t("listenError")}</div>
              )}
              {page === "settings" ? (
                <Settings />
              ) : page === "snippets" ? (
                <Snippets />
              ) : (
                <History />
              )}
              {page !== "settings" && (
                <footer className="bottom">
                  {!quick ? (
                    <span>
                      <LockKeyhole />
                      {t("local")} · {units(data.bytes)}
                    </span>
                  ) : (
                    <Status />
                  )}
                  <div className="grow" />
                  <span>
                    <kbd>↑</kbd>
                    <kbd>↓</kbd>
                    {t("navigate")}
                  </span>
                  <span>
                    <kbd>↵</kbd>
                    {t(quick ? "paste" : "copy")}
                  </span>
                  <span>
                    <kbd>Ctrl K</kbd>
                    {t("actions")}
                  </span>
                </footer>
              )}
            </div>
          </div>
        )}
        <Toast />
      </motion.main>
    </MotionConfig>
  );
}
createRoot(document.getElementById("root")!).render(<App />);
