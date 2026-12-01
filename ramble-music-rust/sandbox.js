/**
 * 洛雪音源沙盒测试脚本 v2
 * 用法：node sandbox.js <音源文件路径> [搜索关键词]
 * 示例：node sandbox.js ./聚合音源_特供版.js 周杰伦
 */

const vm = require("vm");
const fs = require("fs");
const https = require("https");
const http = require("http");
const path = require("path");

// ─────────────────────────────────────────
// 1. 宿主 HTTP 请求实现
// ─────────────────────────────────────────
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
    callback(new Error(`超时: ${url}`), null);
  });
  req.on("error", (e) => callback(new Error(`请求失败: ${e.message}`), null));
  if (body) req.write(body);
  req.end();
}

// ─────────────────────────────────────────
// 2. on/send 事件总线
// ─────────────────────────────────────────
function createEventBus() {
  const listeners = {};
  const sentData = {};

  function on(event, handler) {
    listeners[event] = handler;
  }
  function emit(event, data) {
    const h = listeners[event];
    if (!h) return Promise.reject(new Error(`无 ${event} 处理器`));
    return Promise.resolve(h(data));
  }
  function send(event, data) {
    sentData[event] = data;
    if (event === "inited") {
      console.log("\n✅ 音源初始化成功，支持平台：");
      for (const [id, cfg] of Object.entries(data.sources || {})) {
        console.log(
          `   [${id}] ${cfg.name}  动作:${(cfg.actions || []).join(",")}  音质:${(cfg.qualitys || []).join(",")}`,
        );
      }
    }
  }

  return { on, send, emit, sentData };
}

// ─────────────────────────────────────────
// 3. 加载音源进沙盒
// ─────────────────────────────────────────
function loadSource(filePath) {
  const code = fs.readFileSync(filePath, "utf-8");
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
  try {
    vm.runInContext(code, sandbox, {
      filename: path.basename(filePath),
      timeout: 5000,
    });
  } catch (e) {
    console.error("❌ 音源加载失败:", e.message);
    process.exit(1);
  }

  return bus;
}

// ─────────────────────────────────────────
// 4. 用网易云官方接口搜索歌曲
//    只拿元数据（歌名/歌手/ID），不涉及版权内容
// ─────────────────────────────────────────
function searchNetease(keyword, limit = 10) {
  return new Promise((resolve, reject) => {
    const url = `https://music.163.com/api/search/get?s=${encodeURIComponent(keyword)}&type=1&limit=${limit}&offset=0`;
    hostRequest(
      url,
      {
        method: "GET",
        headers: {
          Referer: "https://music.163.com",
          Cookie: "appver=2.0.2",
        },
      },
      (err, res) => {
        if (err) return reject(err);
        try {
          const data = JSON.parse(res.body);
          if (data.code !== 200)
            return reject(new Error(`网易云搜索失败 code=${data.code}`));
          const songs = (data.result?.songs || []).map((s) => ({
            // 构造音源期望的 musicInfo 格式
            id: String(s.id),
            songmid: String(s.id),
            hash: String(s.id),
            name: s.name,
            singer: s.artists?.map((a) => a.name).join(" / ") || "未知",
            albumName: s.album?.name || "",
            duration: Math.floor((s.duration || 0) / 1000),
            pic: "",
            // 保留原始数据，音源可能用到
            _raw: s,
          }));
          resolve(songs);
        } catch (e) {
          reject(new Error(`搜索结果解析失败: ${e.message}`));
        }
      },
    );
  });
}

// ─────────────────────────────────────────
// 5. 对所有平台挨个测试解析 URL
// ─────────────────────────────────────────
async function testAllPlatforms(bus, songInfo, sources) {
  // wy/tx/kw/kg/mg 这5个平台都只支持 musicUrl
  const platforms = Object.keys(sources).filter(
    (id) => sources[id]?.actions?.includes("musicUrl") && id !== "qsvip",
  );

  console.log(`\n${"─".repeat(55)}`);
  console.log(`🎵 解析测试：${songInfo.name} - ${songInfo.singer}`);
  console.log(`   网易云 ID: ${songInfo.id}`);
  console.log("─".repeat(55));

  const results = {};

  for (const platform of platforms) {
    const qualities = sources[platform]?.qualitys || ["128k"];
    let success = false;

    for (const quality of qualities) {
      try {
        const url = await bus.emit("request", {
          action: "musicUrl",
          source: platform,
          info: { musicInfo: songInfo, type: quality },
        });
        console.log(`\n✅ [${platform}/${quality}] 解析成功`);
        console.log(`   ${String(url).substring(0, 100)}`);
        results[platform] = { quality, url: String(url) };
        success = true;
        break; // 拿到一个就停
      } catch (e) {
        console.log(
          `   [${platform}/${quality}] 失败: ${e.message.substring(0, 60)}`,
        );
      }
    }

    if (!success) {
      console.log(`❌ [${platform}] 所有音质均失败`);
    }
  }

  return results;
}

// ─────────────────────────────────────────
// 6. 入口
// ─────────────────────────────────────────
async function main() {
  const filePath = process.argv[2];
  const keyword = process.argv[3] || "知足";

  if (!filePath) {
    console.log("用法: node sandbox.js <音源文件> [搜索词]");
    console.log("示例: node sandbox.js 聚合音源_特供版.js 周杰伦");
    process.exit(1);
  }
  if (!fs.existsSync(filePath)) {
    console.error(`❌ 文件不存在: ${filePath}`);
    process.exit(1);
  }

  console.log(`📦 加载音源: ${path.basename(filePath)}`);
  const bus = loadSource(filePath);
  await new Promise((r) => setTimeout(r, 100));

  const sources = bus.sentData?.inited?.sources || {};
  if (!Object.keys(sources).length) {
    console.log("⚠️  音源没有注册任何平台");
    process.exit(1);
  }

  // Step 1: 搜索
  console.log(`\n${"─".repeat(55)}`);
  console.log(`🔍 搜索: "${keyword}"`);
  console.log("─".repeat(55));

  let songs;
  try {
    songs = await searchNetease(keyword, 10);
    console.log(`\n找到 ${songs.length} 条结果：`);
    songs
      .slice(0, 5)
      .forEach((s, i) =>
        console.log(`  ${i + 1}. ${s.name} - ${s.singer}  [id:${s.id}]`),
      );
  } catch (e) {
    console.error(`❌ 搜索失败: ${e.message}`);
    process.exit(1);
  }

  if (!songs.length) {
    console.log("没有搜索结果");
    process.exit(0);
  }

  // Step 2: 用第一条结果测试所有平台解析
  const firstSong = songs[0];
  const results = await testAllPlatforms(bus, firstSong, sources);

  // 汇总
  console.log(`\n${"═".repeat(55)}`);
  console.log("📊 汇总");
  console.log("═".repeat(55));
  const working = Object.entries(results);
  if (working.length) {
    console.log(
      `\n可用平台 (${working.length}/${Object.keys(sources).length - 1}个):`,
    );
    working.forEach(([p, r]) =>
      console.log(`  ✅ ${p}  [${r.quality}]  ${r.url.substring(0, 80)}`),
    );
  } else {
    console.log("\n❌ 所有平台解析均失败，该音源的 API 可能已全部失效");
    console.log("   建议更换更新的音源文件");
  }
}

main().catch((e) => {
  console.error("运行出错:", e);
  process.exit(1);
});
