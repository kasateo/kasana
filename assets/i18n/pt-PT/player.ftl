# queue panel
queue-title = Fila
queue-history = Histórico
queue-now-playing = Em reprodução
queue-from = De
queue-from-radio = Rádio de { $name }
queue-next-in-queue = A seguir na fila
queue-up-next = A seguir
queue-reset = Repor
queue-clear = Limpar
queue-added-by = Adicionado por { $name }
queue-empty = A sua fila está vazia
queue-similar = Faixas semelhantes
queue-radio = Reprodução automática de faixas semelhantes
queue-recommended = Recomendada pelo aleatório inteligente
queue-return-playing = Voltar ao que está a tocar

# player bar
player-nothing-playing = Nada em reprodução
player-shuffle = Aleatório
player-repeat = Repetir
player-repeat-all = Repetir tudo
player-repeat-one = Repetir uma
player-mute = Silenciar
player-unmute = Ativar som
player-previous = Faixa anterior
player-next = Faixa seguinte
player-fullscreen = Em reprodução
player-fullscreen-leave = Sair de Em reprodução
player-time-left = -{ $time }
player-time-left-spoken = Faltam { $time }
devices-this-computer = Este computador
devices-connecting = A ligar…
devices-jam-join = Entrar numa Jam…
devices-jam-join-title = Entrar numa Jam
devices-jam-join-detail = Cole a ligação que um amigo partilhou consigo
devices-jam-link-hint = Ligação da Jam
devices-jam-start = Iniciar uma Jam
devices-jam-copy = Copiar ligação da Jam
devices-jam-code-menu = Mostrar código QR
devices-jam-code-title = Digitalize para entrar na Jam de { $host }
devices-jam-code-title-anonymous = Digitalize para entrar na Jam
devices-jam-code-close = Fechar
devices-jam-leave = Sair da Jam
devices-jam-end = Terminar Jam
devices-jam-host = Anfitrião
devices-jam-you = Você
devices-jam-remove = Remover
devices-jam-people = { $count ->
    [one] { $count } pessoa nesta Jam
   *[other] { $count } pessoas nesta Jam
    }
devices-jam-remove-member = Remover { $name }
devices-jam-invite-title = Entrar na Jam de { $host }?
devices-jam-invite-title-anonymous = Entrar nesta Jam?
devices-jam-invite-detail = { $count ->
    [one] { $count } pessoa já está nesta Jam.
   *[other] { $count } pessoas já estão nesta Jam.
}
devices-jam-invite-join = Entrar
player-sessions = Sessões
devices-spotify-jams = Jams do Spotify
devices-session-start = Iniciar uma Sessão
devices-session-join = Entrar numa Sessão…
devices-session-join-title = Entrar numa Sessão
devices-session-join-detail = Introduza o código que um amigo partilhou consigo
devices-session-join-confirm = Entrar
devices-session-code = Código da Sessão
devices-session-code-menu = Mostrar código da Sessão
devices-session-code-title = O código da sua Sessão
devices-session-code-detail = Qualquer pessoa com sessão iniciada no { $provider } pode entrar com este código
devices-session-code-close = Concluído
devices-session-copy = Copiar código
devices-session-leave = Sair da Sessão
devices-session-end = Terminar Sessão
devices-session-reconnecting = A restabelecer a ligação…
devices-session-people = { $count ->
    [one] { $count } pessoa nesta Sessão
   *[other] { $count } pessoas nesta Sessão
    }
fullscreen-artwork = Capa
fullscreen-panels = Vistas Em reprodução

# play button
play-pause = Pausar
play-resume = Retomar
signal-path-codec-alac = ALAC
signal-path-codec-pcm = PCM
signal-path-codec-other = Outro codec

# lyrics
lyrics-title = Letras
lyrics-idle = Toque algo para ver as letras
lyrics-loading = A procurar letras…
lyrics-missing = Nenhuma letra encontrada, lamentamos!
lyrics-instrumental = Esta música é instrumental
lyrics-failed = Não foi possível aceder ao serviço de letras
lyrics-follow = Acompanhe a música novamente
lyrics-copy = Copiar letra
lyrics-source = Letras de { $source }
lyrics-source-local = Letras do ficheiro local
lyrics-writers = Escrita por { $writers }
lyrics-instrumental-break = Pausa instrumental
queue-total = { $count ->
    [one] { $count } faixa, { $time }
   *[other] { $count } faixas, { $time }
}
queue-save-playlist = Guardar fila como playlist
queue-shuffle-upcoming = Misturar o que vem a seguir
queue-dedupe = Remover músicas repetidas
player-sleep = Temporizador de sono
player-ab-loop = Repetição A-B
player-previous-station = Estação anterior
player-next-station = Próxima estação
player-session-looking = A procurar { $name } no seu serviço
player-session-held = A aguardar a Sessão passar de { $name }
devices-session-code-detail-any = Qualquer pessoa pode entrar com este código, em qualquer serviço que ouça
play-stop = Parar
comments-title = Comentários
comments-nothing = Reproduza algo para ler o que os ouvintes dizem sobre a música
comments-unsupported = O serviço desta música não tem comentários
comments-failed = Não foi possível carregar os comentários
comments-empty = Ninguém comentou esta música ainda
comments-closed = Os comentários estão desativados para esta música
comments-loading = A carregar mais comentários…
comments-row = { $name }: { $text }
comments-row-at = { $name } em { $time }: { $text }
comments-play-from = Tocar a partir de { $time }
comments-reply = Responder
comments-delete = Eliminar
comments-artist = Artista
comments-liked-by = { $name } gostou
comments-replies = { $count ->
    [one] { $count } resposta
   *[other] { $count } respostas
}
comments-replies-hide = Ocultar respostas
comments-replies-more = Mais respostas
comments-read-more = Ler mais
comments-loading-replies = A carregar respostas…
comments-like = Gostar
comments-unlike = Remover gosto
comments-likes = { $count ->
    [one] { $count } gosto
   *[other] { $count } gostos
}
comments-count = { $count ->
    [one] { $count } comentário
   *[other] { $count } comentários
}
comments-reposts = { $count ->
    [one] { $count } republicação
   *[other] { $count } republicações
}
comments-repost = Republicar
comments-unrepost = Remover republicação
comments-count-thousands = { $value } mil
comments-count-millions = { $value } mi
comments-write-hint = Escreva um comentário
comments-reply-hint = Escreva uma resposta
comments-replying = A responder a { $name }
comments-reply-cancel = Cancelar a resposta
comments-send = Enviar
comments-post-failed = Não foi possível publicar o comentário
comments-age-minutes = { $count ->
    [one] Há um minuto
   *[other] Há { $count } minutos
}
comments-age-hours = { $count ->
    [one] Há uma hora
   *[other] Há { $count } horas
}
comments-age-days = { $count ->
    [one] Há um dia
   *[other] Há { $count } dias
}
comments-age-weeks = { $count ->
    [one] Há uma semana
   *[other] Há { $count } semanas
}
comments-age-months = { $count ->
    [one] Há um mês
   *[other] Há { $count } meses
}
comments-age-years = { $count ->
    [one] Há um ano
   *[other] Há { $count } anos
}
lyrics-submitter = Enviada por { $name }
likers-one = { $first } gostou
likers-two = { $first } e { $second } gostaram
likers-more = { $first }, { $second } e { $others ->
    [one] mais uma pessoa que segue
   *[other] mais { $others } que segue
} gostaram
mini-player-title = Mini leitor do Kasana
mini-player-new = Abrir mini leitor
mini-player-main = Mostrar janela principal
menu-queue-move-top = Mover para o início da fila
menu-queue-move-bottom = Mover para o fim da fila
fs-edit-cover = Capa
fs-edit-meta = Título e artista
fs-edit-timeline = Linha do tempo
fs-edit-controls = Controlos
fs-edit-panel = Letras e fila
fs-edit-extras = Separadores do painel
fs-edit-visualizer = Visualizador
fs-edit-lyrics = Painel de letras
fs-edit-queue = Painel da fila
fs-edit-clock = Relógio
fs-edit-up-next = A seguir
fs-edit-panel-closed = Letras e fila aparecem aqui quando um separador os abre
fs-edit-visualizer-idle = O visualizador é desenhado aqui enquanto uma música toca
fs-up-next = A seguir
fs-up-next-none = Nada na fila
fs-edit-hide = Ocultar
fs-edit-hide-tip = Ocultar este elemento. Adicione-o de volta pela barra
fs-edit-smaller = Texto menor
fs-edit-larger = Texto maior
fs-edit-front = Trazer para a frente
fs-edit-back = Enviar para trás
fs-edit-opacity = Opacidade
fs-edit-card = Cartão por trás
fs-edit-undo = Desfazer
fs-edit-redo = Refazer
fs-edit-bar-move = Mover esta barra para a outra borda
fs-edit-tray = Layout do ecrã inteiro
fs-edit-hint-stock = Arraste qualquer elemento, ou a etiqueta com o nome dele, para movê-lo para onde quiser. Escolha um para redimensionar, sobrepor, atenuar ou ocultar
fs-edit-hint = Arraste para mover, a alça do canto redimensiona. Segure Alt para posicionar livremente, as setas ajustam, Delete oculta
fs-edit-add = Adicionar
fs-edit-presets = Layouts guardados
fs-edit-preset-save = Guardar layout
fs-edit-preset-forget = Esquecer este layout
fs-edit-preset-default = Layout
fs-edit-reset = Repor layout
fs-edit-done = Concluído
quick-jump-title = Ir para um instante
quick-jump-hint = Tempo, como 1:23
quick-jump-detail = Agora em {$position} de {$total}. Escreva um tempo como 1:23 ou um número de segundos.
quick-jump-nothing = Nada está a tocar para saltar.
quick-jump-confirm = Ir
quick-shortcuts-title = Atalhos de teclado
quick-shortcuts-detail = Pode alterá-los em Definições, Atalhos.
quick-shortcuts-close = Concluído
