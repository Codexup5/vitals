// The styles of the whole designs of the Disks page. The colour fill belongs to the verdict; a folder has a soft ground
// and its word, so that nothing competes with the key block.

export const sheet = `
.app { --cell: var(--look-card); --ink: var(--look-text-1); --soft: var(--look-text-2); --line: var(--look-line);
  --good: light-dark(#1a6b43, #6fdc9c); --good-soft: light-dark(#d3e8dd, #1f3a2b); --warn: light-dark(#a03316, #ff8f74);
  --warn-soft: light-dark(#f8dcd3, #43271f); --keep: light-dark(#e6e6e6, #2b2b2b); --edge: light-dark(#8a8a8a, #7a7a7a);
  --off: light-dark(#dcdcdc, #333); position: relative; display: flex; flex-direction: column; min-height: 900px;
  background: var(--look-page); color: var(--ink); font-family: var(--look-font), 'Segoe UI', sans-serif;
  font-size: var(--look-text); line-height: var(--look-lead); text-align: left; }
.app * { box-sizing: border-box; }
.app :is(h1, h2, h3, p, ul) { margin: 0; padding: 0; list-style: none; }
:where(.app) :where(button) { font: inherit; color: inherit; cursor: pointer; }
.app b { font-variant-numeric: tabular-nums; }
.app button:focus-visible { outline: 2px solid var(--look-accent); outline-offset: 2px; }
.app button:active { transform: var(--look-press-shift); opacity: var(--look-press-dim); }
.ico { flex: none; width: var(--look-icon); height: var(--look-icon); fill: none; stroke: currentColor;
  stroke-width: var(--look-icon-line); stroke-linecap: round; stroke-linejoin: round; }
.bar { display: flex; gap: 16px; align-items: center; height: 32px; padding: 0 16px; font-size: 13px; }
.bar > span { color: var(--soft); }
.bar .win { display: flex; gap: 28px; margin-left: auto; }
.bar .ico { width: 14px; height: 14px; }
.body { display: flex; flex: 1; gap: var(--look-gap); padding: 4px var(--look-pad-page) var(--look-pad-page); }
.nav { display: flex; flex: none; flex-direction: column; gap: 2px; width: 232px; }
.link { display: flex; gap: 12px; align-items: center; min-height: 40px; padding: 0 12px; border: 0; border-radius: 14px;
  background: none; text-align: left; white-space: nowrap; }
.link > span { flex: 1; }
.link > b { color: var(--soft); font-weight: 500; }
.link:hover { background: var(--look-hover-fill); }
.link:last-child { margin-top: auto; }
.link.here { background: var(--ink); color: var(--look-page); }
.link.here > b { color: inherit; }
.main { flex: 1; min-width: 0; container: main / inline-size; }

.head { display: flex; flex-wrap: wrap; gap: 4px 16px; align-items: center; min-height: 44px; margin-bottom: 8px; padding-left: 4px; }
.head h1 { margin-right: auto; font-size: 20px; font-weight: 700; line-height: 1.3; }
.hint { color: var(--soft); font-size: var(--look-small); }
.quiet { min-height: 36px; padding: 0 16px; border: 1px solid var(--look-line-strong); border-radius: var(--look-radius-control); background: none;
  font-weight: 500; }
.quiet:hover { background: var(--look-hover-fill); box-shadow: var(--look-hover-ring); }
.free .act { min-width: 120px; text-align: center; }

.zones, .z { display: grid; gap: var(--look-gap); min-width: 0; }
.zones, .z { align-content: start; grid-template-columns: minmax(0, 1fr); }
.p { min-width: 0; }
.p:not(.p-free) { padding: calc(var(--look-pad-card) - 4px) var(--look-pad-card); border: 1px solid var(--look-border);
  border-radius: var(--look-radius); background: var(--cell); box-shadow: var(--look-shadow); }
.p > header { display: flex; flex-wrap: wrap; gap: 2px 16px; align-items: baseline; justify-content: space-between; margin-bottom: 4px; }
.p:not(.p-free) h2 { font-size: var(--look-h2); font-weight: var(--look-bold); line-height: 1.4; }
.p > header > span { color: var(--soft); font-size: var(--look-small); }
.p > .quiet { margin-top: 12px; }

.list li { display: grid; grid-template-columns: auto minmax(0, 1fr); align-items: center; border-top: 1px solid var(--look-rule); }
.list li:first-child { border-top: 0; }
.tick { display: grid; place-content: center; width: 36px; min-height: var(--look-row); margin-left: -8px; padding: 0; border: 0; background: none; }
.tick i { display: grid; place-content: center; width: 20px; height: 20px; border: 2px solid var(--edge); border-radius: 6px; }
.tick[aria-checked='true'] i { border-color: var(--look-accent); background: var(--look-accent); color: var(--look-on-accent); }
.tick .ico { width: 14px; height: 14px; stroke-width: 3.5; }
.line { display: flex; gap: 12px; align-items: center; min-width: 0; min-height: var(--look-row); padding: 4px 0; border: 0; background: none; text-align: left; }
.line .name { flex: 1; min-width: 0; }
.line:hover .name { text-decoration: underline; text-underline-offset: 3px; }
.line small { display: block; color: var(--soft); font-size: var(--look-small); overflow-wrap: anywhere; }
.line > b { font-weight: 600; white-space: nowrap; }
.line > .ico { width: 16px; height: 16px; color: var(--soft); }
.line[aria-expanded='true'] > .ico { rotate: 180deg; }
.more { display: grid; grid-column: 2; gap: 6px; justify-items: start; padding: 0 0 12px; }
.more .path { color: var(--soft); font-size: var(--look-small); overflow-wrap: anywhere; }
.pill { display: inline-block; padding: 1px 8px; border-radius: 10px; background: var(--keep); font-size: 12px; font-style: normal; font-weight: 500; white-space: nowrap; }
.pill.good, .pill[data-tone='safe'] { background: var(--good-soft); color: var(--good); }
.pill[data-tone='check'] { background: var(--warn-soft); color: var(--warn); }

[data-tone='safe'] { --tone: var(--good); --ground: var(--good-soft); }
[data-tone='check'] { --tone: var(--warn); --ground: var(--warn-soft); }
[data-tone='keep'] { --tone: var(--edge); --ground: var(--keep); }
[data-tone='code'] { --tone: light-dark(#2f7d3a, #8fd694); --ground: light-dark(#dcefdd, #24382a); }
[data-tone='files'] { --tone: light-dark(#1f6fb5, #6cb8ff); --ground: light-dark(#d9e9f8, #1d3245); }
[data-tone='tools'] { --tone: light-dark(#7a4fc0, #c4a5ff); --ground: light-dark(#e8dff8, #322a44); }
[data-tone='caches'] { --tone: light-dark(#b35a1c, #ffb27a); --ground: light-dark(#fae3d1, #43301f); }
.swatch { display: inline-block; width: 10px; height: 10px; margin-right: 8px; border-radius: 3px; background: var(--tone); }
:is(.d-before-after, .d-side-screen) .free[data-tone='alarm'] > .in { box-shadow: inset 0 0 0 2px var(--alarm); }
.keys { display: flex; flex-wrap: wrap; gap: 2px 14px; color: var(--soft); font-size: var(--look-small); }
.keys li { display: flex; gap: 6px; align-items: center; }
.keys i { width: 10px; height: 10px; border-radius: 3px; background: var(--tone); }
.tiles { position: relative; height: var(--map-height, 300px); margin: 12px -2px; }
.tile { position: absolute; container: tile / size; padding: 0; border: 2px solid var(--cell); border-radius: 12px; background: var(--ground); text-align: left; }
.tile span { position: absolute; inset: 0; display: flex; flex-direction: column; padding: 8px 10px; overflow: hidden; line-height: 1.3; }
.tile b { font-weight: 600; overflow-wrap: break-word; }
.tile i { color: var(--soft); font-size: var(--look-small); font-style: normal; white-space: nowrap; }
.tile::after { position: absolute; right: 10px; bottom: 10px; width: 10px; height: 10px; border-radius: 3px; background: var(--tone); content: ''; }
.tile:hover { filter: brightness(1.12); }
.tile[aria-pressed='true'] { box-shadow: inset 0 0 0 2px var(--ink); }
.bars { display: grid; margin: 8px 0 12px; }
.bar-row { display: grid; grid-template-columns: minmax(96px, 150px) minmax(0, 1fr) 72px; gap: 12px; align-items: center; width: 100%; min-height: 36px;
  padding: 0 8px; border: 0; border-radius: 10px; background: none; text-align: left; }
.bar-row:hover { background: var(--look-hover-fill); }
.bar-row[aria-pressed='true'] { background: var(--keep); }
.bar-row i { display: block; }
.bar-row u { display: block; height: 12px; border-radius: 4px; background: var(--tone); }
.bar-row > b { font-weight: 600; text-align: right; white-space: nowrap; }
.about { display: grid; gap: 4px; padding: 12px 14px; border-radius: 14px; background: var(--look-fill); }
.about p:first-child { display: flex; flex-wrap: wrap; gap: 4px 10px; align-items: center; }

.vols { display: grid; gap: 16px; padding-top: 8px; }
.vols li { display: grid; gap: 6px; align-content: start; min-width: 0; }
.vols p:first-child { display: flex; flex-wrap: wrap; gap: 0 12px; justify-content: space-between; }
.vols b { font-weight: 600; }
.vols-dots { grid-template-columns: repeat(3, minmax(0, 1fr)); }
.fill { display: block; height: 14px; border-radius: 5px; overflow: hidden; background: var(--off); }
.fill u { display: block; height: 100%; background: var(--edge); }
.free .dots { max-width: 360px; }
.vols .dots { max-width: 170px; }
.ring { width: 56px; height: 56px; fill: none; stroke: var(--off); stroke-width: 6; }
.ring .arc { stroke: var(--look-accent); transform: rotate(-90deg); transform-origin: center; }
.vols-rings li { grid-template-columns: auto minmax(0, 1fr); gap: 0 14px; align-items: center; }
.vols-rings .ring { grid-row: 1 / span 2; grid-column: 1; }
.vols-rings p { grid-column: 2; }
.disks li { display: grid; gap: 2px; padding: 9px 0; border-top: 1px solid var(--look-rule); }
.disks li:first-child { border-top: 0; }
.disks li > p:first-child, .disks .one { display: flex; gap: 12px; align-items: center; justify-content: space-between; }
.disks b { font-weight: 600; }
.scroll { overflow-x: auto; }
table { width: 100%; border-collapse: collapse; font-variant-numeric: tabular-nums; }
th { color: var(--soft); font-size: var(--look-small); font-weight: 500; }
th, td { padding: 8px 10px 8px 0; text-align: right; white-space: nowrap; }
:is(th, td):nth-child(-n + 2) { text-align: left; }
.soon { display: grid; min-height: 120px; place-content: center; text-align: center; }

.veil { position: absolute; inset: 0; display: grid; place-content: start center; padding: 180px 16px 16px; background: #000000a6; }
.ask { display: grid; gap: 14px; width: min(420px, 100%); padding: 24px; border-radius: var(--look-radius); background: var(--cell); }
.ask h2 { font-size: 24px; font-weight: 700; line-height: 1.2; }
.ask li { display: flex; gap: 16px; justify-content: space-between; min-height: 30px; }
.ask .all { margin-top: 6px; padding-top: 6px; border-top: 1px solid var(--look-line-strong); font-weight: 700; }
.ask .foot { display: flex; gap: 8px; }
.ask :is(.quiet, .danger) { min-height: 44px; }
.danger { padding: 0 20px; border: 0; border-radius: var(--look-radius-control); background: light-dark(#a3123f, #ff5f6d); color: light-dark(#fff, #000); font-weight: 700; }
.alert { display: flex; flex-wrap: wrap; gap: 8px 16px; align-items: center; justify-content: space-between; padding: 8px 8px 8px 16px !important;
  border-radius: 16px; background: var(--cell); }
.app .alert { margin-bottom: var(--look-gap); }
.wait { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: var(--look-gap); }
.wait p, .wait i:nth-of-type(1) { grid-column: 1 / -1; }
.wait i { height: 200px; border-radius: var(--look-radius); background: var(--cell); }
.wait-wave i:nth-of-type(2n) { background: var(--look-fill); }
.wait-line i { height: 4px; }
.wait-line i:nth-of-type(n + 2) { display: none; }

@container main (width >= 720px) {
  .l-fused .zones { grid-template-columns: minmax(0, 1fr) minmax(0, 1.1fr); }
  .l-fused .zones > :is(.z-top, .z-foot, .z-soon) { grid-column: 1 / -1; }
  .z-foot, .z-pair { grid-template-columns: repeat(2, minmax(0, 1fr)); align-content: stretch; }
  .l-fused .z-foot { grid-template-columns: minmax(0, 1fr) minmax(0, 1.1fr); }
  .l-fused .z-left { grid-template-rows: auto 1fr; align-content: stretch; }
  .l-fused .answered .z-left { grid-template-rows: 1fr; }
  .answered .z-pair { grid-template-columns: minmax(0, 1fr); }
  .l-strip .tiles { height: calc(var(--map-height, 300px) * 0.75); }
  .l-side .answered { grid-template-columns: minmax(0, 1fr) minmax(0, 1.55fr); }
  .l-side .answered .z-right { order: -1; }
  .l-fused .z-right { align-content: stretch; }
  .l-fused .p-map { display: flex; flex-direction: column; }
  .l-fused .tiles { flex: 1 0 var(--map-height, 300px); }
  .l-side .zones { grid-template-columns: minmax(0, 1.55fr) minmax(0, 1fr); }
  }
@container tile (width < 84px) or (height < 48px) { .tile span { padding: 4px 6px; font-size: 12px; } .tile i { font-size: 12px; } }

.d-now .main { display: grid; gap: 24px; align-content: start; }
.d-now small { color: var(--soft); font-size: 12px; }
.old-top { display: grid; gap: 8px; padding-bottom: 20px; border-bottom: 1px solid var(--look-line-strong); }
.old-top h1 { font-size: 24px; line-height: 1.33; }
.old-top p { display: flex; gap: 12px; align-items: center; }
.d-now .main button:not(.tile) { min-height: 32px; padding: 0 16px; border: 0; border-radius: 22px; background: var(--keep); font-weight: 500; }
.d-now .main .old-top button { background: var(--look-accent); color: var(--look-on-accent); }
.old-kpi { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(240px, 100%), 1fr)); gap: 12px; }
.old-kpi li, .old-rings li, .old-card { display: grid; gap: 4px; align-content: start; padding: 16px; border-radius: 20px; background: var(--cell); }
.old-kpi b { font-size: 24px; line-height: 1.33; }
.d-now h2 { margin-bottom: 12px; font-size: 14px; font-weight: 600; }
.old-rings { display: grid; grid-template-columns: repeat(auto-fill, minmax(200px, 1fr)); gap: 12px; }
.old-rings li { justify-items: center; }
.d-now .ring { width: 96px; height: 96px; }
.old-pair { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(320px, 100%), 1fr)); gap: 16px; }
.old-card header, .old-card li p { display: flex; gap: 12px; justify-content: space-between; }
.old-card h3 { font-size: 14px; }
.old-card ul { display: grid; gap: 12px; }
.old-card li { display: grid; gap: 4px; justify-items: start; padding-top: 12px; border-top: 1px solid var(--look-line-strong); }
.old-card li p { width: 100%; }
.box { display: inline-block; width: 18px; height: 18px; margin-right: 8px; border: 1px solid var(--edge); border-radius: 4px; vertical-align: -4px; }
.old-clean { justify-items: start; }
.old-clean p { display: flex; gap: 8px; }

@container main (width < 720px) { .l-side .z-right { display: contents; } .l-side .p-free { order: -1; } }
[data-device='laptop'] .app { min-height: 800px; }
:is([data-device='phone'], [data-device='tablet']) .nav { display: none; }
[data-device='phone'] :is(.tick, .line, .quiet, .bar-row, .danger, .main button:not(.tile)) { min-height: 44px; }
[data-device='phone'] .tick { width: 44px; margin-left: -12px; }
[data-device='phone'] .p > header { margin-bottom: 8px; }
[data-device='phone'] .tiles { height: 420px; }
[data-device='phone'] .bar-row { grid-template-columns: minmax(0, 1fr) auto; gap: 4px 12px; padding: 8px; }
[data-device='phone'] .bar-row i { grid-row: 2; grid-column: 1 / -1; }
[data-device='phone'] .head h1 { width: 100%; }
[data-device='phone'] .head .hint { margin-right: auto; }
`;
