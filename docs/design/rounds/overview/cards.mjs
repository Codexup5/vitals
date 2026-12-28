// The second stage of the Overview round: five styles of the verdict block. Every style holds the same content, so the
// owner compares the look alone: the verdict, its reason, one action and the state of the whole system. The data are
// made up.

const detail = (id, name, value, limit, unit, share, word, tone = 'ok') => ({
  ...{ id, name, value, limit, unit, share, word, tone },
});
// A disk is read by what is free, its bar by what is taken
const disk = (free, taken, share, word, tone) => ({
  ...detail('disk', 'Диск C', taken, 465, 'ГБ', share, word, tone),
  ...{ free, label: 'Свободно на C', brief: `${free}&nbsp;ГБ`, amount: `${share}&nbsp;%`, title: 'Диск C, занято' },
});
const DETAILS = [
  detail('cpu', 'Процессор', 46, 95, '°C', 48, 'в норме'),
  detail('gpu', 'Видеокарта', 41, 83, '°C', 49, 'в норме'),
  detail('memory', 'Память', 14, 32, 'ГБ', 44, 'в норме'),
  detail('network', 'Отклик сети', 12, 100, 'мс', 12, 'в норме'),
];
const EVENTS = [
  { day: 2, name: 'Сбой игры', date: '16 дек', tone: 'past' },
  { day: 6, name: 'Очистка 12 ГБ', date: '20 дек', tone: 'past' },
  { day: 10, name: 'Обновления', date: '24 дек', tone: 'past' },
];

// Free space on the disk by days, in GB: it falls, a cleanup gives 12 back, then 18 go in a week
const DAYS = 30;
const falling = Array.from({ length: DAYS }, (_, day) => (day < 21 ? 150 - day * 4.4 : 74 - (day - 21) * 3));
const steady = Array.from({ length: DAYS }, (_, day) => 222 - day * 0.4);

export const data = [
  {
    id: 'attention',
    name: 'На диске мало места',
    value: {
      tone: 'warn',
      verdict: 'Нужно внимание',
      say: 'ПК работает нормально, но на диске C мало места',
      why: 'Свободно 50 из 465 ГБ, за неделю ушло 18 ГБ.',
      month: falling,
      act: 'Освободить место',
      gain: 'Можно вернуть около 23 ГБ',
      details: [disk(50, 415, 89, 'мало места', 'warn'), ...DETAILS],
      events: [...EVENTS, { day: 13, name: 'Мало места на C', date: 'сегодня', tone: 'warn' }],
    },
  },
  {
    id: 'well',
    name: 'Всё хорошо',
    value: {
      tone: 'ok',
      verdict: 'Всё в порядке',
      say: 'ПК работает нормально, делать ничего не нужно',
      why: '12 дней без сбоев, на диске C свободно 210 ГБ.',
      month: steady,
      act: 'Посмотреть отчёт',
      gain: 'Последняя проверка 2 минуты назад',
      details: [disk(210, 255, 55, 'в норме', 'ok'), ...DETAILS],
      events: [...EVENTS, { day: 13, name: 'Всё спокойно', date: 'сегодня', tone: 'ok' }],
    },
  },
];

const variant = (id, name, why, differs, refs, allows) => ({ id, name, why, differs, refs, ...(allows && { allows }) });
const leave = (rule, ref, why) => ({ rule, part: 'verdict', ref, why });

export const cards = [
  variant(
    'signal',
    'Цвет говорит сам',
    'Состояние ПК видно ещё до чтения: весь блок залит цветом вердикта.',
    'Зелёный, когда всё хорошо, янтарный, когда нужно внимание. Рядом точечный экран: как менялось свободное место.',
    ['pixel-widgets'],
  ),
  variant(
    'lime',
    'Один яркий цвет',
    'Сразу понятно, что нажать: лаймовый стоит только на действии.',
    'Тёмная панель, в ней светлый лист со всей системой: строка с проблемой выделена капсулой.',
    ['lime-invoices'],
  ),
  variant(
    'week',
    'Лента двух недель',
    'Видно, как ПК работал в последнее время: сбои, очистки и обновления стоят на одной ленте.',
    'Тёплый серый фон, мягкие капсулы, жёлтый только у того, что требует внимания сегодня.',
    ['cardio-timeline'],
  ),
  variant(
    'panel',
    'Приборная панель',
    'Вся система одним взглядом, для того, кто сначала читает цифры.',
    'Моноширинные цифры с пределом рядом, плитки разного размера, прямые углы и приглушённый синий.',
    ['mono-mosaic'],
    [
      leave('big-number', 'mono-mosaic', 'крупная цифра с мелким пределом и есть приём этой картинки'),
      leave('equal-cards', 'mono-mosaic', 'малые плитки равны между собой, а вердикт и диск крупнее'),
    ],
  ),
  variant(
    'words',
    'Человеческими словами',
    'Не нужно разбираться в цифрах: фраза говорит, что не так, а полосы показывают остальное.',
    'Спокойный стиль Windows с синим действием, как в панели сейчас. Крупная фраза, под ней шкалы.',
    ['healia', 'windows-layout'],
  ),
];

const each = (list, draw) => list.map(draw).join('');
const bar = ({ share, tone }) => `<i class="bar" data-tone="${tone}"><i style="width:${share}%"></i></i>`;
const action = ({ act }) => `<button type="button" class="act">${act}</button>`;
const brief = (one) => one.brief ?? `${one.value}&nbsp;${one.unit}`;
const amount = (one) => one.amount ?? brief(one);
const ofLimit = ({ value, limit, unit }) => `${value} <small>/ ${limit}&nbsp;${unit}</small>`;

// The free space of a month as columns of dots, the highest day fills the screen
const ROWS = 12;
const dotsOf = (month) => {
  const top = Math.max(...month);

  return month
    .flatMap((free, day) =>
      Array.from({ length: ROWS }, (_, row) => {
        const isLit = ROWS - row <= Math.max(1, Math.round((free / top) * (ROWS - 1)));

        return `<rect x="${day * 10 + 1}" y="${row * 10 + 1}" width="7" height="7" rx="2"${isLit ? ' class="lit"' : ''}/>`;
      }),
    )
    .join('');
};
const measures = ({ details }) =>
  each(
    details,
    (one) => `<div data-tone="${one.tone}"><dt>${one.label ?? one.name}</dt><dd>${brief(one)}</dd></div>`,
  );

const CARD = {
  signal: (now) => `<section class="vp signal" data-tone="${now.tone}">
    <div class="signal-main">
      <div class="signal-words">
        <h2>${now.verdict}</h2>
        <p class="say">${now.say}. ${now.why}</p>
        <div class="acts">${action(now)}<span>${now.gain}</span></div>
      </div>
      <figure class="screen">
        <svg viewBox="0 0 ${DAYS * 10} ${ROWS * 10}" role="img" aria-label="Свободное место на диске C за 30 дней">${dotsOf(now.month)}</svg>
        <figcaption><span>Свободно на C, 30 дней</span><b>${brief(now.details[0])}</b></figcaption>
      </figure>
    </div>
    <dl class="line">${measures(now)}</dl>
  </section>`,

  lime: (now) => `<section class="vp lime" data-tone="${now.tone}">
    <div><h2>${now.verdict}</h2><p class="say">${now.say}</p></div>
    <div class="sheet">
      <ul class="rows">${each(
        now.details,
        (one) => `<li data-tone="${one.tone}"><span>${one.name}</span><em>${one.word}</em><b>${amount(one)}</b></li>`,
      )}</ul>
      <div class="focus">
        <h3>Свободно на диске C</h3>
        <p class="figure">${now.details[0].free} <small>/ ${now.details[0].limit}&nbsp;ГБ</small></p>
        ${bar({ ...now.details[0], share: 100 - now.details[0].share })}
        <div class="acts">${action(now)}<span>${now.gain}</span></div>
      </div>
    </div>
  </section>`,

  week: (now) => `<section class="vp week" data-tone="${now.tone}">
    <header>
      <div><h2>${now.verdict}</h2><p class="say">${now.say}. ${now.why} ${now.gain}.</p></div>
      <div class="acts">${action(now)}</div>
    </header>
    <dl class="line">${measures(now)}</dl>
    <ol class="ribbon">${each(
      now.events,
      ({ day, name, date, tone }) =>
        `<li data-tone="${tone}" style="--day:${day}"><i></i><b>${name}</b><span>${date}</span></li>`,
    )}</ol>
  </section>`,

  panel: (now) => `<section class="vp panel" data-tone="${now.tone}">
    <div class="tile lead">
      <h2>${now.verdict}</h2>
      <p class="say">${now.say}.</p>
      <p>${now.why} ${now.gain}.</p>
      <div class="acts">${action(now)}</div>
    </div>
    ${each(
      now.details,
      (one) => `<div class="tile" data-id="${one.id}" data-tone="${one.tone}">
        <h3>${one.title ?? one.name}${one.tone === 'warn' ? `<em>${one.word}</em>` : ''}</h3><p class="figure">${ofLimit(one)}</p>${bar(one)}
      </div>`,
    )}
  </section>`,

  words: (now) => `<section class="vp words" data-tone="${now.tone}">
    <div class="told">
      <p class="mark"><i></i>${now.verdict}</p>
      <h2>${now.say}</h2>
      <p class="say">${now.why} ${now.gain}.</p>
      <div class="acts">${action(now)}</div>
    </div>
    <ul class="scales">${each(
      now.details,
      (one) => `<li data-tone="${one.tone}"><span>${one.name}</span>${bar(one)}<b>${ofLimit(one)}</b></li>`,
    )}</ul>
  </section>`,
};

export const drawStyle = (ctx) => `<div class="v">${CARD[ctx.card](ctx.data)}</div>`;

export const styles = `
/* The grey blocks around the card take their true places: the menu is 232 px wide beside the rest, and stands over it
   where there is no room for both */
.sketch > .sketch-row { flex-wrap: wrap; }
.sketch-row > [data-part='nav'] { flex: 1 1 232px !important; }
.sketch-row > .sketch-column { flex: 999 1 560px !important; }
.sketch-column > .sketch-row { min-height: 240px; }

.v { container-type: inline-size; text-align: left; }
.vp { display: grid; gap: 24px; box-sizing: border-box; padding: 28px; border-radius: 24px; font-size: 14px;
  line-height: 1.45; }
.vp *, .vp *::before { box-sizing: border-box; }
.vp h2, .vp h3, .vp p, .vp dl, .vp dd, .vp ul, .vp ol, .vp figure { margin: 0; padding: 0; list-style: none; }
.vp h2 { font-size: 32px; font-weight: 600; line-height: 1.15; letter-spacing: -.01em; text-wrap: balance; }
.vp h3 { font-size: 14px; font-weight: 500; }
.vp small { font-size: 14px; font-weight: 400; }
.vp .say { max-width: 60ch; margin-top: 8px; font-size: 16px; }
.vp .acts { display: flex; flex-wrap: wrap; gap: 12px 16px; align-items: center; }
.vp .act { min-height: 44px; padding: 0 20px; border: 0; border-radius: 22px; background: var(--act); color: var(--on-act);
  font: inherit; font-size: 15px; font-weight: 600; cursor: pointer; }
.vp .act:focus-visible { outline: 2px solid var(--ink); outline-offset: 2px; }
.vp { background: var(--ground); color: var(--ink); }
.vp dd, .vp b, .vp .figure { font-variant-numeric: tabular-nums; }
.vp .line { display: flex; flex-wrap: wrap; gap: 12px 36px; justify-content: space-between; }
.vp .line dt { color: var(--soft); font-size: 13px; }
.vp .line dd { font-size: 18px; font-weight: 600; }
.vp .bar { display: block; height: 8px; overflow: hidden; border-radius: 4px; background: var(--track); }
.vp .bar i { display: block; height: 100%; border-radius: 4px; background: var(--fill); }
.vp .bar[data-tone='warn'] i { background: var(--warn); }
.vp header { display: flex; flex-wrap: wrap; gap: 16px 24px; align-items: flex-start; justify-content: space-between; }

/* The colour is the verdict */
.signal { --ground: light-dark(#ffb52e, #e39d22); --ink: #1c1300; --soft: light-dark(#4d3600, #3a2800); --act: #1c1300; --on-act: #fff; --screen: #2a1d02;
  --dot: #4a3711; --lit: #ffc552; }
.signal[data-tone='ok'] { --ground: light-dark(#b9ec5a, #a3d648); --ink: #111a00; --soft: light-dark(#34480a, #293a06); --act: #111a00; --screen: #1a2604;
  --dot: #34461a; --lit: #c9f573; }
.signal-main { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 380px); gap: 28px; }
.signal-words { display: flex; flex-direction: column; align-items: flex-start; }
.signal h2 { font-size: 44px; }
.signal .acts { margin-top: auto; padding-top: 20px; }
.signal .line { padding-top: 20px; border-top: 1px solid color-mix(in srgb, var(--ink) 25%, transparent); }
.vp .screen { padding: 16px; border-radius: 16px; background: var(--screen); color: #fff; }
.vp .screen svg { display: block; width: 100%; height: auto; }
.screen rect { fill: var(--dot); stroke: none; }
.screen .lit { fill: var(--lit); }
.screen figcaption { display: flex; justify-content: space-between; margin-top: 12px; font-size: 13px; }

.signal .line [data-tone='warn'] dd { width: fit-content; padding: 0 10px; margin-left: -10px; border-radius: 13px; background: var(--ink);
  color: #fff; }

/* One bright colour, on the action only */
.lime { --ground: #161a23; --ink: #fff; --soft: #b4bac8; --act: #a8f523; --on-act: #101600; --track: #3a4152;
  --warn: #ffb52e; --fill: #a8b0c2; }
.lime .say { color: var(--soft); }
.lime .sheet { display: grid; grid-template-columns: minmax(0, 1.25fr) minmax(0, 1fr); gap: 12px; padding: 12px;
  border-radius: 20px; background: #f6f7f9; color: #161a23; }
.lime .rows li { display: grid; grid-template-columns: minmax(0, 1fr) auto 84px; gap: 12px; align-items: center;
  min-height: 40px; padding: 0 16px; border-radius: 20px; }
.lime .rows em { color: #525a6b; font-size: 13px; font-style: normal; }
.lime .rows b { font-weight: 600; text-align: right; }
.lime .rows [data-tone='warn'] { background: #161a23; color: #fff; }
.lime .rows [data-tone='warn'] em { padding: 2px 10px; border-radius: 12px; background: #ffb52e; color: #1c1300; }
.lime .focus { display: grid; gap: 8px; align-content: center; padding: 16px 20px; border-radius: 14px;
  background: #161a23; color: #fff; }
.lime .focus .bar { margin: 4px 0 8px; }
.lime .focus span { color: var(--soft); }
.lime .figure { font-size: 28px; font-weight: 500; line-height: 1.2; }

/* Two weeks on a ribbon */
.week { --ground: light-dark(#e2e1da, #2a2b2c); --ink: light-dark(#1d1f1e, #f3f2ec); --soft: light-dark(#52534e, #b9b8b0);
  --act: light-dark(#1d1f1e, #f3f2ec); --on-act: light-dark(#fff, #1d1f1e); --lane: light-dark(#a9a89f, #5b5c5a);
  --chip: light-dark(#f5f4ef, #3a3b3c); }
.week .say { color: var(--soft); }
.week .line { padding: 14px 20px; border-radius: 20px; background: var(--chip); }
.week .line [data-tone='warn'] dd { width: fit-content; padding: 0 10px; margin-left: -10px; border-radius: 13px; background: #f2f03a;
  color: #1d1f1e; }
.ribbon { position: relative; display: block; height: 92px; }
.ribbon::before { content: ''; position: absolute; top: 11px; right: 0; left: 0; height: 2px; background: var(--lane); }
.ribbon li { position: absolute; top: 0; left: calc(var(--day) / 16 * 100%); display: grid; gap: 2px;
  justify-items: start; }
.ribbon li i { width: 24px; height: 24px; margin-bottom: 6px; border: 6px solid var(--ground); border-radius: 50%;
  background: var(--soft); box-shadow: inset 0 0 0 0 var(--soft); }
.ribbon li b { font-weight: 600; }
.ribbon li span { color: var(--soft); font-size: 13px; }
.ribbon [data-tone='warn'] i { border: 0; background: #f2f03a; outline: 2px solid #1d1f1e; outline-offset: -2px; }
.ribbon [data-tone='warn'] b { padding: 2px 12px; border-radius: 14px; background: #f2f03a; color: #1d1f1e; }
.ribbon [data-tone='warn'] span { padding-left: 12px; }
.ribbon [data-tone='ok'] i { border: 0; background: #6cb75c; }

/* Instruments */
.panel { --ground: light-dark(#d9d9d3, #101114); --ink: light-dark(#17181b, #f4f3ea); --soft: light-dark(#4b4d52, #b3b3ab);
  --cell: light-dark(#f3f3ee, #1f2024); --track: light-dark(#c9c9c1, #3b3c41); --fill: light-dark(#4a6088, #7f97c4);
  --warn: #a34a00; --act: #f4f3ea; --on-act: #17181b;
  grid-template-columns: minmax(0, 2fr) repeat(3, minmax(0, 1fr)); gap: 8px; padding: 8px; border-radius: 8px;
  font-family: 'JetBrains Mono', Consolas, monospace; }
.panel .tile { display: flex; flex-direction: column; gap: 10px; min-height: 128px; padding: 16px; border-radius: 4px;
  background: var(--cell); }
.panel .figure { margin-top: auto; font-size: 30px; line-height: 1.1; }
.panel h3 { display: flex; flex-wrap: wrap; gap: 4px 12px; justify-content: space-between; }
.panel h3 em { padding: 0 8px; background: #a34a00; color: #fff; font-style: normal; }
.panel small { color: var(--soft); }
.panel .bar, .panel .bar i { height: 4px; border-radius: 0; }
.panel .lead { grid-row: span 2; background: #4a6088; color: #fff; }
.panel .lead h2 { font-size: 34px; font-weight: 400; }
.panel .lead .say { margin: 0; font-size: 15px; }
.panel .lead .acts { margin-top: auto; padding-top: 8px; }
.panel .act { border-radius: 4px; }
.panel [data-id='disk'] { grid-column: span 2; }
.panel .tile[data-tone='warn'] { --soft: #3a3a33; --track: #8f8f83; background: #c9c8b8; color: #17181b; }

/* In words, in the look the panel has now */
.words { --ground: light-dark(#fbfbfb, #2b2b2b); --ink: light-dark(#1b1b1b, #fff); --soft: light-dark(#5c5c5c, #c5c5c5);
  --act: light-dark(#005fb8, #4cc2ff); --on-act: light-dark(#fff, #000); --track: light-dark(#e3e3e3, #454545);
  --fill: light-dark(#767676, #a8a8a8); --warn: light-dark(#b86e00, #fcc419);
  grid-template-columns: minmax(0, 1.1fr) minmax(0, 1fr); gap: 40px; align-items: center;
  border: 1px solid light-dark(#dedede, #3a3a3a); border-radius: 20px; }
.words .mark { display: flex; gap: 8px; align-items: center; margin-bottom: 12px; font-size: 20px;
  font-weight: 600; }
.words .mark i { width: 16px; height: 16px; border-radius: 50%; background: #5aa64d; }
.words[data-tone='warn'] .mark i { background: var(--warn); }
.words .say { color: var(--soft); font-size: 15px; }
.words .acts { margin-top: 20px; }
.words .act { border-radius: 8px; }
.scales { display: grid; gap: 4px; }
.scales li { display: grid; grid-template-columns: 104px minmax(0, 1fr) 104px; gap: 16px; align-items: center;
  min-height: 40px; }
.scales b { font-weight: 600; text-align: right; white-space: nowrap; }
.scales small { color: var(--soft); font-size: 13px; }

@container (max-width: 760px) {
  .vp { gap: 16px; padding: 16px; }
  .vp h2, .signal h2, .panel .lead h2 { font-size: 26px; }
  .signal-main, .lime .sheet, .words { grid-template-columns: minmax(0, 1fr); }
  .lime .sheet { padding: 8px; }
  .lime .rows li { padding: 0 12px; }
  .panel { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px; padding: 8px; }
  .panel .lead, .panel [data-id='disk'] { grid-column: 1 / -1; }
  .panel .figure { font-size: 24px; }
  .ribbon { display: grid; gap: 12px; height: auto; }
  .ribbon::before { top: 12px; bottom: 12px; left: 11px; right: auto; width: 2px; height: auto; }
  .ribbon li { position: relative; left: 0; grid-template-columns: 24px auto auto; gap: 12px; align-items: center;
    justify-content: start; }
  .ribbon li i { margin: 0; }
  .ribbon [data-tone='warn'] span { padding-left: 0; }
  .scales li { grid-template-columns: 92px minmax(0, 1fr) 100px; gap: 12px; }
}
`;
