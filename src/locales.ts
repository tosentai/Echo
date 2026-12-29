const lines = `history|Історія|History
favorite|Обране|Favorites
folders|Колекції|Collections
snippets|Шаблони|Snippets
queue|Черга вставлення|Paste queue
settings|Налаштування|Settings
quick|Швидка панель|Quick panel
main|Відкрити Echo|Open Echo
search|Знайти в історії…|Search clipboard…
filters|Фільтри пошуку|Search filters
sort|Сортування|Sort
new|Спочатку нові|Newest first
old|Спочатку старі|Oldest first
uses|За кількістю вставлень|Most used
all|Усе|All
text|Текст|Text
link|Посилання|Links
image|Зображення|Images
code|Код|Code
file|Файли|Files
color|Кольори|Colors
contact|Контакти|Contacts
rich|З форматуванням|Formatted
pin|Закріпити|Pin
unpin|Відкріпити|Unpin
copy|Копіювати|Copy
paste|Вставити|Paste
plain|Без форматування|Plain text
actions|Дії|Actions
add|Додати|Add
edit|Редагувати|Edit
delete|Видалити|Delete
clear|Очистити|Clear
reset|Видалити локальні дані|Erase local data
undo|Скасувати|Undo
removed|Запис видалено|Item deleted
cancel|Скасувати|Cancel
save|Зберегти|Save
name|Назва|Name
tags|Теги через кому|Comma-separated tags
category|Категорія|Category
shortcut|Скорочення|Shortcut
preview|Перегляд|Preview
source|Джерело|Source
copiedAt|Скопійовано|Copied
sizeLabel|Розмір|Size
times|Використано|Uses
now|щойно|now
today|Сьогодні|Today
yesterday|Учора|Yesterday
empty|Історія поки порожня|Your history is empty
emptyHint|Скопіюй текст, посилання чи зображення. Воно з’явиться тут.|Copy text, a link or an image to see it here.
noResults|Нічого не знайдено|No results
refine|Зміни запит або фільтри|Try a different search or filter
emptyFav|Додай запис в обране за допомогою зірочки|Star a clip to keep it here
emptyFolder|Перетягни сюди записи з історії|Drag clips from history into this collection
newFolder|Нова колекція|New collection
newSnip|Новий шаблон|New snippet
emptySnip|Створи шаблон для тексту, який часто повторюєш.|Create a snippet for text you use often.
variables|Змінні в дужках|Bracketed variables
insertSnip|Заповни шаблон|Fill in snippet
addQueue|Додати до черги|Add to queue
added|Додано до черги|Added to queue
collect|Збір у чергу|Collect copies
collecting|Збираю записи|Collecting
startCollect|Почати збір|Start collecting
stopCollect|Зупинити збір|Stop collecting
next|Вставити наступний|Paste next
skip|Пропустити|Skip
repeat|Повернути попередній|Bring back previous
pasteAll|Вставити все|Paste all
copyAll|Копіювати все|Copy all
saveQueue|Зберегти як колекцію|Save as collection
emptyQueue|Черга порожня|Queue is empty
queueHint|Увімкни збір, скопіюй кілька фрагментів і натискай Ctrl+V у потрібному вікні.|Start collecting, copy several items and press Ctrl+V in the target app for each item.
ctrlQueueHint|Під час збору Ctrl+V вставляє наступний запис. Коли черга порожня або збір вимкнено, Ctrl+V працює як завжди. У ручному режимі обирай запис самостійно.|While collecting, Ctrl+V pastes the next item. Normal paste resumes when the queue is empty or collection stops. In manual mode, choose the item yourself.
ctrlQueueManual|Скористайся меню «Вставити» у потрібній програмі. Запис залишився в черзі.|Use Paste in the destination app’s menu. The item is still queued.
nextUp|Далі|Up next
remaining|Залишилось|Remaining
mode|Порядок вставлення|Paste mode
sequential|По черзі|Sequential
reverse|У зворотному порядку|Reverse
manualMode|Вручну|Manual
separator|Роздільник|Separator
newline|Новий рядок|New line
space|Пробіл|Space
comma|Кома|Comma
tab|Табуляція|Tab
custom|Власний|Custom
tracking|Збір активний|Tracking on
paused|Збір призупинено|Tracking paused
pause|Призупинити збір|Pause tracking
resume|Продовжити збір|Resume tracking
private|Інкогніто|Incognito
local|Лише на цьому ПК|Only on this PC
welcome|Знайомся, Echo|Welcome to Echo
intro|Текст, посилання й зображення з буфера обміну зберігаються тут. Шукай, закріплюй і вставляй їх знову.|Keep copied text, links and images together. Find, pin and paste them again.
continue|Далі|Continue
finish|Почати|Get started
skipIntro|Пропустити|Skip setup
replace|Замінити історію буфера Windows|Replace Windows Clipboard History
replaceHint|Win + V відкриватиме Echo, поки програма працює. Системні налаштування залишаться без змін.|Win + V opens Echo while it runs. Windows settings stay unchanged.
test|Перевірити ще раз|Retry registration
testHint|Натисни Win + V для перевірки|Press Win + V to test
off|Системна історія|Windows default
registered|Комбінацію зареєстровано|Shortcut registered
hook|Перехоплювач підключено|Hook installed
failed|Недоступно. Використай резервну комбінацію.|Unavailable. Use the fallback shortcut.
conflict|Комбінації недоступні. Зміни їх у налаштуваннях.|Shortcuts unavailable. Change them in settings.
trayError|Трей недоступний. Закриття вікна завершить Echo.|Tray unavailable. Closing the window will quit Echo.
listenError|Windows не дозволила читати буфер|Windows denied clipboard access
privacy|Приватність|Privacy
privacyHint|Збір почнеться після налаштування. Echo пропускає позначені секрети та відомі менеджери паролів. Фільтр може не розпізнати деякі паролі.|Tracking starts after setup. Echo skips flagged data and known password managers. Some passwords can still slip through.
protect|Пропускати ймовірні ключі й токени|Skip suspected keys and tokens
days|Зберігати історію|Keep history
1|24 години|24 hours
7|7 днів|7 days
30|30 днів|30 days
90|90 днів|90 days
0|Без обмежень|Forever
startup|Запускати разом із Windows|Start with Windows
background|Автозапуск у фоні|Start in background
exit|Виходити при закритті вікна|Quit on close
general|Загальні|General
integration|Інтеграція з Windows|Windows integration
language|Мова|Language
uk|Українська|Українська
en|English|English
appearance|Вигляд|Appearance
theme|Тема|Theme
dark|Темна|Dark
light|Світла|Light
system|Системна|System
glass|Прозорість вікна|Translucent window
compact|Приховати перегляд у швидкій панелі|Hide quick panel preview
center|По центру монітора|Center on monitor
panelSize|Розмір панелі|Panel size
normal|Звичайний|Normal
large|Великий|Large
dense|Щільний список|Dense list
motion|Анімації|Animations
keys|Гарячі клавіші|Shortcuts
queueFallback|Ctrl+Alt+V працює через резервне перехоплення, поки в черзі є записи.|Ctrl+Alt+V uses the fallback while the queue has items.
queueKeyError|Змінити комбінацію|Change shortcut
keyHint|Натисни нову комбінацію з Ctrl, Alt або Shift і літерою чи цифрою.|Press a new combination with Ctrl, Alt or Shift and a letter or digit.
clipboard|Буфер обміну|Clipboard
limit|Кількість записів|Maximum entries
entry|Текст, МіБ|Text limit, MiB
maxImage|Зображення, МіБ|Image limit, MiB
mb|Обсяг вмісту, МіБ|Content limit, MiB
dedup|Об’єднувати повтори|Merge duplicates
bump|Піднімати після використання|Move to top after use
formats|Зберігати формати|Track formats
hud|Показувати індикатор черги|Show queue HUD
corner|Кут екрана|Screen corner
tr|Праворуч угорі|Top right
tl|Ліворуч угорі|Top left
br|Праворуч унизу|Bottom right
bl|Ліворуч унизу|Bottom left
stop|Зупиняти збір після останнього запису|Stop collecting when finished
exclude|Пропускати застосунки (.exe через кому)|Excluded apps (comma-separated .exe names)
confirm|Підтвердити дію|Confirm action
irreversible|Цю дію не можна скасувати.|This action cannot be undone.
backup|Імпорт і експорт|Import and export
scope|Вміст копії|Backup scope
export|Експортувати|Export
import|Імпортувати|Import
password|Пароль від 10 символів|Password of 10+ characters
warning|Копія може містити приватні дані. Збережи пароль окремо. Імпорт об’єднає записи з поточною історією.|Backups may include private data. Keep your password safe. Import merges with existing history.
about|Про Echo|About Echo
license|Ліцензія|License
copied|Скопійовано|Copied
saved|Збережено|Saved
manual|Запис у буфері. Натисни Ctrl + V у потрібному вікні.|Copied. Press Ctrl + V in your target app.
busy|Буфер зайнятий. Спробуй ще раз.|Clipboard busy. Try again.
disk|Не вдалося записати або прочитати дані.|Could not read or write data.
format|Непідтримуваний формат або некоректні дані|Unsupported format or invalid data
native|Помилка Windows|Windows error
missing|Файл або запис недоступний|File or item unavailable
size|Перевищено ліміт розміру|Size limit exceeded
crypto|Перевір пароль та цілісність даних|Check password and file integrity
startupError|Не вдалося змінити автозапуск|Cannot change startup setting
error|Не вдалося виконати дію|Action failed
upper|ВЕЛИКІ ЛІТЕРИ|UPPERCASE
lower|малі літери|lowercase
title|З Великої Літери|Title Case
trim|Зайві пробіли|Trim whitespace
blank|Прибрати порожні рядки|Remove blank lines
list|Створити список|Make a list
unique|Унікальні рядки|Unique lines
sorted|Сортувати рядки|Sort lines
pretty|Форматувати JSON|Format JSON
valid|Перевірити JSON|Validate JSON
minify|Стиснути JSON|Minify JSON
indent|Відступи по 4 пробіли|Indent with 4 spaces
escape|Екранувати|Escape
domain|Домен|Domain
clean|Прибрати трекінг|Remove tracking
words|Слів|Words
chars|Символів|Characters
contrast|Контраст|Contrast
open|Відкрити|Open
reveal|Показати у Провіднику|Show in Explorer
filename|Назва файлу|File name
path|Шлях|Path
full|На весь розмір|Full size
close|Закрити|Close
maximize|Розгорнути|Maximize
minimize|Згорнути|Minimize
move|Перемістити|Move
back|Назад|Back
more|Більше|More
up|Вгору|Up
down|Вниз|Down
navigate|Навігація|Navigate
manage|Керування|Manage
unfavorite|Прибрати з обраного|Unstar
recheck|Змінити|Change
`;
const map = new Map(
  lines
    .trim()
    .split("\n")
    .map((line) => {
      const [k, ...v] = line.split("|");
      return [k, v];
    }),
);
export const translate =
  (language = "uk") =>
  (k: string) =>
    map.get(k)?.[language === "en" ? 1 : 0] ?? k;
