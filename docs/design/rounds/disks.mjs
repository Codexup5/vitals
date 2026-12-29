// The design round of the Disks page, at its second stage: two grey layouts are taken, the owner is asked for the style
// of the key block, how much can be freed and the button of the cleanup.
// The answers of the owner of 2026-12-29 lead it: the page says first what can be deleted; today the cleanup is at the
// very bottom, the folder map explains nothing and everything has equal weight. The look comes from the round `overview`
// (design `pixel`). The page texts are in Russian: the owner reads the page to choose.

const block = (part, weight = 1) => ({ part, weight });
const row = (...members) => ({ row: members });
const column = (...members) => ({ column: members });

// The styles of the key block. It stands across the page in one layout and in a side column in the other, so each style
// measures its own width with a container query. The colours are the tokens of the window (crates/vitals-ui/styles)
const variant = (id, name, why, differs, refs, allows) => ({ id, name, why, differs, refs, ...(allows && { allows }) });

const cards = [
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

const NBSP = '\u00a0';
const gb = (value) => `${value.toFixed(1).replace('.', ',')}${NBSP}ГБ`;
const digits = (value) => value.toFixed(1).replace('.', ',');
const each = (list, draw) => list.map(draw).join('');
const sumOf = ({ safe }) => safe.reduce((sum, { size }) => sum + size, 0);
const act = (word, kind = '') => `<button type="button" class="act ${kind}">${word}</button>`;

// What the block says in its three cases: something to clean, nothing to clean, never scanned
const told = (disk) => {
  if (!disk.isScanned) {
    return {
      tone: 'plain',
      title: 'Сначала сканирование',
      say: 'Vitals посмотрит папки и покажет, что можно удалить. Само ничего не удаляется.',
      act: 'Сканировать',
    };
  }
  if (sumOf(disk) === 0) {
    return {
      tone: 'calm',
      title: 'Чистить нечего',
      say: 'Временных файлов и лишних кэшей нет.',
      rest: ` Свободно ${gb(disk.free)} из ${gb(disk.size)}.`,
      act: 'Сканировать снова',
    };
  }

  return {
    tone: 'alarm',
    title: `Можно освободить ${gb(sumOf(disk))}`,
    say: 'Это кэши и временные файлы. Перед удалением вы увидите список; в Корзину они не попадут.',
    act: 'Очистить',
  };
};

// `rest` names the free space, for the styles that do not draw it: one number is never said twice
const words = ({ title, say, rest = '' }) => `<div class="told"><h2>${title}</h2><p>${say}${rest}</p></div>`;
const review = ({ review: size }) =>
  size > 0 ? `<p class="soft">Ещё до ${gb(size)} можно найти, если проверить список вручную.</p>` : '';

// The drive as a screen of a hundred squares, a percent each: used, to be freed, free
const SIDE = { columns: 20, rows: 5, step: 12, square: 10 };
const screen = (disk) => {
  const used = Math.round(((disk.size - disk.free) / disk.size) * 100);
  const freed = sumOf(disk) > 0 ? Math.max(1, Math.round((sumOf(disk) / disk.size) * 100)) : 0;
  const share = (index) => (index < used - freed ? 'used' : index < used ? 'freed' : 'free');
  const squares = Array.from({ length: SIDE.columns * SIDE.rows }, (_, index) => {
    const [x, y] = [(index % SIDE.columns) * SIDE.step, Math.floor(index / SIDE.columns) * SIDE.step];

    return `<rect data-share="${share(index)}" x="${x}" y="${y}" width="${SIDE.square}" height="${SIDE.square}" rx="2"/>`;
  });

  return `<svg class="dots" viewBox="0 0 238 58" role="img" aria-label="Диск C занят на ${used}${NBSP}%">${squares.join('')}</svg>`;
};

const reading = (label, value, tone = '') =>
  `<p class="reading ${tone}"><span>${label}</span><b>${digits(value)}</b> <i>ГБ</i></p>`;

const SAFE = 'Сначала покажем список; в Корзину файлы не попадут.';
const dots = (value) => `<em>${digits(value)}</em> ГБ`;
const line = (name, value, kind = '') => `<li class="${kind}"><span>${name}</span><b>${value}</b></li>`;

const CARD = {
  verdict: (disk, text) =>
    `${words(text)}<div class="foot">${act(text.act)}${
      text.tone === 'alarm' ? `<span>Станет свободно ${gb(disk.free + sumOf(disk))}</span>` : ''
    }</div>`,
  screen: (disk, text) =>
    `<div class="lead">${words({ ...text, rest: '' })}${act(text.act)}</div>
    <div class="drive">${screen(disk)}<p class="soft key">Диск C, квадрат — 1${NBSP}%: серые заняты${
      text.tone === 'alarm' ? ', зелёные освободятся' : ''
    }.</p><div class="readings">${reading('Свободно сейчас', disk.free)}${
      text.tone === 'alarm' ? reading('После очистки', disk.free + sumOf(disk), 'good') : ''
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
    }<div class="foot">${act(text.act)}${review(disk)}</div>`,
  button: (disk, text) =>
    text.tone === 'alarm'
      ? `<p class="soft">Кэши и временные файлы на диске C</p>${act(`Очистить ${gb(sumOf(disk))}`, 'big')}
        <p class="soft">${SAFE} Сейчас свободно ${gb(disk.free)}.</p>`
      : `${words(text)}${act(text.act, text.tone === 'calm' ? '' : 'big')}`,
  receipt: (disk, text) =>
    text.tone === 'alarm'
      ? `<h2>${text.title}</h2><ul class="lines">${line('Свободно сейчас', gb(disk.free))}${line(
          'Кэши и временные файлы',
          `+${NBSP}${gb(sumOf(disk))}`,
        )}${line('Станет свободно', dots(disk.free + sumOf(disk)), 'total')}</ul>
        <div class="foot">${act(text.act)}<p class="soft">${SAFE}</p></div>`
      : `<h2>${text.title}</h2><ul class="lines">${line('Свободно сейчас', dots(disk.free), 'only')}</ul>
        <p class="soft">${text.say}</p><div class="foot">${act(text.act)}</div>`,
};

const card = (ctx) => {
  const text = told(ctx.data);

  return `<div class="free" data-tone="${text.tone}"><div class="in ${ctx.card}">${CARD[ctx.card](ctx.data, text)}</div></div>`;
};

const styles = `
.free { --alarm: #ff7a5c; --on-alarm: #1a0d08; --calm: #6fdc9c; --on-calm: #0b1a10; --good: light-dark(#1a6b43, #6fdc9c);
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

@container (width >= 620px) {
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

const DRIVE = { size: 930.3, isScanned: true };
const data = [
  {
    id: 'usual',
    name: 'Есть что чистить',
    value: {
      ...DRIVE,
      free: 248,
      review: 24.3,
      safe: [
        { name: 'Кэши сборок', size: 9.4 },
        { name: 'Кэш npm', size: 5.1 },
        { name: 'Временные файлы', size: 3.1 },
      ],
    },
  },
  { id: 'clean', name: 'Чистить нечего', value: { ...DRIVE, free: 265.6, review: 0, safe: [] } },
  { id: 'new', name: 'Ещё не сканировали', value: { ...DRIVE, free: 248, review: 0, safe: [], isScanned: false } },
];

export const round = {
  format: 3,
  kind: 'look',
  stage: 'cards',
  id: 'disks',
  language: 'ru',
  device: 'desktop',
  title: 'Диски и очистка',
  page: 'Диски',
  understood: [
    'Страницу открывают, чтобы освободить место, поэтому первым видно, сколько можно удалить, и кнопка очистки.',
    'Безопасное чистится одним заходом, а группа «Проверить» стоит отдельно: по каждому пункту решаете вы.',
    'Список очистки лёгкий: галочка, имя и размер. Путь, пояснение и «Открыть в Проводнике» — в подробностях строки.',
    'Карта папок остаётся, но объясняет себя: что это за папка и можно ли её убрать.',
    'Заполнение всех томов и таблица дисков остаются на вторых ролях, одно число дважды не повторяется.',
    'Без сканирования страница предлагает его начать, а блок без ответа не прячет остальные.',
    'Боковое меню и заголовок окна уже выбраны на «Обзоре», здесь меняется только сама страница.',
  ],
  references: [
    {
      id: 'daisydisk',
      origin: 'store',
      name: 'DaisyDisk',
      url: 'https://apps.apple.com/us/app/daisydisk/id411643860',
      good: 'Карта и список рядом говорят об одном: цвет сектора совпадает с точкой у имени папки и её размера',
      layout: 'слева карта, справа короткий список, внизу строка «собрано» с кнопкой удаления',
      density: 'девять папок в списке, мелочь собрана в одну строку',
      colour: 'тёмный фон, цветная только карта, красная одна кнопка',
    },
    {
      id: 'disk-diag',
      origin: 'store',
      name: 'Disk Diag: Storage Cleaner',
      url: 'https://apps.apple.com/us/app/disk-diag-storage-cleaner/id672206759',
      good: 'Кнопка сама говорит, сколько освободится: «Clean 34.09 GB»',
      layout: 'карта занимает большую часть окна, выбранное лежит узкой колонкой справа под кнопкой',
      colour: 'красная кнопка — единственное яркое пятно вне карты',
    },
    {
      id: 'disk-inspector',
      origin: 'store',
      name: 'Disk Space Analyzer: Inspector',
      url: 'https://apps.apple.com/us/app/disk-space-analyzer-inspector/id446243721',
      good: 'Итог отмеченного всегда на виду внизу, рядом с кнопкой «Review to Remove»',
      layout: 'список с галочками слева, карта справа, под ними полоса с итогом и действием',
      density: 'строка в две линии: имя с размером и мелкая папка под ними',
    },
    {
      id: 'cleaner-one',
      origin: 'store',
      name: 'Cleaner One: Disk Clean',
      url: 'https://apps.apple.com/us/app/cleaner-one-disk-clean/id1473079126',
      good: 'До сканирования на экране одна мысль и одна кнопка, а не пустые таблицы',
      layout: 'крупный заголовок, одна строка пояснения и кнопка, остальное убрано в меню',
      type: 'большой тонкий заголовок и мелкое пояснение',
    },
    {
      id: 'mono-mosaic',
      origin: 'owner',
      name: 'Тёмная мозаика с моноширинными цифрами',
      url: null,
      good: 'Плитки разного размера сами говорят, что важнее, а в каждой один показатель и его предел',
      layout: 'мозаика без пустот',
      density: 'в каждой плитке одна мысль',
    },
    {
      id: 'lime-invoices',
      origin: 'owner',
      name: 'Тёмная панель счетов с лаймовым акцентом',
      url: null,
      good: 'Яркий цвет стоит только там, где выбор или действие',
      layout: 'крупные цифры сверху, внизу список слева и подробности справа',
      type: 'крупные цифры, единица бледнее числа',
    },
    {
      id: 'system-status',
      origin: 'store',
      name: 'System Status: hw monitor',
      url: 'https://apps.apple.com/us/app/system-status-hw-monitor/id407752428',
      good: 'Заполненность диска видна полосой раньше, чем прочитано число',
      layout: 'группы одна под другой, в каждой полоса и подпись к ней',
      shape: 'толстые полосы внутри тёмных скруглённых групп',
    },
  ],
  parts: {
    free: { name: 'Сколько освободить и кнопка очистки', parent: 'page' },
    safe: { name: 'Безопасно удалить', parent: 'page' },
    review: { name: 'Проверить по одному', parent: 'page' },
    map: { name: 'Карта папок', parent: 'page' },
    volumes: { name: 'Заполнение томов', parent: 'page' },
    drives: { name: 'Состояние дисков', parent: 'page' },
  },
  sketches: [
    {
      id: 'answer-first',
      name: 'Сначала ответ',
      why: 'Очистка была в самом низу: теперь сколько освободить и кнопка стоят первыми.',
      differs: 'Сверху широкий итог с кнопкой, под ним два списка рядом, потом карта, в конце тома и диски.',
      refs: ['disk-diag', 'lime-invoices'],
      tree: [
        block('free', 3),
        row(block('safe', 2), block('review', 2)),
        block('map', 2),
        row(block('volumes'), block('drives')),
      ],
    },
    {
      id: 'list-and-map',
      name: 'Список и карта вместе',
      why: 'Карта была непонятна: рядом со списком видно, где лежит то, что вы отмечаете.',
      differs: 'Слева узкая колонка с итогом и списками, справа во всю высоту карта, под ней тома и диски.',
      refs: ['daisydisk', 'disk-inspector'],
      tree: [
        row(
          column(block('free', 2), block('safe', 2), block('review')),
          column(block('map', 3), row(block('volumes'), block('drives'))),
        ),
      ],
    },
    {
      id: 'side-total',
      name: 'Итог сбоку',
      why: 'Список тяжёлый: пока вы отмечаете пункты, сумма и кнопка не уходят с экрана.',
      differs: 'Слева главное — списки во всю ширину колонки и карта, справа столбец: итог, тома, диски.',
      refs: ['disk-inspector', 'system-status'],
      tree: [
        row(
          column(block('safe', 3), block('review', 2), block('map', 2)),
          column(block('free', 2), block('volumes'), block('drives')),
        ),
      ],
    },
    {
      id: 'volumes-strip',
      name: 'Тома полосой сверху',
      why: 'Все блоки были одинаково важны: тома сжаты в строку, и за ней сразу главное.',
      differs: 'Тонкая полоса томов, под ней крупный итог рядом со списками, ниже карта и таблица дисков.',
      refs: ['system-status', 'cleaner-one'],
      tree: [
        block('volumes'),
        row(block('free', 3), column(block('safe', 2), block('review'))),
        block('map', 2),
        block('drives'),
      ],
    },
    {
      id: 'mosaic',
      name: 'Мозаика',
      why: 'Размер плитки говорит, что важнее, и вся страница помещается почти без прокрутки.',
      differs: 'Большой итог слева, над ним ничего; справа плитки списков, а карта с дисками и томами в нижнем ряду.',
      refs: ['mono-mosaic', 'cleaner-one'],
      tree: [
        row(block('free', 3), block('safe', 2), block('review', 2)),
        row(block('map', 2), column(block('volumes'), block('drives'))),
      ],
    },
  ],
  carried: { sentAt: '2026-12-29T05:22:29.448Z', sketches: ['answer-first', 'side-total'] },
  key: 'free',
  look: { font: 'Onest', radius: 20, rctl: 22 },
  fonts: ['Handjet'],
  cards,
  card,
  styles,
  data,
};
