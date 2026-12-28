// The styles of the four whole designs and of the page today. A colour fill means one thing in all of them: this needs
// you, or this is the verdict. The colour of the verdict is a setting, the rest follows the general settings.

const BASE = `
.app, .old { --dark: #1a0d08; --page: var(--look-page); --cell: var(--look-card); --line: var(--look-line);
  --ink: var(--look-text-1); --soft: var(--look-text-2); --state: var(--alarm); --number: var(--look-font);
  --rule: var(--look-rule); --good: light-dark(color-mix(in oklab, var(--calm) 72%, #000), var(--calm)); min-height: 900px; background: var(--page); color: var(--ink); font-family: var(--look-font), 'Segoe UI', sans-serif;
  font-size: var(--look-text); line-height: var(--look-lead); text-align: left; }
[data-device='laptop'] .app, [data-device='laptop'] .old { min-height: 800px; }
.app *, .old * { box-sizing: border-box; }
.app :is(h1, h2, h3, p, ul, ol, figure), .old :is(h1, h2, p, ul) { margin: 0; padding: 0; list-style: none; }
.app button, .old button { font: inherit; color: inherit; cursor: pointer; }
.app { display: flex; flex-direction: column; }
.ico { flex: none; width: var(--look-icon); height: var(--look-icon); fill: none; stroke: currentColor; stroke-width: var(--look-icon-line); stroke-linecap: round;
  stroke-linejoin: round; }
.bar { display: flex; gap: 16px; align-items: center; height: 32px; padding: 0 0 0 16px; font-size: 13px; }
.bar > span { color: var(--soft); }
.bar .win { display: flex; gap: 28px; margin-left: auto; padding-right: 16px; color: inherit; }
.bar .ico { width: 14px; height: 14px; }
.body { display: flex; flex: 1; gap: var(--look-gap); padding: 4px var(--look-pad-page) var(--look-pad-page); }
.main { display: grid; flex: 1; gap: var(--look-gap); min-width: 0; }
.verdict, .readings, .todo, .rest, .t { min-width: 0; }
.verdict { grid-area: verdict; } .readings { grid-area: readings; } .todo { grid-area: todo; } .rest { grid-area: rest; }

.nav { display: flex; flex: none; flex-direction: column; gap: 2px; width: 232px; }
.nav-icons { width: 52px; }
.nav-icons .link > span { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
.link { display: flex; gap: var(--look-gap-parts); align-items: center; min-height: var(--look-row); padding: 0 12px; border: 0;
  border-radius: min(var(--look-radius), var(--look-radius-control), 14px); background: none; text-align: left; white-space: nowrap; }
.link > span { flex: 1; }
.link > b { color: var(--soft); font-family: var(--look-mono); font-weight: 500; font-variant-numeric: tabular-nums; }
.link:hover { background: var(--look-hover-fill); }
.app :is(.link, .pc button, .todo li button):hover { box-shadow: var(--look-hover-ring); transform: var(--look-hover-shift); }
.link.on { background: var(--ink); box-shadow: var(--look-selected-ring); color: var(--page); }
.link[data-tone='warn'] > b:not(.dot) { padding: 1px 8px; border-radius: 9px; background: var(--alarm); color: var(--dark); }
.link .dot { width: 8px; height: 8px; border-radius: 50%; background: var(--line); }
.link .dot[data-tone='warn'] { background: var(--alarm); }
.pc { display: grid; gap: 2px; margin-top: auto; padding: 14px 12px; border-radius: min(var(--look-radius), 14px); background: var(--cell);
  font-size: var(--look-small); }
.pc[hidden] { display: none; }
.pc p { display: flex; justify-content: space-between; }
.pc span { color: var(--soft); }
.pc button { min-height: 36px; text-align: center; margin-top: 8px; padding: 0; border: 1px solid var(--look-line-strong); border-radius: var(--look-radius-control); background: none; }
.pc button:hover { background: var(--look-hover-fill); }
.nav-icons .pc { display: none; }
.nav-icons .link:last-child, .pc[hidden] + .link { margin-top: auto; }

.verdict[data-tone='ok'] { --state: var(--calm); }
.told { display: flex; flex-direction: column; align-items: flex-start; }
.told h1 { font-size: var(--look-h1); font-weight: 700; line-height: 1.1; letter-spacing: -.015em; text-wrap: balance; }
.brow { margin-bottom: 8px !important; font-weight: var(--look-bold); }
.told .say { max-width: 52ch; margin-top: 10px; font-size: calc(var(--look-text) + 1px); }
.acts { display: flex; flex-wrap: wrap; gap: 8px 16px; align-items: center; margin-top: auto; padding-top: 18px; }
.app .act { min-height: 44px; padding: 0 20px; border: 0; border-radius: var(--look-radius-control); background: var(--ink);
  color: var(--page); font-weight: var(--look-bold); }
.app .act:hover { transform: var(--look-hover-shift); }
.app button:active { transform: var(--look-press-shift); opacity: var(--look-press-dim); }
.app button:focus-visible { outline: 2px solid var(--look-accent); outline-offset: 2px; }

.app .plot { display: block; flex: none; width: 100%; height: auto; overflow: visible; stroke: none; }
.app .plot rect { fill: var(--off, var(--line)); stroke: none; }
.app .plot rect.lit { fill: var(--hue, currentColor); }
.app .plot .under { fill: var(--hue, currentColor); stroke: none; opacity: .28; }
.app .plot .line { fill: none; stroke: var(--hue, currentColor); stroke-width: 2; vector-effect: non-scaling-stroke; }
.t { display: flex; flex-direction: column; overflow: hidden; }
.t h3 { display: flex; gap: 8px; align-items: center; font-size: var(--look-text); font-weight: 500; }
.fig { font-variant-numeric: tabular-nums; }
/* What is measured stands in the same place in every tile: the name, then what of it */
.t h3 em { margin-left: 6px; color: var(--soft); font-style: normal; font-weight: 400; }
.t .fig b { font-family: var(--number); font-weight: 700; }
.t .aside { font-size: var(--look-small); }
.t .when { margin-top: auto; color: var(--soft); font-size: var(--look-small); text-align: right; }
.app .t .when + .plot { margin-top: 6px; }
.t .plot { margin-top: auto; }

.todo h2, .rest h2 { font-size: var(--look-h2); font-weight: var(--look-bold); }
.todo li { display: grid; grid-template-columns: 72px minmax(0, 1fr) auto; gap: calc(var(--look-gap-parts) + 2px); align-items: center; padding: 10px 0;
  border-top: 1px solid var(--rule); }
.todo li:first-child { border: 0; }
.todo h3 { font-size: calc(var(--look-text) + 1px); font-weight: var(--look-bold); }
.todo p { color: var(--soft); font-size: var(--look-small); }
.todo li button { min-height: 40px; padding: 0 16px; border: 1px solid var(--look-line-strong); border-radius: var(--look-radius-control);
  background: none; font-weight: 500; }
.todo li button:hover { background: var(--look-hover-fill); }
.gain { font-family: var(--number); font-size: 20px; font-variant-numeric: tabular-nums; white-space: nowrap; }
.fall { display: flex; flex-direction: column; gap: 8px; font-size: var(--look-small); }
.app .fall .plot { flex: 1 1 0; height: 0; min-height: 48px; margin: 0; }
.fall p { display: flex; justify-content: space-between; }
.rest ul { display: grid; }
.rest li { display: flex; gap: var(--look-gap-parts); align-items: center; min-height: 38px; border-top: 1px solid var(--rule); }
.rest li span { flex: 1; }
.rest li b { font-family: var(--look-mono); font-weight: var(--look-bold); }
.rest li .ico { color: var(--look-accent); }
.days figcaption, .wide figcaption { display: flex; flex-wrap: wrap; gap: 2px 12px; justify-content: space-between; }
.days figcaption b, .wide figcaption b { font-weight: 600; }
.days figcaption span, .wide figcaption span, .axis { color: var(--soft); font-size: var(--look-small); }
.days > div { display: grid; grid-template-columns: repeat(30, minmax(0, 1fr)); gap: 3px; margin: 10px 0 12px; }
.days i { height: 18px; border-radius: 3px; background: color-mix(in oklab, var(--good) 62%, var(--cell)); }
.days .hit { background: var(--alarm); }
.wide { display: flex; flex-direction: column; gap: 10px; min-width: 0; }
.plots { display: grid; flex: 1; grid-auto-columns: minmax(0, 1fr); grid-auto-flow: column; gap: var(--look-gap); }
.plots > div { display: flex; flex-direction: column; gap: 8px; min-height: 96px; }
.app .plots .plot { flex: 1 1 0; height: 0; min-height: 60px; border-bottom: 1px solid var(--line); }
.plots span { font-weight: 500; }
.axis { display: flex; justify-content: space-between; }

.proof figcaption, .proof p { display: flex; justify-content: space-between; font-size: var(--look-small); }
.proof .plot { margin: 10px 0 8px; }
.use-bar { display: flex; gap: 2px; height: 28px; margin: 10px 0 12px; }
.use-bar i { background: color-mix(in srgb, var(--dark) var(--part), var(--state)); }
.use-bar i:first-child { border-radius: 8px 0 0 8px; } .use-bar i:last-child { border-radius: 0 8px 8px 0; }
.use [data-id='apps'] { --part: 92%; } .use [data-id='system'] { --part: 68%; } .use [data-id='files'] { --part: 46%; }
.use [data-id='back'] { --part: 0%; } .use [data-id='free'] { --part: 16%; }
.use [data-id='back'] > i, .use-bar [data-id='back'] { background: #fff; }
.use ul { display: grid; grid-template-columns: repeat(auto-fit, minmax(190px, 1fr)); gap: 4px 24px; }
.use li { display: flex; gap: 8px; align-items: center; font-size: var(--look-small); }
.use li i { flex: none; width: 10px; height: 10px; border-radius: 3px; background: color-mix(in srgb, var(--dark) var(--part), var(--state)); }
.use li span { flex: 1; }
.use small { font-size: inherit; }

.wait, .blank { grid-area: 1 / 1 / -1 / -1; }
.wait { display: grid; grid-template-rows: auto 1.4fr 1fr; grid-template-columns: repeat(3, 1fr); gap: var(--look-gap); }
.wait p { grid-column: 1 / -1; color: var(--soft); }
.wait i { border-radius: var(--look-radius); background: var(--cell); }
.wait i:nth-of-type(1) { grid-column: 1 / -1; }
.wait-wave i:nth-of-type(2n) { background: var(--look-fill); }
.wait-line { align-content: start; grid-template-rows: auto 4px; }
.wait-line i:nth-of-type(n + 2) { display: none; }
.blank { display: flex; flex-direction: column; gap: 12px; align-items: flex-start; justify-content: center; padding: 48px;
  border-radius: var(--look-radius); background: var(--cell); }
.blank h1 { font-size: var(--look-h1); line-height: 1.15; }
.blank p { max-width: 56ch; color: var(--soft); }
.blank .plot { max-width: 420px; }
.alert { display: flex; gap: 16px; align-items: center; justify-content: space-between; padding: 8px 8px 8px 16px !important;
  border-radius: min(var(--look-radius), 16px); background: var(--cell); }
.app .alert { grid-area: alert; }
.alert button { min-height: 44px; padding: 0 16px; border: 1px solid var(--look-line-strong); border-radius: 12px; background: none; }
`;

const FILLED = `
/* Two designs where the verdict is a block of its colour */
:is(.d-pixel, .d-blocks) .verdict { --ink: var(--dark); --page: #fff; background: var(--state); color: var(--dark); }
.verdict[data-tone='ok'] { --dark: #0b1a10; }
`;

const PIXEL = `
/* Screens of dots */
.d-pixel { --number: 'Handjet'; }
.d-pixel .main { grid-template: 'alert alert' auto 'verdict verdict' auto 'todo rest' minmax(0, 1fr) 'readings readings' auto / minmax(0, 1.55fr) minmax(0, 1fr); }
.d-pixel .verdict { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 330px); gap: 32px; padding: calc(var(--look-pad-card) + 4px);
  border-radius: var(--look-radius); }
.d-pixel .proof { align-self: stretch; display: flex; flex-direction: column; justify-content: center; padding: 14px 16px; border-radius: 14px;
  background: var(--dark); color: #fff; --off: #ffffff24; --hue: var(--state); }
.d-pixel .proof p { font-size: 16px; font-weight: 600; }
.d-pixel .use { --state: #b9aca6; }
.d-pixel .use [data-id='apps'] { --part: 10%; } .d-pixel .use [data-id='system'] { --part: 34%; } .d-pixel .use [data-id='files'] { --part: 54%; }
.d-pixel .use [data-id='free'] { --part: 76%; }
.d-pixel .use ul { grid-template-columns: 1fr; gap: 2px; }
.d-pixel .use li b { font-size: 16px; }
.d-pixel .readings { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: var(--look-gap); }
.d-pixel .t { padding: calc(var(--look-pad-card) - 2px); border-radius: var(--look-radius); background: var(--cell); }
.d-pixel [data-id='cpu'] { --hue: light-dark(#0f62ac, #6fb9ff); }
.d-pixel [data-id='gpu'] { --hue: light-dark(#6d3fc4, #bd9dff); }
.d-pixel [data-id='memory'] { --hue: light-dark(#a02a74, #ff9bd0); }
.d-pixel [data-id='network'] { --hue: light-dark(#0a6b62, #5cdccb); }
.d-pixel .t h3 { color: var(--ink); }
.d-pixel .t h3 .ico { color: var(--hue); }
.d-pixel .t .fig { margin-top: 6px; color: var(--hue); font-family: 'Handjet'; font-size: 34px; line-height: 1; }
.d-pixel .t .fig b { font-size: calc(76px * var(--digits)); line-height: .9; }
.d-pixel .t .aside { margin: 4px 0 14px; color: var(--soft); }
.app.d-pixel .t .plot:not(.plot-dots) { height: 96px; }
.d-pixel :is(.todo, .rest) { padding: calc(var(--look-pad-card) - 2px) var(--look-pad-card) calc(var(--look-pad-card) - 8px); border-radius: var(--look-radius); background: var(--cell); }
.d-pixel :is(.todo, .rest) { display: flex; flex-direction: column; }
.d-pixel :is(.todo ol, .rest ul) { display: grid; flex: 1; }
.d-pixel .gain { font-family: var(--look-font); font-weight: 600; }
.d-pixel .rest .days { margin-top: 10px; }
.d-pixel .rest li { min-height: 34px; }
`;

const BLOCKS = `
/* Colour blocks */
.d-blocks { --number: 'Unbounded'; }
.d-blocks .main { grid-template: 'alert alert' auto 'verdict readings' minmax(430px, 1fr) 'todo rest' auto / minmax(0, 1.12fr) minmax(0, 1fr); }
.d-blocks .verdict { display: flex; flex-direction: column; gap: 24px; justify-content: space-between; padding: calc(var(--look-pad-card) + 4px);
  border-radius: var(--look-radius); }
.d-blocks .told h1 { font-family: 'Unbounded'; letter-spacing: -.03em; }
.d-blocks .told .say { max-width: 44ch; font-size: 17px; }
.d-blocks .proof { padding-top: 18px; border-top: 2px solid var(--dark); --off: color-mix(in srgb, var(--dark) 16%, transparent); --hue: var(--dark); }
.d-blocks .proof .plot { max-width: 520px; }
.d-blocks .proof figcaption { font-weight: 600; }
.d-blocks .use-bar { height: 72px; }
.d-blocks .use li { min-height: 26px; font-size: var(--look-text); }
.d-blocks .use ul { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 2px 32px; }
.d-blocks .readings { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: var(--look-gap); }
.d-blocks .t { padding: calc(var(--look-pad-card) - 4px) calc(var(--look-pad-card) - 4px) 0; border-radius: var(--look-radius); background: var(--fill); color: #12151b; --hue: #12151b;
  --off: #12151b22; }
.d-blocks [data-id='cpu'] { --fill: light-dark(#9accff, #8fc3f7); }
.d-blocks [data-id='gpu'] { --fill: light-dark(#cfbcff, #c3b0f5); }
.d-blocks [data-id='memory'] { --fill: light-dark(#cfd6e2, #bcc5d4); }
.d-blocks [data-id='network'] { --fill: light-dark(#92dfda, #86d1cc); }
.d-blocks .t h3 em { color: #12151b; }
.d-blocks .t .fig { margin-top: 10px; font-size: 20px; line-height: 1; }
.d-blocks .t .fig b { font-size: calc(48px * var(--digits)); letter-spacing: -.03em; }
.d-blocks .t .when { color: #12151b; }
.d-blocks .use [data-id='free'] > i, .d-blocks .use-bar [data-id='free'] { box-shadow: inset 0 0 0 2px var(--dark); }
.d-blocks .t .aside { margin: 8px 0 14px; }
.app.d-blocks .t .plot:not(.plot-dots) { flex: 1 1 0; height: 0; min-height: 48px; max-height: 120px; }
.d-blocks .t .plot-dots { margin-bottom: 18px; }
.d-blocks .t .plot .lit { opacity: .82; }
.d-blocks :is(.todo, .rest) { padding: calc(var(--look-pad-card) - 4px) var(--look-pad-card) calc(var(--look-pad-card) - 12px); border-radius: var(--look-radius); background: var(--cell); }
.d-blocks .gain { font-size: 17px; }
.d-blocks .rest .days { margin-top: 10px; }
.d-blocks .rest li { min-height: 34px; }
`;

const COCKPIT = `
/* One typeface, graphite, steel blue; the only warm colour is the problem */
.d-cockpit { --number: var(--look-font); --steel: #4a6288; --off: var(--line); --hue: light-dark(#4a6288, #86a3d4);
  --page: color-mix(in oklab, light-dark(#d5d7da, #0b0c0e) 65%, var(--look-page)); --cell: color-mix(in oklab, light-dark(#f2f3f3, #1a1c20) 65%, var(--look-card)); --line: light-dark(#c3c7cc, #33373e); }
.d-cockpit .main { grid-template: 'alert alert' auto 'verdict verdict' auto 'todo readings' minmax(0, 1fr) / minmax(0, 1fr) minmax(0, 1fr); }
.d-cockpit .nav { width: 256px; padding: 8px; border-radius: var(--look-radius); background: var(--cell); }
.d-cockpit .nav-icons { width: 60px; }
.d-cockpit .link { font-size: 13px; }
.d-cockpit .verdict { display: grid; grid-template: minmax(150px, auto) minmax(0, 1fr) / minmax(0, 1.9fr) repeat(4, minmax(0, 1fr)); gap: var(--look-gap); }
.d-cockpit .lead { --dark: #17191d; --state: #dfe7f5; display: flex; flex-direction: column; gap: 20px; justify-content: space-between; grid-row: span 2; padding: calc(var(--look-pad-card) + 4px); border-radius: var(--look-radius); background: var(--steel); color: #fff;
  --ink: #fff; --page: #17191d; }
.d-cockpit .told h1 { font-weight: 400; letter-spacing: -.04em; }
.d-cockpit .told .say { font-size: var(--look-text); }
.d-cockpit .t { position: relative; padding: calc(var(--look-pad-card) - 2px) var(--look-pad-card) 0; border-radius: var(--look-radius); background: var(--cell); }
.d-cockpit .t[data-id='disk'] { grid-column: span 4; }
.d-cockpit .t[data-tone='warn'] { --hue: #1a0d08; background: var(--alarm); color: #1a0d08; --soft: #1a0d08; }
.d-cockpit .t h3 { font-size: 14px; }
.d-cockpit .lead .acts { margin: 0; }
.d-cockpit .use-bar { height: 40px; }
.d-cockpit .use-bar i:first-child, .d-cockpit .use-bar i:last-child { border-radius: 0; }
.d-cockpit .use li i { border-radius: 0; }
.d-cockpit .use ul { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 4px 20px; }
.d-cockpit .use small { display: none; }
.d-cockpit .use [data-id] { --tone: #17191d; }
.d-cockpit .use [data-id='system'] { --tone: #9fb0ce; }
.d-cockpit .use [data-id='files'] { --tone: #c9d4e7; }
.d-cockpit .use [data-id='free'] { --tone: #fff; }
.d-cockpit .use [data-id] > i, .d-cockpit .use-bar i { background: var(--tone); }
.d-cockpit .use [data-id='back'] > i, .d-cockpit .use-bar [data-id='back'] { background: var(--alarm); }
.d-cockpit .t[data-id='disk'] { display: grid; grid-template-columns: auto minmax(0, 1fr); gap: 32px; padding-bottom: 14px; }
.d-cockpit .t[data-id='disk'] .aside { margin-bottom: 0; }
.app.d-cockpit .t .fall .plot:not(.plot-dots) { width: 100%; margin: 0; }
.app.d-cockpit .t .fall .plot-dots { height: auto; min-height: 0; max-height: 64px; margin: 0; }
.d-cockpit .t h3 em { display: block; margin: 0; font-size: 13px; }
.d-cockpit .t[data-id='disk'] h3 em { display: inline; margin-left: 8px; }
.d-cockpit .todo { display: flex; flex-direction: column; }
.d-cockpit .todo ol { display: grid; flex: 1; }
.d-cockpit .t .fig { margin-top: 8px; font-size: 15px; line-height: 1; }
.d-cockpit .t .fig b { font-size: calc(44px * var(--digits)); font-weight: 400; letter-spacing: -.05em; }
.d-cockpit .t .aside { margin: 8px 0 12px; color: var(--soft); }
.app.d-cockpit .t .plot:not(.plot-dots) { flex: 1 1 0; width: calc(100% + 2 * var(--look-pad-card)); max-width: none; height: 0; min-height: 40px; max-height: 110px; margin-inline: calc(-1 * var(--look-pad-card)); }
.app.d-cockpit .t .plot-dots { width: 100%; max-height: 64px; margin: auto 0 14px; }
.d-cockpit :is(.todo, .readings) { padding: var(--look-pad-card) calc(var(--look-pad-card) + 2px); border-radius: var(--look-radius); background: var(--cell); }
.d-cockpit .todo { background: light-dark(#e4e6ea, #2b2f36); }
.d-cockpit .gain { font-weight: 400; }
.d-cockpit .readings { display: flex; grid-area: readings; flex-direction: column; }
.d-cockpit .readings ul { flex: 1; }
.d-cockpit .readings .days { margin-top: 10px; }
.d-cockpit .readings ul { grid-template-columns: repeat(2, minmax(0, 1fr)); column-gap: 24px; }
.d-cockpit .days i { border-radius: 0; }
`;

const BLUE = `
/* One blue in its tones */
.d-deep-blue { --number: 'Sofia Sans Condensed'; --page: color-mix(in oklab, light-dark(#dfe7f5, #0a1226) 80%, var(--look-page)); --cell: color-mix(in oklab, light-dark(#f4f7fd, #131e3a) 80%, var(--look-card));
  --line: light-dark(#c4d1e8, #2a3a60); --ink: light-dark(#0b1a3a, #f0f5ff); --soft: color-mix(in oklab, light-dark(#445578, #aab9db) 70%, var(--look-text-2));
  --hue: light-dark(#2456c9, #8db4ff); --look-line-strong: light-dark(#7f93bb, #5c72a6); --look-fill: light-dark(#cfdbf1, #1f2d52); }
.d-deep-blue .main { grid-template: 'alert alert' auto 'verdict todo' minmax(0, 1fr) 'readings todo' auto / minmax(0, 1fr) 340px; }
.d-deep-blue .link.on { background: light-dark(#2456c9, #2a5bd7); color: #fff; }
.d-deep-blue .verdict { display: flex; flex-direction: column; overflow: hidden; border-radius: var(--look-radius); background: var(--cell); }
.d-deep-blue .lead { display: grid; grid-template-columns: minmax(0, 1fr) 260px; gap: 32px; padding: calc(var(--look-pad-card) + 4px); background: #2350bd; color: #fff; --ink: #fff; --page: #0f2a6b; }
.d-deep-blue .told h1 { font-family: 'Sofia Sans Condensed'; letter-spacing: -.01em; }
.d-deep-blue .fall { --hue: #fff; }
.app.d-deep-blue .fall .plot { border-bottom: 1px solid #ffffff66; }
.d-deep-blue .gauges { display: grid; flex: 1; padding: 6px 24px; }
.d-deep-blue .gauges li { display: grid; grid-template-columns: 232px 108px minmax(0, 1fr) 190px; gap: 18px; align-items: center;
  min-height: 52px; border-top: 1px solid var(--rule); }
.d-deep-blue .gauges li:first-child { border: 0; }
.d-deep-blue .who { display: flex; gap: 10px; align-items: center; font-weight: 500; }
.d-deep-blue .fig { font-family: 'Sofia Sans Condensed'; font-size: calc(38px * var(--digits)); font-weight: 700; line-height: 1; white-space: nowrap; }
.d-deep-blue .fig small { font-size: 18px; font-weight: 400; }
.d-deep-blue .scale { position: relative; height: 14px; border-radius: 4px;
  background: repeating-linear-gradient(90deg, var(--cell) 0 2px, transparent 2px 10%), var(--line); }
.d-deep-blue .scale i { display: block; height: 100%; border-radius: 4px 0 0 4px; background: var(--hue); }
.d-deep-blue .aside { color: var(--soft); font-size: var(--look-small); }
.d-deep-blue li[data-tone='warn'] .scale i { background: var(--alarm); }
.d-deep-blue .gauges [data-tone='warn'] .aside { justify-self: start; padding: 2px 10px; border-radius: 8px; background: var(--alarm); color: var(--dark); }
.d-deep-blue :is(.list, .rest, .readings) { padding: var(--look-pad-card) calc(var(--look-pad-card) + 4px); border-radius: var(--look-radius); background: var(--cell); }
.d-deep-blue .todo { display: flex; flex-direction: column; gap: var(--look-gap); }
.d-deep-blue .list { display: flex; flex: 1; flex-direction: column; background: light-dark(#cbd9f5, #1b2b55); --line: light-dark(#a5bae3, #38508c);
  --soft: light-dark(#33456b, #bccaea); }
.d-deep-blue .todo li { grid-template: 'text gain' auto 'act act' auto / minmax(0, 1fr) auto; gap: 10px 12px; align-content: center; align-items: start; padding: 14px 0; }
.d-deep-blue .todo ol { display: grid; flex: 1; }
.d-deep-blue .todo li div { grid-area: text; }
.d-deep-blue .todo li button { grid-area: act; min-height: 40px; text-align: center; }
.d-deep-blue .gain { grid-area: gain; font-size: 18px; line-height: 1.3; }
.d-deep-blue .todo .rest { grid-area: auto; }
.d-deep-blue .todo .rest li { display: flex; gap: 10px; align-items: center; min-height: 38px; padding: 0; }
.d-deep-blue .rest .days { margin-top: 8px; }
.d-deep-blue .readings { display: flex; flex-direction: column; gap: 18px; }
.app.d-deep-blue .plots .plot { flex: none; height: 56px; min-height: 56px; }
.d-deep-blue .plots > div { min-height: 0; }
`;

const TODAY = `
/* The page today */
.old { --page: light-dark(#f3f3f3, #202020); --cell: light-dark(#fff, #2b2b2b); --ink: light-dark(#1a1a1a, #fff);
  --soft: light-dark(#5d5d5d, #c5c5c5); font-family: 'Golos Text', 'Segoe UI', sans-serif; font-size: 14px; }
.old-body { display: flex; }
.old nav { display: flex; flex: none; flex-direction: column; gap: 4px; width: 232px; padding: 16px 12px; }
.old nav button { display: flex; gap: 12px; align-items: center; min-height: 36px; padding: 0 12px; border: 0; border-radius: 4px;
  background: none; color: var(--soft); white-space: nowrap; }
.old nav .on { background: light-dark(#dbeaf7, #1f3a4d); color: var(--ink); font-weight: 600; }
.old nav button:last-child { margin-top: auto; }
.old-page { display: grid; flex: 1; gap: 24px; align-content: start; min-width: 0; max-width: 1024px; padding: 32px; }
.old header:not(.bar) { display: flex; align-items: center; justify-content: space-between; }
.old header button { min-height: 32px; padding: 0 12px; border: 1px solid #8a8a8a; border-radius: 4px; background: var(--cell); }
.old h1, .old-verdict { font-size: 24px; font-weight: 600; }
.old-verdict { display: flex; gap: 12px; align-items: center; }
.old h2 { margin: 0 0 12px; font-size: 14px; font-weight: 600; }
.old .old-page ul { display: grid; grid-template-columns: repeat(auto-fill, minmax(200px, 1fr)); gap: 12px; margin-bottom: 24px; }
.old .old-page li { display: grid; gap: 8px; justify-items: start; align-content: start; padding: 16px; border-radius: 20px; background: var(--cell); }
.old-head { display: flex; gap: 8px; align-items: center; color: var(--soft); }
.old-value { font-size: 24px; font-weight: 700; }
.old em { padding: 2px 10px; border-radius: 99px; background: light-dark(#dff0df, #2b3a2b); font-size: 12px; font-style: normal; }
.old em[data-tone='warn'] { background: light-dark(#fbeccb, #3d3a1f); }
`;

const NARROW = `
/* A narrow window: one column, the menu is a strip that scrolls */
[data-device='phone'] .app, [data-device='phone'] .old { min-height: 844px; }
[data-device='phone'] .bar .win { display: none; }
:is([data-device='phone'], [data-device='tablet']) .body { flex-direction: column; padding-inline: 12px; }
:is([data-device='phone'], [data-device='tablet']) .app .nav { flex-direction: row; width: auto; overflow-x: auto; scrollbar-width: none; }
:is([data-device='phone'], [data-device='tablet']) .app .link { flex: none; min-height: 44px; }
:is([data-device='phone'], [data-device='tablet']) .app .link:last-child { margin: 0; }
:is([data-device='phone'], [data-device='tablet']) .pc { display: none; }
[data-device='phone'] .app .main { display: flex; flex-direction: column; }
[data-device='phone'] .told h1 { font-size: calc(var(--look-h1) * .64); }
[data-device='phone'] .d-pixel .verdict { grid-template-columns: minmax(0, 1fr); gap: 16px; padding: calc(var(--look-pad-card) - 2px); }
[data-device='phone'] .d-pixel .readings { grid-template-columns: repeat(2, minmax(0, 1fr)); }
[data-device='phone'] :is(.d-pixel, .d-blocks) .t { min-height: 210px; }
[data-device='phone'] .app .t h3 em { display: block; margin: 0; }
[data-device='phone'] .d-blocks .t { padding: calc(var(--look-pad-card) - 8px) calc(var(--look-pad-card) - 8px) 0; }
[data-device='phone'] .d-blocks .t .fig b { font-size: calc(36px * var(--digits)); }
[data-device='phone'] .d-blocks .use ul { grid-template-columns: minmax(0, 1fr); }
[data-device='phone'] .d-cockpit .verdict { grid-template: none / repeat(2, minmax(0, 1fr)); }
[data-device='phone'] .d-cockpit :is(.lead, .t[data-id='disk']) { grid-row: auto; grid-column: 1 / -1; }
[data-device='phone'] .d-cockpit .t { min-height: 180px; }
[data-device='phone'] .d-deep-blue .lead { grid-template-columns: minmax(0, 1fr); }
[data-device='phone'] .d-deep-blue .gauges li { grid-template-columns: minmax(0, 1fr) auto; gap: 8px 12px; padding: 12px 0; }
[data-device='phone'] .d-deep-blue .scale { order: 3; }
[data-device='phone'] .d-deep-blue .gauges .aside { order: 2; grid-column: 1 / -1; }
[data-device='phone'] .d-deep-blue .scale { grid-column: 1 / -1; }
[data-device='phone'] .app:not(.d-deep-blue) .todo li { grid-template-columns: 64px minmax(0, 1fr); }
[data-device='phone'] .app:not(.d-deep-blue) .todo li button { grid-column: 1 / -1; }
[data-device='phone'] .app .todo li button { min-height: 44px; text-align: center; }
[data-device='phone'] .d-cockpit .readings ul { grid-template-columns: minmax(0, 1fr); }

[data-device='phone'] .old-body { flex-direction: column; }
[data-device='phone'] .old nav { width: auto; }
`;

const WINDOW = `
/* The window as it opens, 1280 by 800: the whole page is seen without a scroll */
[data-device='laptop'] .told h1 { font-size: calc(var(--look-h1) * .82); }
[data-device='laptop'] .app .t h3 em { display: block; margin: 0; }
[data-device='laptop'] .app .t .aside { font-size: calc(var(--look-small) - 1px); white-space: nowrap; }
[data-device='laptop'] .app .rest li b, [data-device='laptop'] .app .use li { white-space: nowrap; }
[data-device='laptop'] .d-pixel .verdict { padding: calc(var(--look-pad-card) - 2px) var(--look-pad-card); }
[data-device='laptop'] .d-pixel .proof { padding: 10px 14px; }
[data-device='laptop'] .d-pixel .t { padding: calc(var(--look-pad-card) - 6px) calc(var(--look-pad-card) - 4px); }
[data-device='laptop'] .d-pixel .t .fig b { font-size: calc(60px * var(--digits)); }
[data-device='laptop'] .d-pixel .t .aside { margin-bottom: 4px; }
[data-device='laptop'] .d-pixel .t .when { margin-top: -16px; }
[data-device='laptop'] .app.d-pixel .t .plot:not(.plot-dots) { height: 64px; }
[data-device='laptop'] .d-pixel :is(.todo, .rest) { padding: calc(var(--look-pad-card) - 6px) calc(var(--look-pad-card) - 2px) calc(var(--look-pad-card) - 12px); }
[data-device='laptop'] .d-pixel .todo li { padding: 6px 0; }
[data-device='laptop'] .d-pixel .rest li { min-height: 32px; }
[data-device='laptop'] .d-blocks .main { grid-template-rows: auto minmax(0, 1fr) auto; }
[data-device='laptop'] .d-blocks .verdict { gap: 14px; padding: calc(var(--look-pad-card) - 4px) var(--look-pad-card); }
[data-device='laptop'] .d-blocks .told .say { font-size: 16px; }
[data-device='laptop'] .d-blocks .use-bar { height: 40px; }
[data-device='laptop'] .d-blocks .t { padding: calc(var(--look-pad-card) - 8px) calc(var(--look-pad-card) - 8px) 0; }
[data-device='laptop'] .d-blocks :is(.todo, .rest) { padding: calc(var(--look-pad-card) - 10px) calc(var(--look-pad-card) - 4px) calc(var(--look-pad-card) - 16px); }
[data-device='laptop'] .d-blocks .todo li { padding: 8px 0; }
[data-device='laptop'] .d-blocks .rest li { min-height: 31px; }
[data-device='laptop'] .d-cockpit .lead { gap: 12px; padding: var(--look-pad-card); }
[data-device='laptop'] .d-cockpit .use-bar { height: 32px; }
[data-device='laptop'] .d-cockpit .t .fine { width: 6px; height: 6px; margin-right: 4px; }
[data-device='laptop'] .app.d-cockpit .t .aside { letter-spacing: -.03em; }
[data-device='laptop'] .d-cockpit .use li { font-size: 12px; }
[data-device='laptop'] .d-cockpit .use ul { gap: 2px 12px; }
[data-device='laptop'] .d-cockpit .readings li { gap: 8px; min-height: 32px; font-size: 13px; }
[data-device='laptop'] .d-cockpit .verdict { grid-template-rows: 130px minmax(0, 1fr); }
[data-device='laptop'] .d-deep-blue .lead { grid-template-columns: minmax(0, 1fr) 200px; gap: 20px; padding: calc(var(--look-pad-card) - 2px) var(--look-pad-card); }
[data-device='laptop'] .d-deep-blue .gauges { padding: 2px 20px; }
[data-device='laptop'] .d-deep-blue .gauges li { grid-template-columns: 200px 88px minmax(0, 1fr) auto; gap: 14px; min-height: 46px; }
[data-device='laptop'] .d-deep-blue .gauges .aside { min-width: 128px; }
[data-device='laptop'] .d-deep-blue :is(.list, .rest, .readings) { padding: calc(var(--look-pad-card) - 6px) var(--look-pad-card); }
[data-device='laptop'] .d-deep-blue .todo li { padding: 8px 0; }
[data-device='laptop'] .d-deep-blue .todo .rest li { min-height: 32px; }
[data-device='laptop'] .app.d-deep-blue .plots .plot { height: 40px; min-height: 40px; }
`;

const GENERAL = `
/* The general settings that belong to every card and to how the page comes in */
.app :is(.verdict, .t, .todo, .rest, .readings.rest, .pc, .list) { box-shadow: inset 0 0 0 1px var(--look-border), var(--look-shadow); }
.app.d-cockpit .verdict, .app.d-deep-blue .todo { box-shadow: none; }
.app :is(.link, button) { transition: background var(--look-time) var(--look-ease), box-shadow var(--look-time) var(--look-ease),
  transform var(--look-time) var(--look-ease), opacity var(--look-time) var(--look-ease); }
.app .main > * { animation: var(--look-enter) var(--look-time) var(--look-ease) both; }
.app :is(.todo, .rest) li { animation: var(--look-enter-row) var(--look-time) var(--look-ease) both; }
/* What is well has its colour on every page: a dot by the words, the days with no crash */
.fine { display: inline-block; width: 8px; height: 8px; margin-right: 7px; border-radius: 50%; background: var(--good); }
.d-blocks .t .fine { background: var(--calm); box-shadow: 0 0 0 3px #12151b; margin: 0 9px 0 3px; }
`;

export const sheet = [BASE, FILLED, PIXEL, BLOCKS, COCKPIT, BLUE, TODAY, GENERAL, WINDOW, NARROW].join('\n');
