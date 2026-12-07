// The screen pack of the Vitals window for the kit settings page (UI-0, issue #33): the owner picks the structure, the
// visual style, the density and the palette of the rewritten window (UI-1). Every screen draws the same window, so the
// picks of all four combine in each preview. The readings are real: the panel's own database on OLEGPC, 2026-12-07
// (snapshots, days, sensor_samples, net_samples, devices, events). A pick changes nothing until the owner applies it
// through the UI-1 plan.

// ---------- the data, as the panel's database held it on 2026-12-07 ----------

const DATA = {
  errorsToday: 1,
  errorsWeek: 29,
  appCrashes: { count: 1, day: "3 дек" },
  // errors a day, 24 Nov → 7 Dec (days.errors)
  errorDays: [6, 1, 13, 6, 8, 3, 0, 2, 3, 13, 1, 3, 6, 1],
  events: [
    { source: "DistributedCOM", id: 10016, count: 16, level: "warn" },
    { source: "Hyper-V-VmSwitch", id: 15, count: 4, level: "info" },
    { source: "Windows Firewall", id: 2097, count: 4, level: "info" },
    { source: "HAL · IOMMU", id: 47, count: 2, level: "danger" },
    { source: "Service Control Manager", id: 7031, count: 2, level: "warn" },
    { source: "arturiausbmidi", id: 219, count: 2, level: "warn" },
  ],
  disks: [
    { drive: "C:", freeGb: 314.2, totalGb: 931 },
    { drive: "D:", freeGb: 187.1, totalGb: 931 },
    { drive: "F:", freeGb: 775.4, totalGb: 1863 },
  ],
  gpuTemp: 40,
  gpuLoad: 56,
  gpuPower: 97,
  cpuGhz: 5.24,
  ramUsed: 62,
  ramFreeGb: 24.5,
  internetMs: 26,
  gatewayMs: 0,
  loss: 0,
  devices: 10,
  stability: 9.34,
  uptimeH: 23.5,
  gpuDriver: "621.24",
  runner: "OlegPC-vitals · online",
};

const SECTIONS = [
  { id: "overview", name: "Обзор", icon: "◎" },
  { id: "errors", name: "Ошибки и падения", icon: "⚠" },
  { id: "disks", name: "Диски и очистка", icon: "▤" },
  { id: "runners", name: "Раннеры и Docker", icon: "▶" },
  { id: "sensors", name: "Датчики", icon: "◔" },
  { id: "startup", name: "Автозагрузка и службы", icon: "⏻" },
  { id: "updates", name: "Обновления", icon: "↻" },
  { id: "network", name: "Сеть", icon: "⇅" },
  { id: "optimize", name: "Оптимизация", icon: "✦" },
];

// ---------- palettes: every one has a dark and a light set ----------

const PALETTES = {
  catppuccin: {
    dark: {
      bg: "#1e1e2e",
      surface: "#181825",
      raised: "#313244",
      border: "#45475a",
      text: "#cdd6f4",
      muted: "#a6adc8",
      accent: "#b4befe",
      onAccent: "#11111b",
      ok: "#a6e3a1",
      warn: "#f9e2af",
      danger: "#f38ba8",
    },
    light: {
      bg: "#eff1f5",
      surface: "#e6e9ef",
      raised: "#ffffff",
      border: "#ccd0da",
      text: "#4c4f69",
      muted: "#5c5f77",
      accent: "#1c5ce0",
      onAccent: "#ffffff",
      ok: "#2d7d1c",
      warn: "#a15c00",
      danger: "#c80d36",
    },
  },
  fluent: {
    dark: {
      bg: "#202020",
      surface: "#1c1c1c",
      raised: "#2d2d2d",
      border: "#3a3a3a",
      text: "#ffffff",
      muted: "#c5c5c5",
      accent: "#60cdff",
      onAccent: "#000000",
      ok: "#6ccb5f",
      warn: "#fce100",
      danger: "#ff99a4",
    },
    light: {
      bg: "#f3f3f3",
      surface: "#ebebeb",
      raised: "#ffffff",
      border: "#e0e0e0",
      text: "#1a1a1a",
      muted: "#5d5d5d",
      accent: "#005fb8",
      onAccent: "#ffffff",
      ok: "#0f7b0f",
      warn: "#9d5d00",
      danger: "#c42b1c",
    },
  },
  nord: {
    dark: {
      bg: "#2e3440",
      surface: "#272c36",
      raised: "#3b4252",
      border: "#4c566a",
      text: "#eceff4",
      muted: "#d8dee9",
      accent: "#88c0d0",
      onAccent: "#2e3440",
      ok: "#a3be8c",
      warn: "#ebcb8b",
      danger: "#e08a93",
    },
    light: {
      bg: "#eceff4",
      surface: "#e5e9f0",
      raised: "#ffffff",
      border: "#d8dee9",
      text: "#2e3440",
      muted: "#4c566a",
      accent: "#3b6e8f",
      onAccent: "#ffffff",
      ok: "#4c7a34",
      warn: "#8a6a10",
      danger: "#a3404a",
    },
  },
  graphite: {
    dark: {
      bg: "#141414",
      surface: "#0e0e0e",
      raised: "#1f1f1f",
      border: "#2e2e2e",
      text: "#e8e6e3",
      muted: "#a3a09b",
      accent: "#ffb000",
      onAccent: "#141414",
      ok: "#7bd88f",
      warn: "#ffb000",
      danger: "#ff6b5b",
    },
    light: {
      bg: "#f6f5f2",
      surface: "#eeece7",
      raised: "#ffffff",
      border: "#dcd9d2",
      text: "#1d1c1a",
      muted: "#5a5853",
      accent: "#a35f00",
      onAccent: "#ffffff",
      ok: "#26773a",
      warn: "#a35f00",
      danger: "#c0392b",
    },
  },
};

const pal = (picks, device) => {
  const set = PALETTES[picks.palette] ?? PALETTES.catppuccin;
  return device === "light" ? set.light : set.dark;
};

// ---------- styles and density ----------

const STYLE = {
  blueprint: {
    radius: 12,
    border: true,
    shadow: false,
    display: "'Unbounded','Segoe UI',sans-serif",
    body: "'Golos Text','Segoe UI',sans-serif",
    tint: false,
  },
  fluent: {
    radius: 8,
    border: true,
    shadow: true,
    display: "'Segoe UI Variable Display','Segoe UI',sans-serif",
    body: "'Segoe UI Variable Text','Segoe UI',sans-serif",
    tint: false,
  },
  instrument: {
    radius: 2,
    border: false,
    shadow: false,
    display: "'Cascadia Mono',Consolas,monospace",
    body: "'Segoe UI',sans-serif",
    tint: false,
  },
  soft: {
    radius: 20,
    border: false,
    shadow: true,
    display: "'Segoe UI Variable Display','Segoe UI',sans-serif",
    body: "'Segoe UI',sans-serif",
    tint: true,
  },
};

const DENSITY = {
  comfortable: { pad: 20, gap: 16, row: 44, stat: 32, base: 15 },
  compact: { pad: 14, gap: 12, row: 36, stat: 24, base: 14 },
  dense: { pad: 10, gap: 8, row: 28, stat: 18, base: 13 },
};

const NUMBERS = {
  mono: "'Maple Mono','Cascadia Mono',Consolas,monospace",
  tabular: "inherit",
};

const look = (picks, device) => {
  const c = pal(picks, device);
  const s = STYLE[picks.style] ?? STYLE.blueprint;
  const d = DENSITY[picks.wdensity] ?? DENSITY.comfortable;
  const num = NUMBERS[picks.numbers] ?? NUMBERS.mono;
  return { c, s, d, num };
};

// ---------- small parts ----------

const tone = (c, level) =>
  ({ ok: c.ok, warn: c.warn, danger: c.danger, info: c.muted })[level] ??
  c.text;

const box = ({ c, s, d }, inner, extra = "") => {
  const border = s.border ? `border:1px solid ${c.border};` : "";
  const shadow = s.shadow
    ? "box-shadow:0 1px 2px rgba(0,0,0,.18),0 4px 12px rgba(0,0,0,.10);"
    : "";
  const bg = s.border || s.shadow || s.tint ? c.raised : "transparent";
  const rule =
    !s.border && !s.shadow && !s.tint
      ? `border-top:1px solid ${c.border};`
      : "";
  return `<div style="background:${bg};${border}${shadow}${rule}border-radius:${s.radius}px;padding:${d.pad}px;${extra}">${inner}</div>`;
};

const label = ({ c, d }, text) =>
  `<div style="font-size:${d.base - 3}px;color:${c.muted};letter-spacing:.02em;text-transform:${"uppercase"}">${text}</div>`;

const stat = (l, value, unit, color) =>
  `<div style="font-family:${l.num};font-variant-numeric:tabular-nums;font-size:${l.d.stat}px;line-height:1.15;color:${color};font-weight:600">${value}<span style="font-size:${Math.round(
    l.d.stat * 0.5,
  )}px;color:${l.c.muted};margin-left:4px">${unit}</span></div>`;

const spark = (l, values, w = 160, h = 28) => {
  const max = Math.max(...values);
  const step = w / (values.length - 1);
  const pts = values
    .map(
      (v, i) =>
        `${(i * step).toFixed(1)},${(h - (v / max) * (h - 2) - 1).toFixed(1)}`,
    )
    .join(" ");
  return `<svg width="${w}" height="${h}" viewBox="0 0 ${w} ${h}" style="display:block"><polyline points="${pts}" fill="none" stroke="${l.c.accent}" stroke-width="1.5"/></svg>`;
};

const bar = (l, share, color) =>
  `<div style="height:6px;border-radius:3px;background:${l.c.border};overflow:hidden"><div style="width:${Math.round(
    share * 100,
  )}%;height:100%;background:${color}"></div></div>`;

// ---------- the navigation variants ----------

const navSidebar = (l, active) =>
  `<aside style="flex:none;width:232px;padding:${l.d.pad}px 12px;background:${l.c.surface};border-right:1px solid ${l.c.border}">
<div style="display:flex;gap:10px;align-items:center;font-family:${l.s.display};font-weight:700;margin:0 8px ${l.d.gap}px">${logo(l)}Vitals</div>
${SECTIONS.map(
  (x) =>
    `<div style="display:flex;gap:10px;align-items:center;padding:${Math.max(4, l.d.row / 2 - 10)}px 10px;border-radius:${Math.min(
      l.s.radius,
      8,
    )}px;font-size:${l.d.base - 1}px;${x.id === active ? `background:${l.c.raised};color:${l.c.text};box-shadow:inset 3px 0 0 ${l.c.accent}` : `color:${l.c.muted}`}"><span style="width:16px;text-align:center">${x.icon}</span>${x.name}</div>`,
).join("")}
</aside>`;

const navRail = (l, active) =>
  `<aside style="flex:none;width:64px;padding:${l.d.pad}px 0;background:${l.c.surface};border-right:1px solid ${l.c.border};display:flex;flex-direction:column;align-items:center;gap:6px">
<div style="margin-bottom:${l.d.gap}px">${logo(l)}</div>
${SECTIONS.map(
  (x) =>
    `<div title="${x.name}" style="width:40px;height:40px;display:grid;place-items:center;border-radius:${Math.min(l.s.radius, 10)}px;${
      x.id === active
        ? `background:${l.c.accent};color:${l.c.onAccent}`
        : `color:${l.c.muted}`
    }">${x.icon}</div>`,
).join("")}
</aside>`;

const navTop = (l, active) =>
  `<header style="flex:none;display:flex;align-items:center;gap:4px;padding:0 ${l.d.pad}px;height:${l.d.row + 12}px;background:${l.c.surface};border-bottom:1px solid ${l.c.border};overflow:hidden;white-space:nowrap">
<div style="display:flex;gap:8px;align-items:center;font-family:${l.s.display};font-weight:700;margin-right:16px">${logo(l)}Vitals</div>
${SECTIONS.map(
  (x) =>
    `<div style="padding:6px 10px;font-size:${l.d.base - 1}px;${
      x.id === active
        ? `color:${l.c.text};box-shadow:inset 0 -2px 0 ${l.c.accent}`
        : `color:${l.c.muted}`
    }">${x.name}</div>`,
).join("")}
</header>`;

const logo = (l) =>
  `<i style="display:inline-block;width:22px;height:22px;border-radius:${Math.min(l.s.radius, 7)}px;background:${l.c.accent}"></i>`;

// ---------- the pages ----------

const pageTitle = (l, text, sub) =>
  `<div style="margin-bottom:${l.d.gap}px"><h1 style="margin:0;font-family:${l.s.display};font-size:${l.d.stat - 6}px;line-height:1.2;font-weight:600">${text}</h1>${
    sub
      ? `<div style="color:${l.c.muted};font-size:${l.d.base - 1}px;margin-top:4px">${sub}</div>`
      : ""
  }</div>`;

const overview = (l, tiles) => {
  const t = (id, name, level, value, unit, note, extra = "") =>
    box(
      l,
      `<div style="display:flex;justify-content:space-between;align-items:center">${label(l, name)}<i style="width:8px;height:8px;border-radius:50%;background:${tone(
        l.c,
        level,
      )}"></i></div><div style="margin-top:6px">${stat(l, value, unit, l.c.text)}</div><div style="color:${l.c.muted};font-size:${
        l.d.base - 2
      }px;margin-top:4px">${note}</div>${extra}`,
      tiles ? "cursor:pointer" : "",
    );
  return `${pageTitle(l, "Обзор", `OLEGPC · стабильность ${DATA.stability} · аптайм ${DATA.uptimeH} ч`)}
<div style="display:grid;grid-template-columns:repeat(auto-fill,minmax(${l.d.stat * 7}px,1fr));gap:${l.d.gap}px">
${t("errors", "Ошибки и падения", "warn", DATA.errorsToday, "сегодня", `${DATA.errorsWeek} за 7 дней · падение приложения ${DATA.appCrashes.day}`, `<div style="margin-top:8px">${spark(l, DATA.errorDays)}</div>`)}
${t("disks", "Диски", "ok", Math.round(DATA.disks[0].freeGb), "ГБ свободно на C:", `D: ${Math.round(DATA.disks[1].freeGb)} ГБ · F: ${Math.round(DATA.disks[2].freeGb)} ГБ`)}
${t("sensors", "Датчики", "ok", DATA.gpuTemp, "°C GPU", `CPU ${DATA.cpuGhz} ГГц · ОЗУ занято ${DATA.ramUsed} %`)}
${t("network", "Сеть", "ok", DATA.internetMs, "мс", `шлюз ${DATA.gatewayMs} мс · потери ${DATA.loss} % · устройств ${DATA.devices}`)}
${t("runners", "Раннеры и Docker", "ok", 1, "online", DATA.runner)}
${t("updates", "Обновления", "info", "—", "", `драйвер GPU ${DATA.gpuDriver}`)}
</div>`;
};

const errorsPage = (l) => {
  const head = ["Источник", "Код", "За 7 дней", "Уровень"];
  const cell = `padding:0 ${l.d.pad - 4}px;height:${l.d.row}px;border-bottom:1px solid ${l.c.border}`;
  const levelName = {
    warn: "предупреждение",
    info: "сведения",
    danger: "ошибка",
  };
  return `${pageTitle(l, "Ошибки и падения", `${DATA.errorsWeek} ошибок за 7 дней · сегодня ${DATA.errorsToday}`)}
${box(
  l,
  `<div style="display:flex;justify-content:space-between;align-items:end;margin-bottom:${l.d.gap}px">${stat(l, DATA.errorsWeek, "за 7 дней", l.c.text)}${spark(l, DATA.errorDays, 260, 40)}</div>
<table style="width:100%;border-collapse:collapse;font-size:${l.d.base - 1}px">
<thead><tr>${head.map((h, i) => `<th style="${cell};text-align:${i === 2 ? "right" : "left"};color:${l.c.muted};font-weight:500">${h}</th>`).join("")}</tr></thead>
<tbody>${DATA.events
    .map(
      (e) =>
        `<tr><td style="${cell}">${e.source}</td><td style="${cell};font-family:${l.num};color:${l.c.muted}">${e.id}</td><td style="${cell};text-align:right;font-family:${l.num};font-variant-numeric:tabular-nums">${e.count}</td><td style="${cell}"><span style="color:${tone(
          l.c,
          e.level,
        )}">● </span>${levelName[e.level]}</td></tr>`,
    )
    .join("")}</tbody></table>`,
)}`;
};

const sensorsPage = (l) => {
  const card = (name, value, unit, share, color) =>
    box(
      l,
      `${label(l, name)}<div style="margin:6px 0 8px">${stat(l, value, unit, l.c.text)}</div>${bar(l, share, color)}`,
    );
  const disks = DATA.disks
    .map((d) => {
      const used = 1 - d.freeGb / d.totalGb;
      return `<div style="display:grid;grid-template-columns:40px 1fr 90px;gap:12px;align-items:center;height:${l.d.row}px"><b style="font-family:${l.num}">${d.drive}</b>${bar(
        l,
        used,
        used > 0.9 ? l.c.danger : l.c.accent,
      )}<span style="text-align:right;font-family:${l.num};font-variant-numeric:tabular-nums;color:${l.c.muted}">${Math.round(d.freeGb)} ГБ</span></div>`;
    })
    .join("");
  return `${pageTitle(l, "Датчики", "LibreHardwareMonitor · снимок 7 дек, 23:55")}
<div style="display:grid;grid-template-columns:repeat(auto-fill,minmax(${l.d.stat * 5.5}px,1fr));gap:${l.d.gap}px;margin-bottom:${l.d.gap}px">
${card("GPU", DATA.gpuTemp, "°C", DATA.gpuTemp / 100, l.c.ok)}
${card("GPU нагрузка", DATA.gpuLoad, "%", DATA.gpuLoad / 100, l.c.accent)}
${card("GPU мощность", DATA.gpuPower, "Вт", DATA.gpuPower / 450, l.c.accent)}
${card("CPU частота", DATA.cpuGhz, "ГГц", DATA.cpuGhz / 5.7, l.c.accent)}
${card("ОЗУ занято", DATA.ramUsed, "%", DATA.ramUsed / 100, l.c.warn)}
</div>
${box(l, `${label(l, "Свободно на дисках")}<div style="margin-top:8px">${disks}</div>`)}`;
};

// ---------- the window ----------

const PAGE_OF = {
  structure: "overview",
  style: "sensors",
  wdensity: "errors",
  palette: "overview",
};

const windowOf = (picks, device, screen) => {
  const l = look(picks, device);
  const home = picks.home === "first" ? "errors" : "overview";
  const page = screen === "structure" ? home : PAGE_OF[screen];
  const tiles = picks.nav === "tiles";
  const active = page;
  const body =
    page === "overview"
      ? overview(l, tiles)
      : page === "errors"
        ? errorsPage(l)
        : sensorsPage(l);
  const crumb =
    tiles && page !== "overview"
      ? `<div style="color:${l.c.accent};font-size:${l.d.base - 1}px;margin-bottom:8px">← Обзор</div>`
      : "";
  const main = `<main style="flex:1;min-width:0;overflow:hidden;padding:${l.d.pad + 4}px ${l.d.pad + 8}px"><div style="max-width:1200px">${crumb}${body}</div></main>`;
  const font = `font:${l.d.base}px/1.45 ${l.s.body}`;
  const root = `height:100%;background:${l.c.bg};color:${l.c.text};${font};overflow:hidden`;
  if (picks.nav === "top")
    return `<div style="${root};display:flex;flex-direction:column">${navTop(l, active)}${main}</div>`;
  if (picks.nav === "tiles") {
    const bar0 = `<header style="flex:none;display:flex;align-items:center;gap:10px;padding:0 ${l.d.pad}px;height:${l.d.row + 8}px;background:${l.c.surface};border-bottom:1px solid ${l.c.border};font-family:${l.s.display};font-weight:700">${logo(
      l,
    )}Vitals<span style="margin-left:auto;font-family:${l.s.body};font-weight:400;color:${l.c.muted};font-size:${l.d.base - 2}px">Ctrl+K — найти раздел</span></header>`;
    return `<div style="${root};display:flex;flex-direction:column">${bar0}${main}</div>`;
  }
  const side =
    picks.nav === "rail" || device === "minimum"
      ? navRail(l, active)
      : navSidebar(l, active);
  return `<div style="${root};display:flex">${side}${main}</div>`;
};

// ---------- contrast, for the checks ----------

const lum = (hex) => {
  const [r, g, b] = [1, 3, 5]
    .map((i) => parseInt(hex.slice(i, i + 2), 16) / 255)
    .map((v) => (v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
const ratio = (a, b) => {
  const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p);
  return (x + 0.05) / (y + 0.05);
};
const contrastRows = (picks) =>
  ["dark", "light"].flatMap((mode) => {
    const c = (PALETTES[picks.palette] ?? PALETTES.catppuccin)[mode];
    const textOn = Math.min(ratio(c.text, c.bg), ratio(c.text, c.raised));
    const mutedOn = Math.min(
      ratio(c.muted, c.bg),
      ratio(c.muted, c.raised),
      ratio(c.muted, c.surface),
    );
    const accentOn = ratio(c.onAccent, c.accent);
    const states = Math.min(
      ...["ok", "warn", "danger"].map((k) => ratio(c[k], c.raised)),
    );
    const name = mode === "dark" ? "тёмная" : "светлая";
    return [
      {
        ok: textOn >= 4.5,
        text: `${name}: текст ${textOn.toFixed(1)}:1 (нужно 4.5)`,
      },
      {
        ok: mutedOn >= 4.5,
        text: `${name}: вторичный текст ${mutedOn.toFixed(1)}:1 (нужно 4.5)`,
      },
      {
        ok: accentOn >= 4.5,
        text: `${name}: текст на акценте ${accentOn.toFixed(1)}:1 (нужно 4.5)`,
      },
      {
        ok: states >= 3,
        text: `${name}: цвета состояний ${states.toFixed(1)}:1 (нужно 3 для значков)`,
      },
    ];
  });

// ---------- the pack ----------

const frames = [
  { id: "dark", name: "Тёмная 1280×800", width: 1280, height: 800 },
  { id: "light", name: "Светлая 1280×800", width: 1280, height: 800 },
  { id: "minimum", name: "Минимум 720×520", width: 720, height: 520 },
];

const DEVICES = ["dark", "light", "minimum"];

export const pack = {
  format: 2,
  id: "vitals-window",
  frames,
  screens: [
    {
      id: "structure",
      title: "Структура и навигация",
      devices: DEVICES,
      controls: [
        {
          id: "nav",
          label: "Навигация",
          options: [
            {
              v: "sidebar",
              name: "Боковое меню",
              meaning:
                "Сейчас: список разделов слева, 232 px; все подписи видны всегда.",
            },
            {
              v: "rail",
              name: "Узкая колонка значков",
              meaning:
                "64 px значков слева, подпись — во всплывающей подсказке; больше места графикам.",
            },
            {
              v: "top",
              name: "Вкладки сверху",
              meaning:
                "Разделы строкой над страницей, всё окно в ширину; девять вкладок не влезают в 720 px.",
            },
            {
              v: "tiles",
              name: "Обзор-плитки + поиск",
              meaning:
                "Без меню: обзор — плитки разделов, раздел открывается из плитки, назад — «← Обзор», Ctrl+K — поиск.",
            },
          ],
          simple: true,
        },
        {
          id: "home",
          label: "Первый экран",
          options: [
            {
              v: "first",
              name: "Первый модуль",
              meaning: "Сейчас: окно открывается на «Ошибки и падения».",
            },
            {
              v: "overview",
              name: "Обзор",
              meaning:
                "Новая страница: состояние всех разделов одним взглядом, проблемное — цветной точкой.",
            },
          ],
        },
      ],
      draw: (picks, device) => windowOf(picks, device, "structure"),
      checks: (picks) => [
        {
          ok: picks.nav !== "top",
          text: "Все разделы видны при минимальном окне 720 px",
        },
        {
          ok: picks.nav !== "rail",
          text: "Подписи разделов видны без наведения",
        },
        {
          ok: !(picks.nav === "tiles" && picks.home === "first"),
          text: "Плитки обзора — это и есть первый экран",
        },
      ],
    },
    {
      id: "style",
      title: "Визуальный стиль",
      devices: DEVICES,
      controls: [
        {
          id: "style",
          label: "Стиль",
          options: [
            {
              v: "blueprint",
              name: "Blueprint (сейчас)",
              meaning: "Карточки с рамкой, углы 12 px, заголовки Unbounded.",
            },
            {
              v: "fluent",
              name: "Windows 11",
              meaning:
                "Как «Параметры» Windows: мягкие тени, углы 8 px, Segoe UI Variable.",
            },
            {
              v: "instrument",
              name: "Приборная панель",
              meaning:
                "Без карточек: тонкие линии-разделители, моноширинные заголовки, как HWiNFO и терминал.",
            },
            {
              v: "soft",
              name: "Мягкие плитки",
              meaning:
                "Крупные скругления 20 px, тени, без рамок — как виджеты.",
            },
          ],
          simple: true,
        },
        {
          id: "numbers",
          label: "Шрифт чисел",
          options: [
            {
              v: "mono",
              name: "Моноширинный",
              meaning:
                "Сейчас: Maple Mono — цифры ровными колонками, выглядит «технически».",
            },
            {
              v: "tabular",
              name: "Основной, табличные цифры",
              meaning:
                "Шрифт текста с tabular-nums: колонки ровные, вид спокойнее.",
            },
          ],
        },
      ],
      draw: (picks, device) => windowOf(picks, device, "style"),
      checks: (picks) => [
        {
          ok: (STYLE[picks.style] ?? STYLE.blueprint).radius % 2 === 0,
          text: "Скругление на шкале 2/4 px",
        },
        {
          ok: picks.style !== "soft" || picks.wdensity !== "dense",
          text: "Скругления 20 px не спорят с плотной таблицей",
        },
      ],
    },
    {
      id: "wdensity",
      title: "Плотность",
      devices: DEVICES,
      controls: [
        {
          id: "wdensity",
          label: "Плотность",
          options: [
            {
              v: "comfortable",
              name: "Свободно",
              meaning:
                "Сейчас: строки 44 px, числа 32 px — читается через стол.",
            },
            {
              v: "compact",
              name: "Компактно",
              meaning:
                "Строки 36 px, числа 24 px: таблица ошибок и обновлений без прокрутки на 1280×800.",
            },
            {
              v: "dense",
              name: "Плотно",
              meaning:
                "Строки 28 px, числа 18 px, как HWiNFO: максимум данных, мелко издалека.",
            },
          ],
          simple: true,
        },
      ],
      draw: (picks, device) => windowOf(picks, device, "wdensity"),
      checks: (picks) => [
        {
          ok: (DENSITY[picks.wdensity] ?? DENSITY.comfortable).row >= 32,
          text: "Строка не ниже 32 px — цель для мыши по канону окна",
        },
        {
          ok: (DENSITY[picks.wdensity] ?? DENSITY.comfortable).stat >= 24,
          text: "Показание — крупный текст (24 px и больше)",
        },
        {
          ok: (DENSITY[picks.wdensity] ?? DENSITY.comfortable).base >= 14,
          text: "Основной текст не мельче 14 px",
        },
      ],
    },
    {
      id: "palette",
      title: "Палитра",
      devices: DEVICES,
      controls: [
        {
          id: "palette",
          label: "Палитра (тёмная и светлая)",
          options: [
            {
              v: "catppuccin",
              name: "Catppuccin",
              meaning:
                "Сейчас: Mocha и Latte, акцент лавандовый; пастельная, узнаваемая.",
            },
            {
              v: "fluent",
              name: "Windows нейтральная",
              meaning:
                "Серые поверхности Windows 11 и системный синий акцент: окно выглядит «родным».",
            },
            {
              v: "nord",
              name: "Nord",
              meaning:
                "Холодный сине-серый, акцент Frost: спокойная, низкий контраст поверхностей.",
            },
            {
              v: "graphite",
              name: "Графит и янтарь",
              meaning:
                "Почти чёрный графит с янтарным акцентом: приборная, состояния читаются сильнее.",
            },
          ],
          simple: true,
        },
        {
          id: "wtheme",
          label: "Тема при первом запуске",
          options: [
            {
              v: "dark",
              name: "Тёмная",
              meaning: "Сейчас: тёмная по умолчанию, светлая — переключателем.",
            },
            {
              v: "system",
              name: "Как в Windows",
              meaning:
                "Следует системной теме; переключатель окна по-прежнему есть.",
            },
          ],
        },
      ],
      draw: (picks, device) => windowOf(picks, device, "palette"),
      checks: (picks) => contrastRows(picks),
    },
  ],
  styles: "",
};
