/**
 * 播放验证脚本
 * 用法：node play-test.js <音源文件> [搜索词] [平台] [音质]
 * 示例： node .\play-test.js '.\聚合音源 特供版.js' '知足' 'wy' '128k'
 *
 * 依赖：npm install play-sound
 * 或者直接用系统命令播放（ffplay / mpv / vlc）
 */

const vm = require("vm");
const fs = require("fs");
const https = require("https");
const http = require("http");
const path = require("path");
const { execSync, spawn } = require("child_process");

// ── 复用之前的工具函数 ──────────────────────────
function hostRequest(url, options = {}, callback) {
  const timeout = options.timeout || 10000;
  const method = (options.method || "GET").toUpperCase();
  const headers = {
    "User-Agent":
      "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
    ...(options.headers || {}),
  };
  let body = null;
  if (options.data) {
    body =
      typeof options.data === "string"
        ? options.data
        : JSON.stringify(options.data);
    headers["Content-Length"] = Buffer.byteLength(body);
  }
  let urlObj;
  try {
    urlObj = new URL(url);
  } catch (e) {
    return callback(new Error(`URL解析失败: ${url}`), null);
  }
  const lib = urlObj.protocol === "https:" ? https : http;
  const req = lib.request(
    {
      hostname: urlObj.hostname,
      port: urlObj.port || (urlObj.protocol === "https:" ? 443 : 80),
      path: urlObj.pathname + urlObj.search,
      method,
      headers,
    },
    (res) => {
      // 如果是重定向，跟随
      if (
        [301, 302, 303, 307, 308].includes(res.statusCode) &&
        res.headers.location
      ) {
        return hostRequest(res.headers.location, options, callback);
      }
      const chunks = [];
      res.on("data", (c) => chunks.push(c));
      res.on("end", () =>
        callback(null, {
          statusCode: res.statusCode,
          headers: res.headers,
          body: Buffer.concat(chunks).toString("utf-8"),
        }),
      );
    },
  );
  req.setTimeout(timeout, () => {
    req.destroy();
    callback(new Error(`超时`), null);
  });
  req.on("error", (e) => callback(new Error(e.message), null));
  if (body) req.write(body);
  req.end();
}

function createEventBus() {
  const listeners = {};
  const sentData = {};
  const on = (e, h) => {
    listeners[e] = h;
  };
  const send = (e, d) => {
    sentData[e] = d;
  };
  const emit = (e, d) => {
    const h = listeners[e];
    if (!h) return Promise.reject(new Error(`无 ${e} 处理器`));
    return Promise.resolve(h(d));
  };
  return { on, send, emit, sentData };
}

function loadSource(filePath) {
  const bus = createEventBus();
  const sandbox = {
    globalThis: {
      lx: {
        EVENT_NAMES: { request: "request", inited: "inited" },
        request: hostRequest,
        on: bus.on,
        send: bus.send,
      },
    },
    console,
    setTimeout,
    clearTimeout,
    setInterval,
    clearInterval,
    Promise,
    JSON,
    Array,
    Object,
    String,
    Number,
    Boolean,
    Error,
    TypeError,
    RangeError,
    Map,
    Set,
    WeakMap,
    RegExp,
    Math,
    Date,
    Symbol,
    Uint8Array,
    ArrayBuffer,
    encodeURIComponent,
    decodeURIComponent,
    parseInt,
    parseFloat,
    isNaN,
    isFinite,
  };
  vm.createContext(sandbox);
  vm.runInContext(fs.readFileSync(filePath, "utf-8"), sandbox, {
    filename: path.basename(filePath),
    timeout: 5000,
  });
  return bus;
}

function searchNetease(keyword, limit = 10) {
  return new Promise((resolve, reject) => {
    hostRequest(
      `https://music.163.com/api/search/get?s=${encodeURIComponent(keyword)}&type=1&limit=${limit}&offset=0`,
      { headers: { Referer: "https://music.163.com", Cookie: "appver=2.0.2" } },
      (err, res) => {
        if (err) return reject(err);
        try {
          const data = JSON.parse(res.body);
          resolve(
            (data.result?.songs || []).map((s) => ({
              id: String(s.id),
              songmid: String(s.id),
              hash: String(s.id),
              name: s.name,
              singer: s.artists?.map((a) => a.name).join(" / ") || "未知",
              albumName: s.album?.name || "",
              duration: Math.floor((s.duration || 0) / 1000),
              pic: "",
              _raw: s,
            })),
          );
        } catch (e) {
          reject(e);
        }
      },
    );
  });
}

// ── 检测系统可用的播放器 ──────────────────────────
function detectPlayer() {
  const players = [
    {
      cmd: "ffplay",
      args: (url) => ["-nodisp", "-autoexit", "-loglevel", "quiet", url],
    },
    { cmd: "mpv", args: (url) => ["--no-video", url] },
    { cmd: "vlc", args: (url) => ["--intf", "dummy", "--play-and-exit", url] },
  ];
  for (const p of players) {
    try {
      execSync(`${p.cmd} -version 2>&1`, { stdio: "ignore" });
      return p;
    } catch (_) {}
  }
  return null;
}

// ── 验证 URL 是否真的能访问到音频 ──────────────────
function validateAudioUrl(url) {
  return new Promise((resolve) => {
    hostRequest(url, { method: "GET", timeout: 8000 }, (err, res) => {
      if (err) return resolve({ ok: false, reason: err.message });
      const ct = res.headers["content-type"] || "";
      const cl = parseInt(res.headers["content-length"] || "0");
      const isAudio =
        ct.includes("audio") ||
        ct.includes("octet-stream") ||
        ct.includes("mpeg") ||
        ct.includes("flac") ||
        url.match(/\.(mp3|flac|m4a|ogg|aac)(\?|$)/i);
      resolve({
        ok: res.statusCode === 200,
        statusCode: res.statusCode,
        contentType: ct,
        size: cl ? `${(cl / 1024 / 1024).toFixed(2)} MB` : "未知",
        isAudio,
      });
    });
  });
}

// ── 主流程 ────────────────────────────────────────
async function main() {
  const filePath = process.argv[2];
  const keyword = process.argv[3] || "知足";
  const platform = process.argv[4] || "wy";
  const quality = process.argv[5] || "128k";

  if (!filePath || !fs.existsSync(filePath)) {
    console.log(
      "用法: node play-test.js <音源文件> [搜索词] [平台wy/tx/kw/kg/mg] [音质128k/320k/flac]",
    );
    process.exit(1);
  }

  // 1. 加载音源
  process.stdout.write("📦 加载音源... ");
  const bus = loadSource(filePath);
  await new Promise((r) => setTimeout(r, 100));
  console.log("完成");

  // 2. 搜索
  process.stdout.write(`🔍 搜索 "${keyword}"... `);
  const songs = await searchNetease(keyword, 10);
  console.log(`找到 ${songs.length} 条`);

  if (!songs.length) {
    console.log("无结果");
    process.exit(0);
  }

  console.log("\n搜索结果：");
  songs
    .slice(0, 5)
    .forEach((s, i) =>
      console.log(
        `  ${i + 1}. ${s.name} - ${s.singer}  [${s.duration}s]  id:${s.id}`,
      ),
    );

  const song = songs[0];
  console.log(`\n▶  选择第1首：${song.name} - ${song.singer}`);

  // 3. 解析 URL
  process.stdout.write(`\n🔗 解析 [${platform}/${quality}]... `);
  let playUrl;
  try {
    playUrl = await bus.emit("request", {
      action: "musicUrl",
      source: platform,
      info: { musicInfo: song, type: quality },
    });
    console.log("成功");
    console.log(`   ${String(playUrl).substring(0, 100)}`);
  } catch (e) {
    console.log(`失败: ${e.message}`);
    process.exit(1);
  }

  // 4. 验证 URL 可访问性
  process.stdout.write("\n🌐 验证音频链接... ");
  const check = await validateAudioUrl(String(playUrl));
  if (check.ok) {
    console.log(`✅ 可访问`);
    console.log(`   状态码: ${check.statusCode}`);
    console.log(`   类型:   ${check.contentType || "未知"}`);
    console.log(`   大小:   ${check.size}`);
  } else {
    console.log(`⚠️  ${check.reason || `HTTP ${check.statusCode}`}`);
    console.log("   URL 可能需要特定 Headers 才能访问，尝试直接播放...");
  }

  // 5. 尝试播放
  console.log("\n🎵 尝试播放...");
  const player = detectPlayer();

  if (!player) {
    console.log("⚠️  未检测到本地播放器 (ffplay/mpv/vlc)");
    console.log("\n你可以：");
    console.log(
      "  1. 安装 ffmpeg（含 ffplay）: https://ffmpeg.org/download.html",
    );
    console.log("  2. 或者直接把下面的链接粘贴到浏览器/播放器里验证：");
    console.log(`\n  ${playUrl}`);
    process.exit(0);
  }

  console.log(`   使用 ${player.cmd} 播放，按 Ctrl+C 停止\n`);
  const proc = spawn(player.cmd, player.args(String(playUrl)), {
    stdio: "inherit",
  });
  proc.on("exit", (code) => {
    console.log(code === 0 ? "\n✅ 播放完成" : `\n播放进程退出 (code ${code})`);
  });
}

main().catch((e) => {
  console.error("出错:", e.message);
  process.exit(1);
});
