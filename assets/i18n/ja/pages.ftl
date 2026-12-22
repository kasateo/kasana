members-title = メンバー
members-empty = セッションを開始するか参加すると、一緒に聴いている人がここに表示されます
members-picked = 再生中の曲を追加しました

# login
login-restoring = 保存されたセッションを確認しています…
login-authorizing = ブラウザでの承認を待っています…
login-browser-confirmed = サインインが完了しました。Kasana に戻ってください。
login-signed-in = { $name } としてサインイン中
login-failed-title = サインインに失敗しました
login-window-title = { $provider } にサインイン
login-problem-region = 現在いる国からは Spotify のセッションを開始できません。居住国からサインインするか、Spotify アカウントの国設定を変更してください。
login-problem-credentials = このサービスに保存されたセッションは無効になっています。続けるにはもう一度サインインしてください。
login-problem-password = サーバーがユーザー名とパスワードを受け付けませんでした。確認してもう一度お試しください。
login-problem-network = 音楽サービスに接続できませんでした。インターネット接続を確認してもう一度お試しください。
login-problem-blocked = 音楽サービスがお使いのネットワークからの接続を拒否しています。VPN を使っている場合は、別のサーバーに切り替えるかオフにしてください。
login-problem-cancelled = ブラウザでサインインが承認されなかったか、時間切れになりました。最初からやり直してください。
login-problem-refused = Spotify がサインインを拒否しました。しばらく待ってからもう一度お試しください。
login-problem-premium = Kasana は Spotify Premium でストリーミングしますが、このアカウントは Premium プランに加入していません。続けるには Premium アカウントでサインインしてください。
login-problem-subscription = この Apple ID には有効なサブスクリプションがありません。
login-subscription-check = Apple Music を確認
login-sign-in = { $provider } でサインイン
login-connect-cookies = Cookie を手動で貼り付け
login-cookie-open = { $provider } を開く
login-cookie-submit = 続行
login-cookie-hint = Cookie リクエストヘッダーをここに貼り付け
login-cookie-step-1 = music.youtube.com を開き、サインインしていることを確認します。シークレット ウィンドウが最適です。
login-cookie-step-2 = F12 を押して Network タブを開き、ページを再読み込みします。
login-cookie-step-3 = 「browse」または「next」という名前のリクエストを選択します。
login-cookie-step-4 = Headers の Request Headers にある Cookie を右クリックし、その値をコピーします。
login-cookie-step-note = 値全体を貼り付けてください。リクエストの Cookies パネルでは不十分で、値に SAPISID と __Secure-3PAPISID が含まれている必要があります。
login-cookie-header-title = サインインを完了するには { $provider } の Cookie を貼り付けてください
login-cookie-apple-step-3 = { $site } へのリクエストをどれか選択します。
login-cookie-apple-note = { $cookie } を含め、値全体を貼り付けてください。
login-cookie-named-title = サインインを完了するには { $provider } の Cookie を貼り付けてください
login-cookie-named-hint = Cookie の値をここに貼り付け
login-cookie-named-step-1 = { $site } を開き、サインインしていることを確認します。
login-cookie-named-step-2 = F12 を押し、Firefox では Storage タブ、Chrome では Application タブを開きます。
login-cookie-named-step-3 = Cookies を展開して { $site } を選び、{ $cookie } という名前の Cookie を探します。
login-cookie-named-step-4 = その値をダブルクリックしてコピーします。
login-cookie-named-note = { $cookie } の値だけで十分です。Network タブからコピーした Cookie ヘッダー全体でも構いません。
login-guest-title = ゲストモード
login-guest-use = ゲストモードを使う
login-usage-consent = Kasana の利用者数の推計にご協力ください。
login-device-code = { $url } でこのコードを入力してください
login-server-title = Subsonic サーバーに接続
login-server-detail = Navidrome、Gonic、またはその他の OpenSubsonic サーバー。
login-server-hint = https://music.example.com
login-jellyfin-title = Jellyfin に接続
login-jellyfin-detail = Jellyfin のアカウントでサインインしてください。
login-quick-connect = Quick Connect でサインイン
login-username-hint = ユーザー名
login-password-hint = パスワード
login-server-submit = サインイン
login-account-title = アカウントを選択
login-account-detail = このセッションは複数の Google アカウントにサインインしています。Kasana が使うアカウントを選んでください。
login-profile-title = プロフィールを選択
login-profile-detail = このアカウントには複数のプロフィールがあります。Kasana が使うものを選んでください。
login-server-pick-title = サーバーを選択
login-server-pick-detail = この Plex アカウントは複数のサーバーを利用できます。Kasana が再生に使うものを選んでください。
login-library-title = 音楽ライブラリを選択
login-library-detail = このサーバーには複数の音楽ライブラリがあります。Kasana に表示するものを選んでください。
login-choose-title = { $provider } にサインイン
login-choose-detail = { $provider } へのサインイン方法を選んでください。
login-providers = 音楽サービス
login-welcome-title = Kasana へようこそ
login-welcome-detail = サービスはあとから設定で追加できます。
login-or = または
login-offline-title = オフライン
login-offline-use = オフラインで続ける

# album and playlist pages

# artist page
artist-eyebrow = アーティスト
artist-monthly-listeners = { $count ->
   *[other] 月間リスナー { $value }人
}
artist-followers = { $count ->
   *[other] フォロワー { $value }人
}
artist-popular = 人気の曲
artist-popular-empty = このアーティストにはまだ再生できる曲がありません
artist-favorite-songs = お気に入りの曲
artist-favorite-songs-count = { $count ->
   *[other] お気に入りに { $count }曲
}
artist-releases = リリース
artist-filter-all = すべて
artist-filter-singles = シングル
artist-filter-eps = EP
artist-appears-on = 参加作品
album-also-like = おすすめ
album-label = ℗ { $label }

# user profile page
user-eyebrow = プロフィール
user-followers = { $count ->
   *[other] フォロワー { $value }人
}
user-following = { $count ->
   *[other] フォロー中 { $value }人
}
user-playlists = 公開プレイリスト
user-playlists-empty = 公開プレイリストはまだありません

# home page
home-quick-picks = クイックピック
home-quick-picks-empty = 何曲かお気に入りに追加するとここに表示されます
home-recently-added = 最近追加した項目
home-newest-releases = 最新リリース
home-recently-played = 最近再生した項目
home-most-played = よく再生した項目
home-favorite-albums = お気に入りのアルバム
home-artists = アーティスト
home-collection-albums = コレクションのアルバム

# powerbar (quick search)
powerbar-title = クイック検索
powerbar-open = 開く
powerbar-song = 曲を表示

# search page
search-placeholder = 何を聴きたいですか？
search-browse = ブラウズ
search-submit = 検索
search-open-link = Kasana でリンクを開く
search-recent = 最近の検索
search-forget = 履歴から削除
genre-empty = ここにはまだ何もありません
search-best-match = ベストマッチ
search-no-matches = 一致する項目がありません
search-results = 検索結果
search-artists = アーティスト
search-albums-playlists = アルバムとプレイリスト
search-tag = { $kind } ·
search-saved =
    { $count ->
       *[other] ライブラリに { $count }曲
    }

# song page
song-eyebrow = 曲
song-view-album = アルバムを表示
song-album-artist = アルバムアーティスト
song-position = 順位
song-label = レーベル
song-credits = クレジット
song-performed-by = 演奏者
song-tempo = テンポ
song-language = 言語
song-explicit = 露骨な表現あり
song-local = ローカルファイル
artist-about = アーティストについて
artist-about-fallback = アーティストの人気曲やリリースを見てみましょう。
artist-about-open = アーティストを表示
song-copyright = © { $notice }
track-row-name = { $artists } の { $title }

# tags
tags-edit-title = タグを編集
tags-sheet-song = 曲
tags-sheet-album = アルバム
tags-sheet-details = 詳細
tags-title = タイトル
tags-artist = アーティスト
tags-artists = アーティスト
tags-add-artist = アーティストを追加
tags-remove-artist = このアーティストを削除
tags-track = トラック番号
tags-track-total = リリースの曲数
tags-disc = ディスク番号
tags-disc-total = リリースのディスク数
tags-album = アルバム
tags-album-artist = アルバムアーティスト
tags-year = 年
tags-genre = ジャンル
tags-composer = 作曲者
tags-publisher = 発行元
tags-isrc = ISRC
tags-comment = コメント
tags-keep-dates = ファイルの日付を保持

members-listens-on = { $name }（{ $service } で再生中）
challenge-window-title = { $provider } にロボットではないことを証明してください
login-subsonic-hint = Navidrome、Gonic、その他の OpenSubsonic サーバー向けです。
folder-empty = このフォルダは空です
folder-missing = このフォルダはライブラリにありません
release-countdown-heading = リリースまでのカウントダウン
release-countdown-left =
    公開まで{ $days ->
       *[other] { $days }日
    }{ $hours ->
       *[other] { $hours }時間
    }{ $minutes ->
       *[other] { $minutes }分
    }{ $seconds ->
       *[other] { $seconds }秒
    }
release-countdown-days = { $count ->
       *[other] 日
    }
release-countdown-hours = { $count ->
       *[other] 時間
    }
release-countdown-minutes = { $count ->
       *[other] 分
    }
release-countdown-seconds = { $count ->
       *[other] 秒
    }
artist-playlists = プレイリスト
album-more-by = { $artist } のその他の作品
album-similar-artists = 似ているアーティスト
album-disc = ディスク { $number }
album-disc-work = ディスク { $number } · { $work }
album-other-tracks = その他の曲
powerbar-queue = 再生キュー
genre-featured = 注目
search-songs-stations = 曲とラジオ局
song-on-album = { $album } 収録
song-similar = この曲に似た曲
song-waveform = 波形
song-yours = あなたの記録
song-yours-plays = { $count ->
       *[other] { $count }回再生
}
song-yours-liked = { $date } にお気に入りに追加
song-yours-playlists = { $count ->
       *[other] あなたのプレイリストに入っています
}
song-show-in-folder = フォルダで表示
song-streams-count = { $count ->
       *[other] { $shown }回ストリーミング
}
song-description = 説明
song-credits-performance = 演奏
song-credits-writing = 作曲・作詞
song-credits-production = プロダクション・エンジニアリング
song-credits-sources = 情報源
song-role-main-artist = メインアーティスト
song-role-featured-artist = フィーチャリングアーティスト
song-role-performer = パフォーマー
song-role-remixer = リミキサー
song-role-actor = 俳優
song-role-conductor = 指揮者
song-role-orchestra = オーケストラ
song-role-composer = 作曲
song-role-lyricist = 作詞
song-role-writer = ライター
song-role-arranger = 編曲
song-role-producer = プロデューサー
song-role-co-producer = コプロデューサー
song-role-mixing-engineer = ミキシングエンジニア
song-role-mastering-engineer = マスタリングエンジニア
song-role-recording-engineer = レコーディングエンジニア
song-role-engineer = エンジニア
song-role-publisher = 出版社
song-role-assistant-engineer = アシスタントエンジニア
song-role-executive-producer = エグゼクティブプロデューサー
song-role-vocalist = ボーカル
song-role-background-vocalist = バックボーカル
song-role-programmer = プログラミング
song-role-soloist = ソリスト
song-role-choir = 合唱
song-role-chorus-master = 合唱指揮
song-role-concertmaster = コンサートマスター
tags-album-artists = アルバムアーティスト
releases-eyebrow = フォロー中のアーティストから
releases-checking = { $total } 組中 { $done } 組のアーティストを確認中
releases-filters = リリースの種類
releases-filter-albums = アルバム
releases-filter-singles = シングルと EP
releases-filter-compilations = コンピレーション
releases-filter-appears-on = 参加作品
releases-empty = この期間にフォロー中のアーティストの新作はありません。
releases-no-artists = アーティストをフォローすると、新作がここに表示されます。
releases-filtered = この種類のリリースはありません。
releases-not-loaded = 新着リリースを読み込めませんでした。
releases-load-more = さらに読み込む
releases-this-week = 今週
releases-last-week = 先週
releases-month = { $month ->
    [1] 1月
    [2] 2月
    [3] 3月
    [4] 4月
    [5] 5月
    [6] 6月
    [7] 7月
    [8] 8月
    [9] 9月
    [10] 10月
    [11] 11月
   *[12] 12月
}
releases-month-year = { $year }年{ releases-month }
releases-unsupported = このサービスは新着リリースにまだ対応していません。
releases-guest = ゲストモードでは新着リリースを利用できません。サインインしていないと、Kasana はフォロー中のアーティストを確認できません。
releases-offline = 新着リリースの読み込みを完了するには再接続してください。
releases-incomplete = 一部のアーティストのリリースを読み込めませんでした。
song-fans = ファン
song-fans-boards = ファンボード
song-fans-top = トップ
song-fans-first = 最初
song-fans-top-caption = いちばん多く再生した人
song-fans-first-caption = リリース後 { $days ->
       *[other] { $days }日間
    } でいちばん多く再生した人
song-fan-plays = { $count ->
       *[other] { $shown }回再生
}
duplicates-open = 重複
duplicates-title = 重複した曲
duplicates-none = ローカルライブラリに重複した曲は見つかりませんでした
duplicates-summary = { $groups }曲が複数回登場しています（余分なコピーは{ $copies }件）
duplicates-more = ほか{ $count }件
duplicates-hide = 次回のスキャンまで余分なコピーを隠す
