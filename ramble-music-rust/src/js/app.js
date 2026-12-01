/**
 * 应用入口 & 全局状态管理
 */

const App = {
  state: {
    platform: "wy",
    quality: "128k",
    currentView: "discover",
  },

  async init() {
    this.initNavigation();
    this.initPlatformSelector();
    this.initQualitySelector();

    // 初始化子模块
    Player.init();
    Search.init();

    // 加载平台列表
    try {
      const platforms = await Api.getPlatforms();
      console.log("[App] Platforms:", platforms);
    } catch (e) {
      console.warn(
        "[App] Platform list load failed (expected in browser dev):",
        e.message,
      );
    }

    console.log("[App] 聆Music 初始化完成");
  },

  /** 侧边栏导航 */
  initNavigation() {
    const navItems = document.querySelectorAll(".nav-item");
    navItems.forEach((item) => {
      item.addEventListener("click", () => {
        const view = item.dataset.view;
        this.switchView(view);

        // 更新 active 状态
        navItems.forEach((n) => n.classList.remove("active"));
        item.classList.add("active");
      });
    });
  },

  switchView(view) {
    this.state.currentView = view;

    // 隐藏所有视图
    document
      .querySelectorAll(".view")
      .forEach((v) => (v.style.display = "none"));
    document.getElementById("searchResults").style.display = "none";

    switch (view) {
      case "discover":
        document.getElementById("viewDiscover").style.display = "block";
        break;
      case "playlist":
        document.getElementById("viewPlaylist").style.display = "block";
        Player.renderPlaylist();
        break;
      case "history":
        document.getElementById("viewHistory").style.display = "block";
        Player.renderHistory();
        break;
    }
  },

  /** 平台选择器 */
  initPlatformSelector() {
    const btns = document.querySelectorAll("#platformSelector .platform-btn");
    btns.forEach((btn) => {
      btn.addEventListener("click", async () => {
        btns.forEach((b) => b.classList.remove("active"));
        btn.classList.add("active");
        this.state.platform = btn.dataset.platform;

        // 更新音质选择器
        try {
          const qualities = await Api.getQualityList(this.state.platform);
          this.updateQualityButtons(qualities);
        } catch (e) {
          console.warn("Quality list load failed:", e);
        }
      });
    });
  },

  /** 音质选择器 */
  initQualitySelector() {
    const btns = document.querySelectorAll("#qualitySelector .quality-btn");
    btns.forEach((btn) => {
      btn.addEventListener("click", () => {
        btns.forEach((b) => b.classList.remove("active"));
        btn.classList.add("active");
        this.state.quality = btn.dataset.quality;
      });
    });
  },

  updateQualityButtons(qualities) {
    const container = document.getElementById("qualitySelector");
    const qualityLabels = {
      "128k": "标准",
      "192k": "192k",
      "320k": "HQ",
      flac: "无损",
      flac24bit: "Hi-Res",
      hires: "Hi-Res",
      atmos: "杜比",
      master: "母带",
    };

    container.innerHTML = qualities
      .map((q, i) => {
        const label = qualityLabels[q] || q;
        return `<button class="quality-btn ${i === 0 ? "active" : ""}" data-quality="${q}">${label}</button>`;
      })
      .join("");

    // 重新绑定事件
    this.state.quality = qualities[0] || "128k";
    container.querySelectorAll(".quality-btn").forEach((btn) => {
      btn.addEventListener("click", () => {
        container
          .querySelectorAll(".quality-btn")
          .forEach((b) => b.classList.remove("active"));
        btn.classList.add("active");
        this.state.quality = btn.dataset.quality;
      });
    });
  },
};

/**
 * Toast 提示工具
 */
const Toast = {
  show(msg, type = "success") {
    const container = document.getElementById("toastContainer");
    const toast = document.createElement("div");
    toast.className = `toast ${type}`;
    toast.textContent = msg;
    container.appendChild(toast);

    // 3秒后自动移除
    setTimeout(() => {
      if (toast.parentNode) {
        toast.remove();
      }
    }, 3000);
  },
};

window.Toast = Toast;

// ── 启动应用 ────────────────────────
document.addEventListener("DOMContentLoaded", () => {
  Api.init();
  App.init();
});
