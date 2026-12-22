# queue panel
queue-title = 播放佇列
queue-history = 歷史紀錄
queue-now-playing = 正在播放
queue-from = 來自
queue-from-radio = { $name } 電台
queue-next-in-queue = 播放佇列中的下一首
queue-up-next = 接下來播放
queue-reset = 重設
queue-clear = 清空
queue-added-by = 由 { $name } 新增
queue-empty = 播放佇列為空
queue-similar = 相似歌曲
queue-radio = 自動播放相似歌曲
queue-recommended = 由智慧隨機播放推薦
queue-return-playing = 返回正在播放

# player bar
player-nothing-playing = 未播放
player-shuffle = 隨機播放
player-repeat = 循環
player-repeat-all = 全部循環
player-repeat-one = 單曲循環
player-mute = 靜音
player-unmute = 取消靜音
player-previous = 上一首
player-next = 下一首
player-fullscreen = 正在播放
player-fullscreen-leave = 退出正在播放
player-time-left = -{ $time }
player-time-left-spoken = 剩餘 { $time }
devices-this-computer = 此電腦
devices-connecting = 正在連線…
devices-jam-join = 加入 Jam…
devices-jam-join-title = 加入 Jam
devices-jam-join-detail = 貼上好友分享給你的連結
devices-jam-link-hint = Jam 連結
devices-jam-start = 發起 Jam
devices-jam-copy = 複製 Jam 連結
devices-jam-code-menu = 顯示QR 碼
devices-jam-code-title = 掃描 QR 碼加入 { $host } 的 Jam
devices-jam-code-title-anonymous = 掃描 QR 碼加入 Jam
devices-jam-code-close = 關閉
devices-jam-leave = 退出 Jam
devices-jam-end = 結束 Jam
devices-jam-host = 主持人
devices-jam-you = 你
devices-jam-remove = 移除
devices-jam-people = { $count ->
   *[other] 此 Jam 中有 { $count } 人
    }
devices-jam-remove-member = 移除 { $name }
devices-jam-invite-title = 加入 { $host } 的 Jam？
devices-jam-invite-title-anonymous = 加入此 Jam？
devices-jam-invite-detail = { $count ->
    [one] 已有 { $count } 人在此 Jam 中。
   *[other] 已有 { $count } 人在此 Jam 中。
}
devices-jam-invite-join = 加入
player-sessions = 一起聽
devices-spotify-jams = Spotify Jam
devices-session-start = 發起一起聽
devices-session-join = 加入一起聽…
devices-session-join-title = 加入一起聽
devices-session-join-detail = 輸入好友分享給你的代碼
devices-session-join-confirm = 加入
player-session-looking = 正在你的服務中尋找 { $name }
player-session-held = 等待一起聽換到 { $name } 之後的歌曲
devices-session-code = 一起聽代碼
devices-session-code-menu = 顯示一起聽代碼
devices-session-code-title = 你的一起聽代碼
devices-session-code-detail = 任何登入了 { $provider } 的人都可以用此代碼加入
devices-session-code-detail-any = 任何人都可以用此代碼加入，不論使用哪個串流服務
devices-session-code-close = 完成
devices-session-copy = 複製代碼
devices-session-leave = 退出一起聽
devices-session-end = 結束一起聽
devices-session-reconnecting = 正在重新連線…
devices-session-people = { $count ->
   *[other] { $count } 人正在一起聽
    }
fullscreen-artwork = 封面
fullscreen-panels = 正在播放檢視

# play button
play-pause = 暫停
play-resume = 繼續播放
signal-path-codec-alac = ALAC
signal-path-codec-pcm = PCM
signal-path-codec-other = 其他編解碼器
comments-title = 留言
comments-nothing = 播放歌曲即可閱讀聽眾的留言
comments-unsupported = 這首歌的服務不提供留言
comments-failed = 無法載入留言
comments-empty = 還沒有人留言
comments-closed = 這首歌已關閉留言
comments-loading = 正在載入更多留言…
comments-row = { $name }：{ $text }
comments-row-at = { $name }（{ $time }）：{ $text }
comments-play-from = 從 { $time } 開始播放
comments-reply = 回覆
comments-delete = 刪除
comments-artist = 藝人
comments-liked-by = { $name } 喜歡
comments-replies = { $count ->
   *[other] { $count } 則回覆
}
comments-replies-hide = 隱藏回覆
comments-replies-more = 更多回覆
comments-read-more = 顯示更多
comments-loading-replies = 正在載入回覆…
comments-like = 喜歡
comments-unlike = 取消喜歡
comments-likes = { $count ->
   *[other] { $count } 個喜歡
}
comments-count = { $count ->
   *[other] { $count } 則留言
}
comments-reposts = { $count ->
   *[other] { $count } 次轉發
}
comments-repost = 轉發
comments-unrepost = 取消轉發
comments-count-thousands = { $value }K
comments-count-millions = { $value }M
comments-write-hint = 寫下留言
comments-reply-hint = 寫下回覆
comments-replying = 正在回覆 { $name }
comments-reply-cancel = 取消回覆
comments-send = 送出
comments-post-failed = 無法發布留言
comments-age-minutes = { $count ->
   *[other] { $count } 分鐘前
}
comments-age-hours = { $count ->
   *[other] { $count } 小時前
}
comments-age-days = { $count ->
   *[other] { $count } 天前
}
comments-age-weeks = { $count ->
   *[other] { $count } 週前
}
comments-age-months = { $count ->
   *[other] { $count } 個月前
}
comments-age-years = { $count ->
   *[other] { $count } 年前
}

# lyrics
lyrics-title = 歌詞
lyrics-idle = 播放一些內容以檢視歌詞
lyrics-loading = 正在查詢歌詞…
lyrics-missing = 抱歉，未找到歌詞！
lyrics-instrumental = 這首歌是純音樂
lyrics-failed = 無法連線到歌詞服務
lyrics-follow = 重新跟隨歌曲
lyrics-copy = 複製歌詞
lyrics-source = 歌詞來自 { $source }
lyrics-source-local = 歌詞來自本機檔案
lyrics-writers = 由 { $writers } 創作
lyrics-submitter = 由 { $name } 提供
lyrics-instrumental-break = 間奏
likers-one = { $first } 喜歡
likers-two = { $first } 和 { $second } 喜歡
likers-more = { $first }、{ $second } 和你追蹤的其他 { $others ->
   *[other] { $others } 人
} 喜歡
# radio playback
player-previous-station = 上一個電台
player-next-station = 下一個電台
play-stop = 停止


queue-total = { $count ->
       *[other] { $count } 首歌曲，{ $time }
}
queue-save-playlist = 將佇列儲存為播放清單
queue-shuffle-upcoming = 隨機排列接下來的歌曲
queue-dedupe = 移除重複的歌曲
player-sleep = 睡眠定時
player-ab-loop = A-B 循環
mini-player-title = Kasana 迷你播放器
mini-player-new = 開啟迷你播放器
mini-player-main = 顯示主視窗
menu-queue-move-top = 移到佇列頂端
menu-queue-move-bottom = 移到佇列尾端
fs-edit-cover = 封面
fs-edit-meta = 標題與藝人
fs-edit-timeline = 進度列
fs-edit-controls = 控制按鈕
fs-edit-panel = 歌詞與播放佇列
fs-edit-extras = 面板分頁
fs-edit-visualizer = 視覺效果
fs-edit-lyrics = 歌詞面板
fs-edit-queue = 播放佇列面板
fs-edit-clock = 時鐘
fs-edit-up-next = 接下來播放
fs-edit-panel-closed = 透過分頁開啟後，歌詞與播放佇列會顯示在這裡
fs-edit-visualizer-idle = 播放歌曲時，視覺效果會繪製在這裡
fs-up-next = 接下來播放
fs-up-next-none = 佇列中沒有歌曲
fs-edit-hide = 隱藏
fs-edit-hide-tip = 隱藏此元素。可從列中重新加入
fs-edit-smaller = 縮小文字
fs-edit-larger = 放大文字
fs-edit-front = 移到最上層
fs-edit-back = 移到最下層
fs-edit-opacity = 不透明度
fs-edit-card = 背景卡片
fs-edit-undo = 復原
fs-edit-redo = 取消復原
fs-edit-bar-move = 將此列移到另一側邊緣
fs-edit-tray = 全螢幕版面
fs-edit-hint-stock = 拖曳任何元素或其名稱標籤即可移到任意位置。選取後可調整大小、層級、淡化或隱藏
fs-edit-hint = 拖曳移動，拖曳角落的控點調整大小。按住 Alt 可自由擺放，方向鍵微調，Delete 隱藏
fs-edit-add = 加入
fs-edit-presets = 已儲存的版面
fs-edit-preset-save = 儲存版面
fs-edit-preset-forget = 刪除此版面
fs-edit-preset-default = 版面
fs-edit-reset = 重設版面
fs-edit-done = 完成
quick-jump-title = 跳至指定時間
quick-jump-hint = 時間，例如 1:23
quick-jump-detail = 目前 {$position} / {$total}。請輸入如 1:23 的時間或秒數。
quick-jump-nothing = 沒有正在播放的曲目可跳轉。
quick-jump-confirm = 跳轉
quick-shortcuts-title = 鍵盤快速鍵
quick-shortcuts-detail = 可在設定的快速鍵頁面中變更。
quick-shortcuts-close = 完成
