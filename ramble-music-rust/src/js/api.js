/**
 * API 层 - Tauri v2 IPC 封装
 */

const Api = {
  _ready: false,
  _invoke: null,

  /**
   * 等待 Tauri IPC 就绪（Tauri 注入 __TAURI__ 的时机不确定）
   * 最多等 5 秒
   */
  async init() {
    console.log("[API] 等待 Tauri IPC 注入...");

    // 尝试多种路径
    const paths = [
      () => window.__TAURI__?.core?.invoke,
      () => window.__TAURI_INTERNALS__?.invoke,
      () => window.__TAURI_INTERNALS__?.core?.invoke,
    ];

    for (let i = 0; i < 50; i++) {
      for (const fn of paths) {
        const invoke = fn();
        if (typeof invoke === "function") {
          this._invoke = invoke;
          this._ready = true;
          console.log("[API] Tauri IPC 就绪 (尝试次数:", i + 1, ")");
          console.log(
            "[API] __TAURI__ keys:",
            Object.keys(window.__TAURI__ || {}),
          );
          return;
        }
      }
      await new Promise((r) => setTimeout(r, 100));
    }

    // 超时，打印诊断信息
    console.error("[API] Tauri IPC 未就绪。诊断信息:");
    console.error("  window.__TAURI__:", window.__TAURI__);
    console.error("  window.__TAURI_INTERNALS__:", window.__TAURI_INTERNALS__);
    console.error("  navigator.userAgent:", navigator.userAgent);

    // 不抛异常，让后续调用自己报错
    this._ready = false;
  },

  async invoke(cmd, args = {}) {
    if (!this._ready || !this._invoke) {
      throw new Error(
        `Tauri IPC 未就绪。请确保在 Tauri webview 中运行。cmd=${cmd}`,
      );
    }
    console.log(`[API] invoke "${cmd}"`, JSON.stringify(args).slice(0, 200));
    try {
      const result = await this._invoke(cmd, args);
      return result;
    } catch (err) {
      console.error(`[API] "${cmd}" failed:`, err);
      throw err;
    }
  },

  async searchSongs(keyword, limit = 30, offset = 0) {
    return this.invoke("search_songs", {
      request: { keyword, limit, offset },
    });
  },

  async getPlayUrl(song, platform, quality) {
    return this.invoke("get_play_url", {
      request: {
        songId: song.id,
        songName: song.name,
        singer: song.singer,
        platform,
        quality,
      },
    });
  },

  async getQualityList(platform) {
    return this.invoke("get_quality_list", { platform });
  },

  async getPlatforms() {
    return this.invoke("get_platforms");
  },
};

window.Api = Api;
