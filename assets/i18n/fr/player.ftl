# queue panel
queue-title = File d'attente
queue-history = Historique
queue-now-playing = En cours de lecture
queue-from = Depuis
queue-from-radio = Radio de { $name }
queue-next-in-queue = Suivant dans la file d'attente
queue-up-next = À suivre
queue-reset = Réinitialiser
queue-clear = Vider
queue-added-by = Ajouté par { $name }
queue-empty = Votre file d'attente est vide
queue-similar = Titres similaires
queue-radio = Lire automatiquement des titres similaires
queue-recommended = Recommandé par la lecture aléatoire intelligente
queue-return-playing = Revenir à la lecture en cours

# player bar
player-nothing-playing = Aucune lecture en cours
player-shuffle = Lecture aléatoire
player-repeat = Répéter
player-repeat-all = Tout répéter
player-repeat-one = Répéter le titre
player-mute = Couper le son
player-unmute = Rétablir le son
player-previous = Titre précédent
player-next = Titre suivant
player-fullscreen = En cours de lecture
player-fullscreen-leave = Quitter « En cours de lecture »
player-time-left = -{ $time }
player-time-left-spoken = Il reste { $time }
devices-this-computer = Cet ordinateur
devices-connecting = Connexion…
devices-jam-join = Rejoindre une Jam…
devices-jam-join-title = Rejoindre une Jam
devices-jam-join-detail = Collez le lien qu'un ami vous a envoyé
devices-jam-link-hint = Lien de la Jam
devices-jam-start = Lancer une Jam
devices-jam-copy = Copier le lien de la Jam
devices-jam-code-menu = Afficher le code QR
devices-jam-code-title = Scannez pour rejoindre la Jam de { $host }
devices-jam-code-title-anonymous = Scannez pour rejoindre la Jam
devices-jam-code-close = Fermer
devices-jam-leave = Quitter la Jam
devices-jam-end = Terminer la Jam
devices-jam-host = Hôte
devices-jam-you = Vous
devices-jam-remove = Retirer
devices-jam-people = { $count ->
    [one] { $count } personne dans cette Jam
   *[other] { $count } personnes dans cette Jam
    }
devices-jam-remove-member = Retirer { $name }
devices-jam-invite-title = Rejoindre la Jam de { $host } ?
devices-jam-invite-title-anonymous = Rejoindre cette Jam ?
devices-jam-invite-detail = { $count ->
    [one] { $count } personne est déjà dans cette Jam.
   *[other] { $count } personnes sont déjà dans cette Jam.
}
devices-jam-invite-join = Rejoindre
player-sessions = Sessions
devices-spotify-jams = Jams Spotify
devices-session-start = Lancer une Session
devices-session-join = Rejoindre une Session…
devices-session-join-title = Rejoindre une Session
devices-session-join-detail = Saisissez le code qu'un ami vous a envoyé
devices-session-join-confirm = Rejoindre
devices-session-code = Code de la Session
devices-session-code-menu = Afficher le code de la Session
devices-session-code-title = Votre code de Session
devices-session-code-detail = Toute personne connectée à { $provider } peut rejoindre avec ce code
devices-session-code-close = OK
devices-session-copy = Copier le code
devices-session-leave = Quitter la Session
devices-session-end = Terminer la Session
devices-session-reconnecting = Reconnexion…
devices-session-people = { $count ->
    [one] { $count } personne dans cette Session
   *[other] { $count } personnes dans cette Session
    }
fullscreen-artwork = Pochette
fullscreen-panels = Vues de la lecture en cours

# play button
play-pause = Pause
play-resume = Reprendre
signal-path-codec-alac = ALAC
signal-path-codec-pcm = PCM
signal-path-codec-other = Autre codec

# lyrics
lyrics-title = Paroles
lyrics-idle = Lancez une lecture pour voir les paroles
lyrics-loading = Recherche des paroles…
lyrics-missing = Aucune parole trouvée, désolé !
lyrics-instrumental = Ce morceau est instrumental
lyrics-failed = Le service de paroles est injoignable
lyrics-follow = Suivre à nouveau le titre
lyrics-copy = Copier les paroles
lyrics-source = Paroles fournies par { $source }
lyrics-source-local = Paroles du fichier local
lyrics-writers = Écrit par { $writers }
lyrics-instrumental-break = Pause instrumentale
queue-total = { $count ->
    [one] { $count } titre, { $time }
   *[other] { $count } titres, { $time }
}
queue-save-playlist = Enregistrer la file d'attente comme playlist
queue-shuffle-upcoming = Mélanger les titres à venir
queue-dedupe = Retirer les titres en double
player-sleep = Minuteur de veille
player-ab-loop = Boucle A-B
player-previous-station = Station précédente
player-next-station = Station suivante
player-session-looking = Recherche de { $name } sur votre service
player-session-held = En attente que la Session passe à autre chose que { $name }
devices-session-code-detail-any = Tout le monde peut rejoindre avec ce code, quel que soit son service d'écoute
play-stop = Arrêter
comments-title = Commentaires
comments-nothing = Lancez un titre pour lire ce que les auditeurs en disent
comments-unsupported = Le service de ce titre ne gère pas les commentaires
comments-failed = Impossible de charger les commentaires
comments-empty = Personne n'a encore commenté ce titre
comments-closed = Les commentaires sont désactivés pour ce titre
comments-loading = Chargement de commentaires supplémentaires…
comments-row = { $name } : { $text }
comments-row-at = { $name } à { $time } : { $text }
comments-play-from = Lire à partir de { $time }
comments-reply = Répondre
comments-delete = Supprimer
comments-artist = Artiste
comments-liked-by = Aimé par { $name }
comments-replies = { $count ->
    [one] { $count } réponse
   *[other] { $count } réponses
}
comments-replies-hide = Masquer les réponses
comments-replies-more = Plus de réponses
comments-read-more = Lire la suite
comments-loading-replies = Chargement des réponses…
comments-like = J'aime
comments-unlike = Retirer le j'aime
comments-likes = { $count ->
    [one] { $count } j'aime
   *[other] { $count } j'aime
}
comments-count = { $count ->
    [one] { $count } commentaire
   *[other] { $count } commentaires
}
comments-reposts = { $count ->
    [one] { $count } republication
   *[other] { $count } republications
}
comments-repost = Republier
comments-unrepost = Retirer la republication
comments-count-thousands = { $value } k
comments-count-millions = { $value } M
comments-write-hint = Écrire un commentaire
comments-reply-hint = Écrire une réponse
comments-replying = Réponse à { $name }
comments-reply-cancel = Annuler la réponse
comments-send = Envoyer
comments-post-failed = Impossible de publier le commentaire
comments-age-minutes = { $count ->
    [one] Il y a une minute
   *[other] Il y a { $count } minutes
}
comments-age-hours = { $count ->
    [one] Il y a une heure
   *[other] Il y a { $count } heures
}
comments-age-days = { $count ->
    [one] Il y a un jour
   *[other] Il y a { $count } jours
}
comments-age-weeks = { $count ->
    [one] Il y a une semaine
   *[other] Il y a { $count } semaines
}
comments-age-months = { $count ->
    [one] Il y a un mois
   *[other] Il y a { $count } mois
}
comments-age-years = { $count ->
    [one] Il y a un an
   *[other] Il y a { $count } ans
}
lyrics-submitter = Proposé par { $name }
likers-one = Aimé par { $first }
likers-two = Aimé par { $first } et { $second }
likers-more = Aimé par { $first }, { $second } et { $others ->
    [one] une autre personne que vous suivez
   *[other] { $others } autres personnes que vous suivez
}
mini-player-title = Mini-lecteur Kasana
mini-player-new = Ouvrir le mini-lecteur
mini-player-main = Afficher la fenêtre principale
menu-queue-move-top = Placer en haut de la file d'attente
menu-queue-move-bottom = Placer à la fin de la file d'attente
fs-edit-cover = Pochette
fs-edit-meta = Titre et artiste
fs-edit-timeline = Chronologie
fs-edit-controls = Commandes
fs-edit-panel = Paroles et file d'attente
fs-edit-extras = Onglets du panneau
fs-edit-visualizer = Visualiseur
fs-edit-lyrics = Panneau des paroles
fs-edit-queue = Panneau de la file d'attente
fs-edit-clock = Horloge
fs-edit-up-next = À suivre
fs-edit-panel-closed = Les paroles et la file d'attente s'affichent ici quand un onglet les ouvre
fs-edit-visualizer-idle = Le visualiseur s'affiche ici pendant la lecture d'un titre
fs-up-next = À suivre
fs-up-next-none = Rien dans la file d'attente
fs-edit-hide = Masquer
fs-edit-hide-tip = Masquer cet élément. Vous pourrez le rajouter depuis la barre
fs-edit-smaller = Texte plus petit
fs-edit-larger = Texte plus grand
fs-edit-front = Mettre au premier plan
fs-edit-back = Mettre en arrière-plan
fs-edit-opacity = Opacité
fs-edit-card = Carte derrière
fs-edit-undo = Annuler
fs-edit-redo = Rétablir
fs-edit-bar-move = Déplacer cette barre sur l'autre bord
fs-edit-tray = Disposition du plein écran
fs-edit-hint-stock = Faites glisser n'importe quel élément, ou son étiquette, pour le placer où vous voulez. Sélectionnez-en un pour le redimensionner, le superposer, l'estomper ou le masquer
fs-edit-hint = Faites glisser pour déplacer, la poignée d'angle redimensionne. Maintenez Alt pour placer librement, les flèches ajustent, Suppr masque
fs-edit-add = Ajouter
fs-edit-presets = Dispositions enregistrées
fs-edit-preset-save = Enregistrer la disposition
fs-edit-preset-forget = Oublier cette disposition
fs-edit-preset-default = Disposition
fs-edit-reset = Réinitialiser la disposition
fs-edit-done = Terminé
quick-jump-title = Aller à un instant
quick-jump-hint = Temps, par exemple 1:23
quick-jump-detail = Actuellement à {$position} sur {$total}. Saisissez un temps comme 1:23 ou un nombre de secondes.
quick-jump-nothing = Rien n'est en lecture.
quick-jump-confirm = Aller
quick-shortcuts-title = Raccourcis clavier
quick-shortcuts-detail = Vous pouvez les modifier dans Réglages, Raccourcis.
quick-shortcuts-close = Terminé
