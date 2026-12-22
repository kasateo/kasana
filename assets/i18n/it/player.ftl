# queue panel
queue-title = Coda
queue-history = Cronologia
queue-now-playing = In riproduzione
queue-from = Da
queue-from-radio = Radio di { $name }
queue-next-in-queue = Prossimi in coda
queue-up-next = Prossimi
queue-reset = Reimposta
queue-clear = Svuota
queue-added-by = Aggiunto da { $name }
queue-empty = La tua coda è vuota
queue-similar = Brani simili
queue-radio = Riproduci automaticamente brani simili
queue-recommended = Consigliato dallo shuffle smart
queue-return-playing = Torna alla riproduzione

# player bar
player-nothing-playing = Nulla in riproduzione
player-shuffle = Casuale
player-repeat = Ripeti
player-repeat-all = Ripeti tutto
player-repeat-one = Ripeti uno
player-mute = Silenzia
player-unmute = Riattiva audio
player-previous = Brano precedente
player-next = Brano successivo
player-fullscreen = In riproduzione
player-fullscreen-leave = Esci da In riproduzione
player-time-left = -{ $time }
player-time-left-spoken = { $time } rimanenti
devices-this-computer = Questo computer
devices-connecting = Connessione…
devices-jam-join = Unisciti a una Jam…
devices-jam-join-title = Unisciti a una Jam
devices-jam-join-detail = Incolla il link che ti ha condiviso un amico
devices-jam-link-hint = Link della Jam
devices-jam-start = Avvia una Jam
devices-jam-copy = Copia link della Jam
devices-jam-code-menu = Mostra codice QR
devices-jam-code-title = Scansiona per unirti alla Jam di { $host }
devices-jam-code-title-anonymous = Scansiona per unirti alla Jam
devices-jam-code-close = Chiudi
devices-jam-leave = Esci dalla Jam
devices-jam-end = Termina Jam
devices-jam-host = Host
devices-jam-you = Tu
devices-jam-remove = Rimuovi
devices-jam-people = { $count ->
    [one] { $count } persona in questa Jam
   *[other] { $count } persone in questa Jam
    }
devices-jam-remove-member = Rimuovi { $name }
devices-jam-invite-title = Unirti alla Jam di { $host }?
devices-jam-invite-title-anonymous = Unirti a questa Jam?
devices-jam-invite-detail = { $count ->
    [one] { $count } persona è già in questa Jam.
   *[other] { $count } persone sono già in questa Jam.
}
devices-jam-invite-join = Unisciti
player-sessions = Sessioni
devices-spotify-jams = Jam di Spotify
devices-session-start = Avvia una Sessione
devices-session-join = Unisciti a una Sessione…
devices-session-join-title = Unisciti a una Sessione
devices-session-join-detail = Inserisci il codice che ti ha condiviso un amico
devices-session-join-confirm = Unisciti
devices-session-code = Codice sessione
devices-session-code-menu = Mostra codice sessione
devices-session-code-title = Il tuo codice sessione
devices-session-code-detail = Chiunque abbia effettuato l'accesso a { $provider } può unirsi con questo codice
devices-session-code-close = Fatto
devices-session-copy = Copia codice
devices-session-leave = Esci dalla Sessione
devices-session-end = Termina Sessione
devices-session-reconnecting = Riconnessione…
devices-session-people = { $count ->
    [one] { $count } persona in questa Sessione
   *[other] { $count } persone in questa Sessione
    }
fullscreen-artwork = Copertina
fullscreen-panels = Viste In riproduzione

# play button
play-pause = Pausa
play-resume = Riprendi
signal-path-codec-alac = ALAC
signal-path-codec-pcm = PCM
signal-path-codec-other = Altro codec

# lyrics
lyrics-title = Testi
lyrics-idle = Riproduci qualcosa per vedere il testo
lyrics-loading = Cerco il testo…
lyrics-missing = Nessun testo trovato, scusa!
lyrics-instrumental = Questo brano è strumentale
lyrics-failed = Impossibile raggiungere il servizio testi
lyrics-follow = Segui di nuovo il brano
lyrics-copy = Copia testo
lyrics-source = Testi da { $source }
lyrics-source-local = Testi dal file locale
lyrics-writers = Scritto da { $writers }
lyrics-instrumental-break = Pausa strumentale
queue-total = { $count ->
    [one] { $count } traccia, { $time }
   *[other] { $count } tracce, { $time }
}
queue-save-playlist = Salva la coda come playlist
queue-shuffle-upcoming = Mescola i prossimi brani
queue-dedupe = Rimuovi i brani ripetuti
player-sleep = Timer di spegnimento
player-ab-loop = Ripetizione A-B
player-previous-station = Stazione precedente
player-next-station = Stazione successiva
player-session-looking = Ricerca di { $name } sul tuo servizio
player-session-held = In attesa che la Sessione passi oltre { $name }
devices-session-code-detail-any = Chiunque può unirsi con questo codice, qualunque servizio ascolti
play-stop = Stop
comments-title = Commenti
comments-nothing = Riproduci qualcosa per leggere cosa dicono gli ascoltatori
comments-unsupported = Il servizio di questo brano non supporta i commenti
comments-failed = Impossibile caricare i commenti
comments-empty = Nessuno ha ancora commentato questo brano
comments-closed = I commenti sono disattivati per questo brano
comments-loading = Caricamento di altri commenti…
comments-row = { $name }: { $text }
comments-row-at = { $name } a { $time }: { $text }
comments-play-from = Riproduci da { $time }
comments-reply = Rispondi
comments-delete = Elimina
comments-artist = Artista
comments-liked-by = Piace a { $name }
comments-replies = { $count ->
    [one] { $count } risposta
   *[other] { $count } risposte
}
comments-replies-hide = Nascondi le risposte
comments-replies-more = Altre risposte
comments-read-more = Leggi tutto
comments-loading-replies = Caricamento delle risposte…
comments-like = Mi piace
comments-unlike = Rimuovi Mi piace
comments-likes = { $count ->
    [one] { $count } Mi piace
   *[other] { $count } Mi piace
}
comments-count = { $count ->
    [one] { $count } commento
   *[other] { $count } commenti
}
comments-reposts = { $count ->
    [one] { $count } repost
   *[other] { $count } repost
}
comments-repost = Repost
comments-unrepost = Rimuovi repost
comments-count-thousands = { $value } k
comments-count-millions = { $value } M
comments-write-hint = Scrivi un commento
comments-reply-hint = Scrivi una risposta
comments-replying = In risposta a { $name }
comments-reply-cancel = Annulla la risposta
comments-send = Invia
comments-post-failed = Impossibile pubblicare il commento
comments-age-minutes = { $count ->
    [one] Un minuto fa
   *[other] { $count } minuti fa
}
comments-age-hours = { $count ->
    [one] Un'ora fa
   *[other] { $count } ore fa
}
comments-age-days = { $count ->
    [one] Un giorno fa
   *[other] { $count } giorni fa
}
comments-age-weeks = { $count ->
    [one] Una settimana fa
   *[other] { $count } settimane fa
}
comments-age-months = { $count ->
    [one] Un mese fa
   *[other] { $count } mesi fa
}
comments-age-years = { $count ->
    [one] Un anno fa
   *[other] { $count } anni fa
}
lyrics-submitter = Inviato da { $name }
likers-one = Piace a { $first }
likers-two = Piace a { $first } e { $second }
likers-more = Piace a { $first }, { $second } e { $others ->
    [one] un'altra persona che segui
   *[other] altre { $others } persone che segui
}
mini-player-title = Mini player di Kasana
mini-player-new = Apri il mini player
mini-player-main = Mostra la finestra principale
menu-queue-move-top = Sposta all'inizio della coda
menu-queue-move-bottom = Sposta alla fine della coda
fs-edit-cover = Copertina
fs-edit-meta = Titolo e artista
fs-edit-timeline = Barra del tempo
fs-edit-controls = Controlli
fs-edit-panel = Testi e coda
fs-edit-extras = Schede del pannello
fs-edit-visualizer = Visualizzatore
fs-edit-lyrics = Pannello dei testi
fs-edit-queue = Pannello della coda
fs-edit-clock = Orologio
fs-edit-up-next = Prossimo
fs-edit-panel-closed = Testi e coda compaiono qui quando una scheda li apre
fs-edit-visualizer-idle = Il visualizzatore appare qui mentre un brano è in riproduzione
fs-up-next = Prossimo
fs-up-next-none = Niente in coda
fs-edit-hide = Nascondi
fs-edit-hide-tip = Nascondi questo elemento. Puoi riaggiungerlo dalla barra
fs-edit-smaller = Testo più piccolo
fs-edit-larger = Testo più grande
fs-edit-front = Porta in primo piano
fs-edit-back = Porta in secondo piano
fs-edit-opacity = Opacità
fs-edit-card = Scheda dietro
fs-edit-undo = Annulla
fs-edit-redo = Ripeti
fs-edit-bar-move = Sposta questa barra sull'altro lato
fs-edit-tray = Layout a schermo intero
fs-edit-hint-stock = Trascina qualsiasi elemento, o la sua etichetta, per spostarlo dove vuoi. Selezionane uno per ridimensionarlo, sovrapporlo, attenuarlo o nasconderlo
fs-edit-hint = Trascina per spostare, la maniglia d'angolo ridimensiona. Tieni premuto Alt per posizionare liberamente, le frecce spostano di poco, Canc nasconde
fs-edit-add = Aggiungi
fs-edit-presets = Layout salvati
fs-edit-preset-save = Salva layout
fs-edit-preset-forget = Dimentica questo layout
fs-edit-preset-default = Layout
fs-edit-reset = Reimposta layout
fs-edit-done = Fine
quick-jump-title = Vai a un momento
quick-jump-hint = Tempo, ad esempio 1:23
quick-jump-detail = Ora a {$position} di {$total}. Scrivi un tempo come 1:23 o un numero di secondi.
quick-jump-nothing = Non c'è nulla in riproduzione.
quick-jump-confirm = Vai
quick-shortcuts-title = Scorciatoie da tastiera
quick-shortcuts-detail = Puoi cambiarle in Impostazioni, Scorciatoie.
quick-shortcuts-close = Fatto
