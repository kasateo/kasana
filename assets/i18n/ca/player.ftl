# queue panel
queue-title = Cua
queue-history = Historial
queue-now-playing = En reproducció
queue-from = De
queue-from-radio = Ràdio de { $name }
queue-next-in-queue = Següent a la cua
queue-up-next = A continuació
queue-reset = Restableix
queue-clear = Buida
queue-added-by = Afegit per { $name }
queue-empty = La cua és buida
queue-similar = Pistes similars
queue-radio = Reprodueix automàticament pistes similars
queue-recommended = Recomanat per la reproducció aleatòria intel·ligent
queue-return-playing = Torna a la pista en reproducció

# player bar
player-nothing-playing = No s'està reproduint res
player-shuffle = Reproducció aleatòria
player-repeat = Repetició
player-repeat-all = Repeteix-ho tot
player-repeat-one = Repeteix una pista
player-mute = Silencia
player-unmute = Activa el so
player-previous = Pista anterior
player-next = Pista següent
player-fullscreen = En reproducció
player-fullscreen-leave = Surt de la vista «En reproducció»
player-time-left = -{ $time }
player-time-left-spoken = Temps restant: { $time }
devices-this-computer = Aquest ordinador
devices-connecting = S'està connectant…
devices-jam-join = Uneix-te a una Jam…
devices-jam-join-title = Uneix-te a una Jam
devices-jam-join-detail = Enganxa l'enllaç que t'han compartit
devices-jam-link-hint = Enllaç de la Jam
devices-jam-start = Inicia una Jam
devices-jam-copy = Copia l'enllaç de la Jam
devices-jam-code-menu = Mostra el codi QR
devices-jam-code-title = Escaneja el codi per unir-te a la Jam de { $host }
devices-jam-code-title-anonymous = Escaneja el codi per unir-te a la Jam
devices-jam-code-close = Tanca
devices-jam-leave = Surt de la Jam
devices-jam-end = Finalitza la Jam
devices-jam-host = Amfitrió
devices-jam-you = Tu
devices-jam-remove = Expulsa
devices-jam-people = { $count ->
    [one] { $count } persona en aquesta Jam
   *[other] { $count } persones en aquesta Jam
}
devices-jam-remove-member = Expulsa { $name }
devices-jam-invite-title = Vols unir-te a la Jam de { $host }?
devices-jam-invite-title-anonymous = Vols unir-te a aquesta Jam?
devices-jam-invite-detail = { $count ->
    [one] Ja hi ha { $count } persona en aquesta Jam.
   *[other] Ja hi ha { $count } persones en aquesta Jam.
}
devices-jam-invite-join = Uneix-t'hi
player-sessions = Sessions
devices-spotify-jams = Jams de Spotify
devices-session-start = Inicia una sessió
devices-session-join = Uneix-te a una sessió…
devices-session-join-title = Uneix-te a una sessió
devices-session-join-detail = Escriu el codi que t'han compartit
devices-session-join-confirm = Uneix-t'hi
devices-session-code = Codi de la sessió
devices-session-code-menu = Mostra el codi de la sessió
devices-session-code-title = Codi de la teva sessió
devices-session-code-detail = Qualsevol persona que hagi iniciat la sessió a { $provider } s'hi pot unir amb aquest codi
devices-session-code-close = Fet
devices-session-copy = Copia el codi
devices-session-leave = Surt de la sessió
devices-session-end = Finalitza la sessió
devices-session-reconnecting = S'està restablint la connexió…
devices-session-people = { $count ->
    [one] { $count } persona en aquesta sessió
   *[other] { $count } persones en aquesta sessió
}
fullscreen-artwork = Portada
fullscreen-panels = Vistes d'«En reproducció»

# play button
play-pause = Posa en pausa
play-resume = Reprèn
signal-path-codec-alac = ALAC
signal-path-codec-pcm = PCM
signal-path-codec-other = Un altre còdec

# lyrics
lyrics-title = Lletra
lyrics-idle = Reprodueix una cançó per veure'n la lletra
lyrics-loading = S'està cercant la lletra…
lyrics-missing = No s'ha trobat la lletra. Ho sentim!
lyrics-instrumental = Aquesta cançó és instrumental
lyrics-failed = No s'ha pogut contactar amb el servei de lletres
lyrics-follow = Torna a seguir la cançó
lyrics-copy = Copia la lletra
lyrics-source = Lletra de { $source }
lyrics-source-local = Lletra del fitxer local
lyrics-writers = Autoria: { $writers }
lyrics-instrumental-break = Passatge instrumental
queue-total = { $count ->
    [one] { $count } pista, { $time }
   *[other] { $count } pistes, { $time }
}
queue-save-playlist = Desa la cua com a llista de reproducció
queue-shuffle-upcoming = Barreja el que ve a continuació
queue-dedupe = Elimina les cançons repetides
player-sleep = Temporitzador de repòs
player-ab-loop = Bucle A-B
player-previous-station = Emissora anterior
player-next-station = Emissora següent
player-session-looking = Cercant { $name } al teu servei
player-session-held = Esperant que la sessió passi de { $name }
devices-session-code-detail-any = Qualsevol persona hi pot entrar amb aquest codi, sigui quin sigui el servei que escolti
play-stop = Atura
comments-title = Comentaris
comments-nothing = Reprodueix alguna cosa per llegir què en diuen els oients
comments-unsupported = El servei d'aquesta cançó no admet comentaris
comments-failed = No s'han pogut carregar els comentaris
comments-empty = Ningú ha comentat encara aquesta cançó
comments-closed = Els comentaris estan desactivats per a aquesta cançó
comments-loading = Carregant més comentaris…
comments-row = { $name }: { $text }
comments-row-at = { $name } a { $time }: { $text }
comments-play-from = Reprodueix des de { $time }
comments-reply = Respon
comments-delete = Suprimeix
comments-artist = Artista
comments-liked-by = Agrada a { $name }
comments-replies = { $count ->
    [one] { $count } resposta
   *[other] { $count } respostes
}
comments-replies-hide = Amaga les respostes
comments-replies-more = Més respostes
comments-read-more = Llegeix-ne més
comments-loading-replies = Carregant les respostes…
comments-like = M'agrada
comments-unlike = Treu el M'agrada
comments-likes = { $count ->
    [one] { $count } M'agrada
   *[other] { $count } M'agrada
}
comments-count = { $count ->
    [one] { $count } comentari
   *[other] { $count } comentaris
}
comments-reposts = { $count ->
    [one] { $count } republicació
   *[other] { $count } republicacions
}
comments-repost = Republica
comments-unrepost = Elimina la republicació
comments-count-thousands = { $value } k
comments-count-millions = { $value } M
comments-write-hint = Escriu un comentari
comments-reply-hint = Escriu una resposta
comments-replying = Responent a { $name }
comments-reply-cancel = Cancel·la la resposta
comments-send = Envia
comments-post-failed = No s'ha pogut publicar el comentari
comments-age-minutes = { $count ->
    [one] Fa un minut
   *[other] Fa { $count } minuts
}
comments-age-hours = { $count ->
    [one] Fa una hora
   *[other] Fa { $count } hores
}
comments-age-days = { $count ->
    [one] Fa un dia
   *[other] Fa { $count } dies
}
comments-age-weeks = { $count ->
    [one] Fa una setmana
   *[other] Fa { $count } setmanes
}
comments-age-months = { $count ->
    [one] Fa un mes
   *[other] Fa { $count } mesos
}
comments-age-years = { $count ->
    [one] Fa un any
   *[other] Fa { $count } anys
}
lyrics-submitter = Enviada per { $name }
likers-one = Agrada a { $first }
likers-two = Agrada a { $first } i { $second }
likers-more = Agrada a { $first }, { $second } i { $others ->
    [one] una altra persona que segueixes
   *[other] { $others } persones més que segueixes
}
mini-player-title = Minireproductor de Kasana
mini-player-new = Obre el minireproductor
mini-player-main = Mostra la finestra principal
menu-queue-move-top = Mou al principi de la cua
menu-queue-move-bottom = Mou al final de la cua
fs-edit-cover = Portada
fs-edit-meta = Títol i artista
fs-edit-timeline = Línia de temps
fs-edit-controls = Controls
fs-edit-panel = Lletra i cua
fs-edit-extras = Pestanyes del panell
fs-edit-visualizer = Visualitzador
fs-edit-lyrics = Panell de la lletra
fs-edit-queue = Panell de la cua
fs-edit-clock = Rellotge
fs-edit-up-next = A continuació
fs-edit-panel-closed = La lletra i la cua apareixen aquí quan una pestanya les obre
fs-edit-visualizer-idle = El visualitzador es dibuixa aquí mentre sona una cançó
fs-up-next = A continuació
fs-up-next-none = No hi ha res a la cua
fs-edit-hide = Amaga
fs-edit-hide-tip = Amaga aquest element. Torna'l a afegir des de la barra
fs-edit-smaller = Text més petit
fs-edit-larger = Text més gran
fs-edit-front = Porta al davant
fs-edit-back = Envia al darrere
fs-edit-opacity = Opacitat
fs-edit-card = Targeta al darrere
fs-edit-undo = Desfés
fs-edit-redo = Refés
fs-edit-bar-move = Mou aquesta barra a l'altre costat
fs-edit-tray = Disposició de pantalla completa
fs-edit-hint-stock = Arrossega qualsevol element, o la seva etiqueta, per moure'l on vulguis. Selecciona'n un per canviar-ne la mida, la capa, l'opacitat o amagar-lo
fs-edit-hint = Arrossega per moure; el control de la cantonada canvia la mida. Mantén Alt per col·locar-lo lliurement, les fletxes l'ajusten, Supr l'amaga
fs-edit-add = Afegeix
fs-edit-presets = Disposicions desades
fs-edit-preset-save = Desa la disposició
fs-edit-preset-forget = Oblida aquesta disposició
fs-edit-preset-default = Disposició
fs-edit-reset = Restableix la disposició
fs-edit-done = Fet
quick-jump-title = Salta a un moment
quick-jump-hint = Temps, com 1:23
quick-jump-detail = Ara a {$position} de {$total}. Escriu un temps com 1:23 o un nombre de segons.
quick-jump-nothing = No sona res on saltar.
quick-jump-confirm = Salta
quick-shortcuts-title = Dreceres de teclat
quick-shortcuts-detail = Pots canviar-les a Configuració, Dreceres.
quick-shortcuts-close = Fet
