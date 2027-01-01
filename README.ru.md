<p align="center"><img src="assets/logo.png" width="96" alt=""></p>

<h1 align="center">BudsBar <a href="https://github.com/megatocha"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/leafen/title-dark.svg"><img align="right" src=".github/leafen/title-light.svg" width="20%" alt="leafen.eu" title="leafen.eu"></picture></a><picture><img align="left" src=".github/leafen/gap.svg" width="20%" alt=""></picture></h1>

<p align="center">Заряд наушников на панели задач Windows 11: проценты и сколько осталось времени.</p>

<p align="center">
  <a href="https://github.com/megatocha/BudsBar/releases/latest"><picture><source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/v/release/megatocha/BudsBar?label=%D0%B2%D0%B5%D1%80%D1%81%D0%B8%D1%8F&style=for-the-badge&color=268043&labelColor=262b33&logo=github&logoColor=white"><img src="https://img.shields.io/github/v/release/megatocha/BudsBar?label=%D0%B2%D0%B5%D1%80%D1%81%D0%B8%D1%8F&style=for-the-badge&color=268043&labelColor=e6e9ed&logo=github&logoColor=1f2328" height="28" alt="Последняя версия"></picture></a>
  <a href="https://github.com/megatocha/BudsBar/actions/workflows/ci.yml"><picture><source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/actions/workflow/status/megatocha/BudsBar/ci.yml?branch=main&label=%D1%82%D0%B5%D1%81%D1%82%D1%8B&style=for-the-badge&color=268043&labelColor=262b33&logo=githubactions&logoColor=white"><img src="https://img.shields.io/github/actions/workflow/status/megatocha/BudsBar/ci.yml?branch=main&label=%D1%82%D0%B5%D1%81%D1%82%D1%8B&style=for-the-badge&color=268043&labelColor=e6e9ed&logo=githubactions&logoColor=1f2328" height="28" alt="Тесты"></picture></a>
  <a href="LICENSE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/badge/%D0%BB%D0%B8%D1%86%D0%B5%D0%BD%D0%B7%D0%B8%D1%8F-MIT-268043?style=for-the-badge&color=268043&labelColor=262b33&logo=opensourceinitiative&logoColor=white"><img src="https://img.shields.io/badge/%D0%BB%D0%B8%D1%86%D0%B5%D0%BD%D0%B7%D0%B8%D1%8F-MIT-268043?style=for-the-badge&color=268043&labelColor=e6e9ed&logo=opensourceinitiative&logoColor=1f2328" height="28" alt="Лицензия MIT"></picture></a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://skillicons.dev/icons?i=rust%2Cwindows%2Cpowershell%2Cgithubactions&theme=dark">
    <img src="https://skillicons.dev/icons?i=rust,windows,powershell,githubactions&theme=light" height="40" alt="Сделано на Rust, Windows API, PowerShell и GitHub Actions">
  </picture>
</p>

<p align="center"><a href="README.md">English</a> · <b>Русский</b> · <a href="README.uk.md">Українська</a></p>

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="docs/images/ru/hero-dark.png">
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/images/ru/hero-light.png">
    <img src="docs/images/ru/film.webp" width="495" alt="Прогулка по BudsBar: окно над виджетом, график батареи, настройки, языки, разрядка, зарядка в кейсе, светлая тема и другие наушники">
  </picture>
</p>

<h3 align="center"><a href="https://github.com/megatocha/BudsBar/releases/latest/download/BudsBar.exe">Скачать BudsBar.exe</a></h3>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0,8 МБ</h3>один файл,<br>без установки</td>
    <td align="center" width="25%"><h3>4 МБ</h3>памяти<br>во время работы</td>
    <td align="center" width="25%"><h3>0%</h3>процессора, пока<br>ничего не меняется</td>
    <td align="center" width="25%"><h3>0</h3>аккаунтов, рекламы<br>и телеметрии</td>
  </tr>
</table>

<sub>Измерено на Windows 11 24H2 с версией 0.5.0: собственная память процесса и время процессора за 45 секунд покоя. Когда открывается или закрывается любое окно, программа ищет свободное место на панели, это около 10 мс одного ядра. Почему программа маленькая, написано [ниже](#почему-она-маленькая).</sub>

## Что видно

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/ru/states-dark.png">
    <img src="docs/images/ru/states-light.png" alt="Шесть видов виджета: оставшееся время, оба наушника, полноразмерные, игры, низкий заряд, зарядка">
  </picture>
</p>

- Виджет стоит на панели задач, у часов или слева. Левый клик открывает окно, правый сразу ведёт в настройки.
- В окне видно оставшееся время, заряд обоих наушников и кейса и шкалу, где каждый кусок означает час.
- Вместо времени можно считать игры, серии, видео, подкасты, главы, тренировки или поездки. Сколько длится одна, задаёшь сам.
- Виджет показывает заряд одного наушника или обоих, вторую строку можно убрать.
- За полчаса до конца, или когда выберешь, виджет краснеет и звучит короткий сигнал. Поверх игры на весь экран ничего не появляется.
- График показывает, сколько минут держится каждый десяток процентов у левого и правого наушника. Старая батарея теряет последние проценты в несколько раз быстрее, и здесь это видно.
- Пока наушники заряжаются в закрытом кейсе, виджет показывает, сколько в них примерно уже есть, а окно показывает это для каждого наушника и говорит, когда зарядятся оба. Скорость программа узнаёт по твоим наушникам.
- Через два месяца под графиком появится, как изменилось время работы.
- 13 языков, светлая, тёмная и контрастная темы, любой масштаб, панель задач у любого края экрана.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/ru/windows-dark.png">
    <img src="docs/images/ru/windows-light.png" alt="График расхода, настройки и окно, которое считает серии">
  </picture>
</p>

## У каждой модели своя иконка

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/headphones/all-dark.png">
    <img src="docs/images/headphones/all-light.png" width="840" alt="12 моделей из тех, что рисует BudsBar, от AirPods Pro 3 до Marshall Major V">
  </picture>
</p>

BudsBar рисует именно твои наушники и их кейс, а не просто какие-то вкладыши. Иконки нарисованы вручную по фото настоящих моделей. [Найди свою в списке из 155](docs/headphones.ru.md). Если её там нет, [пришли фото](CONTRIBUTING.md#a-picture-of-your-headphones) (инструкция на английском), и она появится.

## Какие наушники подходят

| Наушники | Что видно | Откуда |
| --- | --- | --- |
| Galaxy Buds, все модели с 2019 года | Левый, правый и кейс с точностью до процента | Канал Samsung |
| AirPods, AirPods Pro, AirPods Max, Beats Solo3, Beats Fit Pro | Левый, правый и кейс шагами по 10% | Их объявления по Bluetooth |
| Модели с Google Fast Pair: часть Pixel Buds, Sony, JBL, Nothing, OnePlus, Soundcore и других | Левый, правый и кейс | Открытый протокол Google |
| Остальные с Bluetooth и микрофоном | Один общий процент | Windows |

На живых наушниках пока проверены только Galaxy Buds2 Pro, остальные сверены с описанием протоколов. Если у тебя другая модель, [напиши, как всё прошло](https://github.com/megatocha/BudsBar/issues/new?template=headphones.yml), и когда работает, и когда нет.

Наушники с USB-приёмником 2,4 ГГц не поддерживаются: у каждой марки свой протокол.

## Установка

1. Скачай [BudsBar.exe](https://github.com/megatocha/BudsBar/releases/latest/download/BudsBar.exe) и положи в любую папку, куда можно записывать.
2. Запусти. Виджет появится, когда подключатся наушники.
3. Чтобы программа запускалась сама, включи в настройках «Запускать вместе с Windows».

### Безопасно ли это

У exe нет цифровой подписи, поэтому Windows может показать «Система Windows защитила ваш компьютер»: нажми «Подробнее» и «Выполнить в любом случае». Верить мне на слово не нужно, всё можно проверить:

- Каждый выпуск собирает GitHub из кода в этом репозитории, а не мой компьютер. [Журнал каждой сборки](https://github.com/megatocha/BudsBar/actions/workflows/release.yml) открыт.
- GitHub подписывает, откуда взялся файл. Проверка через [GitHub CLI](https://cli.github.com): `gh attestation verify BudsBar.exe --repo megatocha/BudsBar`
- В описании каждого выпуска есть SHA-256. Сравни его с `Get-FileHash BudsBar.exe`
- Начиная с версии 0.6.0 можно собрать точно такой же файл самому, байт в байт: возьми код выпуска, запусти `./build.ps1` и сравни SHA-256. Версия Rust должна быть та, что указана в описании выпуска.
- Некоторые антивирусы могут определять программу как троян. Это ложные срабатывания. Microsoft Defender определял предыдущие версии как `Wacatac` с окончанием `!ml`, которое обозначает вердикт машинного обучения, а не известный вирус. Корпорация Microsoft проверила версию 0.7.4 и отменила обнаружение. Следующие версии могут быть обнаружены повторно. Каждый выпуск проверяется на VirusTotal, результат доступен в [журнале выпуска](https://github.com/megatocha/BudsBar/actions/workflows/release.yml). Если Defender удалил файл, наиболее вероятная причина заключается в этом.
- Программа не просит прав администратора и ничего не внедряет в другие программы.

### Scoop

Через [Scoop](https://scoop.sh), тогда обновляет тоже он:

    scoop bucket add budsbar https://github.com/megatocha/BudsBar
    scoop install budsbar/budsbar

Нужна Windows 11 на 64-битном процессоре x86. На ARM программа должна пойти через эмуляцию, но этого никто не проверял.

Чтобы удалить программу, выключи запуск вместе с Windows, закрой её из настроек и удали exe и папку `%APPDATA%\BudsBar`.

### Обновления

Раз в четыре часа BudsBar спрашивает у GitHub о новой версии, сверяет SHA-256 файла, заменяет себя и перезапускается, когда нет игры на весь экран и её окно закрыто. Выключается в настройках: «Обновлять автоматически». Нажатие на номер версии там же проверяет обновление сразу.

## Приватность

Единственное, что BudsBar отправляет, это запрос к GitHub о новой версии. Если обновления выключены, программа выходит в сеть, только когда нажимают на номер версии в настройках. Наушникам она тоже ничего не отправляет, только слушает то, что они сообщают сами, и не отбирает их у телефона.

Настройки и выученный расход лежат в `%APPDATA%\BudsBar\BudsBar.ini`. Подробнее в [PRIVACY.md](PRIVACY.md) (на английском).

## Как считается время

Расход измеряется отдельно для каждого наушника и каждого десятка процентов, потому что батарея садится неравномерно. Пока участок не измерен, прогноз берёт тот же участок другого наушника, потом среднюю скорость, потом время работы из характеристик и пишет «примерно». Ещё он следит, чем сегодняшний расход отличается от обычного: звонок сажает батарею быстрее музыки.

Прогноз можно проверить на своих наушниках, как это сделать, написано в [CONTRIBUTING.md](CONTRIBUTING.md#checking-the-forecast) (на английском).

## Почему она маленькая

- Нет Electron, браузера и .NET. Только Rust и Windows API, единственная зависимость это библиотека `windows` от Microsoft.
- Программа рисует себя сама. Direct2D пришлось убрать: он тянет за собой Direct3D с пулом потоков, а это 12 МБ памяти.
- Она спит, пока ничего не происходит. Galaxy Buds и модели с Fast Pair сами сообщают об изменениях, остальные проверяются раз-два в минуту. Перерисовывается только то, что изменилось.
- Виджет это обычное дочернее окно панели задач, в Проводник ничего не внедряется.

## Сборка

Нужен только [rustup](https://rustup.rs), без Visual Studio и Windows SDK. Скрипт поставит тулчейн, прогонит тесты и положит программу в `dist`.

    ./build.ps1

Программу можно посмотреть без наушников:

    cargo run --example demo -- "Galaxy Buds2 Pro" 82 81 worn

## Как помочь

Пул-реквесты приветствуются, маленькие тоже. С чего начать: проверить перевод (все, кроме русского, сделаны ИИ), попробовать свои наушники или взять [открытую задачу](https://github.com/megatocha/BudsBar/issues). Как здесь всё устроено, описано в [CONTRIBUTING.md](CONTRIBUTING.md), то же самое для ИИ-агентов в [AGENTS.md](AGENTS.md). Писать в задачах можно по-русски.

## Лицензия <a href="https://github.com/megatocha"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/leafen/line-dark.svg"><img align="right" src=".github/leafen/line-light.svg" height="38" alt="leafen.eu" title="leafen.eu"></picture></a>

[MIT](LICENSE). Galaxy Buds, AirPods, Beats, Fast Pair и другие названия принадлежат их владельцам. BudsBar с ними не связан.
