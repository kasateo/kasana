# track menu
menu-new-playlist = Listë e re luajtjeje
menu-import-playlist = Importo listë luajtjeje…
menu-no-playlists = Asnjë listë luajtjeje
menu-search-playlists = Kërko një listë luajtjeje
menu-save-library = Biblioteka
menu-add-to-library = Shto te të preferuarat
menu-remove-from-library = Hiq nga të preferuarat
menu-remove-tracks-from-playlist = { $count ->
    [one] Hiq { $count } këngë nga lista e luajtjes
   *[other] Hiq { $count } këngë nga lista e luajtjes
}
menu-remove-tracks-from-history = { $count ->
    [one] Hiq { $count } këngë nga historiku
   *[other] Hiq { $count } këngë nga historiku
}
menu-download = Shkarko
menu-remove-download = Hiq shkarkimin
menu-downloading = Duke shkarkuar. Kliko për ta ndalur
menu-start-radio = Nis radion
menu-go-to-album = Shko te albumi
menu-go-to-artist = Shko te artisti
menu-view-details = Shiko detajet
menu-copy-link = Kopjo lidhjen
menu-select-all = Përzgjidh të gjitha
menu-remove-from-queue = Hiq nga radha
menu-export-playlist = Eksporto listën e luajtjes…
menu-add-playlist-to-library = Shto te Biblioteka
menu-remove-playlist-from-library = Hiq nga Biblioteka
menu-make-playlist-public = Bëje publike
menu-make-playlist-private = Bëje private
menu-play-artist = Luaj artistin

# playlist editor
menu-copy-link-none = Kjo nuk ka lidhje për t'u ndarë
menu-copy-link-local = Artistët dhe listat e luajtjes lokale nuk kanë lidhje
menu-play-next = { $count ->
    [1] Luaj të radhës
    [one] Luaj { $count } këngë të radhës
   *[other] Luaj { $count } këngë të radhës
}
menu-add-to-queue = { $count ->
    [1] Shto në radhë
    [one] Shto { $count } këngë në radhë
   *[other] Shto { $count } këngë në radhë
}
menu-play-last = { $count ->
    [1] Luaj të fundit
    [one] Luaj { $count } këngë të fundit
   *[other] Luaj { $count } këngë të fundit
}
menu-delete-track-files = { $count ->
    [1] Fshi skedarin e këngës
   *[other] Fshi { $count } skedarë këngësh
}
menu-add-to-playlist = { $count ->
    [1] Shto në listë luajtjeje
    [one] Shto { $count } këngë në listë luajtjeje
   *[other] Shto { $count } këngë në listë luajtjeje
}

# smart rules
smart-rules-create-title = Listë e re inteligjente
smart-rules-edit-title = Rregullat inteligjente
smart-rules-loading = Duke lexuar rregullat nga serveri…
smart-rules-saving = Duke ruajtur…
smart-rules-failed-title = Rregullat nuk mund të lexoheshin
smart-rules-match-all = Përputh të gjitha
smart-rules-match-any = Përputh cilëndo
smart-rules-match-toggle = Përputh të gjitha këto rregulla, ose cilindo prej tyre
smart-rules-of-following = nga të mëposhtmet
smart-rules-add-condition = Shto kusht
smart-rules-add-group = Shto grup
smart-rules-remove-group = Hiq këtë grup
smart-rules-remove-condition = Hiq këtë rregull
smart-rules-empty-group = Ende asnjë rregull këtu
smart-rules-field = Fusha
smart-rules-operator = Operatori
smart-rules-value-placeholder = Vlera
smart-rules-range-and = dhe
smart-rules-true = Po
smart-rules-false = Jo
smart-rules-unknown-note = Mbajtur ashtu si e dërgoi serveri
smart-rules-synced-title = Kjo listë luajtjeje sinkronizohet nga një skedar
smart-rules-synced-message = Skanimi i radhës mund ta mbishkruajë një ndryshim të bërë këtu.
smart-rules-sort-label = Rendit sipas
smart-rules-sort-placeholder = title, dateloved, random…
smart-rules-order-none = Pa drejtim
smart-rules-order-asc = Në rritje
smart-rules-order-desc = Në zbritje
smart-rules-order-toggle = Drejtimi i renditjes
smart-rules-limit-label = Kufiri
smart-rules-limit-placeholder = Të gjitha përputhjet
smart-rules-problem-empty-group = Grupi nuk ka asnjë rregull
smart-rules-problem-missing-field = Kushti nuk përmend asnjë fushë
smart-rules-problem-range = Një interval kërkon një kufi të poshtëm dhe një të sipërm
smart-rules-problem-days = Një numër ditësh kërkon një numër
smart-rules-problem-playlist = Një rregull liste kërkon një listë luajtjeje
smart-rules-problem-truth = Rregulli kërkon po ose jo
smart-rules-problem-compared = Vlera nuk i përshtatet rregullit
smart-rules-problem-boolean = Një fushë booleane kërkon po ose jo
smart-rules-problem-bad-order = Renditja është asc ose desc

# playlist editor
playlist-name-placeholder = Emri i listës së luajtjes
playlist-create-title = Krijo listë luajtjeje
playlist-create-shelf = Ruaj te
playlist-edit-title = Ndrysho listën e luajtjes
playlist-cover-choose = Zgjidh figurë
playlist-cover-remove = Hiq kopertinën
playlist-cover-unopenable = Kasana nuk e hap dot këtë skedar
playlist-cover-too-large = Kjo figurë është më e madhe se 40 MB
playlist-cover-not-a-picture = Ky skedar nuk është figurë JPEG, PNG ose WebP

# cover viewer
playlist-delete-title = Fshi listën e luajtjes
playlist-again-title = Ta shtosh përsëri?
playlist-again-confirm = Kjo këngë është tashmë në “{ $name }”. Të shtohet një kopje tjetër?
playlist-again-add = Shto përsëri

# confirm

# cover viewer
cover-view = Shiko kopertinën
cover-zoom-in = Zmadho
cover-zoom-out = Zvogëlo
cover-zoom-fit = Përshtat me dritaren

# confirm
confirm-delete-track-files-title = Të fshihen skedarët e këngëve?
confirm-delete-track-files = { $count ->
    [one] Skedari do të fshihet përgjithmonë nga disku. Kjo nuk mund të zhbëhet.
   *[other] { $count } skedarët do të fshihen përgjithmonë nga disku. Kjo nuk mund të zhbëhet.
    }
confirm-uninstall-widevine-title = Të çinstalohet moduli Widevine?
confirm-uninstall-widevine = Kasana fshin kopjen që shkarkoi nga Google. Këngët e Apple Music ndalojnë së luajturi derisa të shkarkohet përsëri.
confirm-remove-soloist-title = Të hiqet Soloist?
confirm-remove-soloist = Kasana fshin programin Soloist, çelësin tënd API dhe hyrjen e tij. Spotify kthehet te luajtësi i integruar.
confirm-remove-downloads-title = Të hiqen të gjitha shkarkimet?
confirm-remove-downloads = Çdo këngë që ke shkarkuar fshihet nga ky kompjuter, nga çdo shërbim. Ato transmetohen përsëri derisa t'i shkarkosh sërish.
confirm-delete-named = Fshi “{ $name }”? Kjo nuk mund të zhbëhet.
confirm-open-website-title = Të hapet një faqe interneti?
confirm-open-website = { $url } do të hapet në shfletuesin tuaj.
confirm-continue = Vazhdo
menu-new-folder = Dosje e re
menu-playlist-from-folder = Listë luajtjeje nga dosja…
menu-search-folders = Kërko një dosje
menu-repost = Ripostim
menu-unrepost = Hiq ripostimin
menu-go-to-folder = Shko te dosja
menu-move-to-folder = Zhvendose te dosja
menu-folder-top = Pa dosje
menu-copy-link-universal = Kasana
menu-copy-link-universal-hint = Hapet në çdo shërbim përmes sono.rs
menu-copy-local-path = Rruga vendore
menu-play-album = Luaj albumin
menu-play-playlist = Luaj listën e luajtjes
menu-play-station = Luaj stacionin
smart-rules-custom-field = Fushë e personalizuar
smart-rules-custom-field-pick = Fushë e personalizuar…
smart-rules-custom-field-placeholder = Emri i etiketës
folder-name-placeholder = Emri i dosjes
folder-create-title = Krijo dosje
folder-rename-title = Riemërto dosjen
folder-delete-title = Fshi dosjen
folder-delete-confirm = Të fshihet “{ $name }”? Listat e luajtjes brenda saj mbeten në bibliotekën tënde.
station-create = Stacion i ri
station-create-title = Stacion i ri radioje
station-edit-title = Ndrysho stacionin e radios
station-delete-title = Hiq stacionin e radios
station-name = Emri
station-name-placeholder = Emri i stacionit
station-name-missing = Jepi stacionit një emër
station-address = Adresa e rrjedhës
station-address-placeholder = https://example.com/stream.mp3
station-address-wrong = Fut një adresë që fillon me http:// ose https://
station-homepage = Faqja e internetit
station-homepage-placeholder = Opsionale
station-cover = Logoja
station-cover-placeholder = Adresa e figurës, opsionale
station-cover-choose = Zgjidh figurë
station-play = Luaj
station-website = Hap faqen e internetit
station-copy-address = Kopjo adresën e rrjedhës
station-edit = Ndrysho
station-remove = Hiq
stations-import = Importo stacione
stations-export = Eksporto stacione
menu-import-stations = Importo stacione…
menu-export-stations = Eksporto stacione…
cover-copy-address = Kopjo adresën e figurës
confirm-delete-comment-title = Të fshihet ky koment?
confirm-delete-comment = Largohet nga kënga për të gjithë dhe kjo nuk mund të zhbëhet.
confirm-reset-settings-title = Të rivendosen të gjitha cilësimet?
confirm-reset-settings = Çdo preferencë kthehet te parazgjedhja, përfshirë shkurtoret dhe panelet. Llogaritë dhe biblioteka mbeten. Eksporto së pari nëse do një kopje.
