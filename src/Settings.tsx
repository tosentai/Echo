import { useState } from "react";
import {
  Check,
  ArrowRight,
  ShieldCheck,
  Layers,
  ArrowDownToLine,
  ArrowUpFromLine,
} from "lucide-react";
import { Btn, Choice, Icon, Modal, Toggle } from "./ui";
import { settings, useStore, notify, call } from "./store";
import { defaults, types } from "./types";
import { seal, unseal } from "./backup";
import { motion } from "framer-motion";
const groups = [
  "general",
  "integration",
  "appearance",
  "keys",
  "clipboard",
  "queue",
  "privacy",
  "backup",
  "about",
];
export function Settings({ intro = false }: { intro?: boolean }) {
  const { data, t } = useStore(),
    d = data!,
    p = d.prefs;
  const [group, setGroup] = useState("general"),
    [step, advance] = useState(0),
    [clear, ask] = useState(""),
    [kind, choose] = useState("all"),
    [scope, setScope] = useState("all"),
    [password, pw] = useState(""),
    [busy, loading] = useState(false);
  const toggle = (k: string, def = false) => (
    <Toggle
      name={k}
      on={p[k] ?? def}
      run={() => settings({ [k]: !(p[k] ?? def) })}
    />
  );
  const choice = (k: string, options: string[], def = options[0]) => (
    <Choice
      name={k}
      options={options}
      value={p[k] ?? def}
      run={(v) => settings({ [k]: v })}
    />
  );
  const number = (k: string, def: number, max: number, label = k) => (
    <label className="field">
      <span>{t(label)}</span>
      <input
        key={p[k]}
        type="number"
        min="1"
        max={max}
        defaultValue={p[k] ?? def}
        onBlur={(e) =>
          settings({
            [k]: Math.max(1, Math.min(max, Math.round(+e.target.value))),
          })
        }
      />
    </label>
  );
  const input = (k: string) => (
    <label className="blockLabel">
      {t(k)}
      <input
        defaultValue={p[k] || ""}
        onBlur={(e) => settings({ [k]: e.target.value })}
      />
    </label>
  );
  const startup = (
    <Toggle
      name="startup"
      on={d.startup}
      run={() => settings({ startup: !d.startup })}
    />
  );
  const language = choice("language", ["uk", "en"]);
  const days = (
    <Choice
      name="days"
      value={p.days ?? 30}
      options={["1", "7", "30", "90", "0"]}
      run={(days) => settings({ days: Number(days) })}
    />
  );
  const protect = (
    <>
      {toggle("protect", true)}
      {days}
    </>
  );
  const replace = (
    <>
      <Toggle
        name="replace"
        on={!!p.replace}
        run={() => settings({ replace: !p.replace })}
        info={t("replaceHint")}
      />
      <div className="field">
        <kbd>Win + V</kbd>
        <b className="accent">{t(d.status.mode || "off")}</b>
      </div>
    </>
  );
  async function backup(save: boolean) {
    loading(true);
    try {
      if (save) {
        const bytes = await seal(await call("export", { scope }), password);
        if (!(await call<boolean>("save", { ext: "echo", bytes }))) return;
      } else {
        const raw = await call<string>("load");
        if (!raw) return;
        const data = await unseal(raw, password);
        await call("import", { data });
      }
      notify("saved");
      pw("");
    } catch (e) {
      notify(typeof e === "string" ? e : "crypto");
    } finally {
      loading(false);
    }
  }
  if (intro)
    return (
      <div className="intro">
        <div className="introTop">
          <img src="/echo.svg" />
          <strong>Echo</strong>
          <div className="grow" />
          <button
            onClick={() =>
              settings({ language: p.language === "en" ? "uk" : "en" })
            }
          >
            {p.language === "en" ? "UA" : "EN"}
          </button>
        </div>
        <motion.div
          className="introBody"
          key={step}
          initial={{ opacity: 0, y: 8 }}
          animate={{ opacity: 1, y: 0 }}
        >
          {step === 0 ? (
            <>
              <div className="echoArt">
                <div />
                <div />
                <div />
                <img src="/echo.svg" />
              </div>
              <h1>{t("welcome")}</h1>
              <p>{t("intro")}</p>
            </>
          ) : step === 1 ? (
            <>
              <button
                className="demo"
                onClick={() => call("show", { page: "quick" })}
              >
                <Layers />
                <span>{t("quick")}</span>
                <kbd>
                  {p.replace && d.status.mode !== "failed"
                    ? "Win + V"
                    : d.status.backup
                      ? defaults.quick
                      : p.keys?.quick || defaults.quick}
                </kbd>
              </button>
              <h1>Win + V</h1>
              <div className="group">{replace}</div>
            </>
          ) : (
            <>
              <ShieldCheck size={42} className="accent" />
              <h1>{t("privacy")}</h1>
              <p>{t("privacyHint")}</p>
              <div className="group">
                {protect}
                {startup}
              </div>
            </>
          )}
        </motion.div>
        <footer>
          <button
            onClick={() =>
              step ? advance(step - 1) : settings({ ready: true })
            }
          >
            {t(step ? "back" : "skipIntro")}
          </button>
          <div className="steps">
            {[0, 1, 2].map((i) => (
              <i key={i} className={i === step ? "on" : ""} />
            ))}
          </div>
          <button
            className="primary"
            onClick={() =>
              step === 2 ? settings({ ready: true }) : advance(step + 1)
            }
          >
            {t(step === 2 ? "finish" : "continue")}
            {step === 2 ? <Check /> : <ArrowRight />}
          </button>
        </footer>
      </div>
    );
  const failed = d.status.failed || [];
  const content: Record<string, React.ReactNode> = {
    general: (
      <>
        {language}
        {startup}
        {toggle("background", true)}
        {toggle("exit")}
      </>
    ),
    integration: (
      <>
        {replace}
        <p>{t("testHint")}</p>
        <div className="buttons">
          <button onClick={() => call("refresh")}>{t("test")}</button>
          <button onClick={() => call("show", { page: "quick" })}>
            {t("quick")}
          </button>
        </div>
        {toggle("center")}
      </>
    ),
    appearance: (
      <>
        {choice("theme", ["dark", "light", "system"])}
        {toggle("glass")}
        {choice("panelSize", ["normal", "large"])}
        {toggle("compact")}
        {toggle("dense")}
        {toggle("motion", true)}
      </>
    ),
    keys: (
      <>
        <p>{t("keyHint")}</p>
        {d.status.nextHook && <p>{t("queueFallback")}</p>}
        {Object.entries(defaults).map(([k, v]) => (
          <label className="field" key={k}>
            <span>{t(k)}</span>
            <input
              className={failed.includes(k) ? "conflict" : ""}
              value={p.keys?.[k] || v}
              readOnly
              onKeyDown={(e) => {
                if (e.key === "Tab") return;
                e.preventDefault();
                if (
                  !/^(Key[A-Z]|Digit[0-9])$/.test(e.code) ||
                  (!e.ctrlKey && !e.altKey && !e.shiftKey)
                )
                  return;
                const value = [
                  e.ctrlKey && "Ctrl",
                  e.altKey && "Alt",
                  e.shiftKey && "Shift",
                  e.code.slice(-1),
                ]
                  .filter(Boolean)
                  .join("+");
                if (
                  ["Ctrl+C", "Ctrl+X", "Ctrl+V"].includes(value) ||
                  Object.entries({ ...defaults, ...p.keys }).some(
                    ([name, hotkey]) => name !== k && hotkey === value,
                  )
                ) {
                  notify("conflict");
                  return;
                }
                void settings({ keys: { ...p.keys, [k]: value } });
              }}
            />
          </label>
        ))}
        <button onClick={() => settings({ keys: {} })}>{t("undo")}</button>
      </>
    ),
    clipboard: (
      <>
        {number("limit", 10000, 100000)}
        {number("entry", 2, 32)}
        {number("image", 24, 128, "maxImage")}
        {number("mb", 512, 8192)}
        {days}
        {toggle("dedup", true)}
        {toggle("bump")}
        <h3>{t("formats")}</h3>
        {types.slice(1).map((k) => (
          <Toggle
            name={k}
            key={k}
            on={!p.disabled?.includes(k)}
            run={() =>
              settings({
                disabled: p.disabled?.includes(k)
                  ? p.disabled.filter((x) => x !== k)
                  : [...(p.disabled || []), k],
              })
            }
          />
        ))}
      </>
    ),
    queue: (
      <>
        {choice("mode", ["sequential", "reverse", "manualMode"])}
        <p>{t("ctrlQueueHint")}</p>
        {toggle("hud", true)}
        {choice("corner", ["br", "bl", "tr", "tl"])}
        {choice("separator", ["newline", "space", "comma", "tab", "custom"])}
        {p.separator === "custom" && input("custom")}
        {toggle("stop")}
      </>
    ),
    privacy: (
      <>
        <p>{t("privacyHint")}</p>
        {protect}
        <Toggle
          name="private"
          on={d.private}
          run={() => call("action", { index: 7 })}
        />
        <Toggle
          name="pause"
          on={d.paused}
          run={() => call("action", { index: 6 })}
        />
        {input("exclude")}
        <Choice name="clear" options={types} value={kind} run={choose} />
        <div className="buttons">
          <button className="danger" onClick={() => ask(kind)}>
            {t("clear")} · {t(kind)}
          </button>
          <button className="danger" onClick={() => ask("reset")}>
            {t("reset")}
          </button>
        </div>
      </>
    ),
    backup: (
      <>
        <p>{t("warning")}</p>
        <Choice
          name="scope"
          value={scope}
          options={["all", "history", "folders", "favorite", "snippets"]}
          run={setScope}
        />
        <label className="blockLabel">
          {t("password")}
          <input
            type="password"
            autoComplete="new-password"
            value={password}
            onChange={(e) => pw(e.target.value)}
          />
        </label>
        <div className="buttons">
          {["export", "import"].map((k) => (
            <button
              disabled={busy || password.length < 10}
              key={k}
              onClick={() => backup(k === "export")}
            >
              {k === "export" ? <ArrowUpFromLine /> : <ArrowDownToLine />}
              {t(k)}
            </button>
          ))}
        </div>
      </>
    ),
    about: (
      <>
        <div className="brand">
          <img src="/echo.svg" /> Echo <small>v1.0.0</small>
        </div>
        <p>Everything you copy, within reach.</p>
        <p>
          {t("license")} · MIT
          <br />
          Rust · Tauri 2 · React · TypeScript · Zustand · Tailwind CSS · Motion
          · Lucide · SQLite · Geist (OFL)
        </p>
        <p>github.com/tosentai</p>
      </>
    ),
  };
  return (
    <div className="settings">
      <nav>
        {groups.map((k) => (
          <Btn key={k} active={group === k} label={k} run={() => setGroup(k)}>
            <Icon name={k} />
            {t(k)}
          </Btn>
        ))}
      </nav>
      <article key={group}>
        <h2>{t(group)}</h2>
        {failed.length > 0 && ["keys", "integration"].includes(group) && (
          <div className="warning">
            {t("conflict")} {failed.map(t).join(", ")}
            {d.status.backup ? " · " + defaults.quick : ""}
          </div>
        )}
        <div className="group">{content[group]}</div>
      </article>
      {clear && (
        <Modal title="confirm" close={() => ask("")}>
          <p>
            {t(clear === "reset" ? "reset" : "clear")}
            {clear !== "reset" ? " · " + t(clear) : ""}. {t("irreversible")}
          </p>
          <button
            className="danger"
            onClick={() => {
              void call("clear", { kind: clear });
              ask("");
            }}
          >
            {t("delete")}
          </button>
        </Modal>
      )}
    </div>
  );
}
