/**
 * 搜索模块
 */

const Search = {
    currentKeyword: '',
    results: [],
    searchTimer: null,

    init() {
        const input = document.getElementById('searchInput');
        const clearBtn = document.getElementById('searchClear');

        // 输入事件（带防抖）
        input.addEventListener('input', () => {
            const val = input.value.trim();
            clearBtn.style.display = val ? 'flex' : 'none';

            // 防抖搜索
            clearTimeout(this.searchTimer);
            if (val.length > 0) {
                this.searchTimer = setTimeout(() => this.doSearch(val), 400);
            } else {
                this.clearResults();
            }
        });

        // 回车立即搜索
        input.addEventListener('keydown', (e) => {
            if (e.key === 'Enter') {
                clearTimeout(this.searchTimer);
                const val = input.value.trim();
                if (val) this.doSearch(val);
            }
        });

        // 清除按钮
        clearBtn.addEventListener('click', () => {
            input.value = '';
            clearBtn.style.display = 'none';
            this.clearResults();
            input.focus();
        });

        // 热门标签
        document.querySelectorAll('.tag').forEach(tag => {
            tag.addEventListener('click', () => {
                const keyword = tag.dataset.keyword;
                input.value = keyword;
                clearBtn.style.display = 'flex';
                this.doSearch(keyword);
            });
        });

        // 聚焦快捷键 Ctrl+K
        document.addEventListener('keydown', (e) => {
            if ((e.ctrlKey || e.metaKey) && e.key === 'k') {
                e.preventDefault();
                input.focus();
                input.select();
            }
        });
    },

    async doSearch(keyword) {
        if (!keyword) return;

        this.currentKeyword = keyword;
        this.showLoading();
        this.hideEmpty();
        this.hideError();

        try {
            const result = await Api.searchSongs(keyword, 30, 0);
            this.results = result.songs || [];
            this.renderResults();
        } catch (err) {
            console.error('Search failed:', err);
            this.showError(err.toString());
        } finally {
            this.hideLoading();
        }
    },

    renderResults() {
        const container = document.getElementById('songList');

        if (this.results.length === 0) {
            this.showEmpty();
            return;
        }

        document.getElementById('searchResults').style.display = 'block';
        document.getElementById('resultsCount').textContent = `共 ${this.results.length} 首`;

        container.innerHTML = this.results.map((song, i) => {
            const isPlaying = Player.currentSong && Player.currentSong.id === song.id && Player.isPlaying;
            return `
            <div class="song-item ${isPlaying ? 'playing' : ''}" data-id="${song.id}" data-index="${i}">
                <span class="song-index">${i + 1}</span>
                <span class="song-play-btn" data-action="play" data-index="${i}">&#9654;</span>
                <div class="song-cover">
                    ${song.picUrl ? `<img src="${song.picUrl}" alt="" loading="lazy" />` : '<span class="cover-placeholder">&#9835;</span>'}
                </div>
                <div class="song-info">
                    <div class="song-name">${Player.escapeHtml(song.name)}</div>
                    <div class="song-meta">
                        <span>${Player.escapeHtml(song.singer)}</span>
                        ${song.albumName ? `<span>${Player.escapeHtml(song.albumName)}</span>` : ''}
                    </div>
                </div>
                <span class="song-duration">${Player.formatTime(song.duration)}</span>
                <div class="song-actions">
                    <button class="song-action-btn" data-action="add" data-index="${i}" title="添加到播放列表">&#43;</button>
                </div>
            </div>`;
        }).join('');

        // 事件绑定
        this.bindSongEvents(container);

        // 滚动到顶部
        document.getElementById('searchResults').scrollIntoView({ behavior: 'smooth', block: 'start' });
    },

    bindSongEvents(container) {
        // 播放按钮
        container.querySelectorAll('[data-action="play"]').forEach(btn => {
            btn.addEventListener('click', async (e) => {
                e.stopPropagation();
                const song = this.results[parseInt(btn.dataset.index)];
                await this.playSong(song);
            });
        });

        // 添加按钮
        container.querySelectorAll('[data-action="add"]').forEach(btn => {
            btn.addEventListener('click', async (e) => {
                e.stopPropagation();
                const song = this.results[parseInt(btn.dataset.index)];
                await Player.addToPlaylist(song);
                Toast.show('已添加到播放列表');
            });
        });

        // 整行点击播放
        container.querySelectorAll('.song-item').forEach(item => {
            item.addEventListener('click', async () => {
                const song = this.results[parseInt(item.dataset.index)];
                await this.playSong(song);
            });
        });
    },

    async playSong(song) {
        const platform = App.state.platform || 'wy';
        const quality = App.state.quality || '128k';

        try {
            // 显示 loading 状态
            document.getElementById('trackName').textContent = '加载中...';
            document.getElementById('trackArtist').textContent = `${song.name} - ${song.singer}`;

            const result = await Api.getPlayUrl(song, platform, quality);
            await Player.play(song, result.url);

            Toast.show(`正在播放: ${song.name}`);
        } catch (err) {
            Toast.show('获取播放链接失败: ' + err, 'error');
            Player.updateTrackInfo();
        }
    },

    showLoading() {
        document.getElementById('searchResults').style.display = 'block';
        document.getElementById('searchLoading').style.display = 'flex';
        document.getElementById('songList').innerHTML = '';
    },

    hideLoading() {
        document.getElementById('searchLoading').style.display = 'none';
    },

    showEmpty() {
        document.getElementById('searchResults').style.display = 'block';
        document.getElementById('searchEmpty').style.display = 'flex';
        document.getElementById('songList').innerHTML = '';
        document.getElementById('resultsCount').textContent = '';
    },

    hideEmpty() {
        document.getElementById('searchEmpty').style.display = 'none';
    },

    showError(msg) {
        document.getElementById('searchResults').style.display = 'block';
        document.getElementById('searchError').style.display = 'flex';
        document.getElementById('searchErrorMsg').textContent = msg;
        document.getElementById('songList').innerHTML = '';
    },

    hideError() {
        document.getElementById('searchError').style.display = 'none';
    },

    clearResults() {
        document.getElementById('searchResults').style.display = 'none';
        document.getElementById('songList').innerHTML = '';
        this.results = [];
        this.currentKeyword = '';
        this.hideLoading();
        this.hideEmpty();
        this.hideError();
    }
};

window.Search = Search;
