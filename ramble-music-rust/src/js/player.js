/**
 * 播放器模块
 * 管理 HTML5 Audio 播放、进度、音量、播放列表
 */

const Player = {
    audio: null,
    currentSong: null,
    playlist: [],
    playlistIndex: -1,
    history: [],
    playMode: 'list', // list | single | random
    isPlaying: false,
    volume: 0.7,
    updateTimer: null,

    init() {
        this.audio = new Audio();
        this.audio.volume = this.volume;
        this.audio.crossOrigin = 'anonymous';

        // 事件监听
        this.audio.addEventListener('timeupdate', () => this.onTimeUpdate());
        this.audio.addEventListener('loadedmetadata', () => this.onLoaded());
        this.audio.addEventListener('ended', () => this.onEnded());
        this.audio.addEventListener('error', (e) => this.onError(e));
        this.audio.addEventListener('play', () => this.onPlay());
        this.audio.addEventListener('pause', () => this.onPause());
        this.audio.addEventListener('waiting', () => this.onWaiting());
        this.audio.addEventListener('canplay', () => this.onCanPlay());

        // 加载历史
        this.loadHistory();
        this.loadPlaylist();

        // UI 事件
        this.bindUI();
        this.renderHistory();
        this.renderPlaylist();
    },

    bindUI() {
        // 播放/暂停
        document.getElementById('btnPlay').addEventListener('click', () => this.togglePlay());

        // 上一首/下一首
        document.getElementById('btnPrev').addEventListener('click', () => this.prev());
        document.getElementById('btnNext').addEventListener('click', () => this.next());

        // 进度条点击
        const progBar = document.getElementById('progressBar');
        progBar.addEventListener('click', (e) => {
            const rect = progBar.getBoundingClientRect();
            const ratio = (e.clientX - rect.left) / rect.width;
            const time = ratio * (this.audio.duration || 0);
            this.seek(time);
        });

        // 进度条拖拽
        let isDragging = false;
        progBar.addEventListener('mousedown', (e) => {
            isDragging = true;
            const rect = progBar.getBoundingClientRect();
            const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
            this.seek(ratio * (this.audio.duration || 0));
        });
        document.addEventListener('mousemove', (e) => {
            if (!isDragging) return;
            const rect = progBar.getBoundingClientRect();
            const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
            this.updateProgressUI(ratio * (this.audio.duration || 0));
        });
        document.addEventListener('mouseup', () => {
            if (isDragging) {
                isDragging = false;
                const progBar = document.getElementById('progressBar');
                // Already seeked on mousedown
            }
        });

        // 音量
        const volSlider = document.getElementById('volumeSlider');
        volSlider.addEventListener('click', (e) => {
            const rect = volSlider.getBoundingClientRect();
            const ratio = (e.clientX - rect.left) / rect.width;
            this.setVolume(ratio);
        });

        document.getElementById('btnVolume').addEventListener('click', () => {
            this.toggleMute();
        });

        // 播放模式
        document.getElementById('btnPlayMode').addEventListener('click', () => {
            this.cyclePlayMode();
        });

        // 收藏
        document.getElementById('btnFavorite').addEventListener('click', () => {
            this.toggleFavorite();
        });
    },

    /** 加载并播放 URL */
    async play(song, url) {
        if (this.currentSong && this.currentSong.id === song.id) {
            // 同一首歌，切换播放/暂停
            this.togglePlay();
            return;
        }

        this.currentSong = song;
        this.updateTrackInfo();

        // 添加到播放列表
        await this.addToPlaylist(song);

        // 播放
        this.audio.src = url;
        this.audio.load();
        try {
            await this.audio.play();
        } catch (err) {
            console.warn('Play failed:', err.message);
        }
    },

    /** 切换播放/暂停 */
    togglePlay() {
        if (!this.currentSong) return;

        if (this.audio.paused) {
            this.audio.play().catch(() => {});
        } else {
            this.audio.pause();
        }
    },

    /** 停止 */
    stop() {
        this.audio.pause();
        this.audio.currentTime = 0;
        this.isPlaying = false;
        document.getElementById('playIcon').innerHTML = '&#9654;';
    },

    /** 跳转 */
    seek(time) {
        if (this.audio.duration) {
            this.audio.currentTime = Math.max(0, Math.min(time, this.audio.duration));
        }
    },

    /** 上一首 */
    prev() {
        if (this.playlist.length === 0) return;
        if (this.playlist.length === 1) {
            this.seek(0);
            return;
        }

        switch (this.playMode) {
            case 'random':
                this.playlistIndex = Math.floor(Math.random() * this.playlist.length);
                break;
            default:
                this.playlistIndex = (this.playlistIndex - 1 + this.playlist.length) % this.playlist.length;
                break;
        }

        this.playFromPlaylist(this.playlistIndex);
    },

    /** 下一首 */
    next() {
        if (this.playlist.length === 0) return;
        if (this.playlist.length === 1 && this.playMode === 'single') {
            this.seek(0);
            this.audio.play().catch(() => {});
            return;
        }

        switch (this.playMode) {
            case 'single':
                this.seek(0);
                this.audio.play().catch(() => {});
                return;
            case 'random':
                this.playlistIndex = Math.floor(Math.random() * this.playlist.length);
                break;
            default:
                this.playlistIndex = (this.playlistIndex + 1) % this.playlist.length;
                break;
        }

        this.playFromPlaylist(this.playlistIndex);
    },

    /** 从播放列表指定位置播放 */
    async playFromPlaylist(index) {
        const song = this.playlist[index];
        if (!song) return;

        const platform = App.state.platform || 'wy';
        const quality = App.state.quality || '128k';

        try {
            const result = await Api.getPlayUrl(song, platform, quality);
            await this.play(song, result.url);
        } catch (err) {
            Toast.show('获取播放链接失败: ' + err, 'error');
        }
    },

    /** 添加到播放列表 */
    async addToPlaylist(song) {
        // 检查是否已存在
        const exists = this.playlist.findIndex(s => s.id === song.id);
        if (exists >= 0) {
            this.playlistIndex = exists;
        } else {
            this.playlist.push({ ...song });
            this.playlistIndex = this.playlist.length - 1;
        }
        this.savePlaylist();
        this.renderPlaylist();

        // 添加到历史
        await this.addToHistory(song);
    },

    /** 从播放列表移除 */
    removeFromPlaylist(index) {
        if (index === this.playlistIndex) {
            // 正在播放当前曲目，不能删除
            return;
        }
        this.playlist.splice(index, 1);
        if (this.playlistIndex > index) {
            this.playlistIndex--;
        }
        this.savePlaylist();
        this.renderPlaylist();
    },

    /** 添加到历史 */
    async addToHistory(song) {
        // 去重
        this.history = this.history.filter(s => s.id !== song.id);
        this.history.unshift({ ...song, playedAt: Date.now() });
        // 保留最近100条
        if (this.history.length > 100) this.history = this.history.slice(0, 100);
        this.saveHistory();
        this.renderHistory();
    },

    /** 设置音量 */
    setVolume(vol) {
        this.volume = Math.max(0, Math.min(1, vol));
        this.audio.volume = this.volume;
        document.getElementById('volumeFill').style.width = `${this.volume * 100}%`;
    },

    /** 切换静音 */
    toggleMute() {
        if (this.audio.volume > 0) {
            this._lastVolume = this.audio.volume;
            this.audio.volume = 0;
            document.getElementById('volumeFill').style.width = '0%';
            document.getElementById('volumeIcon').innerHTML = '&#128264;';
        } else {
            const vol = this._lastVolume || 0.7;
            this.audio.volume = vol;
            document.getElementById('volumeFill').style.width = `${vol * 100}%`;
            document.getElementById('volumeIcon').innerHTML = '&#128266;';
        }
    },

    /** 切换播放模式 */
    cyclePlayMode() {
        const modes = ['list', 'single', 'random'];
        const icons = { list: '&#128256;', single: '&#128257;', random: '&#128258;' };
        const titles = { list: '列表循环', single: '单曲循环', random: '随机播放' };

        const idx = modes.indexOf(this.playMode);
        this.playMode = modes[(idx + 1) % modes.length];
        document.getElementById('playModeIcon').innerHTML = icons[this.playMode];
        document.getElementById('btnPlayMode').title = titles[this.playMode];

        Toast.show(titles[this.playMode]);
    },

    /** 切换收藏 */
    toggleFavorite() {
        const btn = document.getElementById('btnFavorite');
        btn.classList.toggle('favorited');
        const fav = btn.classList.contains('favorited');
        btn.innerHTML = fav ? '&#9829;' : '&#9825;';
        Toast.show(fav ? '已收藏' : '已取消收藏');
    },

    // ── 事件回调 ──────────────────────
    onTimeUpdate() {
        if (!this.audio.duration) return;
        this.updateProgressUI(this.audio.currentTime);
    },

    onLoaded() {
        document.getElementById('timeTotal').textContent = this.formatTime(this.audio.duration || 0);
    },

    onEnded() {
        this.next();
    },

    onError(e) {
        console.error('Audio error:', e);
        Toast.show('播放出错，尝试下一首', 'error');
        setTimeout(() => this.next(), 1000);
    },

    onPlay() {
        this.isPlaying = true;
        document.getElementById('playIcon').innerHTML = '&#10074;&#10074;';
    },

    onPause() {
        this.isPlaying = false;
        document.getElementById('playIcon').innerHTML = '&#9654;';
    },

    onWaiting() {
        // Buffering indicator could go here
    },

    onCanPlay() {
        // Ready to play
    },

    // ── UI 更新 ───────────────────────
    updateProgressUI(currentTime) {
        const dur = this.audio.duration || 0;
        const ratio = dur > 0 ? currentTime / dur : 0;

        document.getElementById('progressFill').style.width = `${ratio * 100}%`;
        document.getElementById('timeCurrent').textContent = this.formatTime(currentTime);
    },

    updateTrackInfo() {
        if (!this.currentSong) {
            document.getElementById('trackName').textContent = '未在播放';
            document.getElementById('trackArtist').textContent = '选择一首歌曲开始';
            return;
        }

        document.getElementById('trackName').textContent = this.currentSong.name;
        document.getElementById('trackArtist').textContent = this.currentSong.singer;

        // 封面
        const cover = document.getElementById('trackCover');
        if (this.currentSong.picUrl) {
            cover.innerHTML = `<img src="${this.currentSong.picUrl}" alt="" />`;
        } else {
            cover.innerHTML = '<span class="cover-placeholder">&#9835;</span>';
        }
    },

    renderPlaylist() {
        const container = document.getElementById('playlistSongs');
        const empty = document.getElementById('playlistEmpty');

        if (this.playlist.length === 0) {
            if (container) container.innerHTML = '';
            if (empty) empty.style.display = 'flex';
            return;
        }

        if (empty) empty.style.display = 'none';

        if (container) {
            container.innerHTML = this.playlist.map((song, i) => {
                const isPlaying = i === this.playlistIndex && this.isPlaying;
                return `
                <div class="song-item ${isPlaying ? 'playing' : ''}" data-index="${i}">
                    <span class="song-index">${i + 1}</span>
                    <span class="song-play-btn" data-action="play" data-index="${i}">&#9654;</span>
                    <div class="song-cover">
                        ${song.picUrl ? `<img src="${song.picUrl}" alt="" />` : '<span class="cover-placeholder">&#9835;</span>'}
                    </div>
                    <div class="song-info">
                        <div class="song-name">${this.escapeHtml(song.name)}</div>
                        <div class="song-meta">
                            <span>${this.escapeHtml(song.singer)}</span>
                            ${song.albumName ? `<span>${this.escapeHtml(song.albumName)}</span>` : ''}
                        </div>
                    </div>
                    <span class="song-duration">${this.formatTime(song.duration)}</span>
                    <div class="song-actions">
                        <button class="song-action-btn" data-action="remove" data-index="${i}" title="移除">&#10005;</button>
                    </div>
                </div>`;
            }).join('');

            // 事件委托
            container.querySelectorAll('[data-action="play"]').forEach(btn => {
                btn.addEventListener('click', (e) => {
                    e.stopPropagation();
                    this.playFromPlaylist(parseInt(btn.dataset.index));
                });
            });

            container.querySelectorAll('[data-action="remove"]').forEach(btn => {
                btn.addEventListener('click', (e) => {
                    e.stopPropagation();
                    this.removeFromPlaylist(parseInt(btn.dataset.index));
                });
            });

            container.querySelectorAll('.song-item').forEach(item => {
                item.addEventListener('click', () => {
                    this.playFromPlaylist(parseInt(item.dataset.index));
                });
            });
        }
    },

    renderHistory() {
        const container = document.getElementById('historySongs');
        const empty = document.getElementById('historyEmpty');

        if (this.history.length === 0) {
            if (container) container.innerHTML = '';
            if (empty) empty.style.display = 'flex';
            return;
        }

        if (empty) empty.style.display = 'none';

        if (container) {
            container.innerHTML = this.history.slice(0, 30).map((song, i) => `
                <div class="song-item" data-id="${song.id}">
                    <span class="song-index">${i + 1}</span>
                    <span class="song-play-btn" data-action="play-history">&#9654;</span>
                    <div class="song-cover">
                        ${song.picUrl ? `<img src="${song.picUrl}" alt="" />` : '<span class="cover-placeholder">&#9835;</span>'}
                    </div>
                    <div class="song-info">
                        <div class="song-name">${this.escapeHtml(song.name)}</div>
                        <div class="song-meta">
                            <span>${this.escapeHtml(song.singer)}</span>
                        </div>
                    </div>
                    <span class="song-duration">${this.formatTime(song.duration)}</span>
                </div>
            `).join('');

            container.querySelectorAll('.song-item').forEach(item => {
                item.addEventListener('click', () => {
                    const song = this.history.find(s => s.id === item.dataset.id);
                    if (song) this.addToPlaylist(song).then(() => this.playFromPlaylist(this.playlist.length - 1));
                });
            });
        }
    },

    // ── 持久化 ────────────────────────
    savePlaylist() {
        try {
            localStorage.setItem('lingmusic_playlist', JSON.stringify(this.playlist));
        } catch (e) {}
    },

    loadPlaylist() {
        try {
            const data = localStorage.getItem('lingmusic_playlist');
            if (data) this.playlist = JSON.parse(data);
        } catch (e) {
            this.playlist = [];
        }
    },

    saveHistory() {
        try {
            localStorage.setItem('lingmusic_history', JSON.stringify(this.history));
        } catch (e) {}
    },

    loadHistory() {
        try {
            const data = localStorage.getItem('lingmusic_history');
            if (data) this.history = JSON.parse(data);
        } catch (e) {
            this.history = [];
        }
    },

    // ── 工具 ──────────────────────────
    formatTime(seconds) {
        const s = Math.floor(seconds || 0);
        const m = Math.floor(s / 60);
        const sec = s % 60;
        return `${m.toString().padStart(2, '0')}:${sec.toString().padStart(2, '0')}`;
    },

    escapeHtml(str) {
        const div = document.createElement('div');
        div.textContent = str || '';
        return div.innerHTML;
    }
};

window.Player = Player;
