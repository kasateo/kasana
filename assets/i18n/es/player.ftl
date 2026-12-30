# queue panel
queue-title = Cola
queue-history = Historial
queue-now-playing = Sonando ahora
queue-from = De
queue-from-radio = Radio de { $name }
queue-next-in-queue = Siguiente en la cola
queue-up-next = A continuación
queue-reset = Restablecer
queue-clear = Vaciar
queue-added-by = Añadido por { $name }
queue-empty = Tu cola está vacía
queue-similar = Pistas similares
queue-radio = Reproducir pistas similares automáticamente
queue-recommended = Recomendada por el aleatorio inteligente
queue-return-playing = Volver a lo que suena

# player bar
player-nothing-playing = No se está reproduciendo nada
player-shuffle = Aleatorio
player-shuffle-on = Aleatorio activado
player-shuffle-smart = Aleatorio inteligente
player-repeat = Repetir
player-repeat-all = Repetir todo
player-repeat-one = Repetir una
player-mute = Silenciar
player-unmute = Activar el sonido
player-previous = Pista anterior
player-next = Pista siguiente
player-previous-station = Estación anterior
player-next-station = Estación siguiente
player-fullscreen = Sonando ahora
player-fullscreen-leave = Salir de Sonando ahora
player-time-left = -{ $time }
player-time-left-spoken = Quedan { $time }
devices-this-computer = Este equipo
devices-connecting = Conectando…
devices-jam-join = Unirse a una Jam…
devices-jam-join-title = Unirse a una Jam
devices-jam-join-detail = Pega el enlace que te compartió un amigo
devices-jam-link-hint = Enlace de la Jam
devices-jam-start = Iniciar una Jam
devices-jam-copy = Copiar el enlace de la Jam
devices-jam-code-menu = Mostrar el código QR
devices-jam-code-title = Escanea para unirte a la Jam de { $host }
devices-jam-code-title-anonymous = Escanea para unirte a la Jam
devices-jam-code-close = Cerrar
devices-jam-leave = Salir de la Jam
devices-jam-end = Terminar la Jam
devices-jam-host = Anfitrión
devices-jam-you = Tú
devices-jam-remove = Quitar
devices-jam-people = { $count ->
    [one] { $count } persona en esta Jam
   *[other] { $count } personas en esta Jam
    }
devices-jam-remove-member = Quitar a { $name }
devices-jam-invite-title = ¿Unirte a la Jam de { $host }?
devices-jam-invite-title-anonymous = ¿Unirte a esta Jam?
devices-jam-invite-detail = { $count ->
    [one] { $count } persona ya está en esta Jam.
   *[other] { $count } personas ya están en esta Jam.
}
devices-jam-invite-join = Unirse
player-sessions = Sesiones
devices-spotify-jams = Jams de Spotify
devices-session-start = Iniciar una Sesión
devices-session-join = Unirse a una Sesión…
devices-session-join-title = Unirse a una Sesión
devices-session-join-detail = Introduce el código que te compartió un amigo
devices-session-join-confirm = Unirse
player-session-looking = Buscando { $name } en tu servicio
player-session-held = Esperando a que la Sesión pase de { $name }
devices-session-code = Código de la Sesión
devices-session-code-menu = Mostrar el código de la Sesión
devices-session-code-title = Tu código de Sesión
devices-session-code-detail = Cualquier persona conectada a { $provider } puede unirse con este código
devices-session-code-detail-any = Cualquiera puede unirse con este código, sin importar en qué servicio escuche
devices-session-code-close = Listo
devices-session-copy = Copiar el código
devices-session-leave = Salir de la Sesión
devices-session-end = Terminar la Sesión
devices-session-reconnecting = Reconectando…
devices-session-people = { $count ->
    [one] { $count } persona en esta Sesión
   *[other] { $count } personas en esta Sesión
    }
fullscreen-artwork = Portada
fullscreen-panels = Vistas de Sonando ahora

# play button
play-pause = Pausar
play-stop = Detener
play-resume = Reanudar
signal-path-codec-alac = ALAC
signal-path-codec-pcm = PCM
signal-path-codec-other = Otro códec
comments-title = Comentarios
comments-nothing = Reproduce algo para leer lo que opinan quienes lo escuchan
comments-unsupported = El servicio de esta canción no guarda comentarios
comments-failed = No se pudieron cargar los comentarios
comments-empty = Nadie ha comentado esta canción todavía
comments-closed = Los comentarios están desactivados en esta canción
comments-loading = Cargando más comentarios…
comments-row = { $name }: { $text }
comments-row-at = { $name } en { $time }: { $text }
comments-play-from = Reproducir desde { $time }
comments-reply = Responder
comments-delete = Eliminar
comments-artist = Artista
comments-liked-by = Le gusta a { $name }
comments-replies = { $count ->
    [one] { $count } respuesta
   *[other] { $count } respuestas
}
comments-replies-hide = Ocultar respuestas
comments-replies-more = Más respuestas
comments-read-more = Leer más
comments-loading-replies = Cargando respuestas…
comments-like = Me gusta
comments-unlike = Quitar me gusta
comments-likes = { $count ->
    [one] { $count } me gusta
   *[other] { $count } me gusta
}
comments-count = { $count ->
    [one] { $count } comentario
   *[other] { $count } comentarios
}
comments-reposts = { $count ->
    [one] { $count } republicación
   *[other] { $count } republicaciones
}
comments-repost = Republicar
comments-unrepost = Quitar republicación
comments-count-thousands = { $value } mil
comments-count-millions = { $value } M
comments-write-hint = Escribe un comentario
comments-reply-hint = Escribe una respuesta
comments-replying = Respondiendo a { $name }
comments-reply-cancel = Cancelar la respuesta
comments-send = Enviar
comments-post-failed = No se pudo publicar el comentario
comments-age-minutes = { $count ->
    [one] Hace un minuto
   *[other] Hace { $count } minutos
}
comments-age-hours = { $count ->
    [one] Hace una hora
   *[other] Hace { $count } horas
}
comments-age-days = { $count ->
    [one] Hace un día
   *[other] Hace { $count } días
}
comments-age-weeks = { $count ->
    [one] Hace una semana
   *[other] Hace { $count } semanas
}
comments-age-months = { $count ->
    [one] Hace un mes
   *[other] Hace { $count } meses
}
comments-age-years = { $count ->
    [one] Hace un año
   *[other] Hace { $count } años
}

# lyrics
lyrics-title = Letra
lyrics-idle = Reproduce algo para ver su letra
lyrics-loading = Buscando la letra…
lyrics-missing = No se encontró la letra, ¡lo sentimos!
lyrics-instrumental = Esta canción es instrumental
lyrics-failed = No se pudo conectar con el servicio de letras
lyrics-follow = Volver a seguir la canción
lyrics-copy = Copiar letra
lyrics-source = Letra de { $source }
lyrics-source-local = Letra del archivo local
lyrics-writers = Escrita por { $writers }
lyrics-submitter = Enviada por { $name }
lyrics-instrumental-break = Pausa instrumental
likers-one = Le gusta a { $first }
likers-two = Les gusta a { $first } y { $second }
likers-more = Les gusta a { $first }, { $second } y { $others ->
    [one] una persona más que sigues
   *[other] { $others } personas más que sigues
}
queue-total = { $count ->
    [one] { $count } pista, { $time }
   *[other] { $count } pistas, { $time }
}
queue-save-playlist = Guardar la cola como lista
queue-shuffle-upcoming = Mezclar lo que viene a continuación
queue-dedupe = Quitar canciones repetidas
player-sleep = Temporizador
player-ab-loop = Bucle A-B
mini-player-title = Minirreproductor de Kasana
mini-player-new = Abrir el minirreproductor
mini-player-main = Mostrar la ventana principal
menu-queue-move-top = Mover al principio de la cola
menu-queue-move-bottom = Mover al final de la cola
fs-edit-cover = Portada
fs-edit-meta = Título y artista
fs-edit-timeline = Línea de tiempo
fs-edit-controls = Controles
fs-edit-panel = Letra y cola
fs-edit-extras = Pestañas del panel
fs-edit-visualizer = Visualizador
fs-edit-lyrics = Panel de letra
fs-edit-queue = Panel de cola
fs-edit-clock = Reloj
fs-edit-up-next = A continuación
fs-edit-panel-closed = La letra y la cola se muestran aquí cuando una pestaña las abre
fs-edit-visualizer-idle = El visualizador se dibuja aquí mientras suena una canción
fs-up-next = A continuación
fs-up-next-none = No hay nada en la cola
fs-edit-hide = Ocultar
fs-edit-hide-tip = Ocultar este elemento. Vuelve a añadirlo desde la barra
fs-edit-smaller = Texto más pequeño
fs-edit-larger = Texto más grande
fs-edit-front = Traer al frente
fs-edit-back = Enviar al fondo
fs-edit-opacity = Opacidad
fs-edit-card = Tarjeta detrás
fs-edit-undo = Deshacer
fs-edit-redo = Rehacer
fs-edit-bar-move = Mover esta barra al otro borde
fs-edit-tray = Diseño de pantalla completa
fs-edit-hint-stock = Arrastra cualquier elemento, o su etiqueta, para moverlo donde quieras. Elige uno para cambiar su tamaño, su capa, su opacidad u ocultarlo
fs-edit-hint = Arrastra para mover; el tirador de la esquina cambia el tamaño. Mantén Alt para colocarlo libremente, las flechas lo ajustan, Supr lo oculta
fs-edit-add = Añadir
fs-edit-presets = Diseños guardados
fs-edit-preset-save = Guardar diseño
fs-edit-preset-forget = Olvidar este diseño
fs-edit-preset-default = Diseño
fs-edit-reset = Restablecer diseño
fs-edit-done = Listo
quick-jump-title = Saltar a un tiempo
quick-jump-hint = Tiempo, como 1:23
quick-jump-detail = Ahora en {$position} de {$total}. Escribe un tiempo como 1:23 o un número de segundos.
quick-jump-nothing = No suena nada a lo que saltar.
quick-jump-confirm = Saltar
quick-shortcuts-title = Atajos de teclado
quick-shortcuts-detail = Puedes cambiarlos en Ajustes, Atajos.
quick-shortcuts-close = Hecho
