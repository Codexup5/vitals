// The made-up PC of the Disks round: no figure of a real one. `safe` is ticked from the start, `check` never is.

export const NBSP = '\u00a0';
export const digits = (value) => value.toFixed(1).replace('.', ',');
export const gb = (value) => `${digits(value)}${NBSP}ГБ`;
export const each = (list, draw) => list.map(draw).join('');
export const total = (list) => list.reduce((sum, { size }) => sum + size, 0);

const item = (id, name, size, note, path, rest) => ({ id, name, size, note, path, ...rest });
const SAFE = [
  item('builds', 'Кэши сборок', 11.2, 'Создадутся снова при следующей сборке.', 'AppData\\Local\\build-cache'),
  item('npm', 'Кэш npm', 6.3, 'npm скачает нужное заново.', 'AppData\\Local\\npm-cache'),
  item('temp', 'Временные файлы', 2.7, 'Остались от закрытых программ.', 'AppData\\Local\\Temp'),
  item('reports', 'Отчёты о сбоях', 1.2, 'Нужны только разработчикам программ.', 'AppData\\Local\\CrashDumps'),
];
const CHECK = [
  item('docker', 'Образ Docker', 14.2, 'Сожмите вручную: остановите Docker и сожмите образ.', 'AppData\\Local\\Docker', {
    isManual: true,
  }),
  item('old', 'Старые сборки проектов', 6.9, 'Проекты не менялись больше трёх месяцев.', 'Projects'),
  item('downloads', 'Загрузки старше полугода', 3.2, 'Посмотрите, нет ли там нужных документов.', 'Downloads'),
];

// `\u00ad` is where a long name may break in a narrow tile. `can` says whether a folder may go: safe, check or keep; `kind` is its category
const folder = (id, name, size, can, kind, note) => ({ id, name, size, can, kind, note });
const FOLDERS = [
  folder('projects', 'Проекты', 61, 'keep', 'code', 'Ваш код. Vitals предложит только старые сборки внутри.'),
  folder('media', 'Видео и фото', 44, 'keep', 'files', 'Ваши личные файлы. Vitals их не трогает.'),
  folder('docker', 'Docker', 38, 'check', 'tools', 'Образы и контейнеры. Лишнее можно сжать, но вручную.'),
  folder('programs', 'Про\u00adграммы', 27.6, 'keep', 'tools', 'Их настройки и профили. Без них программы забудут вас.'),
  folder('downloads', 'Загрузки', 22.4, 'check', 'files', 'Скачанные файлы. Часть лежит больше полугода.'),
  folder('caches', 'Кэши и временное', 21.4, 'safe', 'caches', 'Копии для скорости и остатки закрытых программ. Нужное создастся заново.'),
  folder('documents', 'Доку\u00adменты', 18.2, 'keep', 'files', 'Ваши личные файлы. Vitals их не трогает.'),
];

const volume = (id, name, used, size) => ({ id, name, used, size });
const drive = (id, name, note) => ({ id, name, note });
const PC = {
  size: 476.4,
  free: 96,
  isScanned: true,
  safe: SAFE,
  check: CHECK,
  folders: FOLDERS,
  volumes: [volume('c', 'C, система', 380.4, 476.4), volume('d', 'D, проекты', 512.8, 931.5), volume('e', 'E, архив', 298.1, 931.5)],
  drives: [
    drive('nvme', 'NVMe, 500 ГБ', { heat: 41, wear: 3, hours: '6 210' }),
    drive('ssd', 'SSD, 1 ТБ', { heat: 34, wear: 7, hours: '14 380' }),
    drive('hdd', 'HDD, 1 ТБ', { heat: 36, wear: null, hours: '21 050' }),
  ],
};

export const data = [
  { id: 'usual', name: 'Есть что чистить', value: PC },
  { id: 'clean', name: 'Чистить нечего', value: { ...PC, free: 117.4, safe: [], check: [] } },
  { id: 'new', name: 'Ещё не сканировали', value: { ...PC, isScanned: false } },
];

// The page after the presses: what is ticked, what is already deleted, what the ticks add up to
export const seen = (value, ui = {}) => {
  const ticks = ui.ticks ?? {};
  const isScanned = value.isScanned || ui.isScanned === true;
  const isLeft = ({ id }) => !(ui.gone ?? []).includes(id);
  const [safe, check] = [value.safe.filter(isLeft), value.check.filter(isLeft)];
  const picked = isScanned
    ? [...safe.filter(({ id }) => ticks[id] !== false), ...check.filter(({ id }) => ticks[id] === true)]
    : [];
  const freed = total([...value.safe, ...value.check].filter((one) => !isLeft(one)));

  const free = value.free + freed;
  // the map and the volumes follow what is left: no cache to delete, no folder to check, less space used
  const folders = value.folders
    .map((one) => (one.id === 'caches' ? { ...one, size: total(safe) } : one))
    .filter(({ size }) => size > 0)
    .map((one) => (one.can === 'check' && check.length === 0 ? { ...one, can: 'keep', note: 'Проверено: лишнего нет.' } : one));
  const volumes = value.volumes.map((one) => (one.id === 'c' ? { ...one, used: value.size - free } : one));

  return { ...value, isScanned, safe, check, picked, freed, free, folders, volumes, sum: total(picked) };
};
