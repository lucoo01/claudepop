/**
 * Settings window. Reads and writes the same config.json the daemon reads, so
 * changes take effect on the next notice without a restart.
 */

import { invoke } from "@tauri-apps/api/core";
import { el } from "./ipc";

/** Mirror of config.rs::Config. */
interface Config {
  info_position: string;
  action_center: boolean;
  respect_shell_state: boolean;
  foreground_delay_ms: number;
  muted_projects: string[];
  paused_until_ms: number;
  sound: boolean;
  idle_teardown_minutes: number;
}

const app = document.getElementById("app")!;
const root = el("div", "settings");
app.appendChild(root);

function row(label: string, hint: string, control: HTMLElement): HTMLElement {
  const wrap = el("div", "row");
  const left = el("div", "label");
  left.appendChild(el("span", undefined, label));
  if (hint) left.appendChild(el("small", undefined, hint));
  wrap.append(left, control);
  return wrap;
}

function checkbox(checked: boolean, onChange: (v: boolean) => void): HTMLElement {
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
): HTMLElement {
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
): HTMLElement {
  const input = el("input");
  input.type = "number";
  input.value = String(value);
  input.min = String(min);
  input.max = String(max);
  input.step = String(step);
  input.addEventListener("change", () => {
    const n = Number(input.value);
    if (Number.isFinite(n)) onChange(n);
  });
  return input;
}

async function main(): Promise<void> {
  let cfg: Config;
  try {
    cfg = await invoke<Config>("get_config");
  } catch (e) {
    root.appendChild(el("p", "hint", `无法读取配置：${String(e)}`));
    return;
  }

  const save = async (): Promise<void> => {
    // Config::save reads the whole file, so we persist through a tiny command.
    await invoke("save_config", { config: cfg }).catch((e) =>
      console.error("save failed", e),
    );
  };

  root.appendChild(el("h1", undefined, "Claudepop 设置"));
  root.appendChild(
    el(
      "p",
      "hint",
      "通知行为、位置与勿扰规则。修改后立即生效，无需重启。",
    ),
  );

  root.appendChild(
    row(
      "完成通知位置",
      "info 级卡片（回复完成）出现的位置",
      select(
        [
          ["corner", "屏幕角落"],
          ["center", "屏幕中央"],
        ],
        cfg.info_position,
        (v) => {
          cfg.info_position = v;
          void save();
        },
      ),
    ),
  );

  root.appendChild(
    row(
      "需要你处理时居中显示",
      "授权请求、等待输入等阻塞事件使用大卡片",
      checkbox(cfg.action_center, (v) => {
        cfg.action_center = v;
        void save();
      }),
    ),
  );

  root.appendChild(
    row(
      "尊重全屏与勿扰",
      "全屏应用、演示模式、专注助手开启时不弹窗，改为稍后合并",
      checkbox(cfg.respect_shell_state, (v) => {
        cfg.respect_shell_state = v;
        void save();
      }),
    ),
  );

  root.appendChild(
    row(
      "项目已在前台时的延迟（毫秒）",
      "你正盯着这个项目时不立即打扰",
      number(cfg.foreground_delay_ms, 0, 10000, 500, (v) => {
        cfg.foreground_delay_ms = v;
        void save();
      }),
    ),
  );

  root.appendChild(
    row(
      "操作类通知播放提示音",
      "仅“需要你处理”的卡片发声",
      checkbox(cfg.sound, (v) => {
        cfg.sound = v;
        void save();
      }),
    ),
  );

  root.appendChild(
    row(
      "闲置后回收界面（分钟，0 = 不回收）",
      "长时间无通知时销毁 WebView，降低内存占用",
      number(cfg.idle_teardown_minutes, 0, 240, 5, (v) => {
        cfg.idle_teardown_minutes = v;
        void save();
      }),
    ),
  );

  const status = el("p", "hint");
  status.textContent = cfg.paused_until_ms
    ? `通知已暂停至 ${new Date(cfg.paused_until_ms).toLocaleString()}`
    : "通知正常";
  root.appendChild(status);

  if (cfg.muted_projects.length > 0) {
    root.appendChild(
      row("已静音的项目", cfg.muted_projects.join("、"), el("span", "hint", "")),
    );
  }
}

void main();
