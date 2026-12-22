members-title = Учасники
members-empty = Почніть сесію або приєднайтеся до неї, щоб побачити, хто слухає разом із вами
members-picked = Додав(-ла) трек, що зараз грає

# login
login-restoring = Перевіряємо збережений сеанс…
login-authorizing = Очікуємо авторизацію у браузері…
login-browser-confirmed = Вхід виконано. Можна повернутися до Kasana.
login-signed-in = Ви увійшли як { $name }
login-failed-title = Не вдалося увійти
login-window-title = Вхід у { $provider }
login-problem-region = Spotify не відкриває сесію з країни, де ви перебуваєте. Увійдіть з домашньої країни або змініть країну в акаунті Spotify.
login-problem-credentials = Збережена сесія цього сервісу більше недійсна. Увійдіть знову, щоб продовжити.
login-problem-password = Сервер не прийняв це ім'я користувача й пароль. Перевірте їх і спробуйте ще раз.
login-problem-network = Kasana не змогла зв'язатися з музичним сервісом. Перевірте інтернет-з'єднання та спробуйте ще раз.
login-problem-blocked = Музичний сервіс відхиляє з'єднання з вашої мережі. Якщо ви користуєтеся VPN, спробуйте інший сервер або вимкніть його.
login-problem-cancelled = Вхід не підтвердили в браузері, або час очікування минув. Почніть знову, щоб завершити вхід.
login-problem-refused = Spotify відхилив вхід. Зачекайте трохи і спробуйте ще раз.
login-problem-premium = Kasana відтворює музику через Spotify Premium, а цей акаунт його не має. Увійдіть в акаунт з Premium, щоб продовжити.
login-problem-subscription = На цьому Apple ID немає активної підписки.
login-subscription-check = Перевірити Apple Music
login-sign-in = Увійти через { $provider }
login-connect-cookies = Вставити cookie вручну
login-cookie-open = Відкрити { $provider }
login-cookie-submit = Продовжити
login-cookie-hint = Вставте сюди заголовок запиту Cookie
login-cookie-step-1 = Відкрийте music.youtube.com і переконайтеся, що ви увійшли в акаунт. Найкраще працює вікно анонімного перегляду.
login-cookie-step-2 = Натисніть F12, відкрийте вкладку «Мережа» та перезавантажте сторінку.
login-cookie-step-3 = Виберіть будь-який запит з назвою «browse» або «next».
login-cookie-step-4 = На вкладці «Заголовки» знайдіть Cookie серед заголовків запиту, клацніть правою кнопкою та скопіюйте значення.
login-cookie-step-note = Вставте значення повністю: панелі «Куки» недостатньо, бо значення має містити SAPISID і __Secure-3PAPISID.
login-cookie-header-title = Вставте cookie { $provider }, щоб завершити вхід
login-cookie-apple-step-3 = Виберіть будь-який запит до { $site }.
login-cookie-apple-note = Вставте значення повністю: воно має містити { $cookie }.
login-cookie-named-title = Вставте cookie { $provider }, щоб завершити вхід
login-cookie-named-hint = Вставте сюди значення cookie
login-cookie-named-step-1 = Відкрийте { $site } і переконайтеся, що ви увійшли в обліковий запис.
login-cookie-named-step-2 = Натисніть F12 і відкрийте вкладку Сховище у Firefox або Application у Chrome.
login-cookie-named-step-3 = Розгорніть Cookies, виберіть { $site } і знайдіть cookie з назвою { $cookie }.
login-cookie-named-step-4 = Двічі клацніть його значення та скопіюйте його.
login-cookie-named-note = Достатньо самого значення { $cookie }. Цілий заголовок Cookie з вкладки Мережа також підійде.
login-guest-title = Гостьовий режим
login-guest-use = Відкрити гостьовий режим
login-usage-consent = Допоможіть нам оцінити, скільки людей користується Kasana.
login-device-code = Введіть цей код на { $url }
login-server-title = Підключіться до свого сервера Subsonic
login-server-detail = Navidrome, Gonic або будь-який сервер OpenSubsonic.
login-server-hint = https://music.example.com
login-jellyfin-title = Підключіться до Jellyfin
login-jellyfin-detail = Увійдіть у свій акаунт Jellyfin.
login-quick-connect = Увійти через Quick Connect
login-username-hint = Ім'я користувача
login-password-hint = Пароль
login-server-submit = Увійти
login-account-title = Виберіть акаунт
login-account-detail = У цій сесії виконано вхід у кілька акаунтів Google. Виберіть той, який має використовувати Kasana.
login-profile-title = Виберіть профіль
login-profile-detail = У цьому акаунті кілька профілів. Виберіть той, який має використовувати Kasana.
login-server-pick-title = Виберіть сервер
login-server-pick-detail = Цьому акаунту Plex доступно кілька серверів. Виберіть той, з якого гратиме Kasana.
login-library-title = Виберіть музичну бібліотеку
login-library-detail = На цьому сервері кілька музичних бібліотек. Виберіть ту, яку показуватиме Kasana.
login-choose-title = Вхід у { $provider }
login-choose-detail = Виберіть спосіб входу в { $provider }.
login-providers = Музичні сервіси
login-welcome-title = Вітаємо в Kasana
login-welcome-detail = Інші сервіси можна додати пізніше в налаштуваннях.
login-or = або
login-offline-title = Офлайн
login-offline-use = Продовжити офлайн

# album and playlist pages

# playlist folder page
folder-empty = Ця папка порожня
folder-missing = Цієї папки більше немає у вашій медіатеці

# artist page
artist-eyebrow = Виконавець
artist-monthly-listeners = { $count ->
    [one] { $value } слухач на місяць
    [few] { $value } слухачі на місяць
   *[other] { $value } слухачів на місяць
}
artist-followers = { $count ->
    [one] { $value } підписник
    [few] { $value } підписники
    [many] { $value } підписників
   *[other] { $value } підписника
}
artist-popular = Популярне
artist-popular-empty = Поки немає чого слухати в цього виконавця
artist-favorite-songs = Ваші улюблені треки
artist-favorite-songs-count = { $count ->
    [one] { $count } трек в улюбленому
    [few] { $count } треки в улюбленому
    [many] { $count } треків в улюбленому
   *[other] { $count } треку в улюбленому
}
artist-releases = Релізи
artist-filter-all = Усі
artist-filter-singles = Сингли
artist-filter-eps = EP
artist-appears-on = З'являється в
album-also-like = Вам також може сподобатися
album-label = ℗ { $label }

# user profile page
user-eyebrow = Профіль
user-followers = { $count ->
    [one] { $value } підписник
    [few] { $value } підписники
   *[other] { $value } підписників
}
user-following = { $count ->
    [one] { $value } підписка
    [few] { $value } підписки
   *[other] { $value } підписок
}
user-playlists = Публічні плейлісти
user-playlists-empty = Поки немає публічних плейлістів

# home page
home-quick-picks = Швидкий вибір
home-quick-picks-empty = Додайте кілька треків, і вони з'являться тут
home-recently-added = Нещодавно додане
home-newest-releases = Нові релізи
home-recently-played = Нещодавно прослухане
home-most-played = Найчастіше слухаєте
home-favorite-albums = Улюблені альбоми
home-artists = Виконавці
home-collection-albums = Альбоми з вашої колекції

# powerbar (quick search)
powerbar-title = Швидкий пошук
powerbar-open = Відкрити
powerbar-song = Перейти до треку

# search page
search-placeholder = Що хочете послухати?
search-browse = Огляд
search-submit = Знайти
search-open-link = Відкрити посилання в Kasana
search-recent = Нещодавні запити
search-forget = Видалити з історії
genre-empty = Тут поки що порожньо
search-best-match = Найкращий збіг
search-no-matches = Нічого не знайдено
search-results = Результати
search-artists = Виконавці
search-albums-playlists = Альбоми та плейлисти
search-tag = { $kind } ·
search-saved =
    { $count ->
        [one] { $count } трек у медіатеці
        [few] { $count } треки у медіатеці
       *[other] { $count } треків у медіатеці
    }

# song page
song-eyebrow = Трек
song-view-album = Відкрити альбом
song-album-artist = Виконавець альбому
song-position = Позиція
song-label = Лейбл
song-credits = Автори
song-performed-by = Виконання
song-tempo = Темп
song-language = Мова
song-explicit = Ненормативна лексика
song-local = Локальний файл
artist-about = Про виконавця
artist-about-fallback = Послухайте популярні треки та релізи виконавця.
artist-about-open = Перейти до виконавця
song-copyright = © { $notice }
track-row-name = { $title } — { $artists }

# tags
tags-edit-title = Змінення тегів
tags-sheet-song = Трек
tags-sheet-album = Альбом
tags-sheet-details = Деталі
tags-title = Назва
tags-artist = Виконавець
tags-artists = Виконавці
tags-add-artist = Додати виконавця
tags-remove-artist = Вилучити цього виконавця
tags-track = Номер треку
tags-track-total = Треків у релізі
tags-disc = Номер диска
tags-disc-total = Дисків у релізі
tags-album = Альбом
tags-album-artist = Виконавець альбому
tags-year = Рік
tags-genre = Жанр
tags-composer = Композитор
tags-publisher = Видавець
tags-isrc = ISRC
tags-comment = Коментар
tags-keep-dates = Зберегти дату файлу
members-listens-on = { $name }, слухає в { $service }
challenge-window-title = Підтвердьте в { $provider }, що ви не робот
login-subsonic-hint = Для Navidrome, Gonic і будь-якого іншого сервера OpenSubsonic.
release-countdown-heading = До виходу релізу
release-countdown-left =
    Вийде через { $days ->
        [one] { $days } день
        [few] { $days } дні
       *[other] { $days } днів
    }, { $hours ->
        [one] { $hours } годину
        [few] { $hours } години
       *[other] { $hours } годин
    }, { $minutes ->
        [one] { $minutes } хвилину
        [few] { $minutes } хвилини
       *[other] { $minutes } хвилин
    } і { $seconds ->
        [one] { $seconds } секунду
        [few] { $seconds } секунди
       *[other] { $seconds } секунд
    }
release-countdown-days = { $count ->
        [one] День
        [few] Дні
       *[other] Днів
    }
release-countdown-hours = { $count ->
        [one] Година
        [few] Години
       *[other] Годин
    }
release-countdown-minutes = { $count ->
        [one] Хвилина
        [few] Хвилини
       *[other] Хвилин
    }
release-countdown-seconds = { $count ->
        [one] Секунда
        [few] Секунди
       *[other] Секунд
    }
artist-playlists = Плейлисти
album-more-by = Ще від { $artist }
album-similar-artists = Схожі виконавці
album-disc = Диск { $number }
album-disc-work = Диск { $number } · { $work }
album-other-tracks = Інші треки
powerbar-queue = Черга
genre-featured = Рекомендуємо
search-songs-stations = Треки та радіостанції
song-on-album = В альбомі «{ $album }»
song-similar = Схожі треки
song-waveform = Форма хвилі
song-yours = Ваше
song-yours-plays = { $count ->
    [1] Прослухано один раз
    [one] Прослухано { $count } раз
    [few] Прослухано { $count } рази
   *[other] Прослухано { $count } разів
}
song-yours-liked = Додано до вподобаного { $date }
song-yours-playlists = { $count ->
    [1] У вашому плейлисті
   *[other] У ваших плейлистах
}
song-show-in-folder = Показати в теці
song-streams-count = { $count ->
    [one] { $shown } потік
    [few] { $shown } потоки
   *[other] { $shown } потоків
}
song-description = Опис
song-credits-performance = Виконавці
song-credits-writing = Музика і слова
song-credits-production = Продюсування та звукорежисура
song-credits-sources = Джерела
song-role-main-artist = Основний виконавець
song-role-featured-artist = Запрошений виконавець
song-role-performer = Виконавець
song-role-remixer = Реміксер
song-role-actor = Актор
song-role-conductor = Диригент
song-role-orchestra = Оркестр
song-role-composer = Композитор
song-role-lyricist = Автор тексту
song-role-writer = Автор
song-role-arranger = Аранжувальник
song-role-producer = Продюсер
song-role-co-producer = Співпродюсер
song-role-mixing-engineer = Звукорежисер зведення
song-role-mastering-engineer = Звукорежисер мастерингу
song-role-recording-engineer = Звукорежисер запису
song-role-engineer = Звукорежисер
song-role-publisher = Видавець
song-role-assistant-engineer = Асистент звукорежисера
song-role-executive-producer = Виконавчий продюсер
song-role-vocalist = Вокал
song-role-background-vocalist = Бек-вокал
song-role-programmer = Програмування
song-role-soloist = Соліст
song-role-choir = Хор
song-role-chorus-master = Хормейстер
song-role-concertmaster = Концертмейстер
tags-album-artists = Виконавці альбому
releases-eyebrow = Від виконавців, на яких ви підписані
releases-checking = Перевірено виконавців: { $done } з { $total }
releases-filters = Типи релізів
releases-filter-albums = Альбоми
releases-filter-singles = Сингли та EP
releases-filter-compilations = Збірки
releases-filter-appears-on = Участь
releases-empty = За цей період немає релізів від виконавців, на яких ви підписані.
releases-no-artists = Підпишіться на виконавців, щоб бачити тут їхні нові релізи.
releases-filtered = Релізів таких типів немає.
releases-not-loaded = Не вдалося завантажити нові релізи.
releases-load-more = Показати ще
releases-this-week = Цього тижня
releases-last-week = Минулого тижня
releases-month = { $month ->
    [1] Січень
    [2] Лютий
    [3] Березень
    [4] Квітень
    [5] Травень
    [6] Червень
    [7] Липень
    [8] Серпень
    [9] Вересень
    [10] Жовтень
    [11] Листопад
   *[12] Грудень
}
releases-month-year = { releases-month } { $year }
releases-unsupported = Цей сервіс поки не підтримує «Нові релізи».
releases-guest = «Нові релізи» недоступні в гостьовому режимі. Без облікового запису Kasana не бачить, на яких виконавців ви підписані.
releases-offline = Підключіться знову, щоб завершити завантаження нових релізів.
releases-incomplete = Релізи деяких виконавців не вдалося завантажити.
song-fans = Фанати
song-fans-boards = Рейтинг фанатів
song-fans-top = Топ
song-fans-first = Перші
song-fans-top-caption = Слухали найчастіше
song-fans-first-caption = Слухали найчастіше { $days ->
    [1] в перший день
    [one] в перші { $days } день
    [few] в перші { $days } дні
   *[other] в перші { $days } днів
}
song-fan-plays = { $count ->
    [one] { $shown } прослуховування
    [few] { $shown } прослуховування
   *[other] { $shown } прослуховувань
}
duplicates-open = Дублікати
duplicates-title = Треки, що повторюються
duplicates-none = У вашій локальній медіатеці немає треків, що повторюються
duplicates-summary = Треків, що трапляються більше одного разу: { $groups } (зайвих копій: { $copies })
duplicates-more = і ще { $count }
duplicates-hide = Сховати зайві копії до наступного сканування
