// The second stage of the Disks round: the styles of the key block, and the key block of the whole designs.

import { digits, each, gb, NBSP, seen, total } from './facts.mjs';

// The styles of the key block. It stands across the page in one layout and in a side column in the other, so each style
// measures its own width with a container query. The colours are the tokens of the window (crates/vitals-ui/styles)
const variant = (id, name, why, differs, refs, allows) => ({ id, name, why, differs, refs, ...(allows && { allows }) });

export const cards = [
  variant(
    'verdict',
    'Залитый вердикт',
    'Главное на странице видно сразу, как на «Обзоре»: цвет занят только этим блоком.',
    'Весь блок залит кораллом, когда есть что чистить, и зелёным, когда чисто. Фраза, пояснение и тёмная кнопка.',
    ['lime-invoices', 'disk-diag'],
  ),
  variant(
    'screen',
    'Диск до и после',
    'Видно, что изменится: сколько свободно сейчас и сколько станет после очистки.',
    'Точечный экран диска C: каждый квадрат — один процент, зелёные освободятся. Рядом два числа теми же точками.',
    ['system-status', 'daisydisk'],
    [{ rule: 'big-number', part: 'free', ref: null, why: 'точечные цифры вы выбрали для показателей на «Обзоре»' }],
  ),
  variant(
    'parts',
    'Из чего сумма',
    'Понятно, откуда взялась сумма, ещё до чтения списка.',
    'Одна толстая полоса поделена между источниками, под ней их имена. Размеры — в списке рядом.',
    ['daisydisk', 'disk-inspector'],
  ),
  variant(
    'button',
    'Сумма на кнопке',
    'Одна мысль и одно действие: кнопка сама говорит, сколько освободится.',
    'Почти весь блок — большая синяя кнопка с суммой, над ней и под ней по одной тихой строке.',
    ['disk-diag', 'cleaner-one'],
  ),
  variant(
    'receipt',
    'Чек',
    'Счёт проверяется глазами: было свободно, прибавится, станет.',
    'Три строки, как в магазинном чеке: числа по правому краю, пунктир и итог точечными цифрами.',
    ['disk-inspector', 'mono-mosaic'],
  ),
];

const act = ({ act: word, press }, kind = '') =>
  `<button type="button" class="act ${kind}" data-act="${press}" data-value="1">${word}</button>`;

const HEADLINE = {
  can: (sum) => `Можно освободить ${sum}`,
  extra: (sum) => `Лишнего на диске C: ${sum}`,
  ask: (sum) => `Освободить ${sum}?`,
};

// What the block says in its cases: something to clean, nothing ticked, just cleaned, nothing to clean, never scanned
const told = (disk, set) => {
  if (!disk.isScanned) {
    return {
      tone: 'plain',
      title: 'Сначала сканирование',
      say: 'Vitals посмотрит папки и покажет, что можно удалить. Само ничего не удаляется.',
      act: 'Сканировать',
      press: 'scan',
    };
  }
  if (disk.sum > 0) {
    return {
      tone: 'alarm',
      title: HEADLINE[set.headline ?? 'can'](gb(disk.sum)),
      say: disk.picked.every((one) => disk.safe.includes(one))
        ? 'Это кэши и временные файлы. Перед удалением вы увидите список; в Корзину они не попадут.'
        : '<strong>Среди отмеченного есть ваши файлы.</strong> Перед удалением вы увидите список; в Корзину они не попадут.',
      act: set.action ?? 'Очистить',
      press: 'ask',
    };
  }
  if (disk.safe.length > 0) {
    return {
      tone: 'plain',
      title: 'Ничего не отмечено',
      say: 'Отметьте в списках, что удалить: сумма появится здесь.',
      act: 'Отметить безопасное',
      press: 'all',
    };
  }

  return {
    tone: 'calm',
    title: disk.freed > 0 ? `Освобождено ${gb(disk.freed)}` : 'Чистить нечего',
    say: 'Временных файлов и лишних кэшей нет.',
    rest: ` Свободно ${gb(disk.free)} из ${gb(disk.size)}.`,
    act: 'Сканировать снова',
    press: 'scan',
  };
};

// `rest` names the free space, for the styles that do not draw it: one number is never said twice
const words = ({ title, say, rest = '' }) => `<div class="told"><h2>${title}</h2><p>${say}${rest}</p></div>`;
const review = ({ check }) =>
  check.length > 0 ? `<p class="soft">Ещё до ${gb(total(check))} можно найти, если проверить список вручную.</p>` : '';

// The drive as a screen of a hundred squares, a percent each: used, to be freed, free
const SIDE = { count: 100, step: 12, square: 10 };
export const screen = (disk, name = 'Диск C', columns = 20) => {
  const used = Math.round(((disk.size - disk.free) / disk.size) * 100);
  const freed = disk.sum > 0 ? Math.max(1, Math.round((disk.sum / disk.size) * 100)) : 0;
  const share = (index) => (index < used - freed ? 'used' : index < used ? 'freed' : 'free');
  const squares = Array.from({ length: SIDE.count }, (_, index) => {
    const [x, y] = [(index % columns) * SIDE.step, Math.floor(index / columns) * SIDE.step];

    return `<rect data-share="${share(index)}" x="${x}" y="${y}" width="${SIDE.square}" height="${SIDE.square}" rx="2"/>`;
  });

  const long = (count) => count * SIDE.step - (SIDE.step - SIDE.square);

  return `<svg class="dots" viewBox="0 0 ${long(columns)} ${long(SIDE.count / columns)}" role="img" aria-label="${name} занят на ${used}${NBSP}%">${squares.join('')}</svg>`;
};

const reading = (label, value, tone = '') =>
  `<p class="reading ${tone}"><span>${label}</span><b>${digits(value)}</b> <i>ГБ</i></p>`;

const SAFE = 'Сначала покажем список; в Корзину файлы не попадут.';
const dots = (value) => `<em>${digits(value)}</em> ГБ`;
const line = (name, value, kind = '') => `<li class="${kind}"><span>${name}</span><b>${value}</b></li>`;

const CARD = {
  verdict: (disk, text) =>
    `${words(text)}<div class="foot">${act(text)}${
      text.tone === 'alarm' ? `<span>Свободно на C: ${digits(disk.free)} → ${gb(disk.free + disk.sum)}</span>` : ''
    }</div>`,
  screen: (disk, text) =>
    `<div class="lead">${words({ ...text, rest: '' })}${act(text)}</div>
    <div class="drive">${screen(disk)}<p class="soft key">Диск C, квадрат — 1${NBSP}%: серые заняты${
      text.tone === 'alarm' ? ', зелёные освободятся' : ''
    }.</p><div class="readings">${reading('Свободно сейчас', disk.free)}${
      text.tone === 'alarm' ? reading('После очистки', disk.free + disk.sum, 'good') : ''
    }</div></div>`,
  parts: (disk, text) =>
    `${words(text)}${
      text.tone === 'alarm'
        ? `<div class="sum"><div class="split" aria-hidden="true">${each(
            disk.safe,
            ({ size }, index) => `<i data-n="${index}" style="flex-grow:${size}"></i>`,
          )}</div><ul class="legend">${each(
            disk.safe,
            ({ name }, index) => `<li><i data-n="${index}"></i><span>${name}</span></li>`,
          )}</ul></div>`
        : ''
    }<div class="foot">${act(text)}${review(disk)}</div>`,
  button: (disk, text) =>
    text.tone === 'alarm'
      ? `<p class="soft">Кэши и временные файлы на диске C</p>${act({ ...text, act: `Очистить ${gb(disk.sum)}` }, 'big')}
        <p class="soft">${SAFE} Сейчас свободно ${gb(disk.free)}.</p>`
      : `${words(text)}${act(text, text.tone === 'calm' ? '' : 'big')}`,
  receipt: (disk, text) =>
    text.tone === 'alarm'
      ? `<h2>${text.title}</h2><ul class="lines">${line('Свободно сейчас', gb(disk.free))}${line(
          'Кэши и временные файлы',
          `+${NBSP}${gb(disk.sum)}`,
        )}${line('Станет свободно', dots(disk.free + disk.sum), 'total')}</ul>
        <div class="foot">${act(text)}<p class="soft">${SAFE}</p></div>`
      : `<h2>${text.title}</h2><ul class="lines">${line('Свободно сейчас', dots(disk.free), 'only')}</ul>
        <p class="soft">${text.say}</p><div class="foot">${act(text)}</div>`,
};

// The verdict of the recommended design: the drive stands inside it on a dark panel, as the usage does on Overview
const PROOF = {
  dots: (disk) =>
    `<div class="squares">${screen(disk, 'Диск C', 25)}<p class="soft">Серые квадраты заняты${disk.sum > 0 ? ', зелёные освободятся' : ''}.</p></div>`,
  bar: (disk) => {
    const share = (value) => ((value / disk.size) * 100).toFixed(1);

    return `<div class="before" aria-hidden="true"><i data-share="used" style="width:${share(disk.size - disk.free - disk.sum)}%"></i><i data-share="freed" style="width:${share(disk.sum)}%"></i></div>`;
  },
  none: () => '',
};
const panel = (disk, proof) => `<div class="panel">${PROOF[proof](disk)}<div class="readings">
  ${reading('Свободно на C', disk.free)}${disk.sum > 0 ? reading('После очистки', disk.free + disk.sum, 'good') : ''}</div></div>`;
const fused = (disk, text, set) =>
  `<div class="lead">${words({ ...text, rest: '' })}${act(text)}</div>${panel(disk, set.proof ?? 'dots')}`;

export const card = (ctx) => {
  const set = ctx.set ?? {};
  const disk = seen(ctx.data, ctx.ui);
  const text = told(disk, ctx.design ? set : {});
  const inside = ctx.design === 'fused' ? fused(disk, text, set) : CARD[ctx.card](disk, text);

  return `<div class="free" data-tone="${text.tone}"><div class="in ${ctx.card}${ctx.design === 'fused' ? ' fused' : ''}">${inside}</div></div>`;
};

export const styles = `
.free { --ground: light-dark(#e6e6e6, #040404); --alarm: #ff7a5c; --on-alarm: #1a0d08; --calm: #6fdc9c; --on-calm: #0b1a10; --good: light-dark(#1a6b43, #6fdc9c);
  --cell: light-dark(#fff, #151515); --ink: light-dark(#1a1a1a, #fff); --soft: light-dark(#5d5d5d, #c5c5c5);
  --edge: light-dark(#8a8a8a, #7a7a7a); --off: light-dark(#dcdcdc, #333);
  container-type: inline-size; min-width: 0; color: var(--ink); font-family: var(--look-font), 'Segoe UI', sans-serif;
  font-size: var(--look-text); line-height: var(--look-lead); text-align: left; }
.free * { box-sizing: border-box; }
.free :is(h2, p, ul) { margin: 0; padding: 0; list-style: none; }
.free b { font-variant-numeric: tabular-nums; white-space: nowrap; }
.in { display: flex; flex-direction: column; gap: 16px; padding: 20px; border-radius: var(--look-radius);
  background: var(--cell); }
.free h2 { font-size: 24px; font-weight: 700; line-height: 1.15; letter-spacing: -.01em; text-wrap: balance; }
.told { display: grid; gap: 8px; }
.told p { max-width: 60ch; }
.free p { text-wrap: pretty; }
.soft { color: var(--soft); }
.foot { display: flex; flex-wrap: wrap; gap: 8px 16px; align-items: center; }
.foot > * { min-width: 0; }
.act { min-height: 44px; padding: 0 20px; border: 0; border-radius: var(--look-radius-control); background: var(--ink);
  color: var(--cell); font: inherit; font-weight: 700; cursor: pointer; }
.act:hover { text-decoration: underline; }
.act:focus-visible { outline: 2px solid var(--look-accent); outline-offset: 2px; }

[data-tone='alarm'] > .verdict { background: var(--alarm); color: var(--on-alarm); }
[data-tone='alarm'] > .verdict .act { background: var(--on-alarm); color: #fff; }
[data-tone='calm'] > .verdict { background: var(--calm); color: var(--on-calm); }
[data-tone='calm'] > .verdict .act { background: var(--on-calm); color: #fff; }
.verdict .foot { margin-top: 8px; font-weight: 600; }

.lead { display: flex; flex-direction: column; gap: 16px; align-items: flex-start; }
.drive { display: grid; gap: 16px; min-width: 0; }
.dots { display: block; width: 100%; height: auto; stroke: none; }
.dots rect { stroke: none; }
.dots [data-share='used'] { fill: var(--edge); }
.dots [data-share='freed'] { fill: var(--good); }
.dots [data-share='free'] { fill: var(--off); }
.readings { display: flex; flex-wrap: wrap; gap: 8px 32px; }
.reading { line-height: 1.1; }
.reading span { display: block; margin-bottom: 4px; color: var(--soft); line-height: 1.4; }
.reading b { font-family: 'Handjet', var(--look-font); font-size: 48px; font-weight: 600; line-height: .9; }
.reading i { font-style: normal; }
.reading.good :is(b, i) { color: var(--good); }

.sum { display: grid; gap: 12px; }
.split { display: flex; gap: 3px; height: 28px; }
.split i { min-width: 6px; border-radius: 4px; }
.split i:first-child { border-radius: 8px 4px 4px 8px; }
.split i:last-child { border-radius: 4px 8px 8px 4px; }
.parts [data-n='0'] { background: light-dark(#b0391b, #ff7a5c); }
.parts [data-n='1'] { background: light-dark(#cc6045, #c0604a); }
.parts [data-n='3'] { background: light-dark(#eab9ab, #5e352b); }
.parts [data-n='2'] { background: light-dark(#e09a86, #84483a); }
.legend { display: flex; flex-wrap: wrap; gap: 4px 20px; }
.legend li { display: flex; gap: 8px; align-items: center; }
.legend li > i { flex: none; width: 10px; height: 10px; border-radius: 3px; }

.button { align-items: center; text-align: center; }
.act.big { display: flex; align-items: center; justify-content: center; width: 100%; max-width: 480px; min-height: 72px; padding: 12px 20px; background: var(--look-accent); color: var(--look-on-accent);
  font-size: 24px; line-height: 1.15; }

.lines { display: grid; }
.lines li { display: flex; gap: 16px; align-items: baseline; justify-content: space-between; min-height: 32px; padding: 5px 0; }
.lines li > b { font-weight: 500; }
.lines .total { margin-top: 6px; padding-top: 12px; border-top: 2px dashed var(--edge); font-size: 16px; font-weight: 700; }
.lines .total > b { color: var(--good); }
.lines li em { font-family: 'Handjet', var(--look-font); font-size: 40px; font-style: normal; font-weight: 600; line-height: .8; }

.squares { display: grid; gap: 8px; }
.squares .soft { font-size: var(--look-small); }
.panel { display: grid; gap: 14px; min-width: 0; padding: 16px; border-radius: 14px; background: var(--on-alarm); color: #fff;
  --edge: #8f807a; --off: #40332e; --good: #6fdc9c; --soft: #d9cfca; }
[data-tone='calm'] .panel { background: var(--on-calm); --edge: #7d8f84; --off: #26382d; --soft: #cfdad3; }
[data-tone='plain'] .panel { background: var(--ground); color: var(--ink); --edge: light-dark(#8a8a8a, #7a7a7a);
  --off: light-dark(#cfcfcf, #333); --soft: light-dark(#4d4d4d, #c5c5c5); }
.before { display: flex; gap: 3px; height: 28px; border-radius: 8px; overflow: hidden; background: var(--off); }
.before [data-share='used'] { background: var(--edge); }
.before [data-share='freed'] { background: var(--good); }

@container (width >= 620px) {
  .in.verdict.fused { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 360px); gap: 32px; align-items: stretch; padding: 20px 20px 20px 24px; }
  .fused .lead { justify-content: space-between; padding: 4px 0; }
  .free h2 { font-size: var(--look-h1); }
  .in { padding: 24px; }
  .in.screen { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 360px); gap: 32px; align-items: center; }
  .in.verdict { flex-direction: row; gap: 32px; align-items: center; justify-content: space-between; }
  .verdict .foot { flex: none; flex-direction: row-reverse; margin: 0; }
  .act.big { min-height: 88px; font-size: var(--look-h1); }
  .in.receipt { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 360px); gap: 16px 40px; }
  .receipt .lines { grid-row: 1 / span 3; grid-column: 2; }
  .receipt .foot { align-self: end; }
}
`;
