# queue panel
queue-title = Черга
queue-history = Історія
queue-now-playing = Зараз грає
queue-from = З
queue-from-radio = Радіо: { $name }
queue-next-in-queue = Наступні в черзі
queue-up-next = Далі
queue-reset = Скинути
queue-clear = Очистити
queue-added-by = Додано: { $name }
queue-empty = Черга порожня
queue-similar = Схожі треки
queue-radio = Автовідтворення схожих треків
queue-recommended = Рекомендовано розумним перемішуванням
queue-return-playing = До поточного треку

# player bar
player-nothing-playing = Нічого не грає
player-shuffle = Перемішати
player-repeat = Повтор
player-repeat-all = Повторювати все
player-repeat-one = Повторювати трек
player-mute = Вимкнути звук
player-unmute = Увімкнути звук
player-previous = Попередній трек
player-next = Наступний трек
player-fullscreen = Зараз грає
player-fullscreen-leave = Закрити «Зараз грає»
player-time-left = -{ $time }
player-time-left-spoken = Лишилося { $time }
devices-this-computer = Цей комп'ютер
devices-connecting = Підключення…
devices-jam-join = Приєднатися до Jam…
devices-jam-join-title = Приєднатися до Jam
devices-jam-join-detail = Вставте посилання, яким поділився друг
devices-jam-link-hint = Посилання на Jam
devices-jam-start = Почати Jam
devices-jam-copy = Копіювати посилання на Jam
devices-jam-code-menu = Показати QR-код
devices-jam-code-title = Скануйте, щоб приєднатися до Jam користувача { $host }
devices-jam-code-title-anonymous = Скануйте, щоб приєднатися до Jam
devices-jam-code-close = Закрити
devices-jam-leave = Вийти з Jam
devices-jam-end = Завершити Jam
devices-jam-host = Організатор
devices-jam-you = Ви
devices-jam-remove = Вилучити
devices-jam-people = { $count ->
    [one] { $count } учасник у цьому Jam
    [few] { $count } учасники в цьому Jam
    [many] { $count } учасників у цьому Jam
   *[other] { $count } учасника в цьому Jam
    }
devices-jam-remove-member = Вилучити { $name }
devices-jam-invite-title = Приєднатися до Jam користувача { $host }?
devices-jam-invite-title-anonymous = Приєднатися до цього Jam?
devices-jam-invite-detail = { $count ->
    [one] У цьому Jam уже { $count } учасник.
    [few] У цьому Jam уже { $count } учасники.
   *[other] У цьому Jam уже { $count } учасників.
}
devices-jam-invite-join = Приєднатися
player-sessions = Сесії
devices-spotify-jams = Spotify Jams
devices-session-start = Почати сесію
devices-session-join = Приєднатися до сесії…
devices-session-join-title = Приєднатися до сесії
devices-session-join-detail = Введіть код, яким із вами поділився друг
devices-session-join-confirm = Приєднатися
devices-session-code = Код сесії
devices-session-code-menu = Показати код сесії
devices-session-code-title = Код вашої сесії
devices-session-code-detail = Приєднатися за цим кодом може будь-хто, хто увійшов у { $provider }
devices-session-code-close = Готово
devices-session-copy = Скопіювати код
devices-session-leave = Вийти із сесії
devices-session-end = Завершити сесію
devices-session-reconnecting = Повторне підключення…
devices-session-people = { $count ->
    [one] { $count } учасник у цій сесії
    [few] { $count } учасники в цій сесії
    [many] { $count } учасників у цій сесії
   *[other] { $count } учасника в цій сесії
    }
fullscreen-artwork = Обкладинка
fullscreen-panels = Екрани «Зараз грає»

# play button
play-pause = Пауза
play-resume = Продовжити
signal-path-codec-alac = ALAC
signal-path-codec-pcm = PCM
signal-path-codec-other = Інший кодек

# lyrics
lyrics-title = Текст
lyrics-idle = Увімкніть трек, щоб побачити текст
lyrics-loading = Шукаємо текст…
lyrics-missing = Тексту не знайшлося, вибачте!
lyrics-instrumental = Ця пісня інструментальна
lyrics-failed = Не вдалося зв'язатися зі службою текстів
lyrics-follow = Знову стежити за піснею
lyrics-copy = Скопіювати текст
lyrics-source = Текст із { $source }
lyrics-source-local = Текст із локального файлу
lyrics-writers = Автори: { $writers }
lyrics-instrumental-break = Інструментальний програш
queue-total = { $count ->
    [one] { $count } трек, { $time }
    [few] { $count } треки, { $time }
   *[other] { $count } треків, { $time }
}
queue-save-playlist = Зберегти чергу як плейлист
queue-shuffle-upcoming = Перемішати те, що далі
queue-dedupe = Прибрати треки, що повторюються
player-sleep = Таймер сну
player-ab-loop = Повтор A-B
player-previous-station = Попередня станція
player-next-station = Наступна станція
player-session-looking = Шукаємо «{ $name }» у вашому сервісі
player-session-held = Чекаємо, поки сесія перейде далі від «{ $name }»
devices-session-code-detail-any = Приєднатися за цим кодом може будь-хто, у якому б сервісі він не слухав
play-stop = Стоп
comments-title = Коментарі
comments-nothing = Увімкніть щось, щоб почитати, що про це пишуть слухачі
comments-unsupported = У сервісу цієї пісні немає коментарів
comments-failed = Не вдалося завантажити коментарі
comments-empty = Цю пісню ще ніхто не прокоментував
comments-closed = Коментарі до цієї пісні вимкнено
comments-loading = Завантажуємо ще коментарі…
comments-row = { $name }: { $text }
comments-row-at = { $name } о { $time }: { $text }
comments-play-from = Відтворити з { $time }
comments-reply = Відповісти
comments-delete = Видалити
comments-artist = Виконавець
comments-liked-by = Подобається { $name }
comments-replies = { $count ->
    [one] { $count } відповідь
    [few] { $count } відповіді
   *[other] { $count } відповідей
}
comments-replies-hide = Сховати відповіді
comments-replies-more = Ще відповіді
comments-read-more = Читати далі
comments-loading-replies = Завантажуємо відповіді…
comments-like = Подобається
comments-unlike = Прибрати вподобання
comments-likes = { $count ->
    [one] { $count } вподобання
    [few] { $count } вподобання
   *[other] { $count } вподобань
}
comments-count = { $count ->
    [one] { $count } коментар
    [few] { $count } коментарі
   *[other] { $count } коментарів
}
comments-reposts = { $count ->
    [one] { $count } репост
    [few] { $count } репости
   *[other] { $count } репостів
}
comments-repost = Репост
comments-unrepost = Прибрати репост
comments-count-thousands = { $value } тис.
comments-count-millions = { $value } млн
comments-write-hint = Написати коментар
comments-reply-hint = Написати відповідь
comments-replying = Відповідь для { $name }
comments-reply-cancel = Скасувати відповідь
comments-send = Надіслати
comments-post-failed = Не вдалося надіслати коментар
comments-age-minutes = { $count ->
    [one] { $count } хвилину тому
    [few] { $count } хвилини тому
   *[other] { $count } хвилин тому
}
comments-age-hours = { $count ->
    [one] { $count } годину тому
    [few] { $count } години тому
   *[other] { $count } годин тому
}
comments-age-days = { $count ->
    [one] { $count } день тому
    [few] { $count } дні тому
   *[other] { $count } днів тому
}
comments-age-weeks = { $count ->
    [one] { $count } тиждень тому
    [few] { $count } тижні тому
   *[other] { $count } тижнів тому
}
comments-age-months = { $count ->
    [one] { $count } місяць тому
    [few] { $count } місяці тому
   *[other] { $count } місяців тому
}
comments-age-years = { $count ->
    [one] { $count } рік тому
    [few] { $count } роки тому
   *[other] { $count } років тому
}
lyrics-submitter = Додав(ла) { $name }
likers-one = Подобається { $first }
likers-two = Подобається { $first } і { $second }
likers-more = Подобається { $first }, { $second } і ще { $others ->
    [1] одній людині з ваших підписок
    [one] { $others } людині з ваших підписок
   *[other] { $others } людям із ваших підписок
}
mini-player-title = Міні-програвач Kasana
mini-player-new = Відкрити міні-програвач
mini-player-main = Показати головне вікно
menu-queue-move-top = На початок черги
menu-queue-move-bottom = В кінець черги
fs-edit-cover = Обкладинка
fs-edit-meta = Назва та виконавець
fs-edit-timeline = Часова шкала
fs-edit-controls = Керування
fs-edit-panel = Текст і черга
fs-edit-extras = Вкладки панелі
fs-edit-visualizer = Візуалізатор
fs-edit-lyrics = Панель тексту
fs-edit-queue = Панель черги
fs-edit-clock = Годинник
fs-edit-up-next = Далі
fs-edit-panel-closed = Текст і черга з'являться тут, коли їх відкриє вкладка
fs-edit-visualizer-idle = Візуалізатор малюється тут, поки грає трек
fs-up-next = Далі
fs-up-next-none = Нічого немає в черзі
fs-edit-hide = Сховати
fs-edit-hide-tip = Сховати цей елемент. Повернути його можна з панелі
fs-edit-smaller = Менший текст
fs-edit-larger = Більший текст
fs-edit-front = На передній план
fs-edit-back = На задній план
fs-edit-opacity = Непрозорість
fs-edit-card = Підкладка
fs-edit-undo = Скасувати
fs-edit-redo = Повторити
fs-edit-bar-move = Перенести цю панель до іншого краю
fs-edit-tray = Макет повноекранного режиму
fs-edit-hint-stock = Перетягніть будь-який елемент або його мітку, щоб поставити його куди завгодно. Виберіть елемент, щоб змінити розмір, порядок шарів, прозорість або сховати його
fs-edit-hint = Перетягуйте, щоб зсунути; кутовий маркер змінює розмір. Alt дає ставити вільно, стрілки зсувають, Delete ховає
fs-edit-add = Додати
fs-edit-presets = Збережені макети
fs-edit-preset-save = Зберегти макет
fs-edit-preset-forget = Видалити цей макет
fs-edit-preset-default = Макет
fs-edit-reset = Скинути макет
fs-edit-done = Готово
quick-jump-title = Перейти до часу
quick-jump-hint = Час, наприклад 1:23
quick-jump-detail = Зараз {$position} із {$total}. Введіть час на кшталт 1:23 або кількість секунд.
quick-jump-nothing = Нічого не грає, переходити нікуди.
quick-jump-confirm = Перейти
quick-shortcuts-title = Комбінації клавіш
quick-shortcuts-detail = Їх можна змінити в Налаштуваннях, розділ «Клавіші».
quick-shortcuts-close = Готово
