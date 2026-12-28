// What the whole designs show beside the verdict: made-up data of the same PC as in cards.mjs.

const HOUR = 24;
const wave = (base, swing, phase, spike = -1) =>
  Array.from({ length: HOUR }, (_, at) => {
    const lift = at === spike ? 0.22 : at === spike + 1 ? 0.12 : 0;

    return Math.min(1, base + swing * Math.sin(at / 2.6 + phase) + swing * 0.6 * Math.sin(at * 1.7 + phase) + lift);
  });

export const readings = [
  {
    ...{ id: 'cpu', icon: 'chip', name: 'Процессор', kind: 'температура', value: 46, unit: '°C', limit: 95 },
    ...{ note: 'загрузка 12 %', series: wave(0.46, 0.08, 0, 15) },
  },
  {
    ...{ id: 'gpu', icon: 'card', name: 'Видеокарта', kind: 'температура', value: 41, unit: '°C', limit: 83 },
    ...{ note: 'загрузка 3 %', series: wave(0.44, 0.05, 2, 9) },
  },
  {
    ...{ id: 'memory', icon: 'memory', name: 'Память', kind: 'занято', value: 14, unit: 'ГБ', limit: 32 },
    ...{ note: 'свободно 18 ГБ', series: wave(0.42, 0.06, 4) },
  },
  {
    ...{ id: 'network', icon: 'network', name: 'Сеть', kind: 'отклик', value: 12, unit: 'мс', limit: 100 },
    ...{ note: 'потерь нет', series: wave(0.2, 0.07, 1, 19) },
  },
];

const step = (id, name, note, act, gain) => ({ id, name, note, act, gain });
const UPDATES = step('updates', 'Обновить 4 программы', 'Поставит winget, около 5 минут', 'Обновить', '4');
const STARTUP = step('startup', 'Убрать лишнее из автозагрузки', '2 программы грузятся дольше всех', 'Выбрать', '2');
const OPTIMIZE = step('optimize', 'Вернуть 5 настроек Windows', 'После обновления они сбились', 'Посмотреть', '5');

export const todo = {
  warn: [
    step('clean', 'Освободить место на диске C', 'Временные файлы и кэши программ', 'Открыть', '23 ГБ'),
    UPDATES,
    STARTUP,
    OPTIMIZE,
  ],
  ok: [UPDATES, STARTUP, OPTIMIZE],
};

export const sections = (isWarn) => [
  { id: 'errors', icon: 'errors', name: 'Ошибки и падения', short: '2', value: '2 за 30 дней', tone: 'ok' },
  {
    ...{ id: 'disks', icon: 'disks', name: 'Диски и очистка', short: isWarn ? '89 %' : '55 %' },
    ...{ value: isWarn ? 'мало места' : 'в норме', tone: isWarn ? 'warn' : 'ok' },
  },
  { id: 'runners', icon: 'runners', name: 'Раннеры и Docker', short: '1', value: '1 в работе', fact: 'свободны', tone: 'ok' },
  { id: 'sensors', icon: 'sensors', name: 'Датчики', short: '46°', value: 'в норме', tone: 'ok' },
  { id: 'startup', icon: 'startup', name: 'Автозагрузка', short: '14', value: '14 программ', fact: '2 тяжёлые', tone: 'ok' },
  { id: 'updates', icon: 'updates', name: 'Обновления', short: '4', value: '4 доступно', fact: '1 важное', tone: 'ok' },
  { id: 'network', icon: 'network', name: 'Сеть', short: '12 мс', value: 'в норме', tone: 'ok' },
  { id: 'optimize', icon: 'optimize', name: 'Оптимизация', short: '31/36', value: '31 из 36', fact: '5 сбились', tone: 'ok' },
];

// What takes the disk, in GB of 465; `back` is what a cleanup returns
export const usage = {
  warn: [
    { id: 'apps', name: 'Программы', size: 214 },
    { id: 'system', name: 'Windows', size: 96 },
    { id: 'files', name: 'Ваши файлы', size: 82 },
    { id: 'back', name: 'Можно убрать', size: 23 },
    { id: 'free', name: 'Свободно', size: 50 },
  ],
  ok: [
    { id: 'apps', name: 'Программы', size: 98 },
    { id: 'system', name: 'Windows', size: 92 },
    { id: 'files', name: 'Ваши файлы', size: 60 },
    { id: 'back', name: 'Можно убрать', size: 5 },
    { id: 'free', name: 'Свободно', size: 210 },
  ],
};

export const crashes = Array.from({ length: 30 }, (_, day) => (day === 6 || day === 17 ? 1 : 0));

const rect = (x, y, w, h) => `M${x} ${y}h${w}v${h}h-${w}z`;
export const ICONS = {
  overview: [rect(3, 3, 7, 9), rect(14, 3, 7, 5), rect(14, 12, 7, 9), rect(3, 16, 7, 5)],
  errors: ['m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3', 'M12 9v4', 'M12 17h.01'],
  disks: [
    'M22 12H2',
    'M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z',
    'M6 16h.01',
    'M10 16h.01',
  ],
  runners: [rect(2, 2, 20, 8), rect(2, 14, 20, 8), 'M6 6h.01', 'M6 18h.01'],
  sensors: ['M14 4v10.54a4 4 0 1 1-4 0V4a2 2 0 0 1 4 0z'],
  startup: ['M12 2v10', 'M18.4 6.6a9 9 0 1 1-12.77.04'],
  updates: [
    'M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8',
    'M21 3v5h-5',
    'M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16',
    'M8 16H3v5',
  ],
  network: ['M12 20h.01', 'M2 8.82a15 15 0 0 1 20 0', 'M5 12.859a10 10 0 0 1 14 0', 'M8.5 16.429a5 5 0 0 1 7 0'],
  optimize: [
    'M4 14a1 1 0 0 1-.78-1.63l9.9-10.2a.5.5 0 0 1 .86.46l-1.92 6.02A1 1 0 0 0 13 10h7a1 1 0 0 1 .78 1.63l-9.9 10.2a.5.5 0 0 1-.86-.46l1.92-6.02A1 1 0 0 0 11 14z',
  ],
  settings: ['M10 5H3', 'M12 19H3', 'M14 3v4', 'M16 17v4', 'M21 12h-9', 'M21 19h-5', 'M21 5h-7', 'M8 10v4', 'M8 12H3'],
  chip: [rect(6, 6, 12, 12), rect(10, 10, 4, 4), 'M9 2v4', 'M15 2v4', 'M9 18v4', 'M15 18v4', 'M2 9h4', 'M2 15h4', 'M18 9h4', 'M18 15h4'],
  card: [rect(2, 6, 20, 11), 'M6 17v3', 'M10 17v3', 'M15.5 9a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5z', 'M6 10h4'],
  memory: [rect(2, 7, 20, 9), 'M6 16v3', 'M10 16v3', 'M14 16v3', 'M18 16v3', 'M7 10v3', 'M12 10v3', 'M17 10v3'],
  minimize: ['M5 12h14'],
  maximize: [rect(5, 5, 14, 14)],
  close: ['M18 6 6 18', 'm6 6 12 12'],
};
