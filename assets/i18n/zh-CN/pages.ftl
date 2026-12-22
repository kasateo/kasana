members-title = 成员
members-empty = 发起或加入一起听，即可看到谁在和你一起收听
members-picked = 将正在播放的歌曲加入了播放队列

# login
login-restoring = 正在检查已保存的会话…
login-authorizing = 正在浏览器中等待授权…
login-browser-confirmed = 登录完成。你可以返回 Kasana 了。
login-signed-in = 已登录为 { $name }
login-failed-title = 登录失败
login-window-title = 登录 { $provider }
login-problem-region = Spotify 不会从你所在的国家/地区开启会话。请从你的居住国家/地区登录，或更改 Spotify 账户上的国家/地区。
login-problem-credentials = 你为此服务保存的会话已失效。请重新登录以继续。
login-problem-password = 服务器不接受该用户名和密码。请检查后重试。
login-problem-network = Kasana 无法连接到音乐服务。请检查网络连接并重试。
login-problem-blocked = 音乐服务拒绝来自你所在网络的连接。如果你在使用 VPN，请尝试更换服务器或将其关闭。
login-problem-cancelled = 登录未在浏览器中获得批准，或已超时。请重新开始以完成登录。
login-problem-refused = Spotify 拒绝了登录请求。请稍等片刻后重试。
login-problem-premium = Kasana 通过 Spotify Premium 串流，而此账户没有 Premium。请使用 Premium 账户登录以继续。
login-problem-subscription = 此 Apple ID 没有有效的订阅。
login-subscription-check = 查看 Apple Music
login-sign-in = 使用 { $provider } 登录
login-connect-cookies = 手动粘贴 Cookies
login-cookie-open = 打开 { $provider }
login-cookie-submit = 继续
login-cookie-hint = 在此粘贴 Cookie 请求头
login-cookie-step-1 = 打开 music.youtube.com 并确保你已登录。使用无痕窗口效果最好。
login-cookie-step-2 = 按 F12，打开网络（Network）标签页并刷新页面。
login-cookie-step-3 = 选择任意名为“browse”或“next”的请求。
login-cookie-step-4 = 在标头（Headers）中，找到请求标头（Request Headers）下的 Cookie，右键点击并复制其值。
login-cookie-step-note = 请确保粘贴完整值，包括 SAPISID 和 __Secure-3PAPISID。
login-cookie-header-title = 粘贴你的 { $provider } Cookies 以完成登录
login-cookie-apple-step-3 = 选择任意发往 { $site } 的请求。
login-cookie-apple-note = 请确保粘贴完整值，包括 { $cookie }。
login-cookie-named-title = 粘贴你的 { $provider } Cookie 以完成登录
login-cookie-named-hint = 在此粘贴 Cookie 值
login-cookie-named-step-1 = 打开 { $site } 并确保你已登录。
login-cookie-named-step-2 = 按 F12，在 Firefox 中打开存储（Storage）标签页，或在 Chrome 中打开应用（Application）标签页。
login-cookie-named-step-3 = 展开 Cookies，选择 { $site }，然后找到名为 { $cookie } 的 Cookie。
login-cookie-named-step-4 = 双击其值并复制。
login-cookie-named-note = 只需 { $cookie } 的值即可。从网络（Network）标签页复制的完整 Cookie 请求头也可以。
login-guest-title = 访客模式
login-guest-use = 使用访客模式
login-usage-consent = 帮助我们估算有多少人使用 Kasana。
login-device-code = 在 { $url } 输入此代码
login-server-title = 连接到你的 Subsonic 服务器
login-server-detail = Navidrome、Gonic 或任意 OpenSubsonic 服务器。
login-server-hint = https://music.example.com
login-jellyfin-title = 连接到 Jellyfin
login-jellyfin-detail = 使用你的 Jellyfin 账户登录。
login-quick-connect = 使用快速连接登录
login-username-hint = 用户名
login-password-hint = 密码
login-server-submit = 登录
login-account-title = 选择一个账户
login-account-detail = 此会话登录了多个 Google 账户。请选择 Kasana 应使用的账户。
login-profile-title = 选择个人资料
login-profile-detail = 此账户有多个个人资料。请选择 Kasana 应使用的个人资料。
login-server-pick-title = 选择服务器
login-server-pick-detail = 此 Plex 账户可以使用多台服务器。请选择 Kasana 应从中播放的服务器。
login-library-title = 选择音乐库
login-library-detail = 此服务器有多个音乐库。请选择 Kasana 应显示的音乐库。
login-choose-title = 登录 { $provider }
login-choose-detail = 选择登录 { $provider } 的方式。
login-providers = 音乐服务
login-welcome-title = 欢迎使用 Kasana
login-welcome-detail = 你之后可以在设置中添加更多服务。
login-or = 或
login-offline-title = 离线
login-offline-use = 离线继续

# album and playlist pages

# artist page
artist-eyebrow = 歌手
artist-monthly-listeners = { $count ->
    [one] { $value } 位每月听众
   *[other] { $value } 位每月听众
}
artist-followers = { $count ->
   *[other] { $value } 位关注者
}
artist-popular = 热门
artist-popular-empty = 这位歌手暂无可播放内容
artist-favorite-songs = 你收藏的歌曲
artist-favorite-songs-count = { $count ->
   *[other] 收藏中有 { $count } 首歌曲
}
artist-releases = 发行作品
artist-filter-all = 全部
artist-filter-singles = 单曲
artist-filter-eps = EP
artist-appears-on = 收录于
album-also-like = 你可能也喜欢
album-label = ℗ { $label }

# user profile page
user-eyebrow = 个人资料
user-followers = { $count ->
    [one] { $value } 位关注者
   *[other] { $value } 位关注者
}
user-following = { $count ->
   *[other] 正在关注 { $value } 人
}
user-playlists = 公开播放列表
user-playlists-empty = 还没有公开播放列表

# home page
home-quick-picks = 快速推荐
home-quick-picks-empty = 收藏几首歌后，它们会显示在这里
home-recently-added = 最近添加
home-newest-releases = 最新发行
home-recently-played = 最近播放
home-most-played = 最常播放
home-favorite-albums = 收藏的专辑
home-artists = 歌手
home-collection-albums = 你音乐库中的专辑

# powerbar (quick search)
powerbar-title = 快速搜索
powerbar-open = 打开
powerbar-song = 前往歌曲

# search page
search-placeholder = 你想听什么？
search-browse = 浏览
search-submit = 搜索
search-open-link = 在 Kasana 中打开链接
search-recent = 最近搜索
search-forget = 从历史记录中移除
genre-empty = 这里暂时没有可显示的内容
search-best-match = 最佳匹配
search-no-matches = 无匹配结果
search-results = 结果
search-artists = 歌手
search-albums-playlists = 专辑和播放列表
search-tag = { $kind } ·
search-saved =
    { $count ->
        [one] 音乐库中有 { $count } 首歌曲
       *[other] 音乐库中有 { $count } 首歌曲
    }

# song page
song-eyebrow = 歌曲
song-view-album = 查看专辑
song-album-artist = 专辑歌手
song-position = 位置
song-label = 唱片公司
song-credits = 制作人员
song-performed-by = 表演者
song-tempo = 速度
song-language = 语言
song-explicit = 露骨内容
song-local = 本地文件
artist-about = 关于歌手
artist-about-fallback = 探索这位歌手的热门歌曲和发行作品。
artist-about-open = 前往歌手
song-copyright = © { $notice }
track-row-name = { $title }，{ $artists }

# tags
tags-edit-title = 编辑标签
tags-sheet-song = 歌曲
tags-sheet-album = 专辑
tags-sheet-details = 详情
tags-title = 标题
tags-artist = 歌手
tags-artists = 歌手
tags-add-artist = 添加歌手
tags-remove-artist = 移除此歌手
tags-track = 歌曲编号
tags-track-total = 发行歌曲总数
tags-disc = 碟片编号
tags-disc-total = 发行碟片总数
tags-album = 专辑
tags-album-artist = 专辑歌手
tags-year = 年份
tags-genre = 流派
tags-composer = 作曲家
tags-publisher = 发行商
tags-isrc = ISRC
tags-comment = 备注
tags-keep-dates = 保留文件日期

members-listens-on = { $name }，正在 { $service } 上收听
challenge-window-title = 向 { $provider } 证明你不是机器人
login-subsonic-hint = 适用于 Navidrome、Gonic 以及任何其他 OpenSubsonic 服务器。
folder-empty = 此文件夹为空
folder-missing = 此文件夹已不在你的音乐库中
release-countdown-heading = 发行倒计时
release-countdown-left =
    距发行还有 { $days ->
       *[other] { $days } 天
    } { $hours ->
       *[other] { $hours } 小时
    } { $minutes ->
       *[other] { $minutes } 分钟
    } { $seconds ->
       *[other] { $seconds } 秒
    }
release-countdown-days = { $count ->
       *[other] 天
    }
release-countdown-hours = { $count ->
       *[other] 小时
    }
release-countdown-minutes = { $count ->
       *[other] 分钟
    }
release-countdown-seconds = { $count ->
       *[other] 秒
    }
artist-playlists = 播放列表
album-more-by = { $artist } 的更多作品
album-similar-artists = 相似歌手
album-disc = 第 { $number } 张碟
album-disc-work = 第 { $number } 张碟 · { $work }
album-other-tracks = 其他曲目
powerbar-queue = 播放队列
genre-featured = 精选
search-songs-stations = 歌曲和电台
song-on-album = 收录于 { $album }
song-similar = 类似歌曲
song-waveform = 波形
song-yours = 你的数据
song-yours-plays = { $count ->
       *[other] 播放过 { $count } 次
}
song-yours-liked = 收藏于 { $date }
song-yours-playlists = { $count ->
       *[other] 在你的播放列表中
}
song-show-in-folder = 在文件夹中显示
song-streams-count = { $count ->
       *[other] { $shown } 次播放
}
song-description = 简介
song-credits-performance = 演出者
song-credits-writing = 作曲和作词
song-credits-production = 制作和工程
song-credits-sources = 来源
song-role-main-artist = 主要歌手
song-role-featured-artist = 特邀歌手
song-role-performer = 演出者
song-role-remixer = 混音师
song-role-actor = 演员
song-role-conductor = 指挥
song-role-orchestra = 管弦乐团
song-role-composer = 作曲
song-role-lyricist = 作词
song-role-writer = 创作者
song-role-arranger = 编曲
song-role-producer = 制作人
song-role-co-producer = 联合制作人
song-role-mixing-engineer = 混音工程师
song-role-mastering-engineer = 母带工程师
song-role-recording-engineer = 录音工程师
song-role-engineer = 工程师
song-role-publisher = 发行方
song-role-assistant-engineer = 助理工程师
song-role-executive-producer = 监制
song-role-vocalist = 主唱
song-role-background-vocalist = 和声
song-role-programmer = 编程
song-role-soloist = 独奏
song-role-choir = 合唱团
song-role-chorus-master = 合唱指挥
song-role-concertmaster = 乐团首席
tags-album-artists = 专辑歌手
releases-eyebrow = 来自你关注的歌手
releases-checking = 正在检查 { $total } 位歌手中的 { $done } 位
releases-filters = 发行类型
releases-filter-albums = 专辑
releases-filter-singles = 单曲和 EP
releases-filter-compilations = 合辑
releases-filter-appears-on = 参与作品
releases-empty = 这段时间内你关注的歌手没有新发行。
releases-no-artists = 关注歌手后，他们的新发行会显示在这里。
releases-filtered = 没有这些类型的发行。
releases-not-loaded = 无法加载新发行。
releases-load-more = 加载更多
releases-this-week = 本周
releases-last-week = 上周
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
releases-unsupported = 此服务暂不支持新发行。
releases-guest = 访客模式下无法使用新发行。未登录账户时，Kasana 无法得知你关注了哪些歌手。
releases-offline = 请重新连接以完成新发行的加载。
releases-incomplete = 部分歌手的发行无法加载。
song-fans = 乐迷
song-fans-boards = 乐迷榜
song-fans-top = 最多
song-fans-first = 最早
song-fans-top-caption = 播放次数最多
song-fans-first-caption = 发行后前 { $days ->
       *[other] { $days } 天
    }播放次数最多
song-fan-plays = { $count ->
       *[other] 播放 { $shown } 次
}
duplicates-open = 重复项
duplicates-title = 重复歌曲
duplicates-none = 本地音乐库中未发现重复歌曲
duplicates-summary = 有 { $groups } 首歌曲出现多次（多出 { $copies } 个副本）
duplicates-more = 还有 { $count } 项
duplicates-hide = 隐藏多余副本，直到下次扫描
