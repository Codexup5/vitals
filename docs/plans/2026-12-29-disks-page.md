# Plan: Disks page that says first what can be deleted

The work runs on `docs/disks-round`, so the PR carries the design round too (no issue number: see Risks). Done means every
Acceptance criterion holds. Each step is its own commit, and its step gates are green after it, except step 7, whose tests
stay red until step 8; `kit-verify` runs once at the end of the run. The file is deleted after the merge.

Step 2 is a session step near the start (a canon edit) and step 15 a session step at the end, before the PR. Steps 1 and
3–14 are the run.

The design is `fused` ("Вердикт с экраном") of the round `disks`: `docs/design/rounds/disks/designs.mjs` (markup, texts,
states), `docs/design/rounds/disks/cards.mjs` (the verdict, `told()`), `docs/design/rounds/disks/sheet.mjs` (`.d-fused`,
`.l-fused` and the general blocks), `docs/design/rounds/disks/facts.mjs` (sample facts). The settings are the defaults of the
round: proof dots, headline "can", action "Очистить", details on press, review list open, map tiles, colour "can", map
height 300, volumes as bars, drives as two lines. Its older pictures show dotted volumes: bars are right.

## Acceptance

- The page `/disks` stands in this order: the heading with the time of the scan and "Scan again", the verdict at full width (words and one button on the left, the dark panel with 100 squares and the big dotted digits on the right), then two columns 1 : 1.1 with "Safe to delete" above "Check one by one" on the left and the folder map on the right, then the volumes as bars beside the drives as two lines. Oracle: design — design `fused` of the round `disks`, route `/disks`: open the page with a scan result, read it top to bottom, open and close one row, press three map tiles; walked in the running Tauri window over CDP (step 15), not in a browser, because without the core the route shows only its error state
- The verdict has its states: never scanned, scanning, items ticked, own files ticked, nothing ticked, nothing to clean, preparing the list, cleaning, freed, nothing deleted, cleanup failed. Each has the words of D12 and at most one button. Oracle: design — `told()` of `docs/design/rounds/disks/cards.mjs`, route `/disks`: walk the states in the order of step 15; in the Tauri window, not in a browser
- Loading shows still blocks in the shape of the page; a failed first answer shows the banner with a retry; a failed refresh keeps the last answer under the banner; no volume or no drive data shows a sentence and "Retry" in its own block and the rest of the page works. Oracle: design — the states `loading` and `failed` of `docs/design/rounds/disks/designs.mjs`, route `/disks`: step 15, in the Tauri window, not in a browser
- Under a window width of 1080 px the page is one column in the order verdict, safe, check, map, volumes, drives; at 720x520 nothing is cut and nothing scrolls sideways, in both themes and both languages. Oracle: design — the phone sheet of design `fused`, route `/disks`: step 15, in the Tauri window, not in a browser
- As soon as a scan result is there, every shown safe item with a size above zero is ticked; nothing of the check group is; an item to do by hand has no tick at all; an item that the page does not show is never ticked. Oracle: spec — the owner's decision of 2026-12-29 (D4), expected values in the table of D4
- A tick the user changed survives a refresh of the page data for the same scan; a new scan result starts from the safe ticks again; the items of a finished cleanup stay unticked until the next scan. Oracle: spec — the rule of D4, cases T4 to T7
- For drive C of 500 GiB with 100 free and the items of D4, the default ticks give "Up to 10.0 GB can be freed", 80 squares in use of which 2 turn green, "Free on C" 100.0 and "After cleanup" up to 108.0. Oracle: formula — the table of D5: after = min(total, free + ticked bytes on the system drive); green = 0 when that sum is 0, else max(1, round(sum / total x 100))
- Nothing is deleted without the dialog: "Clean" calls `CLEANUP_PREVIEW` with the ticked ids only, the dialog lists the items of the answer with their sizes and the total, and only its "Delete" calls `CLEANUP_RUN` with the plan id of that answer; "Cancel" and Esc delete nothing and keep the ticks. Oracle: spec — the owner's constraint of 2026-12-29 and `.claude/rules/rust.md`, safety of actions; the dialog cases are in D6
- The map shows at most nine groups, each with its name, size and a word ("can be deleted", "check yourself", "do not touch as a whole"); a pressed group shows its word, one sentence and up to three biggest folders with their size and "Open in Explorer"; the sum of the groups equals the sum of the scan tiles. Oracle: spec — the owner's decision of 2026-12-29 and the rule table of D7
- The words stay honest: temporary files are said to be older than 7 days, a partly freed cache says "up to", and projects never read "can be deleted". Oracle: spec — the texts of D12 in both languages
- Keyboard and screen reader reach everything: the ticks are native checkboxes, a chevron carries `aria-expanded`, a map tile `aria-pressed` and a full label, the verdict sentence is a live region, the running counter of a scan is not. Oracle: spec — `.claude/rules/ui.md` section 5
- Controls of this page and of its dialog have a radius of 12 px and its glyphs are 15 px; on every other page and in the side menu they stay 22 px and 18 px. Oracle: spec — the owner's decisions of 2026-12-29 (D2, D3)
- Every file of this page is at most 400 lines. Oracle: spec — the owner's constraint of 2026-12-29
- The exe is at most 9 MiB, the installer 4 MiB, the .wasm 2 MiB. Oracle: spec — the budgets of `docs/perf-baseline.md`

## Decisions and trade-offs

The owner decided the design, D2, D3, D4 (the default ticks) and D7 (groups, not paths) on 2026-12-29; the rest are the planner's.
Approving this plan also approves two things: the canon edit of step 2 (D9) and the losses of D10.

- **D1 Files by responsibility, the parent files stay where they are.** `views/disks.rs` and `ui/disks.rs` stay as the parent modules and get children in `views/disks/` and `ui/disks/`. Alternative: `mod.rs`, as in `vitals-win`; rejected because `kit-debt.json` knows `ui/disks.rs` by its path as a logic file with no test, and a renamed and rewritten file would turn that known debt into a new finding. For the same reason a new file in `ui/disks/` holds only `#[component]` functions (closures inside are fine); plain functions that call the core stay in `ui/disks.rs`, and anything that decides goes to `views/disks/` with its own tests. `Tone` stays at `views::disks::Tone`: about twenty files import it. `texts.rs` is not split: Russian text in another file needs a new line in `cyrillic.allow` of `kit.json`, which is canon and needs the owner's explicit yes; the disks texts stay in the catalog, where a missing text does not compile.
- **D2 Radius 12 px on this page only.** A new token `radius.button` of 12 px, and `.page.disks { --radius-control: var(--radius-button); }`. The confirmation dialog is covered: it is drawn inside the page element, so it inherits the property and the shared component does not change. A departure from the canon (a control is 22), so it has a row in `docs/deviations.md`. Alternative: a radius written per button; rejected, five places instead of one.
- **D3 Glyphs of 15 px inside the page.** A plain `width: 15px; height: 15px` on the glyphs of the page's blocks (the chevron, the folder button). `cargo xtask check` passes with no change: the style lint judges raw pixels in margin, padding, gap, font-size, border-radius and inset, not in width and height, and `design/grid` judges tokens only, so no token is made (15 is off its 4 px grid). The large glyph of `Empty` and the side menu keep their size.
- **D4 Ticks are the safe default plus what the user changed.** State: `Ticks { scan: Option<i64>, changed: BTreeMap<String, bool> }`, where `scan` is `finished_at` of the scan the changes belong to; changes of another scan count for nothing. An item can be ticked when it is shown (`bytes >= WORTH_SHOWING`, 1 MiB, or `needs_admin`) and is not `Vhdx`. Ticked = the user's change, else safe and `bytes > 0`. The ticks are computed, never copied by an effect, so a refresh cannot lose them. After a run its ids are marked unticked: the core keeps the same `finished_at` and leaves a remainder (busy files, a command that freed part), which would otherwise tick itself again. Ticks are disabled while a scan, a preview, the dialog or a cleanup is on. Alternative: a set of ids filled when a scan arrives; rejected, it needs an effect and a memory of which scan filled it.
  The items of the cases (GiB = 1024^3): **a** `UserTemp`, safe, `C:\Users\me\AppData\Local\Temp`, 3 GiB; **b** `NpmCache`, safe, `C:\Users\me\AppData\Local\npm-cache`, 5 GiB, upper bound; **c** `NextCache`, safe, `D:\Code\app\.next\cache`, 2 GiB; **d** `Turbo`, safe, `C:\Code\app\.turbo`, 512 KiB; **e** `WindowsTemp`, safe, `C:\Windows\Temp`, 0 bytes, needs admin; **f** `StaleNodeModules`, check, `C:\Code\old\node_modules`, 4 GiB, upper bound; **g** `Vhdx`, check, `C:\Users\me\AppData\Local\Docker\wsl\disk\docker_data.vhdx`, 20 GiB, upper bound.
  T1 a fresh `Ticks` gives exactly a, b, c. T2 d is never ticked, even after `set(d, true)`, because it is not shown. T3 g is never ticked, even after `set(g, true)`. T4 `set(b, false)` and `set(f, true)`, then the same scan read again: a, c, f. T5 the same changes and a scan with another `finished_at`: a, b, c. T6 `untick(a, b)` after a run, then the same scan with a at 1 GiB left: c only. T7 after T6 a new scan: a, b, c. T8 `tick_safe` after everything was unticked with f ticked: a, b, c and f. T9 no scan: nothing.
- **D5 The verdict and the sums.** `after = min(total, free + ticked bytes on the system drive)`; an item is on the system drive when its path starts with `C:` in any case, or it has no path. "Up to" stands before a sum when a ticked item of that sum is an upper bound or has no path: Docker prunes inside its disk image, and Windows may get the space back only after compacting. "After cleanup" and the green squares are absent when nothing ticked lies on the system drive. 100 squares in the order used, freed, free.
  V1 a, b, c: "Up to 10.0 GB can be freed"; lit 78, green 2, empty 20; after up to 108.0. V2 a, b, c, f: up to 14.0; the warning about own files; after up to 112.0; green 2. V3 only a: 3.0, no "up to"; after 103.0; green 1. V4 only c: 2.0; no "after"; green 0; the caption names only the grey squares. V5 none ticked: neutral, "Nothing is ticked", the button ticks the safe ones. V6 one `DockerDangling` of 1 GiB without a path: up to 1.0, after up to 101.0. V7 only e: the headline without a size; no "after"; green 0. V8 no items: calm, "Nothing to clean"; with only f and g left: calm, with the second sentence that names the list below. V9 no scan: neutral, "Scan first". V10 a finished run that freed 3 GiB: calm, "3.0 GB freed", with the report lines; one that freed 0: neutral, "Nothing was deleted", with its lines. V11 a running scan with 1200 files and 2 GiB: neutral, the counter "Scanning: 1,200 files, 2.0 GB" apart from the sentence, the button busy. V12 no volume C: no panel, the words stay. V13 a drive with 495 of 500 GiB free and a, b ticked: after is 500.0.
  Order of the states: scanning, preparing or cleaning, cleanup failed, finished run, never scanned, something ticked, nothing ticked while a safe item can be, nothing to clean. A tick or a new scan ends the finished and failed states. A failed preview keeps the ticked verdict with an alert under it, so "Clean" is the retry.
- **D6 The dialog lists what goes.** One row per answer item of kind Files or Command: title, size, and the path when its kind stands there twice; then the total ("up to" when a row is a command or an upper bound), "The Recycle Bin is not used", and the notes that exist today for admin rights, manual and refused items. The list scrolls inside the dialog. A plan with no file and no command says so, and its confirm only closes, as now. Cases: a (1200 files, 3 GiB), b (command, 5 GiB) and g (manual) give two rows "3.0 GB" and "up to 5.0 GB", total "up to 8.0 GB", a note for g; two `NextCache` items give two rows with their paths; one refused item gives an empty plan with its note.
- **D7 The map shows groups made from the scan tiles in the view model.** First match on the lower-cased `label` of the tile (the path from home); "X" means X itself or a path under it. A folded tile (`is_rest` with an empty label) goes by its category only.
  1 Docker: `appdata\local\docker`, `.docker`. 2 Downloads: `downloads`. 3 Video and photo: `pictures`, `videos`, `music`. 4 AI models: category `AiModels`. 5 Caches and temporary: category `PackageCaches`, `appdata\local\temp`, `appdata\local\nvidia`, `appdata\local\d3dscache`. 6 Projects: category `CodeProjects`. 7 Documents: category `DocumentsMedia`. 8 Programs: categories `DevTools`, `Sdks`, `System`, anything under `appdata`, a first folder that starts with a dot. 9 Other: the rest.
  Words: Projects, Documents, Video and photo, Programs are "do not touch as a whole"; Downloads, Docker, AI models, Other are "check yourself"; Caches are "can be deleted" while a shown safe item with `bytes > 0` lies in one of their folders or around it, else "check yourself". The sentence of Caches names that sum ("up to" when an item is an upper bound), because the group is bigger than what Vitals deletes. Folders of a group: its three biggest tiles that are not `is_rest`, with the label as the name, since `REVEAL_PATH` accepts only paths of the scan. Chosen at first: Caches when present, else the biggest group.
  Geometry: `squarify` in a box of 130 x 100, positions in percent. For the layout alone a group weighs at least 2 % of the whole, so that it can be pressed; the written size is the true one. Positions use Leptos `style:left=…`, which sets the property through the CSSOM (`set_css_property` in tachys 0.2.19): the CSP `style-src 'self'` allows that and refuses a `style` attribute. A bar of a volume is an SVG `rect` with a `width` attribute, as on Overview.
- **D8 The cleanup calls wait up to 10 minutes.** Today `CLEANUP_PREVIEW` and `CLEANUP_RUN` go through `ipc::call` with its limit of 15 s, so a long cleanup or a slow answer to the admin prompt would read as failed while the core goes on deleting. Both take `ipc::call_within(…, UAC_DEADLINE_MS)`, the limit that Optimize uses. Nothing in the core changes.
- **D9 The canon edit.** `.claude/rules/ui.md` gets: rows for `views/disks/` and `ui/disks/`; section 3 says that Handjet also sets the two big readings of the Disks verdict, that the verdict of Disks is filled like the one of Overview, and that the controls of Disks have a radius of 12; the head of section 3 names the design `fused` of the round `disks`. It is approved together with this plan.
- **D10 What the page loses.** The five counters, "Not scanned" among them; the switch of the map colouring, its legend by category and the hatch textures; the 80 single tiles (their paths live on as the biggest folders of a group); the count of links not followed; the rings of the volumes; the table of the drives with its columns; the buttons "Clear the selection" and the line "Selected: N". `Category` stays in the contract, because the grouping reads it.
- **D11 Small departures from the drawing.** The heading uses the 24 px of the other pages, not 20: there is no such token. The time of the scan is the date and the time, not "2 hours ago": it stays true while the page is open. A native checkbox replaces the drawn button. The dotted digits take a new font size token of 48 px. The rest follows the drawing.
- **D12 Texts.** RU from the drawing, EN beside it; every one in `crates/vitals-ui/src/texts.rs`, struct `DisksPage`. New fields stand beside the old ones until step 13 removes the old ones.
  Verdict: "Сначала сканирование" / "Scan first"; "Vitals посмотрит папки и покажет, что можно удалить. Само ничего не удаляется." / "Vitals looks through the folders and shows what can be deleted. Nothing is deleted by itself."; "Можно освободить {sum}" / "{Sum} can be freed", where the sum may be "до 10,0 ГБ" / "Up to 10.0 GB"; "Размер станет известен перед удалением" / "The size will be known before the deletion"; "Это кэши и временные файлы." / "These are caches and temporary files."; "Среди отмеченного есть ваши файлы." / "Some of the ticked files are your own."; "Перед удалением вы увидите список; в Корзину они не попадут." / "You will see the list before anything is deleted; it does not go to the Recycle Bin."; "Ничего не отмечено" / "Nothing is ticked"; "Отметьте в списках, что удалить: сумма появится здесь." / "Tick what to delete in the lists: the sum appears here."; "Чистить нечего" / "Nothing to clean"; "Временных файлов и лишних кэшей нет." / "There are no temporary files and no spare caches."; "Остальное проверьте сами в списке ниже." / "Check the rest yourself in the list below."; "Освобождено {sum}" / "{sum} freed"; "Ничего не удалено" / "Nothing was deleted"; "Идёт сканирование" / "Scanning"; "Файлы только читаются. Это занимает несколько минут." / "Files are only read. It takes a few minutes."; "Готовлю список" / "Preparing the list"; "Идёт очистка" / "Cleaning"; "Это может занять несколько минут." / "It can take a few minutes."; "Очистка не завершилась" / "The cleanup did not finish"; "Пересканируйте: Vitals покажет, что осталось." / "Scan again: Vitals shows what is left.".
  Buttons: "Сканировать" / "Scan"; "Сканировать снова" / "Scan again"; "Очистить" / "Clean"; "Отметить безопасное" / "Tick the safe ones".
  Panel: "Диск C занят на {n} %" / "Drive C is {n} % full"; "Серые квадраты заняты, зелёные освободятся." / "Grey squares are in use, green ones will be freed."; "Серые квадраты заняты." / "Grey squares are in use."; "Свободно на C" / "Free on C"; "После очистки" / "After cleanup"; "до" / "up to".
  Lists: "Безопасно удалить" / "Safe to delete"; "всё отмечено" / "all ticked"; "отмечено {n} из {m}" / "{n} of {m} ticked"; "Проверить по одному" / "Check one by one"; "Заранее ничего не отмечено: по каждому пункту решаете вы." / "Nothing is ticked in advance: you decide on each item."; "Здесь пусто: лишнего не нашлось." / "Empty: nothing spare was found."; "Списки очистки" / "Cleanup lists"; "Они пусты: удалять и проверять нечего." / "They are empty: nothing to delete or check."; "вручную" / "by hand"; "неизвестно" / "unknown" (the size of an unread Windows Temp); "Подробнее: {title}" / "Details: {title}".
  Map: "Карта папок" / "Folder map"; "Ваша домашняя папка: чем больше плитка, тем больше места." / "Your home folder: the bigger the tile, the more space."; "можно удалить" / "can be deleted"; "проверьте сами" / "check yourself"; "целиком не трогать" / "do not touch as a whole"; "Самые большие папки" / "The biggest folders". Names: Проекты / Projects; Документы / Documents; Видео и фото / Video and photo; Загрузки / Downloads; Docker; Программы / Programs; Модели ИИ / AI models; Кэши и временное / Caches and temporary; Другое / Other.
  Sentences of the groups: Projects "Ваш код. Vitals предложит только кэши сборок и старые зависимости внутри." / "Your code. Vitals offers only the build caches and old dependencies inside."; Documents and Video and photo "Ваши личные файлы. Vitals их не трогает." / "Your own files. Vitals does not touch them."; Downloads "Скачанные файлы. Посмотрите, что ещё нужно." / "Downloaded files. See what you still need."; Docker "Образы и контейнеры. Лишнее можно сжать, но вручную." / "Images and containers. The spare space can be compacted, but by hand."; Programs "Их настройки и профили. Без них программы забудут вас." / "Their settings and profiles. Without them the programs forget you."; AI models "Скачанные модели. Ненужные удалите в самой программе." / "Downloaded models. Remove the spare ones in their own program."; Other "Vitals не знает, что это. Посмотрите сами." / "Vitals does not know what this is. Take a look yourself."; Caches with a sum "Копии для скорости и остатки закрытых программ. Сейчас Vitals может освободить {sum}: временные файлы — только старше 7 дней, кэши pnpm и npm — частично." / "Copies for speed and leftovers of closed programs. Vitals can free {sum} now: temporary files only when older than 7 days, the pnpm and npm caches in part."; Caches without a sum "Копии для скорости. Безопасно удалить сейчас нечего." / "Copies for speed. Nothing here is safe to delete now.".
  Foot: "Заполнение томов" / "How full the volumes are"; "занято {x} из {y}" / "{x} of {y} used"; "Windows не ответила о томах. Остальное на странице работает." / "Windows did not answer about the volumes. The rest of the page works."; "Состояние дисков" / "Drive health"; "исправен" / "healthy"; "предупреждение" / "warning"; "неисправен" / "failing"; "нет данных" / "no data"; "{t} °C" / "{t} °C"; "износ {n} %" / "{n} % worn"; "в работе {n} ч" / "{n} h in use"; "Windows не сообщает показателей этого диска." / "Windows reports no counters for this drive."; "Windows не ответила о состоянии дисков. Остальное на странице работает." / "Windows did not answer about the drives. The rest of the page works.".
  Not scanned: "Здесь появятся списки и карта папок. Сканирование занимает несколько минут и только читает файлы." / "The lists and the folder map appear here. A scan takes a few minutes and only reads files.". Dialog: "Всего" / "Total"; "Корзина не используется: вернуть файлы нельзя." / "The Recycle Bin is not used: the files cannot be brought back."; "Удалять нечего." / "There is nothing to delete.".

**Out of scope:** the other eight pages, the core's scan and cleanup, the contract, the update check, version 0.2.0, the "What to do" counts on Overview, splitting `texts.rs` for all pages (its own offer: it needs a new line in `kit.json`).

## Steps

- [x] **1 Record the pick of the round**
  - Files: `docs/design/rounds.json` — the entry disks gets "design": "fused", its status stays open; `docs/design/window-spec.json` — one more sentence in overridden: on 2026-12-29 the design fused of the round disks replaces the pick of the group sections.dk (Rings); the picks stay as history
  - Executor: implementer
  - Size: small
  - Check: `cargo test -p xtask --locked`
  - Commit: `docs(design): record the pick of the disks round`
- [x] **2 Bring the canon to the design** (D1, D2, D9)
  - Files: `.claude/rules/ui.md` — the edits listed in D9, nothing else
  - Executor: session — a canon edit rests on the owner's yes to this plan, and that word is in the session
  - Check: `cargo test -p xtask --locked`, then read the diff against D9
  - Commit: `docs(rules): bring the window canon to the disks design`
- [x] **3 Radius 12 px on the Disks page** (D2)
  - Files: `crates/vitals-ui/tokens/base.tokens.json` — radius.button, 12 px, beside control;
    `crates/vitals-ui/styles/_tokens.scss` — rebuilt by the xtask command for tokens, never by hand;
    `crates/vitals-ui/styles/_disks.scss` — the rule of D2 on the page;
    `crates/vitals-ui/src/ui/disks.rs` — the page element gets the class page disks;
    `docs/deviations.md` — a row: a control is 22 px in the canon, 12 px on Disks and in its dialog, the owner, 2026-12-29
  - Executor: implementer
  - Check: `cargo test -p xtask --locked`
  - Commit: `feat(ui): round the controls of the disks page by 12 px`
- [x] **4 Share the row and the verdict styles, drop a dead rule** (D1)
  - Files: `crates/vitals-ui/styles/_disks.scss` — delete the dead .confirm rules first (no component has the class; .report keeps its own), then move out .scan, .rows, .row, .row-main, .row-title, .row-action, .row-check, which eight other pages use;
    `crates/vitals-ui/styles/_components.scss` — take those rules unchanged;
    `crates/vitals-ui/styles/_mixins.scss` — two mixins cut from the Overview styles: the fill of a verdict (ink, page, panel, the two moods) and its 44 px button;
    `crates/vitals-ui/styles/_overview.scss` — include them; the compiled rules of Overview do not change;
    `crates/vitals-ui/src/views/advice.rs` — Mood::code(), a const fn with the strings that mood_code gives today;
    `crates/vitals-ui/src/ui/overview.rs` — use it, delete mood_code
  - Executor: implementer
  - Check: `cargo test -p xtask --locked`, `cargo test -p vitals-ui --locked advice`
  - Commit: `refactor(ui): share the row and the verdict styles`
- [x] **5 Cut the Disks view model into files, no change of content** (D1)
  - Files: `crates/vitals-ui/src/views/disks.rs` — stays the parent: Tone, Kpi, DisksView, scan_label, disks_view and their tests, the child modules as pub mod, and re-exports so that no importer changes;
    `crates/vitals-ui/src/views/disks/` — create four files by cutting, each with its own tests moved along: squarify.rs (Rect, squarify, four tests), treemap.rs (the treemap, is_inside, cleanup_status, four tests), lists.rs (WORTH_SHOWING, sum_of, the recommendation rows, one test), hardware.rs (rings, volume and drive rows, percent, the ring test); and cleanup.rs, moved with git from the next path;
    `crates/vitals-ui/src/views/cleanup.rs` — moved into the folder above;
    `crates/vitals-ui/src/views/mod.rs` — without cleanup;
    `crates/vitals-ui/src/ui/cleanup.rs` — the import path alone
  - Executor: implementer
  - Check: `cargo test -p vitals-ui --locked disks`
  - Commit: `refactor(ui): cut the disks view model into files`
- [x] **6 Move the cleanup component under the page** (D1)
  - Files: `crates/vitals-ui/src/ui/cleanup.rs` — moved with git to the next path;
    `crates/vitals-ui/src/ui/disks/cleanup.rs` — the moved file, only its super paths change;
    `crates/vitals-ui/src/ui/mod.rs` — without cleanup;
    `crates/vitals-ui/src/ui/disks.rs` — mod cleanup; and the import
  - Executor: implementer
  - Check: `cargo test -p vitals-ui --locked disks`
  - Commit: `refactor(ui): move the cleanup component under the disks page`
- [x] **7 The cases of the ticks, the sums, the verdict and the dialog** (D4, D5, D6, D12)
  - Files: `crates/vitals-ui/src/views/disks/ticks.rs` — create: Ticks with is_ticked, set, tick_safe, untick, ids (each takes the scan or its finished_at), and Sum { count, bytes, is_upper_bound, on_system, system_is_upper_bound, has_own_files } with sum_of_ticks; the cases T1 to T9 of D4;
    `crates/vitals-ui/src/views/disks/verdict.rs` — create: Deed { Scan, Clean, TickSafe }, DisksVerdict (mood, headline, warning, sentence, counter, report lines, alert, button with its label, deed and busy flag, panel), Panel (label, caption, the three counts of squares, the two readings with digits, unit and "up to"), and verdict_of over one input struct (overview, scan status, ticks, stage, starting flag); the cases V1 to V13 of D5;
    `crates/vitals-ui/src/views/disks/cleanup.rs` — beside the old items: Question (plan id, ids, rows, total, notes, empty flag) with question_of(preview, candidates, locale), Outcome { freed, lines } with outcome_of(report, locale), and CleanupStage { Idle, Preparing, Asking(Question), Running, Done(Outcome), PreviewFailed, RunFailed }; the cases of D6;
    `crates/vitals-ui/src/views/disks.rs` — the two module lines, and Shown { overview, error } with take(answer): an answer replaces the overview and clears the error, an error keeps the last overview; two cases;
    `crates/vitals-ui/src/format.rs` — size_figure(bytes, locale): the digits and the unit of bytes apart, bytes built on it, with its body and test now;
    `crates/vitals-ui/src/texts.rs` — the texts of D12 for the verdict, the panel and the dialog, RU and EN.
    Except for size_figure the bodies are stubs with the final signatures. The workspace denies the macros todo and panic, so a stub uses its parameters and returns an empty value of its type. Tests take Russian words from Locale::Ru.texts(): no Cyrillic in these files
  - Executor: implementer
  - Risk: critical — these cases decide which files the page asks the core to delete
  - Check: `cargo test -p vitals-ui --locked disks`, `cargo test -p vitals-ui --locked format`
  - Commit: `test(ui): add the cases of the cleanup ticks and the verdict`
- [x] **8 The ticks, the sums, the verdict and the dialog as data** (D4, D5, D6)
  - Files: `crates/vitals-ui/src/views/disks/ticks.rs` — the bodies; whether an item is shown comes from one function shared with the lists;
    `crates/vitals-ui/src/views/disks/verdict.rs` — the bodies, the order of the states as in D5;
    `crates/vitals-ui/src/views/disks/cleanup.rs` — the bodies; outcome_of reuses report_lines;
    `crates/vitals-ui/src/views/disks/lists.rs` — is_shown(candidate) cut out of the filter that stands there;
    `crates/vitals-ui/src/views/disks.rs` — the body of take. The tests of step 7 do not change
  - Executor: implementer
  - Risk: critical — the selection for an irreversible deletion
  - Check: `cargo test -p vitals-ui --locked disks`, `cargo test -p vitals-ui --locked format`
  - Commit: `feat(ui): tick the safe items and count what they free`
- [x] **9 The folder groups of the map as data, with tests** (D7, D12)
  - Files: `crates/vitals-ui/src/views/disks/map.rs` — create: FolderGroup (nine, ALL), Fate { Safe, Check, Keep } with its code for the styles, MapTile (group, name, size, word, fate, label, position in percent), GroupAbout (name, word, fate, sentence, up to three folders with name, path and size), folder_map, about_of, first_choice. Cases: every rule of D7 with two labels, one of them in other letter case; Downloads2 is Other, not Downloads; folded tiles by category; the sum of the groups equals the sum of the tiles; Caches with b of D4 give "can be deleted" and "up to 5.0 GB", without a safe item "check yourself"; Projects with a safe cache inside stay "do not touch as a whole"; a group of 0.1 % is drawn with at least 1.9 % of the area; is_rest tiles never stand among the folders; no tile gives an empty map;
    `crates/vitals-ui/src/views/disks/treemap.rs` — is_inside becomes visible to the new file;
    `crates/vitals-ui/src/views/disks.rs` — the module line;
    `crates/vitals-ui/src/texts.rs` — the map texts of D12, RU and EN
  - Executor: implementer
  - Check: `cargo test -p vitals-ui --locked disks::map`
  - Commit: `test(ui): group the scanned folders for the map`
- [x] **10 The list rows and the drive lines as data, with tests** (D5, D10, D12)
  - Files: `crates/vitals-ui/src/views/disks/lists.rs` — beside the old rows: CleanupLists { safe, review } and cleanup_lists(candidates, locale); a row has id, title, size ("up to" for an upper bound, "unknown" for an unread item that needs admin), note, path, can_tick, and its path as a second line when the kind stands twice in the list; the review list has its sum with "up to"; ticked_label(n, m, locale). Cases with the items of D4: safe rows b, a, c, e in this order, d absent; review rows g, f, sum "up to 24.0 GB", g without a tick; "3 of 4 ticked" and "all ticked"; two NextCache items show their paths;
    `crates/vitals-ui/src/views/disks/hardware.rs` — DriveRow gets one line of counters that leaves out what Windows does not report, and a sentence when it reports none; VolumeRow says "x of y used". Cases: all three counters, wear missing, none; a full, an empty and a zero-sized volume;
    `crates/vitals-ui/src/texts.rs` — the list and foot texts of D12, RU and EN; the words of the drive health in lower case
  - Executor: implementer
  - Check: `cargo test -p vitals-ui --locked disks`
  - Commit: `test(ui): add the cleanup rows and the drive lines`
- [x] **11 The verdict, the lists and the dialog on the page** (D2, D3, D4, D5, D6, D8, D11)
  - Files: `crates/vitals-ui/src/ui/disks.rs` — the page: heading with the time of the scan and "Scan again" (only when a list has items), Shown over the overview resource, Ticks and CleanupStage as signals, memos per block so that a tick redraws only what it changes; the functions that call the core stay here: scan, reveal, preview (with the ticked ids alone) and run (with the plan id of the dialog, both under D8), each writing its answer with try_set; a run ends with untick of its ids and a refetch. The counters and the old recommendations leave the page; the old map and hardware sections stay until step 12;
    `crates/vitals-ui/src/ui/disks/verdict.rs` — create: the block and the dark panel; the squares are one SVG with a path per kind and an accessible label; sentence and sums in a live region, the scan counter outside it; alert line under the sentence;
    `crates/vitals-ui/src/ui/disks/lists.rs` — create: two lists; a label with a native checkbox, title and size, a separate chevron button with aria-expanded and aria-controls, the open part with note, path and "Open in Explorer"; the empty states;
    `crates/vitals-ui/src/ui/disks/cleanup.rs` — only the dialog is left, over the unchanged ConfirmDialog: rows, total, notes;
    `crates/vitals-ui/src/ui/icons.rs` — Icon::Chevron, path m6 9 6 6 6-6, and the count of ALL;
    `crates/vitals-ui/styles/_disks.scss` — verdict (the mixins of step 4), panel, lists, dialog rows with their own scroll, glyphs of 15 px;
    `crates/vitals-ui/tokens/base.tokens.json` — a font size of 48 px for the panel digits, with the line height of the dots;
    `crates/vitals-ui/styles/_tokens.scss` — rebuilt by the xtask command for tokens. New files in the ui folder hold only components (D1)
  - Executor: implementer
  - Risk: critical — this step wires the button that ends in a deletion; the way over preview, dialog and plan id stays the only one
  - Check: `cargo test -p vitals-ui --locked disks`, `cargo test -p vitals-ui --locked icons`, `cargo test -p xtask --locked`
  - Commit: `feat(ui): open the disks page with what can be freed`
- [x] **12 The map, the volumes, the drives and the layout** (D3, D7, D10, D11)
  - Files: `crates/vitals-ui/src/ui/disks.rs` — the two columns and the foot, the block of a page that was never scanned, still blocks while loading, the chosen group as a signal; the old map with its textures and the old hardware sections leave;
    `crates/vitals-ui/src/ui/disks/map.rs` — create: the three keys, the tiles as buttons with aria-pressed and a full label, placed with style: properties (D7), the block about the chosen group with its folders and "Open in Explorer";
    `crates/vitals-ui/src/ui/disks/hardware.rs` — create: a bar per volume, two lines per drive with the pill, and for an empty answer a sentence with "Retry" that reads the overview again;
    `crates/vitals-ui/styles/_disks.scss` — columns 1 : 1.1, the gap of 12, one column under 1080 px, volumes and drives; the styles of rings and old tiles leave;
    `crates/vitals-ui/styles/_disks-map.scss` — create: the map, at least 300 px high and stretched to its column, soft green, soft coral and neutral tiles with a corner square, smaller type in a tiny tile, the pressed ring;
    `crates/vitals-ui/styles/main.scss` — use the new file
  - Executor: implementer
  - Check: `cargo test -p vitals-ui --locked disks`, `cargo test -p xtask --locked`
  - Commit: `feat(ui): show the folders as groups with a word for each`
- [ ] **13 Delete what the old page left** (D10)
  - Files: `crates/vitals-ui/src/views/disks.rs` — Kpi, DisksView, disks_view, the links in scan_label and their tests; scan_label stays with the time of the scan;
    `crates/vitals-ui/src/ui/disks/hardware.rs` — reads the volumes and the drives from the new function of the view model in place of disks_view; an empty overview gives two empty lists, as now;
    `crates/vitals-ui/src/views/disks/` — treemap.rs (its is_inside and the test of a common prefix move to map.rs), one public function in hardware.rs from the overview to the volume rows and the drive rows, the rings, the old recommendation rows, sum_of when unused, safe_ids, selection, PreviewView, preview_view and their tests; the new tests cover the same rules;
    `crates/vitals-ui/src/texts.rs` — every field of DisksPage that nothing reads, and categories with category() of Disk, in the struct, RU and EN; search each name in `crates/` first, since other pages have fields of the same name;
    `crates/vitals-ui/tokens/` — the eight category-… colours, on-category and the size ring, after a search shows no other user; size.tile-min stays, Network and Sensors use it;
    `crates/vitals-ui/styles/_tokens.scss` — rebuilt by the xtask command for tokens;
    `crates/vitals-ui/styles/_disks.scss` — any rule whose class no component has
  - Executor: implementer
  - Check: `cargo test -p vitals-ui --locked disks`, `cargo test -p xtask --locked`
  - Commit: `refactor(ui): delete the old disks counters, rings and treemap`
- [ ] **14 Move what decides out of the components** (D1, D4, D5)
  - Files: `crates/vitals-ui/src/views/disks/lists.rs` — is_empty of CleanupLists and the count of the ticked safe rows beside ticked_label, each with a test;
    `crates/vitals-ui/src/views/disks/cleanup.rs` — is_busy of CleanupStage (Preparing, Asking, Running), with a test over every stage;
    `crates/vitals-ui/src/views/disks/verdict.rs` — the three path strings of the squares as part of the panel, with a test of 0, 25 and 100 squares. A shown safe item whose size is unread and that is not ticked, with nothing else ticked or to tick, gives the headline and the hint of "nothing ticked" with the button "Scan again", never "Nothing to clean". Two cases: that state; and no green squares and no "After cleanup" while scanning, after a finished run and after a failed run, though items are still ticked;
    `crates/vitals-ui/src/views/disks/ticks.rs` — a case with an exact item on C and an upper bound on D: is_upper_bound is true, system_is_upper_bound is false;
    `crates/vitals-ui/src/views/disks.rs` — scan_label without the status, which its one caller never gives;
    `crates/vitals-ui/src/ui/disks.rs` — has_items and locked read the view model; the call of scan_label;
    `crates/vitals-ui/src/ui/disks/lists.rs` — the empty rule and the count read the view model;
    `crates/vitals-ui/src/ui/disks/verdict.rs` — draws the given paths
  - Executor: implementer
  - Check: `cargo test -p vitals-ui --locked disks`, `cargo test -p xtask --locked`
  - Commit: `refactor(ui): judge the disks page in its view model`
- [ ] **15 Walk the page in the running panel** (D4, D5, D6, D7, D8)
  - Files: `crates/vitals-ui/styles/` — corrections the walk asks for; `crates/vitals-ui/src/ui/disks/` — the same; `crates/vitals-ui/src/ui/disks.rs` — the same; `docs/known-issues.md` — a row only when a trap was met. The session walks it: the walk deletes files and answers an admin prompt, and the look is judged by eye against the drawing
  - Executor: session
  - Check: `cargo test -p vitals-ui --locked disks`, `cargo test -p xtask --locked`, then the walk.
    The installed Vitals is neither stopped nor touched. The debug panel runs with the variable VITALS_E2E_ROOT on a fixture folder in the scratchpad, a WebView2 profile of its own (WEBVIEW2_USER_DATA_FOLDER) and a config overlay in the scratchpad that holds the CDP port 9222, so no file of the repository changes.
    Fixture, under one root on drive C: `appdata/Vitals/vitals.db`, a copy of the database with the setting alerts.sending set to false before the first start; `temp/` with files older than 7 days, one new file and one held open by a program; `windows-temp/` with old files; `home/Desktop/Code/app` with a package.json, .next/cache and .turbo; `home/Desktop/Code/old` with node_modules and every date older than 30 days; `local/Docker/wsl/disk/docker_data.vhdx`; `home/Documents`, `home/Pictures`, `home/Downloads`, `home/AppData/Local/npm-cache`, `home/AppData/Local/Temp` and `home/AppData/Roaming/Some program` with files. Every item is above 1 MiB. The folders `local/pnpm/store` and `local/npm-cache` are not made: their cleanup starts the real pnpm and npm on this PC.
    The states: never scanned; scanning; the safe ticks; one tick off and a refresh; own files ticked; nothing ticked and "Tick the safe ones"; the dialog with Cancel and Esc; one real cleanup with the admin prompt declined, whose report names the busy file and the refusal; the ticks after it; the disk before and after, where the new file, the open file and every unticked folder still stand; a second scan; nothing to clean. The states this PC does not show (loading, a failed first answer, a failed refresh, a failed preview and run, no drives, no volumes) come from a wrapped invoke in the page over CDP. Then each map group and "Open in Explorer"; both themes and both languages at 1280x800 and 720x520; the keyboard alone from the heading to the last row; reduced motion; the radius and the glyphs of the page, of its dialog, of the side menu and of one other page; the eight pages that use the moved row styles, at a glance. The console shows no CSP refusal.
    Last, a release build of the panel and the budgets command of xtask. The start time needs the installed Vitals closed by its owner: named unchecked unless the owner closes it
  - Commit: `fix(ui): fit the disks page after the walk`

## After the merge

- The entry `disks` of `docs/design/rounds.json` becomes `archived` with the next round.
- The owner removes the worktree branch `docs/disks-round` when it is no longer needed.

## Risks and questions

- Not a step, the session's work once the PR exists: the entry `disks` gets `"status": "applied"` and the number of the PR, in a commit of its own on this branch.
- The branch `docs/disks-round` carries code too: it was opened for the round and the project sets no branch pattern. No issue stands behind the task, so the header has no number.
- `kit-debt.json` keeps the known finding for `ui/disks.rs`. A finding for any new file means that a plain function landed in `ui/disks/`: move it (D1), do not freeze it.
- `style:` properties are new in this code base. Should WebView2 refuse them under the CSP, the map goes into one SVG with the positions as attributes; step 15 looks at the console for it.
- Between steps 11 and 12 the page mixes the new verdict with the old map: right in function, not in look. The PR shows only the end.
- No open question to the owner beyond the yes to this plan, which covers the canon edit (step 2) and the losses of D10.

