members-title = Membri
members-empty = Avvia o unisciti a una Sessione per vedere chi sta ascoltando con te
members-picked = Ha messo in coda il brano in riproduzione

# login
login-restoring = Verifica della sessione salvata…
login-authorizing = In attesa dell'autorizzazione nel browser…
login-browser-confirmed = Accesso completato. Puoi tornare su Kasana.
login-signed-in = Connesso come { $name }
login-failed-title = Accesso non riuscito
login-window-title = Accedi a { $provider }
login-problem-region = Spotify non aprirà una sessione dal paese in cui ti trovi. Accedi dal tuo paese di residenza o cambia il paese sul tuo account Spotify.
login-problem-credentials = La sessione salvata per questo servizio non è più valida. Accedi di nuovo per continuare.
login-problem-password = Il server non ha accettato quel nome utente e quella password. Controllali e riprova.
login-problem-network = Kasana non è riuscita a raggiungere il servizio musicale. Controlla la connessione internet e riprova.
login-problem-blocked = Il servizio musicale sta rifiutando le connessioni dalla tua rete. Se usi una VPN, prova un altro server o disattivala.
login-problem-cancelled = L'accesso non è stato approvato nel browser oppure il tempo è scaduto. Ricomincia per completarlo.
login-problem-refused = Spotify ha rifiutato l'accesso. Attendi un momento e riprova.
login-problem-premium = Kasana trasmette tramite Spotify Premium e questo account non lo possiede. Accedi con un account Premium per continuare.
login-problem-subscription = Nessun abbonamento attivo su questo ID Apple.
login-subscription-check = Verifica Apple Music
login-sign-in = Accedi con { $provider }
login-connect-cookies = Incolla i cookie manualmente
login-cookie-open = Apri { $provider }
login-cookie-submit = Continua
login-cookie-hint = Incolla qui l'intestazione Cookie della richiesta
login-cookie-step-1 = Apri music.youtube.com e assicurati di aver effettuato l'accesso. Una finestra in incognito funziona meglio.
login-cookie-step-2 = Premi F12, apri la scheda Rete e ricarica la pagina.
login-cookie-step-3 = Seleziona una richiesta chiamata "browse" o "next".
login-cookie-step-4 = In Intestazioni, trova Cookie tra le intestazioni della richiesta, fai clic destro e copia il valore.
login-cookie-step-note = Incolla l'intero valore qui sotto: il pannello dei Cookie della richiesta non è sufficiente, perché il valore deve contenere SAPISID e __Secure-3PAPISID.
login-cookie-header-title = Incolla i cookie di { $provider } per completare l'accesso
login-cookie-apple-step-3 = Seleziona una richiesta qualsiasi a { $site }.
login-cookie-apple-note = Assicurati di incollare l'intero valore, incluso { $cookie }.
login-cookie-named-title = Incolla il cookie di { $provider } per completare l'accesso
login-cookie-named-hint = Incolla qui il valore del cookie
login-cookie-named-step-1 = Apri { $site } e assicurati di aver effettuato l'accesso.
login-cookie-named-step-2 = Premi F12 e apri la scheda Archiviazione in Firefox, o la scheda Applicazione in Chrome.
login-cookie-named-step-3 = Espandi Cookie, seleziona { $site } e trova il cookie chiamato { $cookie }.
login-cookie-named-step-4 = Fai doppio clic sul suo valore e copialo.
login-cookie-named-note = Basta il solo valore di { $cookie }. Funziona anche un'intera intestazione Cookie copiata dalla scheda Rete.
login-guest-title = Modalità ospite
login-guest-use = Usa modalità ospite
login-usage-consent = Aiutaci a stimare quante persone usano Kasana.
login-device-code = Inserisci questo codice su { $url }
login-server-title = Connettiti al tuo server Subsonic
login-server-detail = Navidrome, Gonic o qualsiasi server OpenSubsonic.
login-server-hint = https://music.example.com
login-jellyfin-title = Connettiti a Jellyfin
login-jellyfin-detail = Accedi con il tuo account Jellyfin.
login-quick-connect = Accedi con Quick Connect
login-username-hint = Nome utente
login-password-hint = Password
login-server-submit = Accedi
login-account-title = Scegli un account
login-account-detail = Questa sessione ha effettuato l'accesso a più di un account Google. Scegli quello che Kasana deve usare.
login-profile-title = Scegli un profilo
login-profile-detail = Questo account ha più di un profilo. Scegli quello che Kasana deve usare.
login-server-pick-title = Scegli un server
login-server-pick-detail = Questo account Plex può usare più di un server. Scegli quello da cui Kasana deve riprodurre.
login-library-title = Scegli una libreria musicale
login-library-detail = Questo server ha più di una libreria musicale. Scegli quella che Kasana deve mostrare.
login-choose-title = Accedi a { $provider }
login-choose-detail = Scegli come accedere a { $provider }.
login-providers = Servizi musicali
login-welcome-title = Benvenuto su Kasana
login-welcome-detail = Puoi aggiungere altri servizi più tardi nelle Impostazioni.
login-or = o
login-offline-title = Offline
login-offline-use = Continua offline

# album and playlist pages

# artist page
artist-eyebrow = Artista
artist-monthly-listeners = { $count ->
    [one] { $value } ascoltatore al mese
   *[other] { $value } ascoltatori al mese
}
artist-followers = { $count ->
    [one] { $value } follower
   *[other] { $value } follower
}
artist-popular = Popolari
artist-popular-empty = Ancora nulla da riprodurre di questo artista
artist-favorite-songs = I tuoi brani preferiti
artist-favorite-songs-count = { $count ->
    [one] { $count } brano nei tuoi Preferiti
   *[other] { $count } brani nei tuoi Preferiti
}
artist-releases = Pubblicazioni
artist-filter-all = Tutti
artist-filter-singles = Singoli
artist-filter-eps = EP
artist-appears-on = Appare in
album-also-like = Potrebbe piacerti anche
album-label = ℗ { $label }

# user profile page
user-eyebrow = Profilo
user-followers = { $count ->
    [one] { $value } follower
   *[other] { $value } follower
}
user-following = { $count ->
    [one] { $value } seguito
   *[other] { $value } seguiti
}
user-playlists = Playlist pubbliche
user-playlists-empty = Ancora nessuna playlist pubblica

# home page
home-quick-picks = Scelte rapide
home-quick-picks-empty = Metti Mi piace a qualche brano e apparirà qui
home-recently-added = Aggiunti di recente
home-newest-releases = Nuove uscite
home-recently-played = Ascoltati di recente
home-most-played = Più ascoltati
home-favorite-albums = Album preferiti
home-artists = Artisti
home-collection-albums = Album dalla tua collezione

# powerbar (quick search)
powerbar-title = Ricerca rapida
powerbar-open = Apri
powerbar-song = Vai al brano

# search page
search-placeholder = Cosa vuoi ascoltare?
search-browse = Sfoglia
search-submit = Cerca
search-open-link = Apri link in Kasana
search-recent = Ricerche recenti
search-forget = Rimuovi dalla cronologia
genre-empty = Nulla da mostrare qui
search-best-match = Miglior risultato
search-no-matches = Nessun risultato
search-results = Risultati
search-artists = Artisti
search-albums-playlists = Album e playlist
search-tag = { $kind } ·
search-saved = { $count ->
    [one] { $count } brano in libreria
   *[other] { $count } brani in libreria
}

# song page
song-eyebrow = Brano
song-view-album = Mostra album
song-album-artist = Artista album
song-position = Posizione
song-label = Etichetta
song-credits = Crediti
song-performed-by = Interpretato da
song-tempo = Tempo
song-language = Lingua
song-explicit = Esplicito
song-local = File locale
artist-about = Sull'artista
artist-about-fallback = Esplora i brani popolari e le pubblicazioni dell'artista.
artist-about-open = Vai all'artista
song-copyright = © { $notice }
track-row-name = { $title } di { $artists }

# tags
tags-edit-title = Modifica tag
tags-sheet-song = Brano
tags-sheet-album = Album
tags-sheet-details = Dettagli
tags-title = Titolo
tags-artist = Artista
tags-artists = Artisti
tags-add-artist = Aggiungi un artista
tags-remove-artist = Rimuovi questo artista
tags-track = Numero traccia
tags-track-total = Tracce nella release
tags-disc = Numero disco
tags-disc-total = Dischi nella release
tags-album = Album
tags-album-artist = Artista album
tags-year = Anno
tags-genre = Genere
tags-composer = Compositore
tags-publisher = Editore
tags-isrc = ISRC
tags-comment = Commento
tags-keep-dates = Mantieni data del file
members-listens-on = { $name }, in ascolto su { $service }
challenge-window-title = Dimostra a { $provider } che non sei un robot
login-subsonic-hint = Per Navidrome, Gonic e qualsiasi altro server OpenSubsonic.
folder-empty = Questa cartella è vuota
folder-missing = Questa cartella non è più nella tua libreria
release-countdown-heading = Conto alla rovescia per l'uscita
release-countdown-left =
    Esce tra { $days ->
        [one] { $days } giorno
       *[other] { $days } giorni
    }, { $hours ->
        [one] { $hours } ora
       *[other] { $hours } ore
    }, { $minutes ->
        [one] { $minutes } minuto
       *[other] { $minutes } minuti
    } e { $seconds ->
        [one] { $seconds } secondo
       *[other] { $seconds } secondi
    }
release-countdown-days = { $count ->
        [one] Giorno
       *[other] Giorni
    }
release-countdown-hours = { $count ->
        [one] Ora
       *[other] Ore
    }
release-countdown-minutes = { $count ->
        [one] Minuto
       *[other] Minuti
    }
release-countdown-seconds = { $count ->
        [one] Secondo
       *[other] Secondi
    }
artist-playlists = Playlist
album-more-by = Altro di { $artist }
album-similar-artists = Artisti simili
album-disc = Disco { $number }
album-disc-work = Disco { $number } · { $work }
album-other-tracks = Altre tracce
powerbar-queue = Coda
genre-featured = In evidenza
search-songs-stations = Brani e stazioni radio
song-on-album = Su { $album }
song-similar = Altri brani simili
song-waveform = Forma d'onda
song-yours = Per te
song-yours-plays = { $count ->
    [one] Riprodotto una volta
   *[other] Riprodotto { $count } volte
}
song-yours-liked = Ti è piaciuto il { $date }
song-yours-playlists = { $count ->
    [one] Nella tua playlist
   *[other] Nelle tue playlist
}
song-show-in-folder = Mostra nella cartella
song-streams-count = { $count ->
    [one] { $shown } ascolto
   *[other] { $shown } ascolti
}
song-description = Descrizione
song-credits-performance = Interpreti
song-credits-writing = Composizione e testo
song-credits-production = Produzione e ingegneria del suono
song-credits-sources = Fonti
song-role-main-artist = Artista principale
song-role-featured-artist = Artista ospite
song-role-performer = Interprete
song-role-remixer = Remixer
song-role-actor = Attore
song-role-conductor = Direttore
song-role-orchestra = Orchestra
song-role-composer = Compositore
song-role-lyricist = Paroliere
song-role-writer = Autore
song-role-arranger = Arrangiatore
song-role-producer = Produttore
song-role-co-producer = Coproduttore
song-role-mixing-engineer = Ingegnere del mixaggio
song-role-mastering-engineer = Ingegnere del mastering
song-role-recording-engineer = Ingegnere della registrazione
song-role-engineer = Ingegnere del suono
song-role-publisher = Editore
song-role-assistant-engineer = Assistente ingegnere del suono
song-role-executive-producer = Produttore esecutivo
song-role-vocalist = Voce
song-role-background-vocalist = Cori
song-role-programmer = Programmazione
song-role-soloist = Solista
song-role-choir = Coro
song-role-chorus-master = Maestro del coro
song-role-concertmaster = Primo violino
tags-album-artists = Artisti dell'album
releases-eyebrow = Dagli artisti che segui
releases-checking = Controllo di { $done } artisti su { $total }
releases-filters = Tipi di uscita
releases-filter-albums = Album
releases-filter-singles = Singoli ed EP
releases-filter-compilations = Compilation
releases-filter-appears-on = Compare in
releases-empty = Nessuna uscita degli artisti che segui in questo periodo.
releases-no-artists = Segui degli artisti per vedere qui le loro nuove uscite.
releases-filtered = Nessuna uscita di questi tipi.
releases-not-loaded = Impossibile caricare le nuove uscite.
releases-load-more = Carica altro
releases-this-week = Questa settimana
releases-last-week = La settimana scorsa
releases-month = { $month ->
    [1] gennaio
    [2] febbraio
    [3] marzo
    [4] aprile
    [5] maggio
    [6] giugno
    [7] luglio
    [8] agosto
    [9] settembre
    [10] ottobre
    [11] novembre
   *[12] dicembre
}
releases-month-year = { releases-month } { $year }
releases-unsupported = Questo servizio non supporta ancora le nuove uscite.
releases-guest = Le nuove uscite non sono disponibili in modalità ospite. Senza un account connesso, Kasana non può vedere quali artisti segui.
releases-offline = Riconnettiti per completare il caricamento delle nuove uscite.
releases-incomplete = Non è stato possibile caricare le uscite di alcuni artisti.
song-fans = Fan
song-fans-boards = Classifica dei fan
song-fans-top = Top
song-fans-first = Primi
song-fans-top-caption = Chi l'ha ascoltato di più
song-fans-first-caption = Chi l'ha ascoltato di più { $days ->
    [one] il primo giorno
   *[other] nei primi { $days } giorni
}
song-fan-plays = { $count ->
    [one] { $shown } riproduzione
   *[other] { $shown } riproduzioni
}
duplicates-open = Duplicati
duplicates-title = Brani duplicati
duplicates-none = Nessun brano duplicato trovato nella tua libreria locale
duplicates-summary = { $groups } brani compaiono più di una volta ({ $copies } copie in più)
duplicates-more = e altri { $count }
duplicates-hide = Nascondi le copie in più fino alla prossima scansione
