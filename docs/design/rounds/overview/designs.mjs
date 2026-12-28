// The third stage of the Overview round: four whole designs of the page and the page today. The owner took two styles,
// "the colour speaks" and "the instruments", and asked for one idea of colour and type, no yellow, a small chart,
// readings that stand out and say what they are, and less empty space.

import { drawStyle } from './cards.mjs';
import { ICONS, crashes, readings, sections, todo, usage } from './facts.mjs';

const block = (part, weight = 1) => ({ part, weight });
const row = (...members) => ({ row: members });
const column = (...members) => ({ column: members });
const leave = (rule, part, ref, why) => ({ rule, part, ref, why });

export const designs = [
  {
    id: 'pixel',
    name: 'Точечные экраны',
    why: 'Вы просили, чтобы температура, память и отклик выделялись: у каждого свой цвет и свой маленький экран.',
    differs: 'Чёрный фон, цифры и графики из точек. Залит цветом только вердикт, графики мелкие, внутри плиток.',
    best: true,
    sketch: 'verdict-lead',
    card: 'signal',
    refs: ['pixel-widgets'],
    layout: 'pixel',
    tree: [row(block('nav'), column(block('verdict', 3), row(block('todo', 2), block('sections')), block('readings')))],
    look: { mono: 'same', rctl: 22, row: 40, icons: 18, h2: 16, lead: 1.4, font: 'Onest', ground: 'deep', radius: 20, gap: 12, pad: 16, padc: 20, h1: 42, text: 14 },
    allows: [
      leave('equal-cards', 'readings', 'pixel-widgets', 'виджеты одного размера, отличаются цветом и рисунком'),
      leave('coloured-text', 'readings', 'pixel-widgets', 'цифра одного цвета со своим экраном'),
      leave('big-number', 'readings', 'pixel-widgets', 'владелец просил, чтобы показатели выделялись'),
    ],
  },
  {
    id: 'blocks',
    name: 'Цветные блоки',
    why: 'Вам понравилось, что цвет говорит сам, но было скучно: здесь цвет получил каждый показатель.',
    differs: 'Вердикт и показатели стоят рядом крупными цветными блоками. В вердикте видно, чем занят диск.',
    sketch: 'verdict-lead',
    card: 'signal',
    refs: ['pixel-widgets', 'mono-mosaic'],
    layout: 'blocks',
    tree: [row(block('nav'), column(row(block('verdict', 3), block('readings')), row(block('todo', 2), block('sections'))))],
    look: { mono: 'same', rctl: 22, row: 40, icons: 18, h2: 16, lead: 1.4, font: 'Golos Text', ground: 'deep', radius: 28, gap: 12, pad: 16, padc: 24, h1: 40, text: 14 },
    allows: [
      leave('equal-cards', 'readings', 'pixel-widgets', 'цветные блоки одного размера, как на картинке'),
      leave('big-number', 'readings', 'pixel-widgets', 'владелец просил, чтобы показатели выделялись'),
    ],
  },
  {
    id: 'cockpit',
    name: 'Кокпит',
    why: 'Приборная панель без пустот: видно, чем занят диск, а график доходит до края плитки.',
    differs: 'Один моноширинный шрифт на всю страницу, графит и стальной синий. Красным горит только проблема.',
    sketch: 'verdict-lead',
    card: 'panel',
    refs: ['mono-mosaic', 'prtg'],
    layout: 'cockpit',
    look: { mono: 'same', rctl: 2, row: 40, icons: 18, h2: 16, lead: 1.4, font: 'JetBrains Mono', ground: 'deep', radius: 4, gap: 4, pad: 12, padc: 16, h1: 40, text: 14 },
    allows: [
      leave('equal-cards', 'verdict', 'mono-mosaic', 'малые плитки равны, вердикт и диск крупнее'),
      leave('big-number', 'verdict', 'mono-mosaic', 'крупная цифра с мелким пределом и есть приём картинки'),
    ],
  },
  {
    id: 'deep-blue',
    name: 'Глубокий синий',
    why: 'Вы просили общую идею по цвету: вся страница собрана из оттенков одного синего.',
    differs: 'Показатели стоят строками со шкалой и пределом, список дел занимает всю высоту справа.',
    sketch: 'verdict-lead',
    card: 'panel',
    refs: ['mono-mosaic', 'healia'],
    layout: 'blue',
    tree: [row(block('nav'), column(block('verdict', 3), block('readings')), block('todo', 2))],
    look: { mono: 'same', rctl: 16, row: 40, icons: 18, h2: 20, lead: 1.4, font: 'Sofia Sans', ground: 'deep', radius: 16, gap: 12, pad: 16, padc: 20, h1: 38, text: 16, small: 14 },
    allows: [leave('big-number', 'verdict', 'mono-mosaic', 'цифры и пределы читают раньше всего')],
  },
  {
    id: 'now',
    name: 'Страница сейчас',
    why: 'Чтобы сравнить с тем, что есть.',
    differs: 'Ничем: так страницу рисует код.',
    now: true,
    layout: 'today',
    look: { font: 'Golos Text', radius: 20 },
  },
];

export const layouts = {
  pixel: { main: ['verdict', 'todo', 'sections', 'readings'] },
  blocks: { main: ['verdict', 'readings', 'todo', 'sections'] },
  cockpit: { main: ['verdict', 'todo', 'readings'] },
  blue: { main: ['verdict', 'readings', 'todo'] },
  today: { main: ['verdict', 'sections'] },
};

export const fonts = ['Handjet', 'Unbounded', 'JetBrains Mono', 'Sofia Sans', 'Sofia Sans Condensed'];

const each = (list, draw) => list.map(draw).join('');
const icon = (name) =>
  `<svg class="ico" viewBox="0 0 24 24" aria-hidden="true">${each(ICONS[name], (d) => `<path d="${d}"/>`)}</svg>`;

// One series of 0..1 as a small picture: dots, columns, an area or a line
const ROWS = 7;
const PLOT = {
  dots: (series, rows = ROWS) =>
    `<svg class="plot plot-dots" viewBox="0 0 ${series.length * 10} ${rows * 10}" aria-hidden="true">${series
      .flatMap((value, at) =>
        Array.from({ length: rows }, (_, line) => {
          const isLit = rows - line <= Math.max(1, Math.round(value * rows));

          return `<rect x="${at * 10 + 1}" y="${line * 10 + 1}" width="8" height="8" rx="2"${isLit ? ' class="lit"' : ''}/>`;
        }),
      )
      .join('')}</svg>`,
  bars: (series) =>
    `<svg class="plot" viewBox="0 0 ${series.length * 10} 100" preserveAspectRatio="none" aria-hidden="true">${series
      .map((value, at) => `<rect class="lit" x="${at * 10 + 1}" y="${100 - value * 100}" width="8" height="${value * 100}"/>`)
      .join('')}</svg>`,
  area: (series) => `<svg class="plot" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
    <path class="under" d="M0 100L${pathOf(series)}L100 100z"/><path class="line" d="M${pathOf(series)}"/></svg>`,
  line: (series) => `<svg class="plot" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
    <path class="line" d="M${pathOf(series)}"/></svg>`,
  none: () => '',
};
const pathOf = (series) =>
  series.map((value, at) => `${((at / (series.length - 1)) * 100).toFixed(1)} ${(100 - value * 100).toFixed(1)}`).join('L');
const PICTURE_OF = { pixel: 'dots-of', blocks: 'columns', cockpit: 'trace', 'deep-blue': 'trace' };
const pictureOf = ({ design, set }) => PLOT[set[PICTURE_OF[design]] ?? 'area'];

const FINE = '<i class="fine"></i>';
const beside = ({ set }, { limit, unit, note }) =>
  ({
    limit: `предел ${limit}&nbsp;${unit}`,
    word: `${FINE}в норме`,
    both: `${FINE}в норме, до ${limit}&nbsp;${unit}`,
    note,
  })[set.beside ?? 'both'];

// The last hour of a reading, drawn taller than its scale so that the shape is seen
const hourOf = (ctx, { series }) => {
  const picture = pictureOf(ctx)(series.map((value) => Math.min(1, value * 1.3)), 8);

  return picture && `<p class="when">за час</p>${picture}`;
};
const tile = (ctx, one) => `<article class="t" data-id="${one.id}" data-key="${one.id}">
  <h3>${icon(one.icon)}<span>${one.name}<em>${one.kind}</em></span></h3>
  <p class="fig"><b>${one.value}</b> <span>${one.unit}</span></p>
  <p class="aside">${beside(ctx, one)}</p>
  ${hourOf(ctx, one)}
</article>`;

const HEADLINE = {
  plain: ({ verdict }) => verdict,
  cause: ({ tone }) => (tone === 'warn' ? 'На диске C мало места' : 'Всё в порядке'),
  count: ({ tone }) => (tone === 'warn' ? 'Одна проблема, её легко убрать' : 'Проблем нет'),
  calm: ({ tone }) => (tone === 'warn' ? 'ПК в порядке, диску C нужно место' : 'ПК в порядке'),
};
const eyebrow = ({ tone, verdict }, set) =>
  set.headline === 'plain' || tone !== 'warn' ? '' : `<p class="brow">${verdict}</p>`;
const words = ({ data, set }) => `<div class="told">
  ${eyebrow(data, set)}
  <h1>${HEADLINE[set.headline ?? 'cause'](data)}</h1>
  <p class="say">${data.tone === 'warn' ? 'Остальное работает нормально. ' : 'ПК работает нормально. '}${data.why.replace(/(\d) ГБ/gu, '$1&nbsp;ГБ')}</p>
  <div class="acts"><button type="button" class="act">${data.act}</button><span>${data.gain}</span></div>
</div>`;

const share = (size) => ((size / 465) * 100).toFixed(1);
const PROOF = {
  month: ({ data }) => {
    const top = Math.max(...data.month) * 1.08;

    return `<figure class="proof"><figcaption>Свободно на C за 30 дней</figcaption>${PLOT.dots(data.month.map((free) => free / top))}
      <p><span>${Math.round(data.month[0])}&nbsp;ГБ</span><b>${data.details[0].free}&nbsp;ГБ</b></p></figure>`;
  },
  usage: ({ data }) => `<figure class="proof use"><figcaption>Чем занят диск C, 465&nbsp;ГБ</figcaption>
    <div class="use-bar">${each(usage[data.tone], ({ id, size }) => `<i data-id="${id}" style="width:${share(size)}%"></i>`)}</div>
    <ul>${each(usage[data.tone], ({ id, name, size }) => `<li data-id="${id}"><i></i><span>${name}</span><b>${size}<small>&nbsp;ГБ</small></b></li>`)}</ul></figure>`,
  none: () => '',
};

const gauge = (ctx, one) => `<li data-id="${one.id}" data-tone="${one.tone ?? 'ok'}" data-key="${one.id}">
  <span class="who">${icon(one.icon)}<span>${one.name}, ${one.kind}</span></span>
  <b class="fig">${one.value} <small>${one.unit}</small></b>
  <span class="scale"><i style="width:${one.share ?? Math.round((one.value / one.limit) * 100)}%"></i></span>
  <span class="aside">${one.aside ?? beside(ctx, one)}</span>
</li>`;

const diskOf = ({ details: [disk], month, tone }) => ({
  ...{ id: 'disk', icon: 'disks', name: 'Диск C', kind: 'свободно', value: disk.free, unit: 'ГБ', limit: 465, tone },
  ...{ series: month.map((free) => free / 235), share: disk.share, aside: `из 465&nbsp;ГБ, занято ${disk.share}&nbsp;%` },
});

const fallOf = (ctx, title = '') => `<figure class="fall">${title}${pictureOf(ctx)(diskOf(ctx.data).series, 6)}
  <p><span>${Math.round(ctx.data.month[0])}&nbsp;ГБ</span><b>${ctx.data.details[0].free}&nbsp;ГБ</b></p></figure>`;

// The key block of a whole design: the two styles the owner took, redrawn by their words
const KEY = {
  pixel: (ctx) => `${words(ctx)}${PROOF[ctx.set.proof ?? 'month'](ctx)}`,
  blocks: (ctx) => `${words(ctx)}${PROOF[ctx.set.evidence ?? 'usage'](ctx)}`,
  cockpit: (ctx) => {
    const disk = diskOf(ctx.data);

    return `<div class="lead">${words(ctx)}${PROOF.usage(ctx)}</div>
      <article class="t" data-id="disk" data-tone="${disk.tone}"><div><h3>${icon('disks')}<span>Диск C<em>свободно, за 30 дней</em></span></h3>
        <p class="fig"><b>${disk.value}</b> <span>ГБ</span></p></div>${fallOf(ctx)}</article>
      ${each(readings, (one) => tile(ctx, one))}`;
  },
  'deep-blue': (ctx) =>
    `<div class="lead">${words(ctx)}${fallOf(ctx, '<figcaption>Свободно на C за 30 дней</figcaption>')}</div><ul class="gauges">${each([diskOf(ctx.data), ...readings], (one) => gauge(ctx, one))}</ul>`,
};
export const card = (ctx) => (ctx.design === '' ? drawStyle(ctx) : KEY[ctx.design](ctx));

const STEPS = { two: 2, three: 3, all: 4 };
const chart = (name, note, list, from, to) => `<figure class="wide"><figcaption><b>${name}</b><span>${note}</span></figcaption>
  <div class="plots">${each(list, ({ id, series, label }) => `<div data-id="${id}">${PLOT.area(series)}<span>${label}</span></div>`)}</div>
  <p class="axis"><span>${from}</span><span>${to}</span></p></figure>`;
const strip = () => `<figure class="days"><figcaption><b>Падения за 30 дней: 2</b><span>последнее 12 дней назад</span></figcaption>
  <div>${each(crashes, (count) => `<i${count ? ' class="hit"' : ''}></i>`)}</div></figure>`;

const factsOf = ({ tone }) =>
  each(
    sections(tone === 'warn').filter(({ fact }) => fact),
    (one) => `<li>${icon(one.icon)}<span>${one.name}</span><b>${one.fact}</b></li>`,
  );
const NAV = { values: ({ short }) => `<b>${short}</b>`, marks: ({ tone }) => `<b class="dot" data-tone="${tone}"></b>`, names: () => '' };
const PARTS = {
  nav: ({ data, set, state }) => {
    const kind = set.menu ?? 'values';
    // before the first reading the menu has nothing to say
    const hasData = state === 'ok' || state === 'error';
    const mark = hasData ? NAV[kind] : null;
    const link = (one, isOn = false) =>
      `<button type="button" class="link${isOn ? ' on' : ''}" data-tone="${hasData ? (one.tone ?? '') : ''}">${icon(one.icon)}<span>${one.name}</span>${mark && one.short ? mark(one) : ''}</button>`;

    return `<nav class="nav nav-${kind}" data-part="nav">
      ${link({ icon: 'overview', name: 'Обзор' }, true)}${each(sections(data.tone === 'warn'), (one) => link(one))}
      <div class="pc"${hasData ? '' : ' hidden'}><p><span>Без перезагрузки</span><b>2 дня</b></p><p><span>Проверено</span><b>2 мин назад</b></p>
        <button type="button">Проверить снова</button></div>
      ${link({ icon: 'settings', name: 'Настройки' })}</nav>`;
  },
  verdict: (ctx) => `<section class="verdict" data-part="verdict" data-tone="${ctx.data.tone}">${card(ctx)}</section>`,
  readings: (ctx) => {
    if (ctx.design === 'pixel' || ctx.design === 'blocks') {
      return `<section class="readings" data-part="readings">${each(readings, (one) => tile(ctx, one))}</section>`;
    }
    const [cpu, gpu, memory] = readings;
    const heat = [
      { id: 'cpu', series: cpu.series, label: `Процессор ${cpu.value}&nbsp;°C` },
      { id: 'gpu', series: gpu.series, label: `Видеокарта ${gpu.value}&nbsp;°C` },
      { id: 'memory', series: memory.series, label: `Память ${memory.value}&nbsp;ГБ` },
    ];

    if (ctx.design === 'cockpit') {
      return `<section class="readings rest" data-part="readings"><h2>Остальная система</h2>${strip()}<ul>
        <li>${icon(cpu.icon)}<span>Загрузка процессора</span><b>12&nbsp;%</b></li>
        <li>${icon(gpu.icon)}<span>Загрузка видеокарты</span><b>3&nbsp;%</b></li>${factsOf(ctx.data)}</ul></section>`;
    }

    return `<section class="readings" data-part="readings">${chart('Последний час', '', heat, '13:20', 'сейчас')}</section>`;
  },
  todo: ({ data, set, design }) => `<section class="todo" data-part="todo">${design === 'deep-blue' ? '<div class="list">' : ''}
    <h2>${data.tone === 'warn' ? 'Что сделать' : 'Можно сделать, не срочно'}</h2>
    <ol>${each(todo[data.tone].slice(0, STEPS[set.tasks ?? 'three']), (one) => `<li data-id="${one.id}" data-key="${one.id}"><b class="gain">${one.gain}</b>
      <div><h3>${one.name}</h3><p>${one.note}</p></div><button type="button">${one.act}</button></li>`)}</ol>${design === 'deep-blue' ? `</div><div class="rest"><h2>Остальная система</h2>${strip()}<ul>${factsOf(data)}</ul></div>` : ''}</section>`,
  sections: ({ data }) => `<section class="rest" data-part="sections"><h2>Остальная система</h2>${strip()}
    <ul>${factsOf(data)}</ul></section>`,
};

const bar = () => `<header class="bar"><b>Vitals</b><span>12 дней без падений</span>
  <span class="win">${icon('minimize')}${icon('maximize')}${icon('close')}</span></header>`;
const retry = '<button type="button" class="act">Повторить</button>';
const STATE = {
  load: ({ set }) => `<section class="wait wait-${set.load}"><p>Читаю датчики, диски и журнал Windows…</p><i></i><i></i><i></i><i></i></section>`,
  empty: ({ set }) => `<section class="blank blank-${set.empty}"><h1>Первый запуск</h1>
    <p>Vitals собирает данные. Первый вердикт появится примерно через минуту.</p>
    ${set.empty === 'line' ? '' : '<button type="button" class="act">Проверить сейчас</button>'}
    ${set.empty === 'draw' ? PLOT.dots(Array.from({ length: 30 }, () => 0)) : ''}</section>`,
  error: () => `<section class="blank"><h1>Раздел «Диски» не ответил</h1>
    <p>Остальные разделы работают. Повторите; если не поможет, перезапустите Vitals.</p>${retry}</section>`,
};

// The page today, by crates/vitals-ui/src/ui/overview.rs and styles/_overview.scss
const TODAY = [
  ['errors', 'Ошибки и падения', '12 дней', 'Падений и сбоев за 30 дней: 2'],
  ['runners', 'Раннеры и Docker', '1 из 1', 'Docker запущен'],
  ['sensors', 'Датчики', '46 °C', 'Видеокарта 41 °C'],
  ['startup', 'Автозагрузка и службы', '14', 'Высокая нагрузка: 2'],
  ['updates', 'Обновления', '4', 'winget'],
  ['network', 'Сеть', '12 мс', 'Потерь нет'],
  ['optimize', 'Оптимизация', '31 из 36', 'Базовых настроек в норме: 31 из 36'],
];
const oldTile = ([id, name, value, hint], word = 'В норме', tone = 'ok') =>
  `<li><p class="old-head">${icon(id)}<b>${name}</b></p><p class="old-value">${value}</p><p>${hint}</p><em data-tone="${tone}">${word}</em></li>`;
const today = ({ data, state }) => {
  const isWarn = data.tone === 'warn';
  const disks = ['disks', 'Диски и очистка', `${data.details[0].free} ГБ`, `Занято ${data.details[0].share} %`];
  const body =
    state === 'ok'
      ? `<p class="old-verdict" data-part="verdict">${icon('errors')}${isWarn ? '1 раздел требует внимания' : 'Всё в порядке'}</p>
        <div data-part="sections">${isWarn ? `<h2>Требуют внимания</h2><ul>${oldTile(disks, 'Внимание', 'warn')}</ul><h2>Остальные разделы</h2>` : ''}
        <ul>${isWarn ? '' : oldTile(disks)}${each(TODAY, (one) => oldTile(one))}</ul></div>`
      : `<p>${{ load: 'Загрузка…', empty: 'Данных пока нет.', error: 'Что-то пошло не так. Перезапустите Vitals.' }[state]}</p>`;

  return `<main class="old">${bar()}<div class="old-body"><nav data-part="nav">
    ${each([{ icon: 'overview', name: 'Обзор' }, ...sections(false), { icon: 'settings', name: 'Настройки' }], (one, at) => `<button type="button"${at === 0 ? ' class="on"' : ''}>${icon(one.icon)}${one.name}</button>`)}</nav>
    <div class="old-page"><header><h1>Обзор</h1><button type="button">Обновить</button></header>${body}</div></div></main>`;
};

export const render = (ctx) => {
  if (ctx.design === 'now') return today(ctx);
  const isBar = ctx.state === 'error' && ctx.set.error === 'bar';
  const parts = ctx.layout.main.map((id) => PARTS[id](ctx)).join('');
  const alert = `<p class="alert"><span>Раздел «Диски» не ответил, остальные работают.</span><button type="button">Повторить</button></p>`;
  const main = ctx.state === 'ok' ? parts : isBar ? alert + parts : STATE[ctx.state](ctx);

  return `<div class="app d-${ctx.design} s-${isBar ? 'ok' : ctx.state}">${bar()}<div class="body">${PARTS.nav(ctx)}<main class="main">${main}</main></div></div>`;
};

const setting = (id, name, why, file, rest) => ({ id, name, why, file, token: null, ...rest });
const options = (...list) =>
  list.map(([value, name, differs], at) => ({ value, name, differs, ...(at === 0 && { best: true }) }));
const TOKENS = 'crates/vitals-ui/tokens';
const SHEET = 'crates/vitals-ui/styles/_overview.scss';
const PAGE = 'crates/vitals-ui/src/ui/overview.rs';
const TEXTS = 'crates/vitals-ui/src/texts.rs';
const pictures = (id, only, why, first) =>
  setting(id, 'Рисунок графиков', why, 'crates/vitals-ui/src/ui/chart.rs', {
    designs: only,
    of: ['readings'],
    options: options(
      ...[
        ['dots', 'Точки', 'как на экране из точек'],
        ['bars', 'Столбики', 'виден каждый отрезок времени'],
        ['area', 'Заливка', 'видна общая форма'],
        ['line', 'Линия', 'самый тихий вариант'],
        ['none', 'Без графика', 'остаётся только цифра'],
      ].toSorted(([a], [b]) => (b === first) - (a === first)),
    ),
  });

export const settings = [
  setting('alarm', 'Цвет «нужно внимание»', 'Жёлтый вам не понравился. Этим цветом залито только то, что требует дела.', TOKENS, {
    of: ['verdict', 'nav', 'readings', 'sections', 'todo'],
    options: options(
      ['#ff7a5c', 'Коралловый', 'тёплый и заметный, но не пугает'],
      ['#ff5f6d', 'Красный', 'строже, похож на тревогу'],
      ['#ff85b8', 'Розовый', 'мягче, без ощущения аварии'],
      ['#ff9950', 'Оранжевый', 'ближе всего к прежнему'],
      ['#c79bff', 'Фиолетовый', 'совсем не похож на тревогу'],
    ),
    css: (value) => ({ '--alarm': value }),
  }),
  setting('calm', 'Цвет «всё в порядке»', 'Точка у нормальных показателей и дни без падений. В примере «Всё хорошо» им залит вердикт.', TOKENS, {
    of: ['verdict', 'readings', 'sections', 'todo'],
    options: options(
      ['#6fdc9c', 'Зелёный', 'понятен без слов'],
      ['#b6ec5c', 'Лаймовый', 'ярче и бодрее'],
      ['#5fd8d0', 'Бирюзовый', 'спокойнее'],
      ['#86c3ff', 'Голубой', 'ближе к Windows'],
      ['#d5dbe6', 'Светлый серый', 'почти без цвета'],
    ),
    css: (value) => ({ '--calm': value }),
  }),
  setting('headline', 'Что говорит вердикт', 'Было непонятно, что делать: первая фраза решает это.', TEXTS, {
    of: ['verdict'],
    options: options(
      ['cause', 'Причину', 'сразу понятно, где проблема'],
      ['plain', 'Общую оценку', '«Нужно внимание», причина ниже'],
      ['count', 'Сколько проблем', 'успокаивает числом'],
      ['calm', 'Сначала хорошее', 'ПК в порядке, но есть одно дело'],
    ),
  }),
  setting('proof', 'Картинка в вердикте', 'График занимал слишком много места: теперь он втрое меньше.', PAGE, {
    designs: ['pixel'],
    of: ['verdict'],
    options: options(
      ['month', 'Место за 30 дней', 'видно, как быстро оно уходит'],
      ['usage', 'Чем занят диск', 'видно, что можно убрать'],
      ['none', 'Без картинки', 'только слова и кнопка'],
    ),
  }),
  setting('evidence', 'Картинка в вердикте', 'Она объясняет, почему появился вердикт.', PAGE, {
    designs: ['blocks'],
    of: ['verdict'],
    options: options(
      ['usage', 'Чем занят диск', 'видно, что можно убрать'],
      ['month', 'Место за 30 дней', 'видно, как быстро оно уходит'],
      ['none', 'Без картинки', 'только слова и кнопка'],
    ),
  }),
  setting('beside', 'Что стоит рядом с цифрой', 'Было непонятно, что значит число и нормально ли оно.', PAGE, {
    of: ['readings', 'verdict'],
    options: options(
      ['both', 'Оценка и предел', 'самый понятный вариант'],
      ['word', 'Только оценка', '«в норме», короче всего'],
      ['limit', 'Только предел', 'для тех, кто читает цифры'],
      ['note', 'Подробность', 'загрузка, свободная память, потери'],
    ),
  }),
  pictures('dots-of', ['pixel'], 'Маленький экран показывает последний час.', 'dots'),
  pictures('columns', ['blocks'], 'Рисунок стоит на нижнем крае блока и не занимает лишнего места.', 'bars'),
  { ...pictures('trace', ['cockpit'], 'График заполняет плитку до края, пустоты не остаётся.', 'area'), of: ['verdict'] },
  setting('digits', 'Размер цифр', 'Вы сказали, что показатели не выделяются.', SHEET, {
    of: ['readings', 'verdict'],
    ...{ type: 'range', min: 80, max: 130, step: 5, def: 100, unit: '%' },
    css: (value) => ({ '--digits': String(value / 100) }),
  }),
  setting('tasks', 'Сколько дел показывать', 'Короткий список легче начать.', PAGE, {
    of: ['todo'],
    options: options(['three', 'Три', 'влезает без прокрутки'], ['two', 'Два', 'только главное'], ['all', 'Все', 'ничего не спрятано']),
  }),
  setting('menu', 'Меню разделов', 'Меню может само показывать состояние разделов.', 'crates/vitals-ui/src/ui/layout.rs', {
    of: ['nav'],
    options: options(
      ['values', 'Названия и цифры', 'вся система видна в меню'],
      ['marks', 'Названия и точки', 'точка горит там, где есть проблема'],
      ['names', 'Только названия', 'как сейчас'],
      ['icons', 'Только значки', 'содержанию остаётся больше места'],
    ),
  }),
];
