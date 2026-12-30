# queue panel
queue-title = Очередь
queue-history = История
queue-now-playing = Сейчас играет
queue-from = Из
queue-from-radio = Радио: { $name }
queue-next-in-queue = Следующие в очереди
queue-up-next = Далее
queue-reset = Сбросить
queue-clear = Очистить
queue-added-by = Добавил(а): { $name }
queue-empty = Очередь пуста
queue-similar = Похожие треки
queue-radio = Автовоспроизведение похожих треков
queue-recommended = Рекомендовано умным перемешиванием
queue-return-playing = К текущему треку

# player bar
player-nothing-playing = Ничего не играет
player-shuffle = Перемешать
player-repeat = Повтор
player-repeat-all = Повторять всё
player-repeat-one = Повторять трек
player-mute = Выключить звук
player-unmute = Включить звук
player-previous = Предыдущий трек
player-next = Следующий трек
player-fullscreen = Сейчас играет
player-fullscreen-leave = Закрыть «Сейчас играет»
player-time-left = -{ $time }
player-time-left-spoken = Осталось { $time }
devices-this-computer = Этот компьютер
devices-connecting = Подключение…
devices-jam-join = Присоединиться к Jam…
devices-jam-join-title = Присоединиться к Jam
devices-jam-join-detail = Вставьте ссылку, которой поделился друг
devices-jam-link-hint = Ссылка на Jam
devices-jam-start = Начать Jam
devices-jam-copy = Копировать ссылку на Jam
devices-jam-code-menu = Показать QR-код
devices-jam-code-title = Отсканируйте, чтобы присоединиться к Jam { $host }
devices-jam-code-title-anonymous = Отсканируйте, чтобы присоединиться к Jam
devices-jam-code-close = Закрыть
devices-jam-leave = Покинуть Jam
devices-jam-end = Завершить Jam
devices-jam-host = Организатор
devices-jam-you = Вы
devices-jam-remove = Убрать
devices-jam-people = { $count ->
    [one] { $count } человек в этом Jam
    [few] { $count } человека в этом Jam
    [many] { $count } человек в этом Jam
   *[other] { $count } человека в этом Jam
    }
devices-jam-remove-member = Убрать { $name }
devices-jam-invite-title = Присоединиться к Jam { $host }?
devices-jam-invite-title-anonymous = Присоединиться к этому Jam?
devices-jam-invite-detail = { $count ->
    [one] В этом Jam уже { $count } человек.
    [few] В этом Jam уже { $count } человека.
   *[other] В этом Jam уже { $count } человек.
}
devices-jam-invite-join = Присоединиться
player-sessions = Сессии
devices-spotify-jams = Spotify Jams
devices-session-start = Начать сессию
devices-session-join = Присоединиться к сессии…
devices-session-join-title = Присоединиться к сессии
devices-session-join-detail = Введите код, которым с вами поделились
devices-session-join-confirm = Присоединиться
player-session-looking = Ищем «{ $name }» в вашем сервисе
player-session-held = Ждём, пока сессия перейдёт дальше с «{ $name }»
devices-session-code = Код сессии
devices-session-code-menu = Показать код сессии
devices-session-code-title = Код вашей сессии
devices-session-code-detail = Присоединиться по этому коду может любой, кто вошёл в { $provider }
devices-session-code-detail-any = Присоединиться по этому коду может любой, в каком бы сервисе он ни слушал
devices-session-code-close = Готово
devices-session-copy = Скопировать код
devices-session-leave = Покинуть сессию
devices-session-end = Завершить сессию
devices-session-reconnecting = Переподключение…
devices-session-people = { $count ->
    [one] { $count } человек в этой сессии
    [few] { $count } человека в этой сессии
   *[many] { $count } человек в этой сессии
    }
fullscreen-artwork = Обложка
fullscreen-panels = Экраны «Сейчас играет»

# play button
play-pause = Пауза
play-resume = Продолжить
signal-path-codec-alac = ALAC
signal-path-codec-pcm = PCM
signal-path-codec-other = Другой кодек

# comments
comments-title = Комментарии
comments-nothing = Включите что-нибудь, чтобы почитать, что о нём пишут слушатели
comments-unsupported = У сервиса этой песни нет комментариев
comments-failed = Не удалось загрузить комментарии
comments-empty = Эту песню ещё никто не прокомментировал
comments-loading = Загружаем ещё комментарии…
comments-row = { $name }: { $text }
comments-row-at = { $name } на { $time }: { $text }
comments-play-from = Включить с { $time }
comments-reply = Ответить
comments-artist = Исполнитель
comments-liked-by = Нравится { $name }
comments-replies = { $count ->
    [one] { $count } ответ
    [few] { $count } ответа
   *[other] { $count } ответов
}
comments-replies-hide = Скрыть ответы
comments-replies-more = Ещё ответы
comments-read-more = Читать дальше
comments-loading-replies = Загружаем ответы…
comments-like = Нравится
comments-unlike = Убрать лайк
comments-likes = { $count ->
    [one] { $count } лайк
    [few] { $count } лайка
   *[other] { $count } лайков
}
comments-count-thousands = { $value } тыс.
comments-count-millions = { $value } млн
comments-write-hint = Написать комментарий
comments-reply-hint = Написать ответ
comments-replying = Ответ для { $name }
comments-reply-cancel = Отменить ответ
comments-send = Отправить
comments-post-failed = Не удалось отправить комментарий
comments-age-minutes = { $count ->
    [one] { $count } минуту назад
    [few] { $count } минуты назад
   *[other] { $count } минут назад
}
comments-age-hours = { $count ->
    [one] { $count } час назад
    [few] { $count } часа назад
   *[other] { $count } часов назад
}
comments-age-days = { $count ->
    [one] { $count } день назад
    [few] { $count } дня назад
   *[other] { $count } дней назад
}
comments-age-weeks = { $count ->
    [one] { $count } неделю назад
    [few] { $count } недели назад
   *[other] { $count } недель назад
}
comments-age-months = { $count ->
    [one] { $count } месяц назад
    [few] { $count } месяца назад
   *[other] { $count } месяцев назад
}
comments-age-years = { $count ->
    [one] { $count } год назад
    [few] { $count } года назад
   *[other] { $count } лет назад
}

# lyrics
lyrics-title = Текст
lyrics-idle = Включите трек, чтобы увидеть текст
lyrics-loading = Ищем текст…
lyrics-missing = Текста не нашлось, извините!
lyrics-instrumental = Эта песня инструментальная
lyrics-failed = Не удалось связаться со службой текстов
lyrics-follow = Снова следовать за песней
lyrics-copy = Копировать текст
lyrics-source = Текст из { $source }
lyrics-source-local = Текст из локального файла
lyrics-writers = Авторы: { $writers }
lyrics-instrumental-break = Инструментальный проигрыш
queue-total = { $count ->
    [one] { $count } трек, { $time }
    [few] { $count } трека, { $time }
   *[other] { $count } треков, { $time }
}
queue-save-playlist = Сохранить очередь как плейлист
queue-shuffle-upcoming = Перемешать то, что дальше
queue-dedupe = Убрать повторяющиеся треки
player-sleep = Таймер сна
player-ab-loop = Повтор A-B
player-previous-station = Предыдущая станция
player-next-station = Следующая станция
play-stop = Стоп
comments-closed = Комментарии к этой песне отключены
comments-delete = Удалить
comments-count = { $count ->
    [one] { $count } комментарий
    [few] { $count } комментария
   *[other] { $count } комментариев
}
comments-reposts = { $count ->
    [one] { $count } репост
    [few] { $count } репоста
   *[other] { $count } репостов
}
comments-repost = Репост
comments-unrepost = Убрать репост
lyrics-submitter = Добавил(а) { $name }
likers-one = Нравится { $first }
likers-two = Нравится { $first } и { $second }
likers-more = Нравится { $first }, { $second } и ещё { $others ->
    [1] одному человеку из ваших подписок
    [one] { $others } человеку из ваших подписок
   *[other] { $others } людям из ваших подписок
}
mini-player-title = Мини-плеер Kasana
mini-player-new = Открыть мини-плеер
mini-player-main = Показать главное окно
menu-queue-move-top = В начало очереди
menu-queue-move-bottom = В конец очереди
fs-edit-cover = Обложка
fs-edit-meta = Название и исполнитель
fs-edit-timeline = Шкала времени
fs-edit-controls = Управление
fs-edit-panel = Текст и очередь
fs-edit-extras = Вкладки панели
fs-edit-visualizer = Визуализатор
fs-edit-lyrics = Панель текста
fs-edit-queue = Панель очереди
fs-edit-clock = Часы
fs-edit-up-next = Далее
fs-edit-panel-closed = Текст и очередь появятся здесь, когда их откроет вкладка
fs-edit-visualizer-idle = Визуализатор рисуется здесь, пока играет трек
fs-up-next = Далее
fs-up-next-none = Ничего не в очереди
fs-edit-hide = Скрыть
fs-edit-hide-tip = Скрыть этот элемент. Вернуть его можно с панели
fs-edit-smaller = Текст меньше
fs-edit-larger = Текст больше
fs-edit-front = На передний план
fs-edit-back = На задний план
fs-edit-opacity = Непрозрачность
fs-edit-card = Подложка
fs-edit-undo = Отменить
fs-edit-redo = Повторить
fs-edit-bar-move = Перенести эту панель к другому краю
fs-edit-tray = Макет полноэкранного режима
fs-edit-hint-stock = Перетащите любой элемент или его метку, чтобы поставить его куда угодно. Выберите элемент, чтобы изменить размер, порядок слоёв, прозрачность или скрыть его
fs-edit-hint = Перетаскивайте, чтобы сдвинуть; угловой маркер меняет размер. Alt позволяет ставить свободно, стрелки сдвигают, Delete скрывает
fs-edit-add = Добавить
fs-edit-presets = Сохранённые макеты
fs-edit-preset-save = Сохранить макет
fs-edit-preset-forget = Удалить этот макет
fs-edit-preset-default = Макет
fs-edit-reset = Сбросить макет
fs-edit-done = Готово
quick-jump-title = Перейти ко времени
quick-jump-hint = Время, например 1:23
quick-jump-detail = Сейчас {$position} из {$total}. Введите время вроде 1:23 или число секунд.
quick-jump-nothing = Ничего не играет, переходить некуда.
quick-jump-confirm = Перейти
quick-shortcuts-title = Сочетания клавиш
quick-shortcuts-detail = Их можно изменить в Настройках, раздел «Клавиши».
quick-shortcuts-close = Готово
player-shuffle-on = Перемешивание включено
player-shuffle-smart = Умное перемешивание
# the audio stream, as volume mixers list it
output-stream-track = Kasana · { $title } - { $artists }
output-stream-title = Kasana · { $title }
