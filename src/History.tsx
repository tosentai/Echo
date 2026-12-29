import { useEffect, useState, useRef } from "react";
import { motion } from "framer-motion";
import {
  Pin,
  Star,
  MoreHorizontal,
  GripVertical,
  X,
  ChevronUp,
  ChevronDown,
  Layers,
} from "lucide-react";
import { Btn, Empty, Icon } from "./ui";
import { call, output, set, useStore, quick, age, png } from "./store";
import { Actions, Preview, Title, remove, edit, enqueue } from "./Preview";
import { QueueBar } from "./Queue";
import { types, type Row, type Clip } from "./types";
import { reorder } from "./transformations";
function Mark({ text, q }: { text: string; q: string }) {
  const part = q
      .toLowerCase()
      .split(" ")
      .find((x) => x && !x.includes(":")),
    i = part ? text.toLowerCase().indexOf(part) : -1;
  return !part || i < 0 ? (
    <>{text}</>
  ) : (
    <>
      {text.slice(0, i)}
      <mark>{text.slice(i, i + part.length)}</mark>
      {text.slice(i + part.length)}
    </>
  );
}
export function History() {
  const { data, t, version, kind, q, page, folder, sort } = useStore(),
    d = data!,
    queue = page === "queue",
    compact = quick && d.prefs.compact;
  const [rows, list] = useState<Row[]>([]),
    [index, select] = useState(0),
    [clip, detail] = useState<Clip>(),
    [menu, open] = useState(false),
    [top, scroll] = useState(0),
    [more, hasMore] = useState(true);
  const viewport = useRef<HTMLDivElement>(null),
    fetching = useRef(false),
    request = useRef(0);
  const h = d.prefs.dense ? 44 : quick ? 51 : 61;
  const id = rows[index]?.id,
    c = id === clip?.id ? clip : undefined;
  async function load(append = false) {
    const token = ++request.current;
    if (queue) {
      list(d.queue);
      hasMore(false);
      return;
    }
    fetching.current = true;
    const today = new Date();
    today.setHours(0, 0, 0, 0);
    const yesterday = new Date(today);
    yesterday.setDate(today.getDate() - 1);
    try {
      const result = await call<Row[]>("find", {
        query: {
          q,
          kind: kind === "all" ? "" : kind,
          folder,
          favorite: page === "favorite",
          sort,
          offset: append ? rows.length : 0,
          today: +today,
          yesterday: +yesterday,
        },
      });
      if (token !== request.current) return;
      list(append ? [...rows, ...result] : result);
      if (
        !append &&
        viewport.current &&
        viewport.current.scrollTop >= h * result.length
      ) {
        viewport.current.scrollTop = 0;
        scroll(0);
        select(0);
      }
      hasMore(result.length === 100);
    } finally {
      if (token === request.current) fetching.current = false;
    }
  }
  useEffect(() => {
    const id = setTimeout(() => load(), q ? 45 : 0);
    return () => {
      clearTimeout(id);
      request.current++;
      fetching.current = false;
    };
  }, [version, kind, folder, q, page, sort]);
  useEffect(() => {
    select(0);
    scroll(0);
    viewport.current?.scrollTo(0, 0);
    open(false);
  }, [kind, folder, q, page, sort]);
  useEffect(() => {
    if (index >= rows.length) select(Math.max(0, rows.length - 1));
  }, [rows, index]);
  useEffect(() => {
    let live = true;
    if (id)
      call<Clip>("detail", { id })
        .then((v) => {
          if (live) detail(v);
        })
        .catch(() => {});
    return () => {
      live = false;
    };
  }, [id, version]);
  useEffect(() => {
    const v = viewport.current;
    if (!v) return;
    if (index * h < v.scrollTop) v.scrollTop = index * h;
    else if ((index + 1) * h > v.clientHeight + v.scrollTop)
      v.scrollTop = (index + 1) * h - v.clientHeight;
    if (more && !fetching.current && index >= rows.length - 6 && rows.length)
      void load(true);
  }, [index, h]);
  function use(i: number, copy = false, plain = false) {
    const r = rows[i];
    if (r)
      void output(
        r.id,
        undefined,
        plain,
        !copy && quick,
        quick && queue && !copy,
      );
  }
  function move(i: number, j: number) {
    if (j < 0 || j >= rows.length) return;
    void call("queue", {
      ids: reorder(
        rows.map((x) => x.id),
        i,
        j,
      ),
    });
    select(j);
  }
  useEffect(() => {
    function key(e: KeyboardEvent) {
      if (document.querySelector("dialog[open]")) return;
      if (e.altKey && /^[1-9]$/.test(e.key)) {
        use(+e.key - 1);
        e.preventDefault();
        return;
      }
      if (["ArrowDown", "ArrowUp"].includes(e.key)) {
        select(
          Math.max(
            0,
            Math.min(rows.length - 1, index + (e.key === "ArrowDown" ? 1 : -1)),
          ),
        );
        e.preventDefault();
        return;
      }
      const el = document.activeElement;
      if (el?.tagName === "BUTTON" || el?.tagName === "SELECT") return;
      if (e.key === "Enter" && id) {
        e.preventDefault();
        use(index, e.ctrlKey, e.shiftKey);
      }
      if (e.key === "Delete" && id && (!q || el?.tagName !== "INPUT")) {
        e.preventDefault();
        if (queue) void call("skip", { index });
        else void remove(id);
      }
      if ((e.ctrlKey && e.code === "KeyK") || e.key === "ContextMenu") {
        e.preventDefault();
        open(true);
      }
      if (e.ctrlKey && e.code === "KeyZ" && !q) void call("undo");
    }
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  });
  const start = Math.max(0, Math.floor(top / h) - 4),
    end = Math.min(
      rows.length,
      start + Math.ceil((viewport.current?.clientHeight || 800) / h) + 10,
    );
  const fresh = d.count === 0 && page === "history" && !q && kind === "all";
  return (
    <>
      {queue ? (
        <QueueBar />
      ) : (
        <div className="filters">
          {types.map((k) => (
            <button
              className={kind === k ? "chosen" : ""}
              key={k}
              title={t(k)}
              aria-label={t(k)}
              aria-pressed={kind === k}
              onClick={() => set({ kind: k })}
            >
              {kind === k && (
                <motion.i layoutId="category" transition={{ duration: 0.14 }} />
              )}
              <Icon name={k} size={14} />
              <span>{t(k)}</span>
            </button>
          ))}
        </div>
      )}
      {rows.length === 0 ? (
        <Empty
          icon={queue ? "queue" : fresh ? "clipboard" : page}
          title={queue ? "emptyQueue" : fresh ? "empty" : "noResults"}
          hint={
            queue
              ? "queueHint"
              : fresh
                ? "emptyHint"
                : page === "favorite"
                  ? "emptyFav"
                  : folder
                    ? "emptyFolder"
                    : "refine"
          }
        >
          {queue && <kbd>{d.prefs.keys?.collect || "Ctrl+Alt+C"}</kbd>}
        </Empty>
      ) : (
        <div className={"columns " + (compact ? "compact" : "")}>
          <div
            className="list"
            role="listbox"
            aria-label={t(page)}
            tabIndex={0}
            ref={viewport}
            onScroll={(e) => {
              const v = e.currentTarget;
              scroll(v.scrollTop);
              if (
                more &&
                !fetching.current &&
                v.scrollHeight - v.scrollTop - v.clientHeight < h * 5
              )
                void load(true);
            }}
          >
            <div style={{ height: h * rows.length, position: "relative" }}>
              {rows.slice(start, end).map((r, j) => {
                const i = start + j,
                  active = i === index;
                return (
                  <motion.div
                    key={
                      queue
                        ? r.id +
                          "-" +
                          rows.slice(0, i).filter((x) => x.id === r.id).length
                        : r.id
                    }
                    layout={queue ? "position" : false}
                    transition={{ duration: 0.16 }}
                    style={{ top: h * i, height: h - 3 }}
                    className={"row " + (active ? "selected" : "")}
                    role="option"
                    aria-selected={active}
                    draggable
                    onDragStart={(e: any) => {
                      e.dataTransfer.setData("clip", r.id);
                      e.dataTransfer.setData("index", String(i));
                    }}
                    onDragOver={(e) => {
                      if (queue) e.preventDefault();
                    }}
                    onDrop={(e) => {
                      if (queue && e.dataTransfer.types.includes("index"))
                        move(Number(e.dataTransfer.getData("index")), i);
                    }}
                    onClick={() => {
                      select(i);
                      if (compact) use(i);
                      else viewport.current?.focus({ preventScroll: true });
                    }}
                    onDoubleClick={() => !compact && use(i)}
                    onContextMenu={(e) => {
                      e.preventDefault();
                      select(i);
                      open(true);
                    }}
                  >
                    {active && (
                      <motion.i
                        layoutId="selected"
                        className="marker"
                        transition={{ duration: 0.12 }}
                      />
                    )}
                    {queue && <GripVertical size={14} />}
                    <Title c={r} />
                    <div className="summary">
                      <strong>
                        <Mark
                          text={
                            r.kind === "file"
                              ? r.text.split("\\").pop() || r.text
                              : r.text
                          }
                          q={q}
                        />
                      </strong>
                      <small>
                        {r.icon && <img src={png(r.icon)} />}
                        {r.app?.replace(/\.exe$/i, "") || t(r.kind)}
                        <i />
                        {age(r.time)}
                      </small>
                    </div>
                    <div className="rowMeta">
                      {r.pinned && <Pin size={13} />}
                      {r.favorite && <Star size={14} fill="currentColor" />}
                      {quick && i < 9 && <small>Alt {i + 1}</small>}
                    </div>
                    <div
                      className="rowTools"
                      onClick={(e) => e.stopPropagation()}
                      onDoubleClick={(e) => e.stopPropagation()}
                    >
                      {queue ? (
                        <>
                          <Btn label="up" run={() => move(i, i - 1)}>
                            <ChevronUp />
                          </Btn>
                          <Btn label="down" run={() => move(i, i + 1)}>
                            <ChevronDown />
                          </Btn>
                          <Btn
                            label="delete"
                            run={() => call("skip", { index: i })}
                          >
                            <X />
                          </Btn>
                        </>
                      ) : (
                        <>
                          <Btn
                            label="favorite"
                            run={() => edit(r.id, { favorite: !r.favorite })}
                          >
                            <Star />
                          </Btn>
                          <Btn label="addQueue" run={() => enqueue(r.id)}>
                            <Layers />
                          </Btn>
                        </>
                      )}
                      <Btn
                        label="actions"
                        run={() => {
                          select(i);
                          open(true);
                        }}
                      >
                        <MoreHorizontal />
                      </Btn>
                    </div>
                  </motion.div>
                );
              })}
            </div>
          </div>
          {!compact && c && (
            <Preview c={c} actions={() => open(true)} queue={queue} />
          )}
        </div>
      )}
      {menu && c && <Actions c={c} close={() => open(false)} />}
    </>
  );
}
