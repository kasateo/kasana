# queue panel
queue-title = 播放队列
queue-history = 历史记录
queue-now-playing = 正在播放
queue-from = 来自
queue-from-radio = { $name } 电台
queue-next-in-queue = 播放队列中的下一首
queue-up-next = 接下来播放
queue-reset = 重置
queue-clear = 清空
queue-added-by = 由 { $name } 添加
queue-empty = 播放队列为空
queue-similar = 相似歌曲
queue-radio = 自动播放相似歌曲
queue-recommended = 由智能随机播放推荐
queue-return-playing = 返回正在播放

# player bar
player-nothing-playing = 未播放
player-shuffle = 随机播放
player-repeat = 循环
player-repeat-all = 全部循环
player-repeat-one = 单曲循环
player-mute = 静音
player-unmute = 取消静音
player-previous = 上一首
player-next = 下一首
player-fullscreen = 正在播放
player-fullscreen-leave = 退出正在播放
player-time-left = -{ $time }
player-time-left-spoken = 剩余 { $time }
devices-this-computer = 此电脑
devices-connecting = 正在连接…
devices-jam-join = 加入 Jam…
devices-jam-join-title = 加入 Jam
devices-jam-join-detail = 粘贴好友分享给你的链接
devices-jam-link-hint = Jam 链接
devices-jam-start = 发起 Jam
devices-jam-copy = 复制 Jam 链接
devices-jam-code-menu = 显示二维码
devices-jam-code-title = 扫码加入 { $host } 的 Jam
devices-jam-code-title-anonymous = 扫码加入 Jam
devices-jam-code-close = 关闭
devices-jam-leave = 退出 Jam
devices-jam-end = 结束 Jam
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
player-sessions = 一起听
devices-spotify-jams = Spotify Jam
devices-session-start = 发起一起听
devices-session-join = 加入一起听…
devices-session-join-title = 加入一起听
devices-session-join-detail = 输入好友分享给你的代码
devices-session-join-confirm = 加入
devices-session-code = 一起听代码
devices-session-code-menu = 显示一起听代码
devices-session-code-title = 你的一起听代码
devices-session-code-detail = 任何登录了 { $provider } 的人都可以用此代码加入
devices-session-code-close = 完成
devices-session-copy = 复制代码
devices-session-leave = 退出一起听
devices-session-end = 结束一起听
devices-session-reconnecting = 正在重新连接…
devices-session-people = { $count ->
   *[other] { $count } 人正在一起听
    }
fullscreen-artwork = 封面
fullscreen-panels = 正在播放视图

# play button
play-pause = 暂停
play-resume = 继续播放
signal-path-codec-alac = ALAC
signal-path-codec-pcm = PCM
signal-path-codec-other = 其他编解码器

# lyrics
lyrics-title = 歌词
lyrics-idle = 播放一些内容以查看歌词
lyrics-loading = 正在查找歌词…
lyrics-missing = 抱歉，未找到歌词！
lyrics-instrumental = 这首歌是纯音乐
lyrics-failed = 无法连接到歌词服务
lyrics-follow = 重新跟随歌曲
lyrics-copy = 复制歌词
lyrics-source = 歌词来自 { $source }
lyrics-source-local = 歌词来自本地文件
lyrics-writers = 由 { $writers } 创作
lyrics-instrumental-break = 间奏

queue-total = { $count ->
       *[other] { $count } 首歌曲，{ $time }
}
queue-save-playlist = 将队列保存为播放列表
queue-shuffle-upcoming = 随机排列接下来的歌曲
queue-dedupe = 移除重复歌曲
player-sleep = 睡眠定时
player-ab-loop = A-B 循环
player-previous-station = 上一个电台
player-next-station = 下一个电台
player-session-looking = 正在你的服务中查找 { $name }
player-session-held = 等待一起听进行到 { $name } 之后
devices-session-code-detail-any = 无论使用哪个服务，任何人都可以通过此代码加入
play-stop = 停止
comments-title = 评论
comments-nothing = 播放内容后即可查看听众的评论
comments-unsupported = 这首歌所在的服务不提供评论
comments-failed = 无法加载评论
comments-empty = 这首歌还没有评论
comments-closed = 这首歌已关闭评论
comments-loading = 正在加载更多评论…
comments-row = { $name }：{ $text }
comments-row-at = { $name } 在 { $time }：{ $text }
comments-play-from = 从 { $time } 开始播放
comments-reply = 回复
comments-delete = 删除
comments-artist = 歌手
comments-liked-by = { $name } 点赞
comments-replies = { $count ->
       *[other] { $count } 条回复
}
comments-replies-hide = 隐藏回复
comments-replies-more = 更多回复
comments-read-more = 展开
comments-loading-replies = 正在加载回复…
comments-like = 点赞
comments-unlike = 取消点赞
comments-likes = { $count ->
       *[other] { $count } 个赞
}
comments-count = { $count ->
       *[other] { $count } 条评论
}
comments-reposts = { $count ->
       *[other] { $count } 次转发
}
comments-repost = 转发
comments-unrepost = 取消转发
comments-count-thousands = { $value }K
comments-count-millions = { $value }M
comments-write-hint = 写评论
comments-reply-hint = 写回复
comments-replying = 回复 { $name }
comments-reply-cancel = 取消回复
comments-send = 发送
comments-post-failed = 无法发表评论
comments-age-minutes = { $count ->
       *[other] { $count } 分钟前
}
comments-age-hours = { $count ->
       *[other] { $count } 小时前
}
comments-age-days = { $count ->
       *[other] { $count } 天前
}
comments-age-weeks = { $count ->
       *[other] { $count } 周前
}
comments-age-months = { $count ->
       *[other] { $count } 个月前
}
comments-age-years = { $count ->
       *[other] { $count } 年前
}
lyrics-submitter = 由 { $name } 提交
likers-one = { $first } 点赞
likers-two = { $first } 和 { $second } 点赞
likers-more = { $first }、{ $second } 和你关注的 { $others ->
       *[other] 另外 { $others } 人
    }点赞
mini-player-title = Kasana 迷你播放器
mini-player-new = 打开迷你播放器
mini-player-main = 显示主窗口
menu-queue-move-top = 移到队列顶部
menu-queue-move-bottom = 移到队列末尾
fs-edit-cover = 封面
fs-edit-meta = 标题和歌手
fs-edit-timeline = 进度条
fs-edit-controls = 控制按钮
fs-edit-panel = 歌词和播放队列
fs-edit-extras = 面板标签
fs-edit-visualizer = 可视化效果
fs-edit-lyrics = 歌词面板
fs-edit-queue = 播放队列面板
fs-edit-clock = 时钟
fs-edit-up-next = 接下来播放
fs-edit-panel-closed = 通过标签打开后，歌词和播放队列会显示在这里
fs-edit-visualizer-idle = 播放歌曲时，可视化效果会绘制在这里
fs-up-next = 接下来播放
fs-up-next-none = 队列中没有歌曲
fs-edit-hide = 隐藏
fs-edit-hide-tip = 隐藏此元素。可从栏中重新添加
fs-edit-smaller = 减小文字
fs-edit-larger = 增大文字
fs-edit-front = 置于顶层
fs-edit-back = 置于底层
fs-edit-opacity = 不透明度
fs-edit-card = 背景卡片
fs-edit-undo = 撤销
fs-edit-redo = 重做
fs-edit-bar-move = 将此栏移到另一侧边缘
fs-edit-tray = 全屏布局
fs-edit-hint-stock = 拖动任意元素或其名称标签即可移到任何位置。选中后可调整大小、层级、淡化或隐藏
fs-edit-hint = 拖动移动，拖动角上的手柄调整大小。按住 Alt 可自由放置，方向键微调，Delete 隐藏
fs-edit-add = 添加
fs-edit-presets = 已保存的布局
fs-edit-preset-save = 保存布局
fs-edit-preset-forget = 删除此布局
fs-edit-preset-default = 布局
fs-edit-reset = 重置布局
fs-edit-done = 完成
quick-jump-title = 跳转到指定时间
quick-jump-hint = 时间，例如 1:23
quick-jump-detail = 当前 {$position} / {$total}。请输入如 1:23 的时间或秒数。
quick-jump-nothing = 没有正在播放的曲目可跳转。
quick-jump-confirm = 跳转
quick-shortcuts-title = 键盘快捷键
quick-shortcuts-detail = 可在设置的快捷键页面中更改。
quick-shortcuts-close = 完成
