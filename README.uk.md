<p align="center"><img src="assets/logo.png" width="96" alt=""></p>

<h1 align="center">BudsBar <a href="https://github.com/megatocha"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/leafen/title-dark.svg"><img align="right" src=".github/leafen/title-light.svg" width="20%" alt="leafen.eu" title="leafen.eu"></picture></a><picture><img align="left" src=".github/leafen/gap.svg" width="20%" alt=""></picture></h1>

<p align="center">Заряд навушників на панелі завдань Windows 11: відсотки та скільки лишилося часу.</p>

<p align="center">
  <a href="https://github.com/megatocha/BudsBar/releases/latest"><picture><source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/v/release/megatocha/BudsBar?label=%D0%B2%D0%B5%D1%80%D1%81%D1%96%D1%8F&style=for-the-badge&color=268043&labelColor=262b33&logo=github&logoColor=white"><img src="https://img.shields.io/github/v/release/megatocha/BudsBar?label=%D0%B2%D0%B5%D1%80%D1%81%D1%96%D1%8F&style=for-the-badge&color=268043&labelColor=e6e9ed&logo=github&logoColor=1f2328" height="28" alt="Остання версія"></picture></a>
  <a href="https://github.com/megatocha/BudsBar/actions/workflows/ci.yml"><picture><source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/actions/workflow/status/megatocha/BudsBar/ci.yml?branch=main&label=%D1%82%D0%B5%D1%81%D1%82%D0%B8&style=for-the-badge&color=268043&labelColor=262b33&logo=githubactions&logoColor=white"><img src="https://img.shields.io/github/actions/workflow/status/megatocha/BudsBar/ci.yml?branch=main&label=%D1%82%D0%B5%D1%81%D1%82%D0%B8&style=for-the-badge&color=268043&labelColor=e6e9ed&logo=githubactions&logoColor=1f2328" height="28" alt="Тести"></picture></a>
  <a href="LICENSE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/badge/%D0%BB%D1%96%D1%86%D0%B5%D0%BD%D0%B7%D1%96%D1%8F-MIT-268043?style=for-the-badge&color=268043&labelColor=262b33&logo=opensourceinitiative&logoColor=white"><img src="https://img.shields.io/badge/%D0%BB%D1%96%D1%86%D0%B5%D0%BD%D0%B7%D1%96%D1%8F-MIT-268043?style=for-the-badge&color=268043&labelColor=e6e9ed&logo=opensourceinitiative&logoColor=1f2328" height="28" alt="Ліцензія MIT"></picture></a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://skillicons.dev/icons?i=rust%2Cwindows%2Cpowershell%2Cgithubactions&theme=dark">
    <img src="https://skillicons.dev/icons?i=rust,windows,powershell,githubactions&theme=light" height="40" alt="Зроблено на Rust, Windows API, PowerShell і GitHub Actions">
  </picture>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.ru.md">Русский</a> · <b>Українська</b></p>

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="docs/images/uk/hero-dark.png">
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/images/uk/hero-light.png">
    <img src="docs/images/uk/film.webp" width="495" alt="Прогулянка по BudsBar: вікно над віджетом, графік батареї, налаштування, мови, розряджання, заряджання в кейсі, світла тема та інші навушники">
  </picture>
</p>

<h3 align="center"><a href="https://github.com/megatocha/BudsBar/releases/latest/download/BudsBar.exe">Завантажити BudsBar.exe</a></h3>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0,8 МБ</h3>один файл,<br>без встановлення</td>
    <td align="center" width="25%"><h3>4 МБ</h3>пам’яті<br>під час роботи</td>
    <td align="center" width="25%"><h3>0%</h3>процесора, поки<br>нічого не змінюється</td>
    <td align="center" width="25%"><h3>0</h3>акаунтів, реклами<br>і телеметрії</td>
  </tr>
</table>

<sub>Виміряно на Windows 11 24H2 з версією 0.5.0: власна пам’ять процесу та час процесора за 45 секунд спокою. Коли відкривається або закривається будь-яке вікно, програма шукає вільне місце на панелі, це близько 10 мс одного ядра. Чому програма маленька, написано [нижче](#чому-вона-маленька).</sub>

## Що видно

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/uk/states-dark.png">
    <img src="docs/images/uk/states-light.png" alt="Шість видів віджета: час, що лишився, обидва навушники, повнорозмірні, ігри, низький заряд, заряджання">
  </picture>
</p>

- Віджет стоїть на панелі завдань, біля годинника або ліворуч. Лівий клік відкриває вікно, правий одразу веде в налаштування.
- У вікні видно час, що лишився, заряд обох навушників і кейса та шкалу, де кожна частина означає годину.
- Замість часу можна рахувати ігри, серії, відео, подкасти, розділи, заняття або поїздки. Скільки триває одна, задаєш сам.
- Віджет показує заряд одного навушника або обох, другий рядок можна прибрати.
- За пів години до кінця, або коли вибереш, віджет червоніє й лунає короткий сигнал. Поверх гри на весь екран нічого не з’являється.
- Графік показує, скільки хвилин тримається кожен десяток відсотків у лівого й правого навушника. Стара батарея втрачає останні відсотки в кілька разів швидше, і тут це видно.
- Поки навушники заряджаються в закритому кейсі, віджет показує, скільки в них приблизно вже є, а вікно показує це для кожного навушника і каже, коли зарядяться обидва. Швидкість програма дізнається з твоїх навушників.
- Через два місяці під графіком з’явиться, як змінився час роботи.
- 13 мов, світла, темна й контрастна теми, будь-який масштаб, панель завдань біля будь-якого краю екрана.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/uk/windows-dark.png">
    <img src="docs/images/uk/windows-light.png" alt="Графік витрати, налаштування та вікно, яке рахує серії">
  </picture>
</p>

## У кожної моделі своя іконка

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/headphones/all-dark.png">
    <img src="docs/images/headphones/all-light.png" width="840" alt="12 моделей з тих, що малює BudsBar, від AirPods Pro 3 до Marshall Major V">
  </picture>
</p>

BudsBar малює саме твої навушники та їхній кейс, а не просто якісь вкладиші. Іконки намальовано вручну за фото справжніх моделей. [Знайди свою у списку зі 155](docs/headphones.uk.md). Якщо її там немає, [надішли фото](CONTRIBUTING.md#a-picture-of-your-headphones) (інструкція англійською), і вона з'явиться.

## Які навушники підходять

| Навушники | Що видно | Звідки |
| --- | --- | --- |
| Galaxy Buds, усі моделі з 2019 року | Лівий, правий і кейс із точністю до відсотка | Канал Samsung |
| AirPods, AirPods Pro, AirPods Max, Beats Solo3, Beats Fit Pro | Лівий, правий і кейс кроками по 10% | Їхні оголошення через Bluetooth |
| Моделі з Google Fast Pair: частина Pixel Buds, Sony, JBL, Nothing, OnePlus, Soundcore та інших | Лівий, правий і кейс | Відкритий протокол Google |
| Решта з Bluetooth і мікрофоном | Один спільний відсоток | Windows |

На живих навушниках поки перевірено тільки Galaxy Buds2 Pro, решту звірено з описом протоколів. Якщо в тебе інша модель, [напиши, як усе пройшло](https://github.com/megatocha/BudsBar/issues/new?template=headphones.yml), і коли працює, і коли ні.

Навушники з USB-приймачем 2,4 ГГц не підтримуються: у кожної марки свій протокол.

## Встановлення

1. Завантаж [BudsBar.exe](https://github.com/megatocha/BudsBar/releases/latest/download/BudsBar.exe) і поклади в будь-яку папку, куди можна записувати.
2. Запусти. Віджет з’явиться, коли під’єднаються навушники.
3. Щоб програма запускалася сама, увімкни в налаштуваннях запуск разом із Windows.

### Чи це безпечно

В exe немає цифрового підпису, тому Windows може показати попередження «Система Windows захистила ваш ПК»: натисни «Докладніше» і «Усе одно запустити». Вірити мені на слово не треба, усе можна перевірити:

- Кожен випуск збирає GitHub із коду в цьому репозиторії, а не мій комп’ютер. [Журнал кожної збірки](https://github.com/megatocha/BudsBar/actions/workflows/release.yml) відкритий.
- GitHub підписує, звідки взявся файл. Перевірка через [GitHub CLI](https://cli.github.com): `gh attestation verify BudsBar.exe --repo megatocha/BudsBar`
- В описі кожного випуску є SHA-256. Порівняй його з `Get-FileHash BudsBar.exe`
- Починаючи з версії 0.6.0 можна зібрати точно такий самий файл самому, байт у байт: візьми код випуску, запусти `./build.ps1` і порівняй SHA-256. Версія Rust має бути та, що вказана в описі випуску.
- Деякі антивіруси можуть визначати програму як троян. Це хибні спрацювання. Microsoft Defender визначав попередні версії як `Wacatac` із закінченням `!ml`, яке позначає вердикт машинного навчання, а не відомий вірус. Корпорація Microsoft перевірила версію 0.7.4 і скасувала виявлення. Наступні версії можуть бути виявлені повторно. Кожен випуск перевіряється на VirusTotal, результат доступний у [журналі випуску](https://github.com/megatocha/BudsBar/actions/workflows/release.yml). Якщо Defender видалив файл, найімовірніша причина полягає в цьому.
- Програма не просить прав адміністратора й нічого не вбудовує в інші програми.

### Scoop

Через [Scoop](https://scoop.sh), тоді оновлює теж він:

    scoop bucket add budsbar https://github.com/megatocha/BudsBar
    scoop install budsbar/budsbar

Потрібна Windows 11 на 64-бітному процесорі x86. На ARM програма має піти через емуляцію, але цього ніхто не перевіряв.

Щоб видалити програму, вимкни запуск разом із Windows, закрий її з налаштувань і видали exe та папку `%APPDATA%\BudsBar`.

### Оновлення

Раз на чотири години BudsBar питає в GitHub про нову версію, звіряє SHA-256 файлу, замінює себе й перезапускається, коли немає гри на весь екран і її вікно закрите. Вимикається в налаштуваннях: «Оновлювати автоматично». Натискання на номер версії там само перевіряє оновлення одразу.

## Приватність

Єдине, що BudsBar надсилає, це запит до GitHub про нову версію. Якщо оновлення вимкнено, програма виходить у мережу, лише коли натискають на номер версії в налаштуваннях. Навушникам вона теж нічого не надсилає, лише слухає те, що вони повідомляють самі, і не забирає їх у телефона.

Налаштування й вивчена витрата лежать у `%APPDATA%\BudsBar\BudsBar.ini`. Докладніше в [PRIVACY.md](PRIVACY.md) (англійською).

## Як рахується час

Витрата вимірюється окремо для кожного навушника й кожного десятка відсотків, бо батарея сідає нерівномірно. Поки ділянку не виміряно, прогноз бере ту саму ділянку іншого навушника, потім середню швидкість, потім час роботи з характеристик і пише «приблизно». Ще він стежить, чим сьогоднішня витрата відрізняється від звичайної: дзвінок садить батарею швидше за музику.

Прогноз можна перевірити на своїх навушниках, як це зробити, написано в [CONTRIBUTING.md](CONTRIBUTING.md#checking-the-forecast) (англійською).

## Чому вона маленька

- Немає Electron, браузера й .NET. Тільки Rust і Windows API, єдина залежність це бібліотека `windows` від Microsoft.
- Програма малює себе сама. Direct2D довелося прибрати: він тягне за собою Direct3D з пулом потоків, а це 12 МБ пам’яті.
- Вона спить, поки нічого не відбувається. Galaxy Buds і моделі з Fast Pair самі повідомляють про зміни, решта перевіряється раз-два на хвилину. Перемальовується тільки те, що змінилося.
- Віджет це звичайне дочірнє вікно панелі завдань, у Провідник нічого не впроваджується.

## Збірка

Потрібен тільки [rustup](https://rustup.rs), без Visual Studio і Windows SDK. Скрипт поставить тулчейн, прожене тести й покладе програму в `dist`.

    ./build.ps1

Програму можна подивитися без навушників:

    cargo run --example demo -- "Galaxy Buds2 Pro" 82 81 worn

## Як допомогти

Пул-реквести вітаються, маленькі теж. З чого почати: перевірити переклад (усі, крім російського, зроблені ШІ), спробувати свої навушники або взяти [відкриту задачу](https://github.com/megatocha/BudsBar/issues). Як тут усе влаштовано, описано в [CONTRIBUTING.md](CONTRIBUTING.md), те саме для ШІ-агентів у [AGENTS.md](AGENTS.md). Писати в задачах можна українською.

## Ліцензія <a href="https://github.com/megatocha"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/leafen/line-dark.svg"><img align="right" src=".github/leafen/line-light.svg" height="38" alt="leafen.eu" title="leafen.eu"></picture></a>

[MIT](LICENSE). Galaxy Buds, AirPods, Beats, Fast Pair та інші назви належать їхнім власникам. BudsBar з ними не пов’язаний.
