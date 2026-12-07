// The screen pack of the Vitals panel for the kit settings page: the window frame and the readout cards, each with the
// variants the tokens of crates/vitals-ui/tokens/base.tokens.json can take. The colours are the Mocha palette of the
// panel; a pick here changes nothing until the owner applies it through a plan.

const C = {
  bg: "#1e1e2e",
  surface: "#181825",
  border: "#45475a",
  text: "#cdd6f4",
  muted: "#a6adc8",
  accent: "#b4befe",
  accentSoft: "#36384f",
  ok: "#a6e3a1",
  warn: "#f9e2af",
  danger: "#f38ba8",
};

const NAV = [
  "Errors and crashes",
  "Disks and cleanup",
  "Runners and Docker",
  "Sensors",
  "Startup",
  "Updates",
  "Network",
];

const SIDEBAR = { narrow: 200, regular: 240, wide: 280 };
const CONTENT = { reading: 960, wide: 1200, full: null };
const RADIUS = { sm: 8, md: 12 };
const STAT = { title: 24, display: 32 };

// The frame of the window at its default size and at its minimum, as tauri.conf.json sets them
const frames = [
  { id: "window", name: "Window 1280×800", width: 1280, height: 800 },
  { id: "minimum", name: "Minimum 720×520", width: 720, height: 520 },
];

const sidebarOf = (picks) => SIDEBAR[picks.sidebar] ?? SIDEBAR.regular;

const nav = (width) =>
  `<aside class="vx-side" style="width:${width}px"><div class="vx-brand"><i></i>Vitals</div><ul>${NAV.map(
    (name, i) => `<li class="${i === 3 ? "on" : ""}">${name}</li>`,
  ).join("")}</ul></aside>`;

const card = (picks, label, value, tone) =>
  `<div class="vx-card" style="border-radius:${RADIUS[picks.radius] ?? RADIUS.md}px"><span>${label}</span><b style="font-size:${
    STAT[picks.stat] ?? STAT.display
  }px;color:${tone}">${value}</b></div>`;

const cards = (picks) =>
  [
    card(picks, "CPU", "61 °C", C.ok),
    card(picks, "GPU", "74 °C", C.warn),
    card(picks, "NVMe", "48 °C", C.ok),
    card(picks, "Fan", "1 240 rpm", C.text),
  ].join("");

const page = (picks, device) => {
  const side = device === "minimum" ? 200 : sidebarOf(picks);
  const content = CONTENT[picks.content] ?? null;
  const max = content === null ? "none" : `${content}px`;

  return `<div class="vx">${nav(side)}<main><div class="vx-content" style="max-width:${max}"><h1>Sensors</h1><div class="vx-grid">${cards(
    picks,
  )}</div><div class="vx-chart"></div></div></main></div>`;
};

export const pack = {
  format: 2,
  id: "vitals-panel",
  frames,
  screens: [
    {
      id: "frame",
      title: "Window frame",
      devices: ["window", "minimum"],
      controls: [
        {
          id: "sidebar",
          label: "Sidebar width (token sidebar-width)",
          options: [
            {
              v: "narrow",
              name: "200 px",
              meaning: "More room for the charts; the longest label wraps.",
            },
            {
              v: "regular",
              name: "240 px",
              meaning: "Now: every label fits on one line.",
            },
            {
              v: "wide",
              name: "280 px",
              meaning:
                "Room for a count beside each label; the content narrows.",
            },
          ],
          simple: true,
        },
        {
          id: "content",
          label: "Content width (token content-width)",
          options: [
            {
              v: "reading",
              name: "960 px",
              meaning: "Now: lines stay short, empty space at 1280 and above.",
            },
            {
              v: "wide",
              name: "1200 px",
              meaning: "Tables of errors and updates show more columns.",
            },
            {
              v: "full",
              name: "Whole window",
              meaning: "Charts use all the width; text lines get long.",
            },
          ],
        },
      ],
      draw: (picks, device) => page(picks, device),
      checks: (picks) => [
        {
          ok: picks.sidebar !== "narrow",
          text: "The longest navigation label fits on one line",
        },
        {
          ok: picks.content !== "full",
          text: "Text lines stay under about 100 characters",
        },
      ],
    },
    {
      id: "readouts",
      title: "Readout cards",
      devices: ["window", "minimum"],
      controls: [
        {
          id: "radius",
          label: "Card corner (token radius)",
          options: [
            {
              v: "sm",
              name: "8 px",
              meaning: "Tighter, closer to the Windows 11 controls.",
            },
            {
              v: "md",
              name: "12 px",
              meaning:
                "Now: softer cards, as in the Settings app of Windows 11.",
            },
          ],
          simple: true,
        },
        {
          id: "stat",
          label: "Size of the reading (font-size.stat)",
          options: [
            {
              v: "title",
              name: "24 px",
              meaning: "More cards fit in a row at the minimum window.",
            },
            {
              v: "display",
              name: "32 px",
              meaning: "Now: the number reads from across the desk.",
            },
          ],
        },
      ],
      draw: (picks, device) => page(picks, device),
      checks: (picks) => [
        {
          ok: (RADIUS[picks.radius] ?? 12) % 4 === 0,
          text: "The corner is on the 4 px radius scale",
        },
        {
          ok: (STAT[picks.stat] ?? 32) >= 24,
          text: "The reading counts as large text (3:1 is enough)",
        },
      ],
    },
  ],
  styles: `.vx{display:flex;height:100%;background:${C.bg};color:${C.text};font:16px/1.5 'Segoe UI',system-ui,sans-serif}
.vx-side{flex:none;padding:24px 16px;background:${C.surface};border-right:1px solid ${C.border}}
.vx-brand{display:flex;gap:12px;align-items:center;font-weight:700;margin-bottom:24px}
.vx-brand i{width:24px;height:24px;border-radius:8px;background:${C.accent}}
.vx-side ul{list-style:none;margin:0;padding:0;display:flex;flex-direction:column;gap:4px}
.vx-side li{padding:8px 12px;border-radius:8px;color:${C.muted};font-size:14px}
.vx-side li.on{background:${C.accentSoft};color:${C.accent}}
.vx main{flex:1;overflow:hidden;padding:24px}
.vx-content{margin:0 auto}
.vx h1{font-size:24px;line-height:32px;margin:0 0 16px}
.vx-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(160px,1fr));gap:16px}
.vx-card{display:flex;flex-direction:column;gap:4px;padding:16px;background:${C.surface};border:1px solid ${C.border}}
.vx-card span{font-size:12px;color:${C.muted}}
.vx-card b{line-height:1.25}
.vx-chart{height:240px;margin-top:16px;border:1px solid ${C.border};border-radius:12px;background:linear-gradient(180deg,${C.accentSoft},${C.surface})}`,
};
