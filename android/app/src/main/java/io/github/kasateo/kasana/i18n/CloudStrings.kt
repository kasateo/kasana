package io.github.kasateo.kasana.i18n

internal data class CloudStrings(
    val title: String,
    val detail: String,
    val signIn: String,
    val signInDetail: String,
    val signedInAs: String,
    val signOut: String,
    val upload: String,
    val uploadDetail: String,
    val download: String,
    val downloadDetail: String,
    val fromPc: String,
    val fromPcDetail: String,
    val done: String,
    val nothing: String,
    val failed: String,
    val lyricsStyle: String,
    val lyricsStyleDetail: String,
)

private val English = CloudStrings(
    title = "Kasana Cloud",
    detail = "The same account as on your computer",
    signIn = "Sign in",
    signInDetail = "With Discord, in the browser",
    signedInAs = "Signed in as",
    signOut = "Sign out",
    upload = "Upload",
    uploadDetail = "Save this phone's settings",
    download = "Download",
    downloadDetail = "Restore this phone's settings",
    fromPc = "Take",
    fromPcDetail = "Use the lyrics style from your computer",
    done = "Done",
    nothing = "Nothing saved in the cloud yet",
    failed = "The cloud cannot be reached",
    lyricsStyle = "Style",
    lyricsStyleDetail = "How the lyrics move as they are sung",
)

private val Russian = CloudStrings(
    title = "Kasana Cloud",
    detail = "Тот же аккаунт, что и на компьютере",
    signIn = "Войти",
    signInDetail = "Через Discord, в браузере",
    signedInAs = "Вы вошли как",
    signOut = "Выйти",
    upload = "Загрузить",
    uploadDetail = "Сохранить настройки этого телефона",
    download = "Скачать",
    downloadDetail = "Вернуть настройки этого телефона",
    fromPc = "Взять",
    fromPcDetail = "Стиль текста как на компьютере",
    done = "Готово",
    nothing = "В облаке пока ничего нет",
    failed = "Облако недоступно",
    lyricsStyle = "Стиль",
    lyricsStyleDetail = "Как двигается текст во время пения",
)

internal fun cloudStringsFor(localeTag: String): CloudStrings =
    if (localeTag.startsWith("ru")) Russian else English
