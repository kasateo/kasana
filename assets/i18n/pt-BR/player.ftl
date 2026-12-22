# queue panel
queue-title = Fila
queue-history = Histórico
queue-now-playing = Tocando agora
queue-from = De
queue-from-radio = Rádio de { $name }
queue-next-in-queue = A seguir na fila
queue-up-next = A seguir
queue-reset = Redefinir
queue-clear = Limpar
queue-added-by = Adicionado por { $name }
queue-empty = Sua fila está vazia
queue-similar = Faixas semelhantes
queue-radio = Reprodução automática de faixas semelhantes
queue-recommended = Recomendada pelo aleatório inteligente
queue-return-playing = Voltar ao que está tocando

# player bar
player-nothing-playing = Nada tocando
player-shuffle = Aleatório
player-repeat = Repetir
player-repeat-all = Repetir tudo
player-repeat-one = Repetir uma
player-mute = Silenciar
player-unmute = Ativar som
player-previous = Faixa anterior
player-next = Próxima faixa
player-fullscreen = Tocando agora
player-fullscreen-leave = Sair do Tocando agora
player-time-left = -{ $time }
player-time-left-spoken = Tempo restante: { $time }
devices-this-computer = Este computador
devices-connecting = Conectando…
devices-jam-join = Entrar em uma Jam…
devices-jam-join-title = Entrar em uma Jam
devices-jam-join-detail = Cole o link que um amigo compartilhou com você
devices-jam-link-hint = Link da Jam
devices-jam-start = Iniciar uma Jam
devices-jam-copy = Copiar link da Jam
devices-jam-code-menu = Mostrar código QR
devices-jam-code-title = Escaneie para entrar na Jam de { $host }
devices-jam-code-title-anonymous = Escaneie para entrar na Jam
devices-jam-code-close = Fechar
devices-jam-leave = Sair da Jam
devices-jam-end = Encerrar Jam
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
devices-session-start = Iniciar uma sessão
devices-session-join = Entrar em uma sessão…
devices-session-join-title = Entrar em uma sessão
devices-session-join-detail = Digite o código que um amigo compartilhou com você
devices-session-join-confirm = Entrar
devices-session-code = Código da sessão
devices-session-code-menu = Mostrar código da sessão
devices-session-code-title = Código da sua sessão
devices-session-code-detail = Qualquer pessoa conectada ao { $provider } pode entrar com este código
devices-session-code-close = Concluído
devices-session-copy = Copiar código
devices-session-leave = Sair da sessão
devices-session-end = Encerrar sessão
devices-session-reconnecting = Reconectando…
devices-session-people = { $count ->
    [one] { $count } pessoa nesta sessão
   *[other] { $count } pessoas nesta sessão
}
fullscreen-artwork = Capa
fullscreen-panels = Visualizações de Tocando agora

# play button
play-pause = Pausar
play-resume = Retomar
signal-path-codec-alac = ALAC
signal-path-codec-pcm = PCM
signal-path-codec-other = Outro codec

# lyrics
lyrics-title = Letras
lyrics-idle = Toque algo para ver suas letras
lyrics-loading = Procurando letras…
lyrics-missing = Nenhuma letra encontrada, desculpe!
lyrics-instrumental = Esta música é instrumental
lyrics-failed = Não foi possível acessar o serviço de letras
lyrics-follow = Acompanhe a música novamente
lyrics-copy = Copiar letras
lyrics-source = Letras de { $source }
lyrics-source-local = Letras do arquivo local
lyrics-writers = Escrita por { $writers }
lyrics-instrumental-break = Trecho instrumental
queue-total = { $count ->
    [one] { $count } faixa, { $time }
   *[other] { $count } faixas, { $time }
}
queue-save-playlist = Salvar fila como playlist
queue-shuffle-upcoming = Embaralhar o que vem a seguir
queue-dedupe = Remover músicas repetidas
player-sleep = Timer para dormir
player-ab-loop = Repetição A-B
player-previous-station = Estação anterior
player-next-station = Próxima estação
player-session-looking = Procurando { $name } no seu serviço
player-session-held = Aguardando a Sessão passar de { $name }
devices-session-code-detail-any = Qualquer pessoa pode entrar com este código, em qualquer serviço que ouça
play-stop = Parar
comments-title = Comentários
comments-nothing = Toque algo para ler o que os ouvintes dizem sobre a música
comments-unsupported = O serviço desta música não tem comentários
comments-failed = Não foi possível carregar os comentários
comments-empty = Ninguém comentou esta música ainda
comments-closed = Os comentários estão desativados para esta música
comments-loading = Carregando mais comentários…
comments-row = { $name }: { $text }
comments-row-at = { $name } em { $time }: { $text }
comments-play-from = Tocar a partir de { $time }
comments-reply = Responder
comments-delete = Excluir
comments-artist = Artista
comments-liked-by = Curtido por { $name }
comments-replies = { $count ->
    [one] { $count } resposta
   *[other] { $count } respostas
}
comments-replies-hide = Ocultar respostas
comments-replies-more = Mais respostas
comments-read-more = Ler mais
comments-loading-replies = Carregando respostas…
comments-like = Curtir
comments-unlike = Remover curtida
comments-likes = { $count ->
    [one] { $count } curtida
   *[other] { $count } curtidas
}
comments-count = { $count ->
    [one] { $count } comentário
   *[other] { $count } comentários
}
comments-reposts = { $count ->
    [one] { $count } repost
   *[other] { $count } reposts
}
comments-repost = Repostar
comments-unrepost = Remover repost
comments-count-thousands = { $value } mil
comments-count-millions = { $value } mi
comments-write-hint = Escreva um comentário
comments-reply-hint = Escreva uma resposta
comments-replying = Respondendo a { $name }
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
likers-one = Curtido por { $first }
likers-two = Curtido por { $first } e { $second }
likers-more = Curtido por { $first }, { $second } e { $others ->
    [one] mais uma pessoa que você segue
   *[other] mais { $others } que você segue
}
mini-player-title = Mini player do Kasana
mini-player-new = Abrir mini player
mini-player-main = Mostrar janela principal
menu-queue-move-top = Mover para o início da fila
menu-queue-move-bottom = Mover para o fim da fila
fs-edit-cover = Capa
fs-edit-meta = Título e artista
fs-edit-timeline = Linha do tempo
fs-edit-controls = Controles
fs-edit-panel = Letras e fila
fs-edit-extras = Abas do painel
fs-edit-visualizer = Visualizador
fs-edit-lyrics = Painel de letras
fs-edit-queue = Painel da fila
fs-edit-clock = Relógio
fs-edit-up-next = A seguir
fs-edit-panel-closed = Letras e fila aparecem aqui quando uma aba as abre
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
fs-edit-tray = Layout da tela cheia
fs-edit-hint-stock = Arraste qualquer elemento, ou a etiqueta com o nome dele, para movê-lo para onde quiser. Escolha um para redimensionar, sobrepor, esmaecer ou ocultar
fs-edit-hint = Arraste para mover, a alça do canto redimensiona. Segure Alt para posicionar livremente, as setas ajustam, Delete oculta
fs-edit-add = Adicionar
fs-edit-presets = Layouts salvos
fs-edit-preset-save = Salvar layout
fs-edit-preset-forget = Esquecer este layout
fs-edit-preset-default = Layout
fs-edit-reset = Redefinir layout
fs-edit-done = Concluído
quick-jump-title = Ir para um tempo
quick-jump-hint = Tempo, como 1:23
quick-jump-detail = Agora em {$position} de {$total}. Digite um tempo como 1:23 ou um número de segundos.
quick-jump-nothing = Nada está tocando para pular.
quick-jump-confirm = Ir
quick-shortcuts-title = Atalhos de teclado
quick-shortcuts-detail = Você pode mudá-los em Configurações, Atalhos.
quick-shortcuts-close = Pronto
