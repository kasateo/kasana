# queue panel
queue-title = صف پخش
queue-history = تاریخچه
queue-now-playing = در حال پخش
queue-from = از
queue-from-radio = رادیوی { $name }
queue-next-in-queue = بعدی در صف
queue-up-next = پخش بعدی
queue-reset = بازنشانی
queue-clear = پاک کردن
queue-added-by = افزوده‌شده توسط { $name }
queue-empty = صف پخش شما خالی است
queue-similar = آهنگ‌های مشابه
queue-radio = پخش خودکار آهنگ‌های مشابه
queue-recommended = پیشنهادشده توسط پخش تصادفی هوشمند
queue-return-playing = بازگشت به آهنگ در حال پخش

# player bar
player-nothing-playing = چیزی در حال پخش نیست
player-shuffle = پخش تصادفی
player-repeat = تکرار
player-repeat-all = تکرار همه
player-repeat-one = تکرار یک آهنگ
player-mute = بی‌صدا
player-unmute = لغو بی‌صدا
player-previous = آهنگ قبلی
player-next = آهنگ بعدی
player-previous-station = ایستگاه قبلی
player-next-station = ایستگاه بعدی
player-fullscreen = در حال پخش
player-fullscreen-leave = خروج از صفحه در حال پخش
player-time-left = -{ $time }
player-time-left-spoken = { $time } باقی مانده است
devices-this-computer = این رایانه
devices-connecting = در حال اتصال…
devices-jam-join = پیوستن به Jam…
devices-jam-join-title = پیوستن به Jam
devices-jam-join-detail = پیوندی را که دوستتان برای شما فرستاده است، جای‌گذاری کنید
devices-jam-link-hint = پیوند Jam
devices-jam-start = شروع Jam
devices-jam-copy = کپی پیوند Jam
devices-jam-code-menu = نمایش کد QR
devices-jam-code-title = برای پیوستن به Jamِ { $host }، اسکن کنید
devices-jam-code-title-anonymous = برای پیوستن به Jam، اسکن کنید
devices-jam-code-close = بستن
devices-jam-leave = ترک Jam
devices-jam-end = پایان Jam
devices-jam-host = میزبان
devices-jam-you = شما
devices-jam-remove = حذف
devices-jam-people =
    { $count ->
        [one] { $count } نفر در این Jam
       *[other] { $count } نفر در این Jam
    }
devices-jam-remove-member = حذف { $name }
devices-jam-invite-title = به Jamِ { $host } بپیوندید؟
devices-jam-invite-title-anonymous = به این Jam بپیوندید؟
devices-jam-invite-detail =
    { $count ->
        [one] { $count } نفر هم‌اکنون در این Jam است.
       *[other] { $count } نفر هم‌اکنون در این Jam هستند.
    }
devices-jam-invite-join = پیوستن
player-sessions = نشست‌ها
devices-spotify-jams = Jamهای Spotify
devices-session-start = شروع جلسه
devices-session-join = پیوستن به جلسه…
devices-session-join-title = پیوستن به جلسه
devices-session-join-detail = کدی را که دوستتان برای شما فرستاده است، وارد کنید
devices-session-join-confirm = پیوستن
player-session-looking = در حال جست‌وجوی { $name } در سرویس شما
player-session-held = در انتظار تا جلسه از { $name } بگذرد
devices-session-code = کد جلسه
devices-session-code-menu = نمایش کد جلسه
devices-session-code-title = کد جلسه شما
devices-session-code-detail = هر کسی که در { $provider } وارد شده باشد، می‌تواند با این کد بپیوندد
devices-session-code-detail-any = هر کسی می‌تواند با این کد بپیوندد، در هر سرویسی که گوش می‌دهد
devices-session-code-close = تمام شد
devices-session-copy = کپی کد
devices-session-leave = ترک جلسه
devices-session-end = پایان جلسه
devices-session-reconnecting = در حال اتصال دوباره…
devices-session-people =
    { $count ->
        [one] { $count } نفر در این جلسه
       *[other] { $count } نفر در این جلسه
    }
fullscreen-artwork = تصویر جلد
fullscreen-panels = نماهای در حال پخش

# play button
play-pause = مکث
play-stop = توقف
play-resume = ادامه پخش
signal-path-codec-alac = ALAC
signal-path-codec-pcm = PCM
signal-path-codec-other = کدک دیگر

# comments
comments-title = نظرها
comments-nothing = چیزی پخش کنید تا نظر شنوندگان دربارهٔ آن را بخوانید
comments-unsupported = سرویس این آهنگ از نظرها پشتیبانی نمی‌کند
comments-failed = نظرها بارگذاری نشد
comments-empty = هنوز کسی برای این آهنگ نظر نداده است
comments-closed = نظرها برای این آهنگ بسته است
comments-loading = در حال بارگذاری نظرهای بیشتر…
comments-row = ⁨{ $name }⁩: ⁨{ $text }⁩
comments-row-at = ⁨{ $name }⁩ در { $time }: ⁨{ $text }⁩
comments-play-from = پخش از { $time }
comments-reply = پاسخ
comments-delete = حذف
comments-artist = هنرمند
comments-liked-by = پسندیده‌شده توسط { $name }
comments-replies = { $count ->
    [one] { $count } پاسخ
   *[other] { $count } پاسخ
}
comments-replies-hide = پنهان کردن پاسخ‌ها
comments-replies-more = پاسخ‌های بیشتر
comments-read-more = بیشتر بخوانید
comments-loading-replies = در حال بارگذاری پاسخ‌ها…
comments-like = پسندیدن
comments-unlike = حذف پسند
comments-likes = { $count ->
    [one] { $count } پسند
   *[other] { $count } پسند
}
comments-count = { $count ->
    [one] { $count } نظر
   *[other] { $count } نظر
}
comments-reposts = { $count ->
    [one] { $count } بازنشر
   *[other] { $count } بازنشر
}
comments-repost = بازنشر
comments-unrepost = حذف بازنشر
comments-count-thousands = { $value } هزار
comments-count-millions = { $value } میلیون
comments-write-hint = نظری بنویسید
comments-reply-hint = پاسخی بنویسید
comments-replying = در حال پاسخ به { $name }
comments-reply-cancel = لغو پاسخ
comments-send = ارسال
comments-post-failed = نظر ارسال نشد
comments-age-minutes = { $count ->
    [one] یک دقیقه پیش
   *[other] { $count } دقیقه پیش
}
comments-age-hours = { $count ->
    [one] یک ساعت پیش
   *[other] { $count } ساعت پیش
}
comments-age-days = { $count ->
    [one] یک روز پیش
   *[other] { $count } روز پیش
}
comments-age-weeks = { $count ->
    [one] یک هفته پیش
   *[other] { $count } هفته پیش
}
comments-age-months = { $count ->
    [one] یک ماه پیش
   *[other] { $count } ماه پیش
}
comments-age-years = { $count ->
    [one] یک سال پیش
   *[other] { $count } سال پیش
}

# lyrics
lyrics-title = متن ترانه
lyrics-idle = آهنگی پخش کنید تا متن ترانه آن را ببینید
lyrics-loading = در جست‌وجوی متن ترانه…
lyrics-missing = متأسفانه متن ترانه‌ای پیدا نشد!
lyrics-instrumental = این آهنگ بی‌کلام است
lyrics-failed = به سرویس متن ترانه دسترسی پیدا نشد
lyrics-follow = دنبال کردن دوباره آهنگ
lyrics-copy = کپی کردن متن آهنگ
lyrics-source = متن ترانه از { $source }
lyrics-source-local = متن ترانه از فایل محلی
lyrics-writers = نوشته‌شده توسط { $writers }
lyrics-submitter = فرستاده‌شده توسط { $name }
lyrics-instrumental-break = بخش بی‌کلام
likers-one = پسندیده‌شده توسط { $first }
likers-two = پسندیده‌شده توسط { $first } و { $second }
likers-more = پسندیده‌شده توسط { $first }، { $second } و { $others ->
    [one] یک نفر دیگر که دنبال می‌کنید
   *[other] { $others } نفر دیگر که دنبال می‌کنید
}

queue-total = { $count ->
        [one] { $count } آهنگ، { $time }
       *[other] { $count } آهنگ، { $time }
}
queue-save-playlist = ذخیرهٔ صف پخش به‌عنوان لیست پخش
queue-shuffle-upcoming = بُر زدن آهنگ‌های بعدی
queue-dedupe = حذف آهنگ‌های تکراری
player-sleep = زمان‌سنج خواب
player-ab-loop = تکرار A-B
mini-player-title = مینی‌پلیر Kasana
mini-player-new = باز کردن مینی‌پلیر
mini-player-main = نمایش پنجرهٔ اصلی
menu-queue-move-top = انتقال به ابتدای صف پخش
menu-queue-move-bottom = انتقال به انتهای صف پخش
fs-edit-cover = جلد
fs-edit-meta = عنوان و هنرمند
fs-edit-timeline = خط زمانی
fs-edit-controls = کنترل‌ها
fs-edit-panel = متن ترانه و صف پخش
fs-edit-extras = زبانه‌های پنل
fs-edit-visualizer = نمایشگر صدا
fs-edit-lyrics = پنل متن ترانه
fs-edit-queue = پنل صف پخش
fs-edit-clock = ساعت
fs-edit-up-next = پخش بعدی
fs-edit-panel-closed = وقتی یک زبانه آن‌ها را باز کند، متن ترانه و صف پخش اینجا نمایش داده می‌شوند
fs-edit-visualizer-idle = هنگام پخش آهنگ، نمایشگر صدا اینجا رسم می‌شود
fs-up-next = پخش بعدی
fs-up-next-none = چیزی در صف نیست
fs-edit-hide = پنهان کردن
fs-edit-hide-tip = این عنصر را پنهان کنید. با نوار می‌توانید دوباره اضافه‌اش کنید
fs-edit-smaller = متن کوچک‌تر
fs-edit-larger = متن بزرگ‌تر
fs-edit-front = آوردن به جلو
fs-edit-back = فرستادن به پشت
fs-edit-opacity = شفافیت
fs-edit-card = کارت پشت آن
fs-edit-undo = واگرد
fs-edit-redo = بازانجام
fs-edit-bar-move = انتقال این نوار به لبهٔ دیگر
fs-edit-tray = چیدمان تمام‌صفحه
fs-edit-hint-stock = هر عنصر یا برچسب نامش را بکشید تا هرجا خواستید قرار بگیرد. برای تغییر اندازه، لایه، محو کردن یا پنهان کردن، یکی را انتخاب کنید
fs-edit-hint = برای جابه‌جایی بکشید و با دستگیرهٔ گوشه اندازه را تغییر دهید. Alt را نگه دارید تا آزادانه قرار دهید، کلیدهای جهت‌نما جابه‌جایی جزئی می‌دهند و Delete پنهان می‌کند
fs-edit-add = افزودن
fs-edit-presets = چیدمان‌های ذخیره‌شده
fs-edit-preset-save = ذخیرهٔ چیدمان
fs-edit-preset-forget = حذف این چیدمان
fs-edit-preset-default = چیدمان
fs-edit-reset = بازنشانی چیدمان
fs-edit-done = تمام شد
quick-jump-title = رفتن به یک زمان
quick-jump-hint = زمان، مثلاً 1:23
quick-jump-detail = اکنون در {$position} از {$total}. زمانی مانند 1:23 یا تعداد ثانیه را بنویسید.
quick-jump-nothing = چیزی پخش نمی‌شود که بتوان در آن جابه‌جا شد.
quick-jump-confirm = برو
quick-shortcuts-title = میانبرهای صفحه‌کلید
quick-shortcuts-detail = می‌توانید آن‌ها را در تنظیمات، میانبرها تغییر دهید.
quick-shortcuts-close = تمام
