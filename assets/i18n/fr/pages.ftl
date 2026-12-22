members-title = Membres
members-empty = Lancez ou rejoignez une Session pour voir qui écoute avec vous
members-picked = A ajouté le titre en cours à la file d'attente

# login
login-restoring = Vérification de votre session enregistrée…
login-authorizing = En attente de l'autorisation dans votre navigateur…
login-browser-confirmed = Connexion réussie. Vous pouvez revenir dans Kasana.
login-signed-in = Connecté en tant que { $name }
login-failed-title = Échec de la connexion
login-window-title = Se connecter à { $provider }
login-problem-region = Spotify n'ouvre pas de session depuis le pays où vous êtes. Connectez-vous depuis votre pays d'origine, ou changez le pays de votre compte Spotify.
login-problem-credentials = Votre session enregistrée pour ce service n'est plus valide. Reconnectez-vous pour continuer.
login-problem-password = Le serveur n'a pas accepté ce nom d'utilisateur et ce mot de passe. Vérifiez-les et réessayez.
login-problem-network = Kasana n'a pas pu joindre le service de musique. Vérifiez votre connexion internet et réessayez.
login-problem-blocked = Le service de musique refuse les connexions depuis votre réseau. Si vous utilisez un VPN, essayez un autre serveur ou désactivez-le.
login-problem-cancelled = La connexion n'a pas été approuvée dans le navigateur, ou le délai a expiré. Recommencez pour aller au bout.
login-problem-refused = Spotify a refusé la connexion. Patientez un instant et réessayez.
login-problem-premium = Kasana diffuse via Spotify Premium, et ce compte ne l'a pas. Connectez-vous avec un compte Premium pour continuer.
login-problem-subscription = Aucun abonnement actif sur cet identifiant Apple.
login-subscription-check = Vérifier Apple Music
login-sign-in = Se connecter avec { $provider }
login-connect-cookies = Coller les cookies manuellement
login-cookie-open = Ouvrir { $provider }
login-cookie-submit = Continuer
login-cookie-hint = Collez ici l'en-tête de requête Cookie
login-cookie-step-1 = Ouvrez music.youtube.com et vérifiez que vous êtes connecté. Une fenêtre de navigation privée fonctionne le mieux.
login-cookie-step-2 = Appuyez sur F12, ouvrez l'onglet Réseau et rechargez la page.
login-cookie-step-3 = Sélectionnez une requête nommée « browse » ou « next ».
login-cookie-step-4 = Dans les en-têtes, trouvez Cookie sous les en-têtes de requête, faites un clic droit dessus et copiez sa valeur.
login-cookie-step-note = Collez la valeur entière ci-dessous : le panneau Cookies de la requête ne suffit pas, car la valeur doit contenir SAPISID et __Secure-3PAPISID.
login-cookie-header-title = Collez vos cookies { $provider } pour terminer la connexion
login-cookie-apple-step-3 = Sélectionnez n'importe quelle requête vers { $site }.
login-cookie-apple-note = Veillez à coller la valeur entière, y compris { $cookie }.
login-cookie-named-title = Collez votre cookie { $provider } pour terminer la connexion
login-cookie-named-hint = Collez ici la valeur du cookie
login-cookie-named-step-1 = Ouvrez { $site } et vérifiez que vous êtes connecté.
login-cookie-named-step-2 = Appuyez sur F12 et ouvrez l'onglet Stockage dans Firefox, ou l'onglet Application dans Chrome.
login-cookie-named-step-3 = Dépliez Cookies, sélectionnez { $site } et trouvez le cookie nommé { $cookie }.
login-cookie-named-step-4 = Double-cliquez sur sa valeur et copiez-la.
login-cookie-named-note = La valeur de { $cookie } seule suffit. Un en-tête Cookie entier copié depuis l'onglet Réseau fonctionne aussi.
login-guest-title = Mode invité
login-guest-use = Utiliser le mode invité
login-usage-consent = Aidez-nous à estimer combien de personnes utilisent Kasana.
login-device-code = Saisissez ce code sur { $url }
login-server-title = Connectez-vous à votre serveur Subsonic
login-server-detail = Navidrome, Gonic ou tout autre serveur OpenSubsonic.
login-server-hint = https://music.example.com
login-jellyfin-title = Se connecter à Jellyfin
login-jellyfin-detail = Connectez-vous avec votre compte Jellyfin.
login-quick-connect = Se connecter avec Quick Connect
login-username-hint = Nom d'utilisateur
login-password-hint = Mot de passe
login-server-submit = Se connecter
login-account-title = Choisir un compte
login-account-detail = Cette session est connectée à plusieurs comptes Google. Choisissez celui que Kasana doit utiliser.
login-profile-title = Choisir un profil
login-profile-detail = Ce compte a plusieurs profils. Choisissez celui que Kasana doit utiliser.
login-server-pick-title = Choisir un serveur
login-server-pick-detail = Ce compte Plex a accès à plusieurs serveurs. Choisissez celui sur lequel Kasana doit lire.
login-library-title = Choisir une bibliothèque musicale
login-library-detail = Ce serveur a plusieurs bibliothèques musicales. Choisissez celle que Kasana doit afficher.
login-choose-title = Se connecter à { $provider }
login-choose-detail = Choisissez comment vous connecter à { $provider }.
login-providers = Services de musique
login-welcome-title = Bienvenue dans Kasana
login-welcome-detail = Vous pourrez ajouter d'autres services plus tard dans les paramètres.
login-or = ou
login-offline-title = Hors ligne
login-offline-use = Continuer hors ligne

# album and playlist pages

# artist page
artist-eyebrow = Artiste
artist-monthly-listeners = { $count ->
    [one] { $value } auditeur mensuel
   *[other] { $value } auditeurs mensuels
}
artist-followers = { $count ->
    [one] { $value } abonné
   *[other] { $value } abonnés
}
artist-popular = Populaires
artist-popular-empty = Rien à écouter de cet artiste pour l'instant
artist-favorite-songs = Vos titres favoris
artist-favorite-songs-count = { $count ->
    [one] { $count } titre dans vos favoris
   *[other] { $count } titres dans vos favoris
}
artist-releases = Sorties
artist-filter-all = Toutes
artist-filter-singles = Singles
artist-filter-eps = EP
artist-appears-on = Apparaît sur
album-also-like = Vous aimerez peut-être aussi
album-label = ℗ { $label }

# user profile page
user-eyebrow = Profil
user-followers = { $count ->
    [one] { $value } abonné
   *[other] { $value } abonnés
}
user-following = { $count ->
    [one] { $value } abonnement
   *[other] { $value } abonnements
}
user-playlists = Playlists publiques
user-playlists-empty = Aucune playlist publique pour le moment

# home page
home-quick-picks = Sélection rapide
home-quick-picks-empty = Likez quelques titres et ils apparaîtront ici
home-recently-added = Ajoutés récemment
home-newest-releases = Dernières sorties
home-recently-played = Écoutés récemment
home-most-played = Les plus écoutés
home-favorite-albums = Albums favoris
home-artists = Artistes
home-collection-albums = Albums de votre collection

# powerbar (quick search)
powerbar-title = Recherche rapide
powerbar-open = Ouvrir
powerbar-song = Aller au titre

# search page
search-placeholder = Que voulez-vous écouter ?
search-browse = Parcourir
search-submit = Rechercher
search-open-link = Ouvrir le lien dans Kasana
search-recent = Recherches récentes
search-forget = Retirer de l'historique
genre-empty = Rien à afficher ici pour l'instant
search-best-match = Meilleur résultat
search-no-matches = Aucun résultat
search-results = Résultats
search-artists = Artistes
search-albums-playlists = Albums et playlists
search-tag = { $kind } ·
search-saved =
    { $count ->
        [one] { $count } titre dans la bibliothèque
       *[other] { $count } titres dans la bibliothèque
    }

# song page
song-eyebrow = Titre
song-view-album = Voir l'album
song-album-artist = Artiste de l'album
song-position = Position
song-label = Label
song-credits = Crédits
song-performed-by = Interprété par
song-tempo = Tempo
song-language = Langue
song-explicit = Explicite
song-local = Fichier local
artist-about = À propos de l'artiste
artist-about-fallback = Découvrez les titres populaires et les sorties de l'artiste.
artist-about-open = Aller à l'artiste
song-copyright = © { $notice }
track-row-name = { $title } par { $artists }

# tags
tags-edit-title = Modifier les tags
tags-sheet-song = Titre
tags-sheet-album = Album
tags-sheet-details = Détails
tags-title = Titre
tags-artist = Artiste
tags-artists = Artistes
tags-add-artist = Ajouter un artiste
tags-remove-artist = Retirer cet artiste
tags-track = Numéro de piste
tags-track-total = Titres dans la sortie
tags-disc = Numéro de disque
tags-disc-total = Disques dans la sortie
tags-album = Album
tags-album-artist = Artiste de l’album
tags-year = Année
tags-genre = Genre
tags-composer = Compositeur
tags-publisher = Éditeur
tags-isrc = ISRC
tags-comment = Commentaire
tags-keep-dates = Garder la date du fichier
members-listens-on = { $name }, écoute sur { $service }
challenge-window-title = Prouvez à { $provider } que vous n'êtes pas un robot
login-subsonic-hint = Pour Navidrome, Gonic et tout autre serveur OpenSubsonic.
folder-empty = Ce dossier est vide
folder-missing = Ce dossier n'est plus dans votre bibliothèque
release-countdown-heading = Compte à rebours de la sortie
release-countdown-left =
    Disponible dans { $days ->
        [one] { $days } jour
       *[other] { $days } jours
    }, { $hours ->
        [one] { $hours } heure
       *[other] { $hours } heures
    }, { $minutes ->
        [one] { $minutes } minute
       *[other] { $minutes } minutes
    } et { $seconds ->
        [one] { $seconds } seconde
       *[other] { $seconds } secondes
    }
release-countdown-days = { $count ->
        [one] Jour
       *[other] Jours
    }
release-countdown-hours = { $count ->
        [one] Heure
       *[other] Heures
    }
release-countdown-minutes = { $count ->
        [one] Minute
       *[other] Minutes
    }
release-countdown-seconds = { $count ->
        [one] Seconde
       *[other] Secondes
    }
artist-playlists = Playlists
album-more-by = Plus de { $artist }
album-similar-artists = Artistes similaires
album-disc = Disque { $number }
album-disc-work = Disque { $number } · { $work }
album-other-tracks = Autres titres
powerbar-queue = File d'attente
genre-featured = À la une
search-songs-stations = Titres et stations de radio
song-on-album = Sur { $album }
song-similar = Dans le même esprit
song-waveform = Forme d'onde
song-yours = Pour vous
song-yours-plays = { $count ->
    [one] Écouté une fois
   *[other] Écouté { $count } fois
}
song-yours-liked = Aimé le { $date }
song-yours-playlists = { $count ->
    [one] Dans votre playlist
   *[other] Dans vos playlists
}
song-show-in-folder = Afficher dans le dossier
song-streams-count = { $count ->
    [one] { $shown } écoute
   *[other] { $shown } écoutes
}
song-description = Description
song-credits-performance = Interprètes
song-credits-writing = Composition et paroles
song-credits-production = Production et ingénierie
song-credits-sources = Sources
song-role-main-artist = Artiste principal
song-role-featured-artist = Artiste invité
song-role-performer = Interprète
song-role-remixer = Remixeur
song-role-actor = Acteur
song-role-conductor = Chef d'orchestre
song-role-orchestra = Orchestre
song-role-composer = Compositeur
song-role-lyricist = Parolier
song-role-writer = Auteur
song-role-arranger = Arrangeur
song-role-producer = Producteur
song-role-co-producer = Coproducteur
song-role-mixing-engineer = Ingénieur du mixage
song-role-mastering-engineer = Ingénieur du mastering
song-role-recording-engineer = Ingénieur d'enregistrement
song-role-engineer = Ingénieur du son
song-role-publisher = Éditeur
song-role-assistant-engineer = Assistant ingénieur du son
song-role-executive-producer = Producteur exécutif
song-role-vocalist = Chant
song-role-background-vocalist = Chœurs
song-role-programmer = Programmation
song-role-soloist = Soliste
song-role-choir = Chœur
song-role-chorus-master = Chef de chœur
song-role-concertmaster = Violon solo
tags-album-artists = Artistes de l'album
releases-eyebrow = Des artistes que vous suivez
releases-checking = Vérification de { $done } artistes sur { $total }
releases-filters = Types de sorties
releases-filter-albums = Albums
releases-filter-singles = Singles et EP
releases-filter-compilations = Compilations
releases-filter-appears-on = Apparaît sur
releases-empty = Aucune sortie des artistes que vous suivez sur cette période.
releases-no-artists = Suivez des artistes pour voir ici leurs nouvelles sorties.
releases-filtered = Aucune sortie de ces types.
releases-not-loaded = Impossible de charger les nouveautés.
releases-load-more = Charger plus
releases-this-week = Cette semaine
releases-last-week = La semaine dernière
releases-month = { $month ->
    [1] janvier
    [2] février
    [3] mars
    [4] avril
    [5] mai
    [6] juin
    [7] juillet
    [8] août
    [9] septembre
    [10] octobre
    [11] novembre
   *[12] décembre
}
releases-month-year = { releases-month } { $year }
releases-unsupported = Ce service ne prend pas encore en charge les nouveautés.
releases-guest = Les nouveautés ne sont pas disponibles en mode invité. Sans compte connecté, Kasana ne peut pas voir quels artistes vous suivez.
releases-offline = Reconnectez-vous pour terminer le chargement des nouveautés.
releases-incomplete = Les sorties de certains artistes n'ont pas pu être chargées.
song-fans = Fans
song-fans-boards = Classement des fans
song-fans-top = Top
song-fans-first = Premiers
song-fans-top-caption = Les plus gros auditeurs
song-fans-first-caption = Les plus gros auditeurs durant { $days ->
    [one] le premier jour
   *[other] les { $days } premiers jours
}
song-fan-plays = { $count ->
    [one] { $shown } lecture
   *[other] { $shown } lectures
}
duplicates-open = Doublons
duplicates-title = Titres en double
duplicates-none = Aucun titre en double dans votre bibliothèque locale
duplicates-summary = { $groups } titres apparaissent plusieurs fois ({ $copies } copies en trop)
duplicates-more = et { $count } de plus
duplicates-hide = Masquer les copies en trop jusqu'à la prochaine analyse
