members-title = Участники
members-empty = Начните сессию или присоединитесь к ней, чтобы увидеть, кто слушает вместе с вами
members-picked = Добавил(а) трек, который сейчас играет
members-listens-on = { $name }, слушает в { $service }

# login
login-restoring = Проверяем сохранённую сессию…
login-authorizing = Ожидаем авторизацию в браузере…
login-browser-confirmed = Вход выполнен. Можно вернуться в Kasana.
login-signed-in = Вы вошли как { $name }
login-failed-title = Не удалось войти
login-window-title = Вход в { $provider }
login-problem-region = Spotify не открывает сессию из страны, где вы находитесь. Войдите из домашней страны или смените страну в аккаунте Spotify.
login-problem-credentials = Сохранённая сессия этого сервиса больше недействительна. Войдите заново, чтобы продолжить.
login-problem-password = Сервер не принял это имя пользователя и пароль. Проверьте их и попробуйте снова.
login-problem-network = Kasana не смогла связаться с музыкальным сервисом. Проверьте интернет-соединение и попробуйте снова.
login-problem-blocked = Музыкальный сервис отклоняет подключения из вашей сети. Если вы пользуетесь VPN, попробуйте другой сервер или выключите его.
login-problem-cancelled = Вход не подтвердили в браузере, или время ожидания истекло. Начните заново, чтобы завершить вход.
login-problem-refused = Spotify отклонил вход. Подождите немного и попробуйте снова.
login-problem-premium = Kasana играет музыку через Spotify Premium, а у этого аккаунта его нет. Войдите в аккаунт с Premium, чтобы продолжить.
login-problem-subscription = На этом Apple ID нет активной подписки.
login-subscription-check = Проверить Apple Music
login-sign-in = Войти через { $provider }
login-connect-cookies = Вставить cookie вручную
login-cookie-open = Открыть { $provider }
login-cookie-submit = Продолжить
login-cookie-hint = Вставьте сюда заголовок запроса Cookie
login-cookie-step-1 = Откройте music.youtube.com и убедитесь, что вы вошли в аккаунт. Лучше всего работает окно в режиме инкогнито.
login-cookie-step-2 = Нажмите F12, откройте вкладку «Сеть» и перезагрузите страницу.
login-cookie-step-3 = Выберите любой запрос с именем «browse» или «next».
login-cookie-step-4 = На вкладке «Заголовки» найдите Cookie в заголовках запроса, щёлкните правой кнопкой и скопируйте значение.
login-cookie-step-note = Вставьте значение целиком: панели «Куки» недостаточно, потому что значение должно содержать SAPISID и __Secure-3PAPISID.
login-cookie-header-title = Вставьте cookie { $provider }, чтобы завершить вход
login-cookie-apple-step-3 = Выберите любой запрос к { $site }.
login-cookie-apple-note = Вставьте значение целиком: оно должно содержать { $cookie }.
login-cookie-named-title = Вставьте cookie { $provider }, чтобы завершить вход
login-cookie-named-hint = Вставьте сюда значение cookie
login-cookie-named-step-1 = Откройте { $site } и убедитесь, что вы вошли в аккаунт.
login-cookie-named-step-2 = Нажмите F12 и откройте вкладку Хранилище в Firefox или Application в Chrome.
login-cookie-named-step-3 = Раскройте Cookies, выберите { $site } и найдите cookie с именем { $cookie }.
login-cookie-named-step-4 = Дважды щёлкните по его значению и скопируйте его.
login-cookie-named-note = Достаточно одного значения { $cookie }. Целый заголовок Cookie из вкладки Сеть тоже подойдёт.
login-guest-title = Гостевой режим
login-guest-use = Открыть гостевой режим
login-usage-consent = Помогите нам оценить, сколько людей пользуется Kasana.
login-device-code = Введите этот код на { $url }
login-server-title = Подключитесь к своему серверу Subsonic
login-server-detail = Navidrome, Gonic или любой сервер OpenSubsonic.
login-server-hint = https://music.example.com
login-jellyfin-title = Подключитесь к Jellyfin
login-jellyfin-detail = Войдите в свой аккаунт Jellyfin.
login-quick-connect = Войти через Quick Connect
login-username-hint = Имя пользователя
login-password-hint = Пароль
login-server-submit = Войти
login-account-title = Выберите аккаунт
login-account-detail = В этой сессии выполнен вход в несколько аккаунтов Google. Выберите тот, который должна использовать Kasana.
login-profile-title = Выберите профиль
login-profile-detail = В этом аккаунте несколько профилей. Выберите тот, который должна использовать Kasana.
login-server-pick-title = Выберите сервер
login-server-pick-detail = Этому аккаунту Plex доступно несколько серверов. Выберите тот, с которого будет играть Kasana.
login-library-title = Выберите музыкальную библиотеку
login-library-detail = На этом сервере несколько музыкальных библиотек. Выберите ту, которую будет показывать Kasana.
login-choose-title = Вход в { $provider }
login-choose-detail = Выберите способ входа в { $provider }.
login-providers = Музыкальные сервисы
login-welcome-title = Добро пожаловать в Kasana
login-welcome-detail = Другие сервисы можно добавить позже в настройках.
login-or = или
login-offline-title = Офлайн
login-offline-use = Продолжить офлайн

# album and playlist pages

# playlist folder page
folder-empty = Эта папка пуста
folder-missing = Этой папки больше нет в вашей медиатеке

# artist page
artist-eyebrow = Исполнитель
artist-monthly-listeners = { $count ->
    [one] { $value } слушатель в месяц
    [few] { $value } слушателя в месяц
   *[other] { $value } слушателей в месяц
}
artist-followers = { $count ->
    [one] { $value } подписчик
    [few] { $value } подписчика
    [many] { $value } подписчиков
   *[other] { $value } подписчика
}
artist-popular = Популярное
artist-popular-empty = Пока нечего слушать у этого исполнителя
artist-favorite-songs = Ваши любимые треки
artist-favorite-songs-count = { $count ->
    [one] { $count } трек в избранном
    [few] { $count } трека в избранном
    [many] { $count } треков в избранном
   *[other] { $count } трека в избранном
}
artist-releases = Релизы
artist-filter-all = Все
artist-filter-singles = Синглы
artist-filter-eps = EP
artist-appears-on = Появляется в
album-also-like = Вам также может понравиться
album-label = ℗ { $label }

# user profile page
user-eyebrow = Профиль
user-followers = { $count ->
    [one] { $value } подписчик
    [few] { $value } подписчика
   *[other] { $value } подписчиков
}
user-following = { $count ->
    [one] { $value } подписка
    [few] { $value } подписки
   *[other] { $value } подписок
}
user-playlists = Публичные плейлисты
user-playlists-empty = Пока нет публичных плейлистов

# home page
home-quick-picks = Быстрый выбор
home-quick-picks-empty = Добавьте несколько треков, и они появятся здесь
home-recently-added = Недавно добавленные
home-newest-releases = Новые релизы
home-recently-played = Недавно прослушанные
home-most-played = Чаще всего слушаете
home-favorite-albums = Избранные альбомы
home-artists = Исполнители
home-collection-albums = Альбомы из вашей коллекции

# powerbar (quick search)
powerbar-title = Быстрый поиск
powerbar-open = Открыть
powerbar-song = Перейти к треку

# search page
search-placeholder = Что хотите послушать?
search-browse = Обзор
search-submit = Найти
search-open-link = Открыть ссылку в Kasana
search-recent = Недавние запросы
search-forget = Удалить из истории
genre-empty = Здесь пока пусто
search-best-match = Лучшее совпадение
search-no-matches = Ничего не найдено
search-results = Результаты
search-artists = Исполнители
search-albums-playlists = Альбомы и плейлисты
search-tag = { $kind } ·
search-saved =
    { $count ->
        [one] { $count } трек в медиатеке
        [few] { $count } трека в медиатеке
       *[other] { $count } треков в медиатеке
    }

# song page
song-eyebrow = Трек
song-view-album = Открыть альбом
song-album-artist = Исполнитель альбома
song-description = Описание
song-position = Позиция
song-label = Лейбл
song-credits = Авторы
song-performed-by = Исполнение
song-tempo = Темп
song-language = Язык
song-explicit = Ненормативная лексика
song-local = Локальный файл
artist-about = Об исполнителе
artist-about-fallback = Послушайте популярные треки и релизы исполнителя.
artist-about-open = Перейти к исполнителю
song-copyright = © { $notice }
track-row-name = { $title } — { $artists }

# tags
tags-edit-title = Изменение тегов
tags-sheet-song = Трек
tags-sheet-album = Альбом
tags-sheet-details = Детали
tags-title = Название
tags-artist = Исполнитель
tags-artists = Исполнители
tags-add-artist = Добавить исполнителя
tags-remove-artist = Удалить этого исполнителя
tags-track = Номер трека
tags-track-total = Треков в релизе
tags-disc = Номер диска
tags-disc-total = Дисков в релизе
tags-album = Альбом
tags-album-artist = Исполнитель альбома
tags-year = Год
tags-genre = Жанр
tags-composer = Композитор
tags-publisher = Издатель
tags-isrc = ISRC
tags-comment = Комментарий
tags-keep-dates = Сохранить дату файла
challenge-window-title = Подтвердите в { $provider }, что вы не робот
login-subsonic-hint = Для Navidrome, Gonic и любого другого сервера OpenSubsonic.
release-countdown-heading = До выхода релиза
release-countdown-left =
    Выйдет через { $days ->
        [one] { $days } день
        [few] { $days } дня
       *[other] { $days } дней
    }, { $hours ->
        [one] { $hours } час
        [few] { $hours } часа
       *[other] { $hours } часов
    }, { $minutes ->
        [one] { $minutes } минуту
        [few] { $minutes } минуты
       *[other] { $minutes } минут
    } и { $seconds ->
        [one] { $seconds } секунду
        [few] { $seconds } секунды
       *[other] { $seconds } секунд
    }
release-countdown-days = { $count ->
        [one] День
        [few] Дня
       *[other] Дней
    }
release-countdown-hours = { $count ->
        [one] Час
        [few] Часа
       *[other] Часов
    }
release-countdown-minutes = { $count ->
        [one] Минута
        [few] Минуты
       *[other] Минут
    }
release-countdown-seconds = { $count ->
        [one] Секунда
        [few] Секунды
       *[other] Секунд
    }
artist-playlists = Плейлисты
album-more-by = Ещё от { $artist }
album-similar-artists = Похожие исполнители
album-disc = Диск { $number }
album-disc-work = Диск { $number } · { $work }
album-other-tracks = Другие треки
powerbar-queue = Очередь
genre-featured = Рекомендуем
search-songs-stations = Треки и радиостанции
song-on-album = В альбоме «{ $album }»
song-similar = Похожие треки
song-waveform = Форма волны
song-yours = Ваше
song-yours-plays = { $count ->
    [1] Прослушан один раз
    [one] Прослушан { $count } раз
    [few] Прослушан { $count } раза
   *[other] Прослушан { $count } раз
}
song-yours-liked = Добавлен в избранное { $date }
song-yours-playlists = { $count ->
    [1] В вашем плейлисте
   *[other] В ваших плейлистах
}
song-show-in-folder = Показать в папке
song-streams-count = { $count ->
    [one] { $shown } поток
    [few] { $shown } потока
   *[other] { $shown } потоков
}
song-credits-performance = Исполнители
song-credits-writing = Музыка и слова
song-credits-production = Продюсирование и звукорежиссура
song-credits-sources = Источники
song-role-main-artist = Основной исполнитель
song-role-featured-artist = Приглашённый исполнитель
song-role-performer = Исполнитель
song-role-remixer = Ремиксер
song-role-actor = Актёр
song-role-conductor = Дирижёр
song-role-orchestra = Оркестр
song-role-composer = Композитор
song-role-lyricist = Автор текста
song-role-writer = Автор
song-role-arranger = Аранжировщик
song-role-producer = Продюсер
song-role-co-producer = Сопродюсер
song-role-mixing-engineer = Звукорежиссёр сведения
song-role-mastering-engineer = Звукорежиссёр мастеринга
song-role-recording-engineer = Звукорежиссёр записи
song-role-engineer = Звукорежиссёр
song-role-publisher = Издатель
song-role-assistant-engineer = Ассистент звукорежиссёра
song-role-executive-producer = Исполнительный продюсер
song-role-vocalist = Вокал
song-role-background-vocalist = Бэк-вокал
song-role-programmer = Программирование
song-role-soloist = Солист
song-role-choir = Хор
song-role-chorus-master = Хормейстер
song-role-concertmaster = Концертмейстер
tags-album-artists = Исполнители альбома
releases-eyebrow = От исполнителей, на которых вы подписаны
releases-checking = Проверено исполнителей: { $done } из { $total }
releases-filters = Типы релизов
releases-filter-albums = Альбомы
releases-filter-singles = Синглы и EP
releases-filter-compilations = Сборники
releases-filter-appears-on = Участие
releases-empty = За этот период нет релизов от исполнителей, на которых вы подписаны.
releases-no-artists = Подпишитесь на исполнителей, чтобы видеть здесь их новые релизы.
releases-filtered = Релизов таких типов нет.
releases-not-loaded = Не удалось загрузить новые релизы.
releases-load-more = Показать ещё
releases-this-week = На этой неделе
releases-last-week = На прошлой неделе
releases-month = { $month ->
    [1] Январь
    [2] Февраль
    [3] Март
    [4] Апрель
    [5] Май
    [6] Июнь
    [7] Июль
    [8] Август
    [9] Сентябрь
    [10] Октябрь
    [11] Ноябрь
   *[12] Декабрь
}
releases-month-year = { releases-month } { $year }
releases-unsupported = Этот сервис пока не поддерживает «Новые релизы».
releases-guest = «Новые релизы» недоступны в гостевом режиме. Без аккаунта Kasana не видит, на каких исполнителей вы подписаны.
releases-offline = Подключитесь снова, чтобы завершить загрузку новых релизов.
releases-incomplete = Релизы некоторых исполнителей не удалось загрузить.
song-fans = Фанаты
song-fans-boards = Рейтинг фанатов
song-fans-top = Топ
song-fans-first = Первые
song-fans-top-caption = Слушали чаще всех
song-fans-first-caption = Слушали чаще всех { $days ->
    [1] в первый день
    [one] в первые { $days } день
    [few] в первые { $days } дня
   *[other] в первые { $days } дней
}
song-fan-plays = { $count ->
    [one] { $shown } прослушивание
    [few] { $shown } прослушивания
   *[other] { $shown } прослушиваний
}
duplicates-open = Дубликаты
duplicates-title = Повторяющиеся треки
duplicates-none = В вашей локальной медиатеке нет повторяющихся треков
duplicates-summary = Треков, встречающихся больше одного раза: { $groups } (лишних копий: { $copies })
duplicates-more = и ещё { $count }
duplicates-hide = Скрыть лишние копии до следующего сканирования
login-server-edit-title = Изменить сервер
login-password-keep = Оставьте пустым, чтобы не менять пароль.
login-connection-name = Название
login-connection-name-hint = Домашний сервер
