/**
 * Settings window. Reads and writes the same config.json the daemon reads, so
 * changes take effect on the next notice without a restart.
 */

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { t } from "./i18n";
import { CardView, el } from "./ipc";
import { renderMarkdown } from "./markdown";
import { applyFontScale, applyTheme } from "./theme";
import type { UiState } from "./ui";

/** Mirror of config.rs::ProjectRule. */
interface ProjectRule {
  project: string;
  mute: boolean;
  info_ttl_ms: number | null;
  sound: boolean | null;
  webhook_route: string;
  webhook_url: string;
  webhook_kind: string;
}

/** Mirror of config.rs::Config. */
interface Config {
  info_position: string;
  action_center: boolean;
  theme: string;
  locale: string;
  respect_shell_state: boolean;
  foreground_delay_ms: number;
  muted_projects: string[];
  paused_until_ms: number;
  sound: boolean;
  idle_teardown_minutes: number;
  info_ttl_ms: number;
  max_visible: number;
  panel_corner: string;
  panel_pos: [number, number] | null;
  panel_opacity: number;
  quiet_hours_enabled: boolean;
  quiet_start: string;
  quiet_end: string;
  auto_update_check: boolean;
  font_scale: number;
  feishu_webhook: string;
  wecom_webhook: string;
  project_rules: ProjectRule[];
}

/** Mirror of history.rs::HistoryEntry. */
interface HistoryEntry {
  at_ms: number;
  surface: string;
  card: CardView;
}

interface UpdateInfo {
  current: string;
  latest: string;
  available: boolean;
  notes: string;
  published_at: string;
  download_url: string;
}

interface UpdateProgress {
  stage: string;
  downloaded: number;
  total: number;
  message: string;
}

const app = document.getElementById("app")!;
const root = el("div", "settings");
app.appendChild(root);

let statusEl: HTMLElement | null = null;
let statusTimer: number | null = null;
let infoPositionSelect: HTMLSelectElement | null = null;
let panelCornerSelect: HTMLSelectElement | null = null;

function showStatus(text: string, error: boolean): void {
  if (!statusEl) return;
  statusEl.textContent = text;
  statusEl.classList.toggle("error", error);
  statusEl.classList.add("visible");
  if (statusTimer !== null) window.clearTimeout(statusTimer);
  statusTimer = window.setTimeout(
    () => statusEl?.classList.remove("visible"),
    1800,
  );
}

async function save(cfg: Config): Promise<boolean> {
  try {
    await invoke("save_config", { config: cfg });
    showStatus(t("saved"), false);
    return true;
  } catch (e) {
    showStatus(t("saveFailed", { error: String(e) }), true);
    return false;
  }
}

function row(label: string, hint: string, control: HTMLElement): HTMLElement {
  const wrap = el("div", "row");
  const left = el("div", "label");
  left.appendChild(el("span", undefined, label));
  if (hint) left.appendChild(el("small", undefined, hint));
  wrap.append(left, control);
  return wrap;
}

function checkbox(
  checked: boolean,
  onChange: (v: boolean) => void,
): HTMLInputElement {
  const input = el("input");
  input.type = "checkbox";
  input.checked = checked;
  input.addEventListener("change", () => onChange(input.checked));
  return input;
}

function select(
  options: Array<[string, string]>,
  value: string,
  onChange: (v: string) => void,
): HTMLSelectElement {
  const sel = el("select");
  for (const [optValue, label] of options) {
    const opt = el("option", undefined, label);
    opt.value = optValue;
    sel.appendChild(opt);
  }
  sel.value = value;
  sel.addEventListener("change", () => onChange(sel.value));
  return sel;
}

function number(
  value: number,
  min: number,
  max: number,
  step: number,
  onChange: (v: number) => void,
): HTMLInputElement {
  const input = el("input");
  input.type = "number";
  input.value = String(value);
  input.min = String(min);
  input.max = String(max);
  input.step = String(step);
  input.addEventListener("change", () => {
    const n = Number(input.value);
    if (!Number.isFinite(n)) return;
    const clamped = Math.min(max, Math.max(min, n));
    input.value = String(clamped);
    onChange(clamped);
  });
  return input;
}

function textInput(placeholder: string): HTMLInputElement {
  const input = el("input");
  input.type = "text";
  input.placeholder = placeholder;
  return input;
}

function timeInput(value: string, onChange: (v: string) => void): HTMLInputElement {
  const input = el("input");
  input.type = "time";
  input.value = value;
  input.addEventListener("change", () => onChange(input.value));
  return input;
}

function button(label: string, className = "btn"): HTMLButtonElement {
  return el("button", className, label);
}

function renderHeader(cfg: Config): HTMLElement {
  const head = el("div", "settings-head");
  head.appendChild(el("h1", undefined, t("settingsTitle")));
  head.appendChild(el("p", "hint", t("settingsSubtitle")));
  const state = el("span", "save-state");
  statusEl = state;
  head.appendChild(state);

  if (cfg.paused_until_ms > Date.now()) {
    head.appendChild(
      el(
        "p",
        "pause-note",
        t("pausedUntil", {
          time: new Date(cfg.paused_until_ms).toLocaleString(),
        }),
      ),
    );
  }
  return head;
}

function renderAppearance(cfg: Config, panel: HTMLElement): void {
  panel.appendChild(
    row(
      t("themeLabel"),
      t("themeHint"),
      select(
        [
          ["system", t("themeSystem")],
          ["light", t("themeLight")],
          ["dark", t("themeDark")],
        ],
        cfg.theme,
        (v) => {
          cfg.theme = v;
          applyTheme(v);
          void save(cfg);
        },
      ),
    ),
  );
  panel.appendChild(
    row(
      t("localeLabel"),
      t("localeHint"),
      select(
        [
          ["system", t("localeSystem")],
          ["zh-CN", t("localeZh")],
          ["en-US", t("localeEn")],
        ],
        cfg.locale,
        (v) => {
          cfg.locale = v;
          void save(cfg).then((ok) => {
            if (ok) location.reload();
          });
        },
      ),
    ),
  );
  panel.appendChild(
    row(
      t("panelOpacityLabel"),
      t("panelOpacityHint"),
      number(Math.round(cfg.panel_opacity * 100), 10, 100, 5, (v) => {
        cfg.panel_opacity = v / 100;
        void save(cfg);
      }),
    ),
  );
  // Slider: preview while dragging, persist when released.
  const fontScale = el("input");
  fontScale.type = "range";
  fontScale.min = "80";
  fontScale.max = "150";
  fontScale.step = "5";
  fontScale.value = String(Math.round(cfg.font_scale * 100));
  fontScale.setAttribute("aria-label", t("fontScaleLabel"));
  const fontScaleValue = el("span", undefined, `${fontScale.value}%`);
  fontScale.addEventListener("input", () => {
    fontScaleValue.textContent = `${fontScale.value}%`;
    cfg.font_scale = Number(fontScale.value) / 100;
    applyFontScale(cfg.font_scale);
  });
  fontScale.addEventListener("change", () => void save(cfg));
  const fontScaleSlider = el("div", "slider");
  fontScaleSlider.append(fontScaleValue, fontScale);
  panel.appendChild(
    row(t("fontScaleLabel"), t("fontScaleHint"), fontScaleSlider),
  );
}

function renderNotifications(cfg: Config, panel: HTMLElement): void {
  const infoPosition = select(
    [
      ["center", t("infoCenter")],
      ["top-center", t("cornerTopCenter")],
      ["bottom-center", t("cornerBottomCenter")],
      ["top-left", t("cornerTopLeft")],
      ["top-right", t("cornerTopRight")],
      ["bottom-left", t("cornerBottomLeft")],
      ["bottom-right", t("cornerBottomRight")],
    ],
    cfg.info_position === "center" ? "center" : cfg.panel_corner,
    (v) => {
      if (v === "center") {
        cfg.info_position = "center";
      } else {
        cfg.info_position = "corner";
        cfg.panel_corner = v;
        // Choosing a corner resets any dragged position.
        cfg.panel_pos = null;
      }
      if (panelCornerSelect) panelCornerSelect.value = cfg.panel_corner;
      void save(cfg);
    },
  );
  infoPositionSelect = infoPosition;
  panel.appendChild(
    row(t("infoPositionLabel"), t("infoPositionHint"), infoPosition),
  );
  panel.appendChild(
    row(
      t("actionCenterLabel"),
      t("actionCenterHint"),
      checkbox(cfg.action_center, (v) => {
        cfg.action_center = v;
        void save(cfg);
      }),
    ),
  );
  panel.appendChild(
    row(
      t("infoTtlLabel"),
      t("infoTtlHint"),
      number(Math.round(cfg.info_ttl_ms / 1000), 2, 30, 1, (v) => {
        cfg.info_ttl_ms = v * 1000;
        void save(cfg);
      }),
    ),
  );
  panel.appendChild(
    row(
      t("maxVisibleLabel"),
      t("maxVisibleHint"),
      number(cfg.max_visible, 1, 6, 1, (v) => {
        cfg.max_visible = v;
        void save(cfg);
      }),
    ),
  );
  panel.appendChild(
    row(
      t("soundLabel"),
      t("soundHint"),
      checkbox(cfg.sound, (v) => {
        cfg.sound = v;
        void save(cfg);
      }),
    ),
  );
  panel.appendChild(
    row(
      t("foregroundDelayLabel"),
      t("foregroundDelayHint"),
      number(cfg.foreground_delay_ms, 0, 10000, 500, (v) => {
        cfg.foreground_delay_ms = v;
        void save(cfg);
      }),
    ),
  );
  panel.appendChild(
    row(
      t("idleTeardownLabel"),
      t("idleTeardownHint"),
      number(cfg.idle_teardown_minutes, 0, 240, 5, (v) => {
        cfg.idle_teardown_minutes = v;
        void save(cfg);
      }),
    ),
  );
  renderWebhooks(cfg, panel);
}

/** One bot URL field with a save-on-change input and a "Test" button. */
function webhookField(
  cfg: Config,
  kind: "feishu" | "wecom",
  field: "feishu_webhook" | "wecom_webhook",
  label: string,
  hint: string,
  placeholder: string,
): HTMLElement {
  const wrap = el("div", "webhook-field");
  const head = el("div", "block-head");
  head.append(el("span", undefined, label), el("small", undefined, hint));

  const input = textInput(placeholder);
  input.value = cfg[field];
  input.spellcheck = false;

  const status = el("div", "hint webhook-status");
  const test = button(t("webhookTest"), "btn ghost");
  let statusTimer: number | null = null;

  const showResult = (text: string, error: boolean): void => {
    status.textContent = text;
    status.classList.toggle("error", error);
    if (statusTimer !== null) window.clearTimeout(statusTimer);
    statusTimer = window.setTimeout(() => {
      status.textContent = "";
      status.classList.remove("error");
    }, 8000);
  };

  // Save on blur/Enter rather than per keystroke: every save rewrites the
  // config file and emits config-changed to all windows.
  const commit = (): void => {
    const url = input.value.trim();
    input.value = url;
    cfg[field] = url;
    void save(cfg);
  };
  input.addEventListener("change", commit);
  input.addEventListener("keydown", (ev) => {
    if (ev.key === "Enter") input.blur();
  });

  test.addEventListener("click", async () => {
    const url = input.value.trim();
    if (!url) {
      showResult(t("webhookTestEmpty"), true);
      return;
    }
    cfg[field] = url;
    test.disabled = true;
    const label = test.textContent;
    test.textContent = t("webhookTesting");
    try {
      // The backend reads the saved config, so persist before testing.
      if (!(await save(cfg))) return;
      await invoke("test_webhook", { kind });
      showResult(t("webhookTestOk"), false);
    } catch (e) {
      showResult(t("webhookTestFailed", { error: String(e) }), true);
    } finally {
      test.disabled = false;
      test.textContent = label;
    }
  });

  const controls = el("div", "mute-add");
  controls.append(input, test);
  wrap.append(head, controls, status);
  return wrap;
}

function renderWebhooks(cfg: Config, panel: HTMLElement): void {
  const wrap = el("div", "block webhooks");
  const head = el("div", "block-head");
  head.append(
    el("span", undefined, t("webhooksTitle")),
    el("small", undefined, t("webhooksHint")),
  );
  wrap.appendChild(head);
  wrap.appendChild(
    webhookField(
      cfg,
      "feishu",
      "feishu_webhook",
      t("feishuWebhookLabel"),
      t("feishuWebhookHint"),
      t("feishuWebhookPlaceholder"),
    ),
  );
  wrap.appendChild(
    webhookField(
      cfg,
      "wecom",
      "wecom_webhook",
      t("wecomWebhookLabel"),
      t("wecomWebhookHint"),
      t("wecomWebhookPlaceholder"),
    ),
  );
  panel.appendChild(wrap);
}

function renderPosition(cfg: Config, panel: HTMLElement): void {
  const panelCorner = select(
    [
      ["center", t("infoCenter")],
      ["top-center", t("cornerTopCenter")],
      ["bottom-center", t("cornerBottomCenter")],
      ["top-left", t("cornerTopLeft")],
      ["top-right", t("cornerTopRight")],
      ["bottom-left", t("cornerBottomLeft")],
      ["bottom-right", t("cornerBottomRight")],
    ],
    cfg.info_position === "center" ? "center" : cfg.panel_corner,
    (v) => {
      if (v === "center") {
        cfg.info_position = "center";
      } else {
        cfg.info_position = "corner";
        cfg.panel_corner = v;
        // Choosing a corner resets any dragged position.
        cfg.panel_pos = null;
      }
      if (infoPositionSelect) infoPositionSelect.value = v;
      void save(cfg);
    },
  );
  panelCornerSelect = panelCorner;
  panel.appendChild(
    row(t("panelCornerLabel"), t("panelCornerHint"), panelCorner),
  );
  panel.appendChild(
    row(
      t("respectShellLabel"),
      t("respectShellHint"),
      checkbox(cfg.respect_shell_state, (v) => {
        cfg.respect_shell_state = v;
        void save(cfg);
      }),
    ),
  );

  const start = timeInput(cfg.quiet_start, (v) => {
    cfg.quiet_start = v;
    void save(cfg);
  });
  const end = timeInput(cfg.quiet_end, (v) => {
    cfg.quiet_end = v;
    void save(cfg);
  });
  start.disabled = !cfg.quiet_hours_enabled;
  end.disabled = !cfg.quiet_hours_enabled;

  const quietToggle = checkbox(cfg.quiet_hours_enabled, (v) => {
    cfg.quiet_hours_enabled = v;
    start.disabled = !v;
    end.disabled = !v;
    void save(cfg);
  });
  panel.appendChild(
    row(t("quietHoursLabel"), t("quietHoursHint"), quietToggle),
  );

  const times = el("div", "time-row");
  times.append(
    el("span", "hint", t("quietStart")),
    start,
    el("span", "hint", t("quietEnd")),
    end,
  );
  panel.appendChild(times);

  renderProjectRules(cfg, panel);
}

/** One project rule: mute, TTL, sound and webhook routing. */
function ruleCard(
  cfg: Config,
  rule: ProjectRule,
  index: number,
  rerender: () => void,
): HTMLElement {
  const box = el("div", "rule-card");

  const head = el("div", "rule-head");
  head.appendChild(el("span", "rule-project", rule.project));
  const remove = el("button", "chip-remove", "✕");
  remove.title = t("ruleRemove");
  remove.setAttribute("aria-label", t("ruleRemove"));
  remove.addEventListener("click", () => {
    cfg.project_rules.splice(index, 1);
    rerender();
    void save(cfg);
  });
  head.appendChild(remove);

  const controls = el("div", "rule-controls");

  const mute = el("label", "rule-control");
  mute.append(
    checkbox(rule.mute, (v) => {
      rule.mute = v;
      void save(cfg);
    }),
    el("span", undefined, t("ruleMute")),
  );

  const ttl = el("label", "rule-control");
  const ttlInput = el("input");
  ttlInput.type = "number";
  ttlInput.min = "2";
  ttlInput.max = "30";
  ttlInput.step = "1";
  ttlInput.placeholder = t("ruleDefault");
  ttlInput.value = rule.info_ttl_ms
    ? String(Math.round(rule.info_ttl_ms / 1000))
    : "";
  ttlInput.addEventListener("change", () => {
    const value = Number(ttlInput.value);
    rule.info_ttl_ms =
      ttlInput.value.trim() && Number.isFinite(value)
        ? Math.min(30, Math.max(2, value)) * 1000
        : null;
    ttlInput.value = rule.info_ttl_ms
      ? String(rule.info_ttl_ms / 1000)
      : "";
    void save(cfg);
  });
  ttl.append(el("span", undefined, t("ruleTtl")), ttlInput);

  const sound = el("label", "rule-control");
  sound.append(
    el("span", undefined, t("ruleSound")),
    select(
      [
        ["default", t("ruleDefault")],
        ["on", t("ruleOn")],
        ["off", t("ruleOff")],
      ],
      rule.sound === null ? "default" : rule.sound ? "on" : "off",
      (v) => {
        rule.sound = v === "default" ? null : v === "on";
        void save(cfg);
      },
    ),
  );

  const route = el("label", "rule-control");
  route.append(
    el("span", undefined, t("ruleWebhook")),
    select(
      [
        ["default", t("ruleDefault")],
        ["off", t("ruleOff")],
        ["feishu", t("ruleFeishuOnly")],
        ["wecom", t("ruleWecomOnly")],
        ["custom", t("ruleCustom")],
      ],
      rule.webhook_route || "default",
      (v) => {
        rule.webhook_route = v;
        rerender();
        void save(cfg);
      },
    ),
  );

  controls.append(mute, ttl, sound, route);
  box.append(head, controls);

  if (rule.webhook_route === "custom") {
    const custom = el("div", "rule-controls rule-custom");
    custom.append(
      select(
        [
          ["feishu", t("feishuWebhookLabel")],
          ["wecom", t("wecomWebhookLabel")],
        ],
        rule.webhook_kind === "wecom" ? "wecom" : "feishu",
        (v) => {
          rule.webhook_kind = v;
          void save(cfg);
        },
      ),
    );
    const url = textInput(t("ruleUrlPlaceholder"));
    url.value = rule.webhook_url;
    url.addEventListener("change", () => {
      rule.webhook_url = url.value.trim();
      url.value = rule.webhook_url;
      void save(cfg);
    });
    custom.append(url);
    box.appendChild(custom);
  }

  return box;
}

function renderProjectRules(cfg: Config, panel: HTMLElement): void {
  const wrap = el("div", "block");
  const head = el("div", "block-head");
  head.append(
    el("span", undefined, t("rulesLabel")),
    el("small", undefined, t("rulesHint")),
  );
  const list = el("div", "rule-list");
  wrap.append(head, list);

  const render = (): void => {
    list.replaceChildren();
    if (cfg.project_rules.length === 0) {
      list.appendChild(el("span", "hint", t("rulesEmpty")));
      return;
    }
    cfg.project_rules.forEach((rule, index) =>
      list.appendChild(ruleCard(cfg, rule, index, render)),
    );
  };
  render();

  const input = textInput(t("rulePlaceholder"));
  const add = button(t("ruleAdd"), "btn ghost");
  const addProject = (): void => {
    const value = input.value.trim();
    if (!value) return;
    const exists = cfg.project_rules.some(
      (r) => r.project.toLowerCase() === value.toLowerCase(),
    );
    if (!exists) {
      cfg.project_rules.push({
        project: value,
        mute: false,
        info_ttl_ms: null,
        sound: null,
        webhook_route: "default",
        webhook_url: "",
        webhook_kind: "feishu",
      });
      render();
      void save(cfg);
    }
    input.value = "";
  };
  add.addEventListener("click", addProject);
  input.addEventListener("keydown", (ev) => {
    if (ev.key === "Enter") addProject();
  });

  const addRow = el("div", "mute-add");
  addRow.append(input, add);
  wrap.appendChild(addRow);
  panel.appendChild(wrap);
}

function renderSystem(
  cfg: Config,
  ui: UiState,
  autostart: boolean,
  panel: HTMLElement,
): void {
  const toggle = checkbox(autostart, (v) => {
    void invoke("set_autostart", { enabled: v })
      .then(() => showStatus(t("saved"), false))
      .catch((e) => {
        toggle.checked = !v;
        showStatus(t("autostartFailed", { error: String(e) }), true);
      });
  });
  panel.appendChild(
    row(t("autostartLabel"), t("autostartHint"), toggle),
  );
  panel.appendChild(
    row(
      t("autoUpdateLabel"),
      t("autoUpdateHint"),
      checkbox(cfg.auto_update_check, (v) => {
        cfg.auto_update_check = v;
        void save(cfg);
      }),
    ),
  );

  const updateBox = el("div", "block");
  const updateHead = el("div", "block-head");
  updateHead.append(
    el("span", undefined, t("updateLabel")),
    el(
      "small",
      undefined,
      t(ui.installable ? "updateHint" : "updateHintManual"),
    ),
  );
  const updateActions = el("div", "update-actions");
  const checkBtn = button(t("checkUpdate"), "btn ghost");
  const installBtn = button(t("installUpdate"), "btn primary");
  installBtn.hidden = true;
  const progressEl = el("progress", "update-progress");
  progressEl.hidden = true;
  const updateStatus = el(
    "div",
    "hint update-status",
    t("updateCurrent", { version: ui.version }),
  );
  updateActions.append(checkBtn, installBtn);
  updateBox.append(updateHead, updateActions, progressEl, updateStatus);
  panel.appendChild(updateBox);

  const showInfo = (info: UpdateInfo): void => {
    updateStatus.classList.remove("error");
    if (info.available && ui.installable) {
      updateStatus.textContent = t("updateAvailable", {
        latest: info.latest,
        current: info.current,
      });
      installBtn.hidden = false;
    } else if (info.available) {
      // The user upgrades by rerunning the install command (see update.rs).
      updateStatus.textContent = t("updateAvailableManual", {
        latest: info.latest,
        current: info.current,
      });
      installBtn.hidden = true;
    } else {
      updateStatus.textContent = t("updateLatest", {
        version: info.current,
      });
      installBtn.hidden = true;
    }
  };

  void invoke<UpdateInfo | null>("get_update_status")
    .then((info) => {
      if (info) showInfo(info);
    })
    .catch(() => {});

  checkBtn.addEventListener("click", async () => {
    checkBtn.disabled = true;
    updateStatus.classList.remove("error");
    updateStatus.textContent = t("updateChecking");
    try {
      const info = await invoke<UpdateInfo>("check_update");
      showInfo(info);
    } catch (e) {
      updateStatus.textContent = t("updateFailed", { error: String(e) });
      updateStatus.classList.add("error");
    } finally {
      checkBtn.disabled = false;
    }
  });

  installBtn.addEventListener("click", async () => {
    installBtn.disabled = true;
    checkBtn.disabled = true;
    updateStatus.classList.remove("error");
    updateStatus.textContent = t("updateStarting");
    try {
      await invoke("install_update");
    } catch (e) {
      installBtn.disabled = false;
      checkBtn.disabled = false;
      updateStatus.textContent = t("updateFailed", { error: String(e) });
      updateStatus.classList.add("error");
    }
  });

  void listen<UpdateProgress>("update-progress", (event) => {
    const p = event.payload;
    if (p.stage === "downloading") {
      progressEl.hidden = false;
      progressEl.max = p.total || 1;
      progressEl.value = p.downloaded;
      if (p.total > 0) {
        const percent = Math.min(100, Math.round((p.downloaded / p.total) * 100));
        updateStatus.textContent = t("updateDownloadingPct", { percent });
      } else {
        updateStatus.textContent = t("updateDownloading");
      }
    } else if (p.stage === "installing") {
      progressEl.hidden = false;
      progressEl.max = 1;
      progressEl.value = 1;
      updateStatus.textContent = t("updateInstalling");
      installBtn.disabled = true;
      checkBtn.disabled = true;
    } else if (p.stage === "error") {
      progressEl.hidden = true;
      updateStatus.textContent = t("updateFailed", { error: p.message });
      updateStatus.classList.add("error");
      installBtn.disabled = false;
      checkBtn.disabled = false;
    }
  });

  const reset = button(t("resetButton"), "btn danger");
  const confirm = el("div", "confirm");
  confirm.appendChild(el("span", undefined, t("resetConfirmText")));
  const yes = button(t("resetConfirmYes"), "btn danger");
  const cancel = button(t("resetCancel"), "btn ghost");
  confirm.append(yes, cancel);
  confirm.style.display = "none";

  reset.addEventListener("click", () => {
    confirm.style.display = "flex";
  });
  cancel.addEventListener("click", () => {
    confirm.style.display = "none";
  });
  yes.addEventListener("click", () => {
    void invoke("reset_config")
      .then(() => location.reload())
      .catch((e) => showStatus(String(e), true));
  });

  const resetRow = el("div", "block");
  const resetHead = el("div", "block-head");
  resetHead.append(
    el("span", undefined, t("resetLabel")),
    el("small", undefined, t("resetHint")),
  );
  resetRow.append(resetHead, reset, confirm);
  panel.appendChild(resetRow);

  const about = el("div", "about");
  about.append(
    el("div", undefined, t("aboutVersion", { version: ui.version })),
    el("div", "hint", t("aboutRepo")),
    el("div", "hint", t("aboutLicense")),
  );
  panel.appendChild(about);
}

/** One history entry: meta line, title, and a clamped Markdown body that
 * expands on click. */
function historyItem(entry: HistoryEntry): HTMLElement {
  const item = el("div", "history-item");
  item.dataset.urgency = entry.card.urgency;

  const head = el("div", "history-head");
  head.append(
    el("span", "dot"),
    el("span", "history-project", entry.card.project || "?"),
    el(
      "span",
      "history-time",
      new Date(entry.at_ms).toLocaleString(),
    ),
  );

  const title = el("div", "history-title", entry.card.title);
  const body = el("div", "history-body");
  const md = el("div", "md");
  md.innerHTML = renderMarkdown(entry.card.body);
  body.appendChild(md);
  body.addEventListener("click", () => body.classList.toggle("expanded"));

  item.append(head, title, body);
  return item;
}

/**
 * Notification history. Returns the loader so the tab can refresh itself
 * every time it is opened (the list lives on disk, written by the daemon).
 */
function renderHistory(panel: HTMLElement): () => void {
  const toolbar = el("div", "history-toolbar");
  const search = textInput(t("historySearchPlaceholder"));
  const refresh = button(t("historyRefresh"), "btn ghost");
  const clear = button(t("historyClear"), "btn danger");
  toolbar.append(search, refresh, clear);

  const confirm = el("div", "confirm");
  confirm.hidden = true;
  const yes = button(t("historyClearYes"), "btn danger");
  const no = button(t("resetCancel"), "btn ghost");
  confirm.append(
    el("span", undefined, t("historyClearConfirm")),
    yes,
    no,
  );

  const count = el("p", "hint");
  const list = el("div", "history-list");
  panel.append(toolbar, confirm, count, list);

  let entries: HistoryEntry[] = [];

  const render = (): void => {
    const query = search.value.trim().toLowerCase();
    const shown = entries.filter(
      (e) =>
        !query ||
        [e.card.title, e.card.body, e.card.project, e.card.cwd].some((v) =>
          v.toLowerCase().includes(query),
        ),
    );
    count.textContent = t("historyCount", {
      n: shown.length,
      total: entries.length,
    });
    list.replaceChildren();
    if (shown.length === 0) {
      list.appendChild(
        el(
          "span",
          "hint",
          entries.length > 0 ? t("historyNoMatch") : t("historyEmpty"),
        ),
      );
      return;
    }
    for (const entry of shown) list.appendChild(historyItem(entry));
  };

  const load = async (): Promise<void> => {
    try {
      entries = await invoke<HistoryEntry[]>("get_history");
    } catch (e) {
      entries = [];
      count.textContent = t("historyLoadFailed", { error: String(e) });
      count.classList.add("error");
      return;
    }
    count.classList.remove("error");
    render();
  };

  search.addEventListener("input", render);
  refresh.addEventListener("click", () => void load());
  clear.addEventListener("click", () => {
    confirm.hidden = false;
  });
  no.addEventListener("click", () => {
    confirm.hidden = true;
  });
  yes.addEventListener("click", async () => {
    await invoke("clear_history").catch(() => {});
    confirm.hidden = true;
    entries = [];
    render();
  });

  return () => void load();
}

interface Category {
  key: string;
  label: string;
  title: string;
  desc: string;
  render: (panel: HTMLElement) => void;
  /** Runs every time the tab is selected (used to reload live data). */
  onShow?: () => void;
}

async function main(): Promise<void> {
  let cfg: Config;
  try {
    cfg = await invoke<Config>("get_config");
  } catch (e) {
    root.appendChild(el("p", "hint", t("loadFailed", { error: String(e) })));
    return;
  }
  const ui = await invoke<UiState>("get_ui").catch(() => ({
    theme: cfg.theme,
    lang: "zh",
    max_visible: cfg.max_visible,
    panel_opacity: cfg.panel_opacity,
    font_scale: cfg.font_scale,
    version: "",
    installable: false,
  }));
  const autostart = await invoke<boolean>("get_autostart").catch(() => false);

  root.appendChild(renderHeader(cfg));

  const tabs = el("div", "tabs");
  const body = el("div", "settings-body");
  root.append(tabs, body);

  const categories: Category[] = [
    {
      key: "appearance",
      label: t("tabAppearance"),
      title: t("sectionAppearance"),
      desc: t("appearanceDesc"),
      render: (panel) => renderAppearance(cfg, panel),
    },
    {
      key: "notifications",
      label: t("tabNotifications"),
      title: t("sectionNotifications"),
      desc: t("notificationsDesc"),
      render: (panel) => renderNotifications(cfg, panel),
    },
    {
      key: "history",
      label: t("tabHistory"),
      title: t("sectionHistory"),
      desc: t("historyDesc"),
      render: (panel) => {
        loadHistory = renderHistory(panel);
      },
      // Reload whenever the tab opens: the daemon appends to the file while
      // the settings window may be sitting open.
      onShow: () => loadHistory?.(),
    },
    {
      key: "position",
      label: t("tabPosition"),
      title: t("sectionPosition"),
      desc: t("positionDesc"),
      render: (panel) => renderPosition(cfg, panel),
    },
    {
      key: "system",
      label: t("tabSystem"),
      title: t("sectionSystem"),
      desc: t("systemDesc"),
      render: (panel) => renderSystem(cfg, ui, autostart, panel),
    },
  ];

  const panels = new Map<string, HTMLElement>();
  const tabButtons: HTMLButtonElement[] = [];
  let loadHistory: (() => void) | null = null;

  for (const category of categories) {
    const tab = el("button", "tab", category.label);
    tab.type = "button";
    tab.dataset.category = category.key;
    tab.addEventListener("click", () => selectCategory(category.key));
    tabs.appendChild(tab);
    tabButtons.push(tab);

    const panel = el("div", "panel");
    panel.dataset.category = category.key;
    panel.appendChild(el("h2", "panel-title", category.title));
    panel.appendChild(el("p", "panel-desc", category.desc));
    category.render(panel);
    body.appendChild(panel);
    panels.set(category.key, panel);
  }

  function selectCategory(key: string): void {
    for (const [name, panel] of panels) {
      panel.classList.toggle("active", name === key);
    }
    for (const tab of tabButtons) {
      tab.classList.toggle("active", tab.dataset.category === key);
    }
    categories.find((c) => c.key === key)?.onShow?.();
  }

  selectCategory("appearance");
}

void main();
