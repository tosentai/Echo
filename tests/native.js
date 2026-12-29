(async () => {
  const api = window.__TAURI__,
    call = (op, args = {}) =>
      api.core.invoke("request", { request: { op, ...args } });
  const wait = (n) => new Promise((r) => setTimeout(r, n));
  const test = (v, k) => {
    if (!v) throw new Error(k);
  };
  const checks = [];
  try {
    await wait(1500);
    test(
      window.__startupFailures === 0 && !document.querySelector(".toast"),
      "startup",
    );
    checks.push("clean startup");
    test(document.querySelector(".intro"), "intro");
    checks.push("onboarding");
    await call("settings", {
      prefs: { ready: true, language: "en", theme: "light" },
    });
    await call("folders", {
      folders: [
        { id: "studio", name: "Studio", icon: "work", color: "#649bfa" },
        {
          id: "development",
          name: "Development",
          icon: "code",
          color: "#60cbb4",
        },
        { id: "ideas", name: "Ideas", icon: "flash", color: "#e9a561" },
      ],
    });
    const items = [
      "https://developer.mozilla.org/en-US/docs/Web/API/Clipboard",
      "Design review — Friday, 10:30",
      "D:\\Projects\\Echo\\README.md",
      "hello@example.com",
      "https://github.com/tauri-apps/tauri",
      "Everything you copy, within reach.",
      'const palette = {\n  primary: "#353535",\n  surface: "#1B1B1B",\n  radius: 12,\n};',
      "Привіт! Дякую за зворотний зв’язок.",
      "#353535",
    ];
    const kinds = [
      "link",
      "text",
      "file",
      "contact",
      "link",
      "text",
      "code",
      "text",
      "color",
    ];
    await call("import", {
      data: {
        version: 1,
        folders: [],
        snippets: [
          {
            name: "Greeting",
            text: "Hello [name]!",
            shortcut: "hi",
            category: "Work",
            tags: "mail",
            id: "hi",
          },
        ],
        items: items.map((text, i) => [
          {
            text,
            kind: kinds[i],
            app:
              [
                "Chrome",
                "Notepad",
                "Explorer",
                "Outlook",
                "Edge",
                "Notepad",
                "Code",
                "Telegram",
                "Figma",
              ][i] + ".exe",
            time: Date.now() - (9 - i) ** 2 * 60000,
            favorite: i === 4 || i === 6,
            tags: i === 8 ? ["brand", "design"] : [],
          },
          "",
        ]),
      },
    });
    await wait(750);
    test(
      document.documentElement.lang === "en" &&
        document.querySelector(".swatch"),
      "en/light preview",
    );
    test(
      getComputedStyle(document.documentElement)
        .getPropertyValue("--primary")
        .trim()
        .toLowerCase() === "#7252cf",
      "light palette",
    );
    checks.push("import", "en/light");
    const find = (q) => call("find", { query: { q } });
    const rows = await find("");
    test(
      rows.length === 9 &&
        (await find("app:vscode type:code palette")).length === 1,
      "search",
    );
    test((await find("ПРИВІТ")).length === 1, "uk");
    checks.push("FTS");
    await call("queue", { ids: rows.slice(0, 4).map((x) => x.id) });
    await call("skip", { index: 1 });
    test((await call("state")).queue.length === 3, "queue");
    checks.push("queue");
    test(!(await call("state")).ctrlQueue, "default Ctrl+V");
    await call("action", { index: 1 });
    await wait(250);
    test((await call("state")).ctrlQueue, "Ctrl+V ready");
    const queueIds = (await call("state")).queue.map((x) => x.id);
    await call("queue", { ids: [] });
    test(!(await call("state")).ctrlQueue, "Ctrl+V empty");
    await call("queue", { ids: queueIds });
    await wait(180);
    test((await call("state")).ctrlQueue, "Ctrl+V refilled");
    await call("action", { index: 1 });
    test(!(await call("state")).ctrlQueue, "Ctrl+V disabled");
    checks.push("Ctrl+V on/empty/refill/off");
    await call("remove", { id: rows[0].id });
    await call("undo");
    test((await find("")).length === 9, "undo");
    checks.push("undo");
    await call("settings", {
      prefs: { ready: true, language: "uk", theme: "dark" },
    });
    await wait(600);
    test(
      document.querySelector(".row") && document.documentElement.lang === "uk",
      "uk/dark",
    );
    for (const token of [
      "bg",
      "surface",
      "raised",
      "border",
      "fg",
      "muted",
      "accent",
      "primary",
      "selected",
      "green",
      "blue",
      "orange",
    ]) {
      const color = getComputedStyle(document.documentElement)
        .getPropertyValue("--" + token)
        .trim();
      test(
        /^#([0-9a-f]{2})\1\1$/i.test(color) || /^#([0-9a-f])\1\1$/i.test(color),
        "graphite " + token,
      );
    }
    checks.push("uk/dark", "graphite");
    await call("qaReport", { message: checks.join(", ") });
    await wait(3500);
    const win = api.window.getCurrentWindow();
    const panel = await api.window.Window.getByLabel("quick");
    let metrics = [];
    for (let i = 0; i < 6; i++) {
      const t = performance.now();
      await call("show", { page: "quick" });
      const visible = await panel.isVisible();
      metrics.push([Math.round((performance.now() - t) * 10) / 10, visible]);
      await wait(240);
      await panel.hide();
      await call("show", { page: "main" });
      await wait(130);
    }
    await call("settings", {
      prefs: { ready: true, language: "uk", theme: "dark", replace: true },
    });
    await wait(500);
    await call("show", { page: "main" });
    await wait(200);
    const mode = (await call("state")).status.mode;
    await call("settings", {
      prefs: { ready: true, language: "uk", theme: "dark", replace: false },
    });
    await wait(250);
    await call("qaReport", {
      message: JSON.stringify({
        checks,
        metrics,
        mode,
        off: (await call("state")).status.mode,
      }),
    });
    await call("show", { page: "quick" });
  } catch (e) {
    await call("qaReport", {
      message: "error " + String(e) + " " + checks.join(", "),
    });
  }
})();
