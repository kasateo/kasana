# queue panel
queue-title = Queue
queue-history = History
queue-now-playing = Now playing
queue-from = From
queue-from-radio = { $name } radio
queue-next-in-queue = Next in queue
queue-up-next = Up next
queue-reset = Reset
queue-clear = Clear
queue-total = { $count ->
    [one] { $count } song, { $time }
   *[other] { $count } songs, { $time }
}
queue-save-playlist = Save queue as playlist
queue-shuffle-upcoming = Shuffle what is up next
queue-dedupe = Remove repeated songs
queue-added-by = Added by { $name }
queue-empty = Your queue is empty
queue-similar = Similar songs
queue-radio = Autoplay similar songs
queue-recommended = Recommended by smart shuffle
queue-return-playing = Back to now playing

# player bar
player-nothing-playing = Nothing playing
player-shuffle = Shuffle
player-shuffle-on = Shuffle on
player-shuffle-smart = Smart shuffle
player-repeat = Repeat
player-repeat-all = Repeat all
player-repeat-one = Repeat one
player-sleep = Sleep timer
player-ab-loop = A-B loop
player-mute = Mute
player-unmute = Unmute
player-previous = Previous song
player-next = Next song
player-previous-station = Previous station
player-next-station = Next station
player-fullscreen = Now playing
player-fullscreen-leave = Leave Now playing
player-time-left = -{ $time }
player-time-left-spoken = { $time } left
devices-this-computer = This computer
devices-connecting = Connecting…
devices-jam-join = Join a Jam…
devices-jam-join-title = Join a Jam
devices-jam-join-detail = Paste the link a friend shared with you
devices-jam-link-hint = Jam link
devices-jam-start = Start a Jam
devices-jam-copy = Copy Jam link
devices-jam-code-menu = Show QR code
devices-jam-code-title = Scan to join { $host }'s Jam
devices-jam-code-title-anonymous = Scan to join the Jam
devices-jam-code-close = Close
devices-jam-leave = Leave Jam
devices-jam-end = End Jam
devices-jam-host = Host
devices-jam-you = You
devices-jam-remove = Remove
devices-jam-people = { $count ->
    [one] { $count } person in this Jam
   *[other] { $count } people in this Jam
    }
devices-jam-remove-member = Remove { $name }
devices-jam-invite-title = Join { $host }'s Jam?
devices-jam-invite-title-anonymous = Join this Jam?
devices-jam-invite-detail = { $count ->
    [one] { $count } person is already in this Jam.
   *[other] { $count } people are already in this Jam.
}
devices-jam-invite-join = Join
player-sessions = Sessions
devices-spotify-jams = Spotify Jams
devices-session-start = Start a Session
devices-session-join = Join a Session…
devices-session-join-title = Join a Session
devices-session-join-detail = Enter the code a friend shared with you
devices-session-join-confirm = Join
player-session-looking = Looking for { $name } on your service
player-session-held = Waiting until the Session moves on from { $name }
devices-session-code = Session code
devices-session-code-menu = Show Session code
devices-session-code-title = Your Session code
devices-session-code-detail = Anyone signed in to { $provider } can join with this code
devices-session-code-detail-any = Anyone can join with this code, whichever service they listen on
devices-session-code-close = Done
devices-session-copy = Copy code
devices-session-leave = Leave Session
devices-session-end = End Session
devices-session-reconnecting = Reconnecting…
devices-session-people = { $count ->
    [one] { $count } person in this Session
   *[other] { $count } people in this Session
    }
fullscreen-artwork = Artwork
fullscreen-panels = Now playing views

# play button
play-pause = Pause
play-stop = Stop
play-resume = Resume
signal-path-codec-alac = ALAC
signal-path-codec-pcm = PCM
signal-path-codec-other = Other codec

# comments
comments-title = Comments
comments-nothing = Play something to read what listeners say about it
comments-unsupported = This song's service keeps no comments
comments-failed = Could not load the comments
comments-empty = Nobody has commented on this song yet
comments-closed = Comments are turned off for this song
comments-loading = Loading more comments…
comments-row = { $name }: { $text }
comments-row-at = { $name } at { $time }: { $text }
comments-play-from = Play from { $time }
comments-reply = Reply
comments-delete = Delete
comments-artist = Artist
comments-liked-by = Liked by { $name }
comments-replies = { $count ->
    [one] { $count } reply
   *[other] { $count } replies
}
comments-replies-hide = Hide replies
comments-replies-more = More replies
comments-read-more = Read more
comments-loading-replies = Loading replies…
comments-like = Like
comments-unlike = Remove like
comments-likes = { $count ->
    [one] { $count } like
   *[other] { $count } likes
}
comments-count = { $count ->
    [one] { $count } comment
   *[other] { $count } comments
}
comments-reposts = { $count ->
    [one] { $count } repost
   *[other] { $count } reposts
}
comments-repost = Repost
comments-unrepost = Remove repost
comments-count-thousands = { $value }K
comments-count-millions = { $value }M
comments-write-hint = Write a comment
comments-reply-hint = Write a reply
comments-replying = Replying to { $name }
comments-reply-cancel = Cancel the reply
comments-send = Send
comments-post-failed = Could not post the comment
comments-age-minutes = { $count ->
    [one] A minute ago
   *[other] { $count } minutes ago
}
comments-age-hours = { $count ->
    [one] An hour ago
   *[other] { $count } hours ago
}
comments-age-days = { $count ->
    [one] A day ago
   *[other] { $count } days ago
}
comments-age-weeks = { $count ->
    [one] A week ago
   *[other] { $count } weeks ago
}
comments-age-months = { $count ->
    [one] A month ago
   *[other] { $count } months ago
}
comments-age-years = { $count ->
    [one] A year ago
   *[other] { $count } years ago
}

# lyrics
lyrics-title = Lyrics
lyrics-idle = Play something to see its lyrics
lyrics-loading = Looking for lyrics…
lyrics-missing = No lyrics found, sorry!
lyrics-instrumental = This song is instrumental
lyrics-failed = Could not reach the lyrics service
lyrics-follow = Follow the song again
lyrics-copy = Copy lyrics
lyrics-source = Lyrics from { $source }
lyrics-source-local = Lyrics from the local file
lyrics-writers = Written by { $writers }
lyrics-submitter = Submitted by { $name }
lyrics-instrumental-break = Instrumental break
likers-one = Liked by { $first }
likers-two = Liked by { $first } and { $second }
likers-more = Liked by { $first }, { $second } and { $others ->
    [one] one more you follow
   *[other] { $others } more you follow
}

mini-player-title = Kasana mini player
mini-player-new = Open mini player
mini-player-main = Show main window
menu-queue-move-top = Move to top of the queue
menu-queue-move-bottom = Move to end of the queue
fs-edit-cover = Cover
fs-edit-meta = Title and artist
fs-edit-timeline = Timeline
fs-edit-controls = Controls
fs-edit-panel = Lyrics and queue
fs-edit-extras = Panel tabs
fs-edit-visualizer = Visualizer
fs-edit-lyrics = Lyrics panel
fs-edit-queue = Queue panel
fs-edit-clock = Clock
fs-edit-up-next = Up next
fs-edit-panel-closed = Lyrics and queue show here when a tab opens them
fs-edit-visualizer-idle = The visualizer draws here while a song plays
fs-up-next = Up next
fs-up-next-none = Nothing queued
fs-edit-hide = Hide
fs-edit-hide-tip = Hide this element. Add it back from the bar
fs-edit-smaller = Smaller text
fs-edit-larger = Larger text
fs-edit-front = Bring to front
fs-edit-back = Send to back
fs-edit-opacity = Opacity
fs-edit-card = Card behind it
fs-edit-undo = Undo
fs-edit-redo = Redo
fs-edit-bar-move = Move this bar to the other edge
fs-edit-tray = Fullscreen layout
fs-edit-hint-stock = Drag any element, or its name tag, to move it anywhere. Pick one to resize, layer, fade or hide it
fs-edit-hint = Drag to move, the corner handle resizes. Hold Alt to place freely, arrows nudge, Delete hides
fs-edit-add = Add
fs-edit-presets = Saved layouts
fs-edit-preset-save = Save layout
fs-edit-preset-forget = Forget this layout
fs-edit-preset-default = Layout
fs-edit-reset = Reset layout
fs-edit-done = Done
quick-jump-title = Jump to a time
quick-jump-hint = Time, such as 1:23
quick-jump-detail = Now at { $position } of { $total }. Type a time such as 1:23, or a number of seconds.
quick-jump-nothing = Nothing is playing to jump in.
quick-jump-confirm = Jump
quick-shortcuts-title = Keyboard shortcuts
quick-shortcuts-detail = Change any of them under Settings, Keybinds.
quick-shortcuts-close = Done

# the audio stream, as volume mixers list it
output-stream-track = Kasana · { $title } - { $artists }
output-stream-title = Kasana · { $title }
