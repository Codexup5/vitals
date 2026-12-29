// The third stage of the Disks round: five whole designs of the page and the page today. One drawing serves all five:
// the zones come from the layout, the key block from `card`, the rest from the settings.

import { ICONS, sections } from '../overview/facts.mjs';
import { card, screen } from './cards.mjs';
import { digits, each, gb, NBSP, seen, total } from './facts.mjs';

const block = (part, weight = 1) => ({ part, weight });
const row = (...members) => ({ row: members });
const column = (...members) => ({ column: members });
const DOTS = { rule: 'big-number', part: 'free', ref: null, why: 'точечные цифры вы выбрали для показателей на «Обзоре»' };

export const designs = [
  {
    id: 'fused',
    name: 'Вердикт с экраном',
    why: 'Вы взяли оба стиля: здесь они вместе, а страница открывается так же, как «Обзор».',
    differs: 'Внутри цветного вердикта — диск из точек до и после. Под ним списки слева и карта папок рядом.',
    best: true,
    sketch: 'answer-first',
    card: 'verdict',
    refs: ['disk-diag', 'daisydisk'],
    layout: 'fused',
    tree: [block('free', 3), row(column(block('safe', 2), block('review')), block('map', 2)), row(block('volumes'), block('drives'))],
    allows: [DOTS],
  },
  {
    id: 'strip',
    name: 'Вердикт полосой',
    why: 'Очистка была в самом низу: теперь ответ занимает одну строку, и сразу под ним списки.',
    differs: 'Самый короткий верх. Списки стоят рядом, карта занимает всю ширину, тома показаны полосами.',
    sketch: 'answer-first',
    card: 'verdict',
    refs: ['lime-invoices', 'disk-diag'],
    layout: 'strip',
  },
  {
    id: 'before-after',
    name: 'До и после',
    why: 'Видно, что изменит очистка, и страница спокойная: цветом отмечено только то, что освободится.',
    differs: 'Заливки нет. Сверху диск из точек и два числа, папки идут списком с полосами, а не плитками.',
    sketch: 'answer-first',
    card: 'screen',
    refs: ['system-status', 'daisydisk'],
    layout: 'strip',
    allows: [DOTS],
  },
  {
    id: 'side-verdict',
    name: 'Вердикт сбоку',
    why: 'Список был тяжёлым: пока вы отмечаете пункты, сумма и кнопка остаются рядом.',
    differs: 'Слева работа: списки и карта. Справа узкий столбец: цветной итог, тома и диски.',
    sketch: 'side-total',
    card: 'verdict',
    refs: ['disk-inspector', 'lime-invoices'],
    layout: 'side',
  },
  {
    id: 'side-screen',
    name: 'Экран сбоку',
    why: 'Каждая галочка сразу меняет картинку: зелёных квадратов становится больше или меньше.',
    differs: 'Тот же столбец справа, но вместо заливки в нём диск из точек, а папки идут списком.',
    sketch: 'side-total',
    card: 'screen',
    refs: ['disk-inspector', 'system-status'],
    layout: 'side',
    allows: [DOTS],
  },
  {
    id: 'now',
    name: 'Страница сейчас',
    why: 'Чтобы сравнить с тем, что есть.',
    differs: 'Ничем: так страницу рисует код.',
    now: true,
    layout: 'today',
  },
];

export const layouts = {
  fused: { top: ['free'], left: ['safe', 'review'], right: ['map'], foot: ['volumes', 'drives'] },
  strip: { top: ['free'], pair: ['safe', 'review'], wide: ['map'], foot: ['volumes', 'drives'] },
  side: { left: ['safe', 'review', 'map'], right: ['free', 'volumes', 'drives'] },
  today: { main: ['free', 'volumes', 'drives', 'map', 'safe', 'review'] },
};

const CARD_OF = Object.fromEntries(designs.map(({ id, card: chosen }) => [id, chosen]));
const icon = (name) =>
  `<svg class="ico" viewBox="0 0 24 24" aria-hidden="true">${each(ICONS[name], (d) => `<path d="${d}"/>`)}</svg>`;
const mark = (d) => `<svg class="ico" viewBox="0 0 24 24" aria-hidden="true"><path d="${d}"/></svg>`;
const TICK = 'm5 12 5 5 9-10';
const CHEVRON = 'm6 9 6 6 6-6';
const press = (name, value, word, kind = 'quiet') =>
  `<button type="button" class="${kind}" data-act="${name}" data-value="${value}">${word}</button>`;

// A row of a list: the tick, the name and the size; what it is, where it lies and Explorer are behind a press
const more = ({ note, path }) =>
  `<div class="more"><p>${note}</p><p class="path">${path}</p>${press('open', path, 'Открыть в Проводнике')}</div>`;
const entry = (ctx, disk, one) => {
  const isOn = disk.picked.some(({ id }) => id === one.id);
  const kind = ctx.set.details ?? 'press';
  const isOpen = kind === 'press' && ctx.ui.row === one.id;
  const tick = one.isManual
    ? '<span class="tick none"></span>'
    : `<button type="button" class="tick" role="checkbox" aria-checked="${isOn}" aria-label="${one.name}" data-act="tick" data-value="${one.id}"><i>${isOn ? mark(TICK) : ''}</i></button>`;
  const said = `<span class="name">${one.name}${one.isManual ? ' <em class="pill">вручную</em>' : ''}${
    kind === 'press' ? '' : `<small>${kind === 'path' ? one.path : one.note}</small>`
  }</span><b>${gb(one.size)}</b>`;

  return `<li data-key="${one.id}">${tick}<button type="button" class="line" data-act="row" data-value="${one.id}" aria-expanded="${isOpen}">${said}${mark(CHEVRON)}</button>${isOpen ? more(one) : ''}</li>`;
};

const FOLD = 'Показать список';
// The square of the map at the head of the list that says the same
const swatch = ({ set }, tone) => ((set.colour ?? 'can') === 'can' ? `<i class="swatch" data-tone="${tone}"></i>` : '');
const isBare = (disk) => disk.isScanned && disk.safe.length + disk.check.length === 0;
const LISTS = {
  safe: (ctx, disk) => {
    const on = disk.safe.filter(({ id }) => disk.picked.some((one) => one.id === id)).length;

    return `<header><h2>${swatch(ctx, 'safe')}Безопасно удалить</h2><span>${on === disk.safe.length ? 'всё отмечено' : `отмечено ${on} из ${disk.safe.length}`}</span></header>
      <ul class="list">${each(disk.safe, (one) => entry(ctx, disk, one))}</ul>`;
  },
  review: (ctx, disk) => {
    const isFolded = ctx.set.fold === 'folded' && !ctx.ui.isUnfolded;
    const note = '<p class="hint">Заранее ничего не отмечено: по каждому пункту решаете вы.</p>';

    return `<header><h2>${swatch(ctx, 'check')}Проверить по одному</h2><span>до ${gb(total(disk.check))}</span></header>${note}
      ${isFolded ? press('unfold', '1', FOLD) : `<ul class="list">${each(disk.check, (one) => entry(ctx, disk, one))}</ul>`}`;
  },
};
const EMPTY = { safe: 'Безопасно удалить', check: 'Проверить по одному' };
const listOf = (part, group) => (ctx, disk) => {
  if (isBare(disk)) return '<header><h2>Списки очистки</h2></header><p class="hint">Они пусты: удалять и проверять нечего.</p>';
  if (disk[group].length > 0) return LISTS[part](ctx, disk);

  return `<header><h2>${EMPTY[group]}</h2></header><p class="hint">Здесь пусто: лишнего не нашлось.</p>`;
};

// The folders as tiles: the list is cut in two halves of about one weight, along the longer side, until one is left
const cut = (list, box, ratio) => {
  if (list.length === 1) return [{ ...list[0], box }];
  const half = total(list) / 2;
  let at = 1;
  while (at < list.length - 1 && total(list.slice(0, at)) + list[at].size / 2 < half) at += 1;
  const [first, second] = [list.slice(0, at), list.slice(at)];
  const share = total(first) / total(list);
  const { x, y, w, h } = box;
  const isWide = w * ratio >= h;
  const boxes = isWide
    ? [{ x, y, w: w * share, h }, { x: x + w * share, y, w: w * (1 - share), h }]
    : [{ x, y, w, h: h * share }, { x, y: y + h * share, w, h: h * (1 - share) }];

  return [...cut(first, boxes[0], ratio), ...cut(second, boxes[1], ratio)];
};

const CAN = { safe: 'можно удалить', check: 'проверьте сами', keep: 'целиком не трогать' };
const KIND = { code: 'код', files: 'ваши файлы', tools: 'программы', caches: 'кэши' };
const COLOURS = { can: CAN, kind: KIND };
const toneOf = (set, one) => (set.colour === 'kind' ? one.kind : one.can);
const near = (value) => value.toFixed(2);

// How much wider than high the map is drawn; on a phone less than it is, so that the tiles come out wide
const RATIO = { fused: 1.3, strip: 3, side: 1.7 };
const ratioOf = ({ device, layout }) =>
  device === 'phone' ? 0.45 : layout?.wide ? RATIO.strip : layout?.top ? RATIO.fused : RATIO.side;
const tiles = ({ set, ...ctx }, disk, chosen) =>
  `<div class="tiles">${each(
    cut(disk.folders, { x: 0, y: 0, w: 100, h: 100 }, ratioOf(ctx)),
    ({ box, ...one }) =>
      `<button type="button" class="tile" data-tone="${toneOf(set, one)}" data-act="folder" data-value="${one.id}" data-key="${one.id}" aria-pressed="${one.id === chosen}" aria-label="${one.name}, ${gb(one.size)}, ${CAN[one.can]}" style="left:${near(box.x)}%;top:${near(box.y)}%;width:${near(box.w)}%;height:${near(box.h)}%"><span><b>${one.name}</b><i>${gb(one.size)}</i></span></button>`,
  )}</div>`;
const bars = ({ set }, disk, chosen) =>
  `<ul class="bars">${each(
    disk.folders,
    (one) =>
      `<li data-key="${one.id}"><button type="button" class="bar-row" data-tone="${toneOf(set, one)}" data-act="folder" data-value="${one.id}" aria-pressed="${one.id === chosen}"><span>${one.name}</span><i><u style="width:${near((one.size / disk.folders[0].size) * 100)}%"></u></i><b>${gb(one.size)}</b></button></li>`,
  )}</ul>`;
const MAPS = { tiles, bars };
const mapKind = ({ design, set }) =>
  (['before-after', 'side-screen'].includes(design) ? set.folders : set.map) ?? 'tiles';

const VOLUME = {
  dots: (one) => screen({ size: one.size, free: one.size - one.used, sum: 0 }, one.name, 10),
  bars: (one) => `<i class="fill"><u style="width:${near((one.used / one.size) * 100)}%"></u></i>`,
  rings: (one) =>
    `<svg class="ring" viewBox="0 0 40 40" aria-hidden="true"><circle cx="20" cy="20" r="16"/><circle class="arc" cx="20" cy="20" r="16" pathLength="100" stroke-dasharray="${near((one.used / one.size) * 100)} 100"/></svg>`,
  words: () => '',
};
const volumeKind = ({ set }) => set.volumes ?? 'bars';

const DRIVE = {
  lines: ({ name, note }) =>
    `<li><p><b>${name}</b><em class="pill good">исправен</em></p><p class="hint">${note.heat}${NBSP}°C, ${note.wear === null ? '' : `износ ${note.wear}${NBSP}%, `}в работе ${note.hours}${NBSP}ч</p></li>`,
  short: ({ name }) => `<li class="one"><b>${name}</b><em class="pill good">исправен</em></li>`,
};
const table = (drives) => `<div class="scroll"><table><thead><tr><th>Диск</th><th>Состояние</th><th>°C</th><th>Износ</th><th>Часы</th></tr></thead>
  <tbody>${each(drives, ({ name, note }) => `<tr><td>${name}</td><td><em class="pill good">исправен</em></td><td>${note.heat}</td><td>${note.wear === null ? 'нет данных' : `${note.wear}${NBSP}%`}</td><td>${note.hours}</td></tr>`)}</tbody></table></div>`;

const PARTS = {
  free: (ctx) => card({ ...ctx, card: CARD_OF[ctx.design] }),
  safe: listOf('safe', 'safe'),
  review: listOf('review', 'check'),
  map: (ctx, disk) => {
    const chosen = disk.folders.find(({ id }) => id === (ctx.ui.folder ?? 'caches')) ?? disk.folders[0];

    return `<header><h2>Карта папок</h2><ul class="keys">${each(
      Object.entries(COLOURS[ctx.set.colour ?? 'can']),
      ([id, name]) => `<li data-tone="${id}"><i></i>${name}</li>`,
    )}</ul></header>
      <p class="hint">Ваша домашняя папка${mapKind(ctx) === 'tiles' ? ': чем больше плитка, тем больше места.' : ', сначала самое большое.'}</p>
      ${MAPS[mapKind(ctx)](ctx, disk, chosen.id)}
      <div class="about"><p><b>${chosen.name}</b><em class="pill" data-tone="${chosen.can}">${CAN[chosen.can]}</em></p><p>${chosen.note}</p></div>`;
  },
  volumes: (ctx, disk) =>
    `<header><h2>Заполнение томов</h2></header><ul class="vols vols-${volumeKind(ctx)}">${each(
      disk.volumes,
      (one) => `<li data-key="${one.id}"><p><b>${one.name}</b><span>${Math.round((one.used / one.size) * 100)}${NBSP}%</span></p>
        ${VOLUME[volumeKind(ctx)](one)}<p class="hint">занято ${digits(one.used)} из ${gb(one.size)}</p></li>`,
    )}</ul>`,
  drives: (ctx, disk) => {
    const kind = ctx.set.drives ?? 'lines';
    const failed = ctx.state === 'error' && ctx.set.error !== 'bar';
    const body = failed
      ? `<p>Windows не ответила о состоянии дисков. Остальное на странице работает.</p>${press('retry', '1', 'Повторить')}`
      : kind === 'table'
        ? table(disk.drives)
        : `<ul class="disks">${each(disk.drives, DRIVE[kind])}</ul>`;

    return `<header><h2>Состояние дисков</h2></header>${body}`;
  },
};

const part = (id, ctx, disk) => `<section class="p p-${id}" data-part="${id}">${PARTS[id](ctx, disk)}</section>`;
const NEEDS_SCAN = new Set(['safe', 'review', 'map']);
const soon = `<section class="p soon"><p class="hint">Здесь появятся списки и карта папок. Сканирование занимает несколько минут и только читает файлы.</p></section>`;
const zones = (ctx, disk) => {
  const drawn = Object.entries(ctx.layout).map(([zone, ids]) => {
    const left = ids.filter((id) => (disk.isScanned || !NEEDS_SCAN.has(id)) && !(id === 'review' && isBare(disk)));

    return left.length > 0 ? `<div class="z z-${zone}">${each(left, (id) => part(id, ctx, disk))}</div>` : '';
  });

  return disk.isScanned ? drawn.join('') : `${drawn[0]}<div class="z z-soon">${soon}</div>${drawn.slice(1).join('')}`;
};

// The question before a deletion: it cannot be undone, so the list is read once more
const asked = (disk) => `<div class="veil"><div class="ask" role="dialog" aria-modal="true" aria-label="Удалить навсегда?">
  <h2>Удалить навсегда?</h2><ul>${each(disk.picked, ({ name, size }) => `<li><span>${name}</span><b>${gb(size)}</b></li>`)}<li class="all"><span>Всего</span><b>${gb(disk.sum)}</b></li></ul>
  <p>Корзина не используется: вернуть файлы нельзя.</p>
  <div class="foot">${press('clean', '1', 'Удалить', 'danger')}${press('close', '1', 'Отмена')}</div></div></div>`;

const bar = () => `<header class="bar"><b>Vitals</b><span>12 дней без падений</span>
  <span class="win">${icon('minimize')}${icon('maximize')}${icon('close')}</span></header>`;
const nav = (percent) => `<nav class="nav" aria-label="Разделы">
  ${each([{ icon: 'overview', name: 'Обзор' }, ...sections(false), { id: 'settings', icon: 'settings', name: 'Настройки' }], (one) => `<button type="button" class="link${one.id === 'disks' ? ' here' : ''}">${icon(one.icon)}<span>${one.name}</span>${one.short ? `<b>${one.id === 'disks' ? `${percent}${NBSP}%` : one.short}</b>` : ''}</button>`)}</nav>`;
const frame = (ctx, inside) => {
  const { free, size } = seen(ctx.data, ctx.ui);

  return `<div class="app d-${ctx.design} l-${ctx.design === 'now' ? 'today' : ctx.layout.top ? (ctx.layout.pair ? 'strip' : 'fused') : 'side'}">${bar()}<div class="body">${nav(Math.round((1 - free / size) * 100))}<main class="main">${inside}</main></div>`;
};

const SCANNED = `Сканировано 2${NBSP}часа назад`;
const heading = (ctx, disk) => {
  const isDone = disk.isScanned && ctx.state !== 'load' && ctx.state !== 'empty';
  // The cleaned page offers the scan in its key block already
  const isOffered = isDone && (disk.safe.length > 0 || disk.check.length > 0);

  return `<header class="head"><h1>Диски и очистка</h1>${isDone ? `<p class="hint">${SCANNED}</p>` : ''}${isOffered ? press('rescan', '1', 'Сканировать снова') : ''}</header>`;
};

const wait = ({ set }) =>
  `<div class="wait wait-${set.load}"><p class="hint">Читаю диски и последнее сканирование…</p>${each([1, 2, 3, 4, 5], () => '<i></i>')}</div>`;

// The page today, by crates/vitals-ui/src/ui/disks.rs and styles/_disks.scss
const kpi = (value, label, hint = '') => `<li><b>${gb(value)}</b><span>${label}</span>${hint && `<small>${hint}</small>`}</li>`;
const oldRow = (one, isManual = false) => `<li><p><span>${isManual ? '' : '<i class="box"></i>'}${one.name}${isManual ? ' <em class="pill">Вручную</em>' : ''}</span><b>${gb(one.size)}</b></p>
  <small>${one.note}</small><small>${one.path}</small><button type="button">Открыть в Проводнике</button></li>`;
const oldGroup = (id, title, hint, list) => `<section class="old-card" data-part="${id}"><header><h3>${title}</h3><em class="pill">до ${gb(total(list))}</em></header>
  <small>${hint}</small><ul>${list.length > 0 ? each(list, (one) => oldRow(one, one.isManual)) : '<li>Ничего не найдено.</li>'}</ul></section>`;
const today = (ctx) => {
  const disk = seen(ctx.data);
  const top = `<header class="old-top"><small>SMART · тома · домашняя папка</small><h1>Диски и очистка</h1><p><button type="button">Сканировать</button>${disk.isScanned ? '<small>Сканировано 29.12.2026, 08:15</small>' : ''}</p></header>`;
  const word = { load: 'Загрузка…', empty: 'Windows не вернула ни томов, ни физических дисков.', error: 'Что-то пошло не так. Перезапустите Vitals.' }[ctx.state];
  if (word) return frame(ctx, `${top}<p>${word}</p>`);
  const safe = total(disk.safe);

  return frame(
    ctx,
    `${top}<ul class="old-kpi" data-part="free">${kpi(disk.free, 'Свободно на C:')}${kpi(disk.free + safe, 'Свободно после безопасной очистки')}${kpi(safe, 'Безопасно удалить')}${kpi(total(disk.check), 'Сначала проверить')}${kpi(147.8, 'Не сканировалось', 'Место вне домашней папки: Windows, программы, другие пользователи')}</ul>
    <section data-part="volumes"><h2>Тома</h2><ul class="old-rings">${each(disk.volumes, (one) => `<li>${VOLUME.rings(one)}<b>${one.name[0]}:</b><span>${digits(one.used)} ГБ из ${gb(one.size)}</span><small>свободно ${gb(one.size - one.used)}</small></li>`)}</ul></section>
    <section data-part="drives"><h2>Физические диски</h2><div class="old-card">${table(disk.drives)}</div></section>
    <section data-part="map"><h2>Домашняя папка</h2>${
      disk.isScanned
        ? tiles({ set: { colour: 'kind' }, device: ctx.device, layout: { wide: [] } }, disk, '')
        : '<div class="old-card"><small>Домашняя папка ещё не сканировалась.</small></div>'
    }</section>
    ${disk.isScanned ? `<h2>Рекомендации</h2><div class="old-card old-clean"><p><button type="button">Выбрать безопасное</button><button type="button">Снять выбор</button></p><small>Выбрано: 0</small><button type="button">Очистить…</button></div>
    <div class="old-pair">${oldGroup('safe', 'Безопасно удалить', 'Белый список: удаляется навсегда после предпросмотра, без Корзины.', disk.safe)}${oldGroup('review', 'Сначала проверить', 'Решаете поштучно. Ничего не отмечено заранее.', disk.check)}</div>` : ''}`,
  ).concat('</div>');
};

export const render = (ctx) => {
  if (ctx.design === 'now') return ctx.state === 'ok' ? today(ctx) : `${today(ctx)}</div>`;
  const isEmpty = ctx.state === 'empty';
  const disk = seen(isEmpty ? { ...ctx.data, isScanned: false } : ctx.data, ctx.ui);
  const shown = isEmpty ? { ...ctx, data: { ...ctx.data, isScanned: false } } : ctx;
  const alert =
    ctx.state === 'error' && ctx.set.error === 'bar'
      ? `<p class="alert"><span>Состояние дисков не ответило, остальное работает.</span>${press('retry', '1', 'Повторить')}</p>`
      : '';
  const inside = ctx.state === 'load' ? wait(ctx) : `${alert}<div class="zones${disk.isScanned && !isBare(disk) ? '' : ' answered'}">${zones(shown, disk)}</div>`;

  return `${frame(ctx, heading(ctx, disk) + inside)}${ctx.ui.isAsked && disk.sum > 0 ? asked(disk) : ''}</div>`;
};

const ALL = { builds: true, npm: true, temp: true, reports: true };
const flip = (map = {}, id) => ({ ...map, [id]: !(map[id] ?? id in ALL) });
const ACTS = {
  tick: (id, ui) => ({ ...ui, ticks: flip(ui.ticks, id) }),
  all: (_, ui) => ({ ...ui, ticks: { ...ui.ticks, ...ALL } }),
  row: (id, ui) => ({ ...ui, row: ui.row === id ? '' : id }),
  folder: (id, ui) => ({ ...ui, folder: id }),
  unfold: (_, ui) => ({ ...ui, isUnfolded: true }),
  scan: (_, ui) => ({ ...ui, isScanned: true }),
  ask: (_, ui) => ({ ...ui, isAsked: true }),
  close: (_, ui) => ({ ...ui, isAsked: false }),
  clean: (_, ui) => {
    const ticks = { ...ALL, ...ui.ticks };
    const gone = Object.keys(ticks).filter((id) => ticks[id]);

    return { ...ui, isAsked: false, gone: [...(ui.gone ?? []), ...gone] };
  },
};
export const act = (name, value, ui) => (ACTS[name] ? ACTS[name](value, ui) : ui);

const PAGE = 'crates/vitals-ui/src/ui/disks.rs';
const SHEET = 'crates/vitals-ui/styles/_disks.scss';
const TEXTS = 'crates/vitals-ui/src/texts.rs';
const setting = (id, name, why, file, rest) => ({ id, name, why, file, token: null, ...rest });
const options = (...list) =>
  list.map(([value, name, differs], at) => ({ value, name, differs, ...(at === 0 && { best: true }) }));
const TILES = ['tiles', 'Плитки', 'размер виден сразу'];
const BARS = ['bars', 'Список с полосами', 'проще сравнить и прочитать'];
const SCREENS = ['dots', 'Экраны из точек', 'как диск C в главном блоке'];
const FILLS = ['bars', 'Полосы', 'самые короткие'];
const RINGS = ['rings', 'Кольца', 'как сейчас, но мельче'];
const WORDS = ['words', 'Только слова', 'самый тихий вариант'];

export const settings = [
  setting('proof', 'Картинка в вердикте', 'Она показывает, что изменит очистка.', PAGE, {
    designs: ['fused'],
    of: ['free'],
    options: options(
      ['dots', 'Диск из точек', 'квадрат — один процент'],
      ['bar', 'Полоса', 'ниже, вердикт короче'],
      ['none', 'Только числа', 'сейчас и после'],
    ),
  }),
  setting('headline', 'Что говорит главная фраза', 'Страницу открывают ради этого ответа.', TEXTS, {
    of: ['free'],
    options: options(
      ['can', 'Можно освободить', 'спокойно говорит, что возможно'],
      ['extra', 'Лишнего на диске', 'говорит, что не так'],
      ['ask', 'Освободить?', 'вопрос, на который отвечает кнопка'],
    ),
  }),
  setting('action', 'Слово на кнопке', 'Кнопка сначала открывает список, а потом удаляет.', TEXTS, {
    of: ['free'],
    options: options(
      ['Очистить', 'Очистить', 'коротко и привычно'],
      ['Посмотреть и удалить', 'Посмотреть и удалить', 'честно говорит про два шага'],
      ['Освободить место', 'Освободить место', 'говорит о пользе'],
      ['Удалить лишнее', 'Удалить лишнее', 'прямо говорит, что произойдёт'],
    ),
  }),
  setting('details', 'Подробности строки', 'Список был тяжёлым: пояснение, путь и кнопка стояли у каждого пункта.', PAGE, {
    of: ['safe', 'review'],
    options: options(
      ['press', 'По нажатию', 'в строке только имя и размер'],
      ['note', 'Пояснение сразу', 'видно, что это такое'],
      ['path', 'Папка сразу', 'видно, где это лежит'],
    ),
  }),
  setting('fold', 'Список «Проверить»', 'Он важен, но идёт после безопасного.', PAGE, {
    of: ['review'],
    options: options(['open', 'Открыт', 'всё видно сразу'], ['folded', 'Свёрнут', 'страница короче на три строки']),
  }),
  setting('map', 'Как показать папки', 'Карта была непонятна.', PAGE, {
    designs: ['fused', 'strip', 'side-verdict'],
    of: ['map'],
    options: options(TILES, BARS),
  }),
  setting('folders', 'Как показать папки', 'Карта была непонятна.', PAGE, {
    designs: ['before-after', 'side-screen'],
    of: ['map'],
    options: options(BARS, TILES),
  }),
  setting('colour', 'Что значит цвет папки', 'Цвет должен отвечать на вопрос, а не украшать.', PAGE, {
    of: ['map'],
    options: options(['can', 'Можно ли удалить', 'отвечает на главный вопрос'], ['kind', 'Что внутри', 'код, файлы, программы, кэши']),
  }),
  setting('height', 'Высота карты', 'Мелкие папки должны читаться.', SHEET, {
    designs: ['fused', 'strip', 'side-verdict'],
    of: ['map'],
    ...{ type: 'range', min: 200, max: 440, step: 20, def: 300, unit: 'px' },
    css: (value) => ({ '--map-height': `${value}px` }),
  }),
  setting('volumes', 'Заполнение томов', 'Тома на вторых ролях, но видны все.', PAGE, {
    of: ['volumes'],
    options: options(FILLS, SCREENS, RINGS, WORDS),
  }),
  setting('drives', 'Состояние дисков', 'Пока диск исправен, хватает одного слова.', PAGE, {
    of: ['drives'],
    options: options(
      ['lines', 'Две строки на диск', 'слово, а под ним цифры'],
      ['short', 'Одно слово', 'цифры видны, только когда что-то не так'],
      ['table', 'Таблица', 'как сейчас'],
    ),
  }),
];
