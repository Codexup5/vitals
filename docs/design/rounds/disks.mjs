// The design round of the Disks page, at its third stage: two grey layouts and two styles of the key block are taken, the
// owner is asked for a whole design and its settings.
// The answers of the owner of 2026-12-29 lead it: the page says first what can be deleted; today the cleanup is at the
// very bottom, the folder map explains nothing and everything has equal weight. The look comes from the round `overview`
// (design `pixel`). The page texts are in Russian: the owner reads the page to choose.

import { card, cards, styles } from './disks/cards.mjs';
import { act, designs, layouts, render, settings } from './disks/designs.mjs';
import { data } from './disks/facts.mjs';
import { sheet } from './disks/sheet.mjs';

const block = (part, weight = 1) => ({ part, weight });
const row = (...members) => ({ row: members });
const column = (...members) => ({ column: members });

export const round = {
  format: 3,
  kind: 'look',
  stage: 'designs',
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
  carried: {
    sentAt: '2026-12-29T05:56:19.224Z',
    sketches: ['answer-first', 'side-total'],
    cards: ['verdict', 'screen'],
  },
  key: 'free',
  // The look the owner accepted on Overview
  look: {
    ...{ font: 'Onest', mono: 'same', text: 14, small: 13, h1: 30, h2: 16, lead: 1.4, quiet: 'strong' },
    ...{ ground: 'deep', radius: 20, rctl: 22, icons: 18, row: 40, padc: 20, gap: 12, pad: 16 },
  },
  fonts: ['Handjet'],
  cards,
  card,
  styles: `${styles}\n${sheet}`,
  data,
  designs,
  layouts,
  settings,
  render,
  act,
};
