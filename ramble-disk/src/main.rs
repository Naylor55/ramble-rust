use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::time::Instant;

use clap::Parser;
use humansize::{format_size, BINARY};
use serde::{Deserialize, Serialize};
use tiny_http::{Header, Method, Response, Server, StatusCode};

// ─── CLI ─────────────────────────────────────────────────────────────────────

#[derive(Parser, Debug)]
#[clap(name = "diskmap", about = "🗺  DiskMap – Disk space visualizer", version = "0.2.0")]
struct Args {
    /// Directory to scan (skipped in --serve mode)
    path: Option<PathBuf>,

    /// Launch interactive web UI (http://localhost:PORT)
    #[clap(long)]
    serve: bool,

    /// Port for web server mode
    #[clap(long, default_value = "7317")]
    port: u16,

    /// Max display depth
    #[clap(short, long, default_value = "4")]
    depth: usize,

    /// Min file size to show (bytes)
    #[clap(short, long, default_value = "0")]
    min_size: u64,

    /// Output format: treemap | list | json
    #[clap(short, long, default_value = "treemap")]
    format: String,

    /// Top N items in list mode
    #[clap(short = 'n', long, default_value = "20")]
    top: usize,

    /// Export HTML report
    #[clap(long)]
    html: Option<PathBuf>,

    /// Follow symbolic links
    #[clap(long)]
    follow_links: bool,
}

// ─── File Tree ────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FileNode {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub size_on_disk: u64,
    pub file_count: u64,
    pub dir_count: u64,
    pub depth: usize,
    pub is_dir: bool,
    pub children: Vec<FileNode>,
}

impl FileNode {
    fn new_file(name: String, path: String, size: u64, depth: usize) -> Self {
        Self { name, path, size, size_on_disk: align_cluster(size), file_count: 1, dir_count: 0, depth, is_dir: false, children: vec![] }
    }
    fn new_dir(name: String, path: String, depth: usize) -> Self {
        Self { name, path, size: 0, size_on_disk: 0, file_count: 0, dir_count: 1, depth, is_dir: true, children: vec![] }
    }
    fn add_child(&mut self, c: FileNode) {
        self.size += c.size; self.size_on_disk += c.size_on_disk;
        self.file_count += c.file_count; self.dir_count += c.dir_count;
        self.children.push(c);
    }
    fn sort_desc(&mut self) {
        self.children.sort_by(|a, b| b.size.cmp(&a.size));
        for c in &mut self.children { c.sort_desc(); }
    }
}

fn align_cluster(size: u64) -> u64 {
    const C: u64 = 4096;
    if size == 0 { 0 } else { ((size + C - 1) / C) * C }
}

// ─── Scanner ──────────────────────────────────────────────────────────────────

fn scan(root: &Path, follow_links: bool) -> std::io::Result<FileNode> {
    let name = root.file_name().map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| root.to_string_lossy().to_string());
    let mut node = FileNode::new_dir(name, root.to_string_lossy().to_string(), 0);
    scan_dir(root, &mut node, 0, follow_links)?;
    node.sort_desc();
    Ok(node)
}

fn scan_dir(dir: &Path, parent: &mut FileNode, depth: usize, follow_links: bool) -> std::io::Result<()> {
    let entries = match fs::read_dir(dir) { Ok(e) => e, Err(_) => return Ok(()) };
    let mut subdirs = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let meta = match if follow_links { fs::metadata(&path) } else { fs::symlink_metadata(&path) } {
            Ok(m) => m, Err(_) => continue,
        };
        if meta.file_type().is_symlink() && !follow_links { continue; }
        if meta.is_file() {
            let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            parent.add_child(FileNode::new_file(name, path.to_string_lossy().to_string(), meta.len(), depth + 1));
        } else if meta.is_dir() {
            subdirs.push(path);
        }
    }
    for path in subdirs {
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let mut dn = FileNode::new_dir(name, path.to_string_lossy().to_string(), depth + 1);
        scan_dir(&path, &mut dn, depth + 1, follow_links)?;
        parent.add_child(dn);
    }
    Ok(())
}

// ─── Squarified Treemap ───────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize)]
pub struct TRect {
    pub x: f64, pub y: f64, pub w: f64, pub h: f64,
    pub name: String, pub path: String,
    pub size: u64, pub size_human: String,
    pub file_count: u64, pub dir_count: u64,
    pub depth: usize, pub is_dir: bool, pub color: String,
}

fn compute_treemap(node: &FileNode, max_depth: usize) -> Vec<TRect> {
    let mut out = Vec::new();
    squarify(&node.children, 0.0, 0.0, 1200.0, 750.0, node.size, 0, max_depth, &mut out);
    out
}

fn squarify(nodes: &[FileNode], rx: f64, ry: f64, rw: f64, rh: f64,
            total: u64, depth: usize, max_depth: usize, out: &mut Vec<TRect>) {
    if nodes.is_empty() || total == 0 || rw < 1.0 || rh < 1.0 { return; }
    let mut ax = rx; let mut ay = ry; let mut aw = rw; let mut ah = rh;
    let mut i = 0;
    while i < nodes.len() {
        let rem: u64 = nodes[i..].iter().map(|n| n.size).sum();
        if rem == 0 { break; }
        let re = best_row(&nodes[i..], aw, ah, rem);
        let row = &nodes[i..i + re];
        let rs: u64 = row.iter().map(|n| n.size).sum();
        lay_row(row, ax, ay, aw, ah, rem, depth, max_depth, out);
        let frac = rs as f64 / rem as f64;
        if aw >= ah { let dw = aw * frac; ax += dw; aw -= dw; }
        else        { let dh = ah * frac; ay += dh; ah -= dh; }
        i += re;
    }
}

fn best_row(nodes: &[FileNode], w: f64, h: f64, total: u64) -> usize {
    let short = w.min(h); let area = w * h;
    let mut best = f64::MAX; let mut end = 1; let mut rs = 0u64;
    for (i, n) in nodes.iter().enumerate() {
        rs += n.size;
        let ra = area * rs as f64 / total as f64;
        let strip = if short > 0.0 { ra / short } else { 0.0 };
        let worst = nodes[..=i].iter().map(|x| {
            let frac = x.size as f64 / rs as f64;
            let hh = short * frac;
            if strip > 0.0 && hh > 0.0 { (strip/hh).max(hh/strip) } else { f64::MAX }
        }).fold(0.0f64, f64::max);
        if worst <= best { best = worst; end = i + 1; } else { break; }
    }
    end
}

fn lay_row(row: &[FileNode], rx: f64, ry: f64, rw: f64, rh: f64,
           rem: u64, depth: usize, max_depth: usize, out: &mut Vec<TRect>) {
    let rs: u64 = row.iter().map(|n| n.size).sum();
    if rs == 0 { return; }
    let horiz = rw >= rh;
    let frac = rs as f64 / rem as f64;
    let (sw, sh) = if horiz { (rw * frac, rh) } else { (rw, rh * frac) };
    let mut off = 0.0f64;
    for n in row {
        if n.size == 0 { continue; }
        let f = n.size as f64 / rs as f64;
        let (x, y, w, h) = if horiz { (rx, ry + off, sw, sh * f) } else { (rx + off, ry, sw * f, sh) };
        off += if horiz { h } else { w };
        out.push(TRect {
            x, y, w, h, name: n.name.clone(), path: n.path.clone(),
            size: n.size, size_human: format_size(n.size, BINARY),
            file_count: n.file_count, dir_count: n.dir_count,
            depth, is_dir: n.is_dir, color: depth_color(depth, n.is_dir).into(),
        });
        if n.is_dir && !n.children.is_empty() && (max_depth == 0 || depth + 1 < max_depth) {
            squarify(&n.children, x, y, w, h, n.size, depth + 1, max_depth, out);
        }
    }
}

fn depth_color(d: usize, is_dir: bool) -> &'static str {
    const D: &[&str] = &["#4A90D9","#5BA85C","#D4913A","#9B59B6","#E74C3C","#1ABC9C","#E67E22","#3498DB"];
    const F: &[&str] = &["#2171B5","#31A354","#C77A1E","#7B2D8B","#C0392B","#148A74","#CA6F1E","#217DBB"];
    (if is_dir { D } else { F })[d % 8]
}

// ─── Terminal Rendering ───────────────────────────────────────────────────────

fn file_icon(name: &str) -> &'static str {
    match name.rfind('.').map(|i| &name[i+1..]).unwrap_or("").to_lowercase().as_str() {
        "exe"|"msi"|"dll" => "⚙ ", "zip"|"rar"|"7z"|"tar"|"gz" => "🗜",
        "mp4"|"mkv"|"avi" => "🎬", "mp3"|"flac"|"wav" => "🎵",
        "jpg"|"jpeg"|"png"|"gif"|"webp" => "🖼", "pdf" => "📄",
        "rs"|"py"|"js"|"ts"|"java"|"cpp"|"go"|"c" => "💻",
        _ => "📄",
    }
}

fn print_tree(node: &FileNode, depth: usize, max_depth: usize, min_size: u64, prefix: &str, is_last: bool) {
    if node.size < min_size { return; }
    let (conn, ext) = if is_last { ("└── ", "    ") } else { ("├── ", "│   ") };
    let icon = if node.is_dir { "📁" } else { file_icon(&node.name) };
    println!("{}{}{} {}  {}  {}", prefix, conn, icon, node.name,
        format_size(node.size, BINARY),
        if node.is_dir { format!("({} files)", node.file_count) } else { String::new() });
    if node.is_dir && !node.children.is_empty() && (max_depth == 0 || depth + 1 < max_depth) {
        let np = format!("{}{}", prefix, ext);
        let shown: Vec<_> = node.children.iter().filter(|c| c.size >= min_size).take(20).collect();
        let hidden = node.children.iter().filter(|c| c.size >= min_size).count() - shown.len();
        for (i, c) in shown.iter().enumerate() {
            print_tree(c, depth+1, max_depth, min_size, &np, i == shown.len()-1 && hidden == 0);
        }
        if hidden > 0 { println!("{}    └── … {} more", prefix, hidden); }
    }
}

fn print_list(node: &FileNode, top: usize, min_size: u64) {
    let mut items: Vec<(String, u64, bool)> = Vec::new();
    fn collect(n: &FileNode, v: &mut Vec<(String, u64, bool)>) {
        v.push((n.path.clone(), n.size, n.is_dir));
        for c in &n.children { collect(c, v); }
    }
    collect(node, &mut items);
    items.retain(|(_, s, _)| *s >= min_size);
    items.sort_by(|a, b| b.1.cmp(&a.1));
    println!("\n  {:>14}  {:<10}  Path", "Size", "Type");
    println!("  {}  {}  {}", "─".repeat(14), "─".repeat(10), "─".repeat(60));
    for (path, size, is_dir) in items.iter().take(top) {
        println!("  {:>14}  {:<10}  {}", format_size(*size, BINARY),
            if *is_dir { "📁 Folder" } else { "📄 File" }, path);
    }
}

fn print_summary(node: &FileNode, secs: f64) {
    let oh = if node.size > 0 { (node.size_on_disk as f64 / node.size as f64 - 1.0) * 100.0 } else { 0.0 };
    println!("┌──────────────────────────────────────────────┐");
    println!("│           📊  DiskMap  Summary               │");
    println!("├──────────────────────────────────────────────┤");
    let p = &node.path; let pl = p.len().min(30);
    println!("│  Path:         {:<30}│", &p[p.len()-pl..]);
    println!("│  Actual size:  {:<30}│", format_size(node.size, BINARY));
    println!("│  On disk:      {:<30}│", format!("{} (+{:.1}%)", format_size(node.size_on_disk, BINARY), oh));
    println!("│  Files:        {:<30}│", node.file_count);
    println!("│  Dirs:         {:<30}│", node.dir_count.saturating_sub(1));
    println!("│  Scan time:    {:<30}│", format!("{:.2}s", secs));
    println!("└──────────────────────────────────────────────┘\n");
}

// ─── HTML Export ─────────────────────────────────────────────────────────────

fn build_html(node: &FileNode, max_depth: usize) -> String {
    let rects = compute_treemap(node, max_depth);
    let rects_json = serde_json::to_string(&rects).unwrap();
    let total_human = format_size(node.size, BINARY);
    let tmpl = include_str!("template.html");
    tmpl.replace("{scan_path}", &node.path)
        .replace("{total_human}", &total_human)
        .replace("{rects_json}", &rects_json)
        .replace("{total_size}", &node.size.to_string())
        .replace("{file_count}", &node.file_count.to_string())
        .replace("{dir_count}", &node.dir_count.saturating_sub(1).to_string())
}

// ─── Web Server ───────────────────────────────────────────────────────────────

fn serve(port: u16) {
    let addr = format!("0.0.0.0:{}", port);
    let server = Server::http(&addr).expect("Failed to bind server");
    let url = format!("http://127.0.0.1:{}", port);
    println!("┌──────────────────────────────────────────────────────┐");
    println!("│  🗺  DiskMap Web UI                                   │");
    println!("│                                                      │");
    println!("│  ➜  {}                        │", url);
    println!("│                                                      │");
    println!("│  在浏览器中打开上方链接，即可扫描任意路径              │");
    println!("│  按 Ctrl+C 停止服务                                   │");
    println!("└──────────────────────────────────────────────────────┘\n");

    // Try to auto-open browser on various platforms
    let _ = std::process::Command::new("cmd").args(["/c", "start", &url]).spawn();
    let _ = std::process::Command::new("xdg-open").arg(&url).spawn();
    let _ = std::process::Command::new("open").arg(&url).spawn();

    for mut req in server.incoming_requests() {
        let method = req.method().clone();
        let url_path = req.url().to_string();

        match (method, url_path.as_str()) {
            // ── GET / → serve launcher UI ──
            (Method::Get, "/") | (Method::Get, "/index.html") => {
                let html = include_str!("launcher.html");
                let resp = Response::from_string(html)
                    .with_header(Header::from_bytes("Content-Type", "text/html; charset=utf-8").unwrap());
                let _ = req.respond(resp);
            }

            // ── GET /drives → list available drives (Windows: A-Z:\, Linux: /) ──
            (Method::Get, "/drives") => {
                let drives = list_drives();
                let json = serde_json::to_string(&drives).unwrap();
                let resp = Response::from_string(json)
                    .with_header(Header::from_bytes("Content-Type", "application/json").unwrap());
                let _ = req.respond(resp);
            }

            // ── POST /scan  body: {"path":"C:\\Users","depth":4} → treemap JSON ──
            (Method::Post, "/scan") => {
                let mut body = String::new();
                let _ = req.as_reader().read_to_string(&mut body);

                #[derive(Deserialize)]
                struct ScanReq { path: String, #[serde(default = "default_depth")] depth: usize }
                fn default_depth() -> usize { 4 }

                let (status, json) = match serde_json::from_str::<ScanReq>(&body) {
                    Err(e) => (400u16, format!("{{\"error\":\"bad request: {}\"}}", e)),
                    Ok(req_body) => {
                        let p = Path::new(&req_body.path);
                        if !p.exists() {
                            (404, format!("{{\"error\":\"Path not found: {}\"}}", req_body.path))
                        } else {
                            let t = Instant::now();
                            match scan(p, false) {
                                Err(e) => (500, format!("{{\"error\":\"{}\"}}", e)),
                                Ok(tree) => {
                                    let elapsed = t.elapsed().as_secs_f64();
                                    let rects = compute_treemap(&tree, req_body.depth);
                                    #[derive(Serialize)]
                                    struct ScanResp<'a> {
                                        rects: &'a Vec<TRect>,
                                        total_size: u64,
                                        total_human: String,
                                        file_count: u64,
                                        dir_count: u64,
                                        scan_path: String,
                                        elapsed: f64,
                                    }
                                    let resp = ScanResp {
                                        rects: &rects,
                                        total_size: tree.size,
                                        total_human: format_size(tree.size, BINARY),
                                        file_count: tree.file_count,
                                        dir_count: tree.dir_count.saturating_sub(1),
                                        scan_path: tree.path.clone(),
                                        elapsed,
                                    };
                                    (200, serde_json::to_string(&resp).unwrap())
                                }
                            }
                        }
                    }
                };
                let resp = Response::new(
                    StatusCode(status),
                    vec![Header::from_bytes("Content-Type", "application/json").unwrap(),
                         Header::from_bytes("Access-Control-Allow-Origin", "*").unwrap()],
                    Cursor::new(json.into_bytes()), None, None,
                );
                let _ = req.respond(resp);
            }

            // ── OPTIONS (CORS preflight) ──
            (Method::Options, _) => {
                let resp = Response::empty(StatusCode(204))
                    .with_header(Header::from_bytes("Access-Control-Allow-Origin", "*").unwrap())
                    .with_header(Header::from_bytes("Access-Control-Allow-Methods", "GET, POST, OPTIONS").unwrap())
                    .with_header(Header::from_bytes("Access-Control-Allow-Headers", "Content-Type").unwrap());
                let _ = req.respond(resp);
            }

            _ => {
                let resp = Response::from_string("{\"error\":\"not found\"}")
                    .with_status_code(StatusCode(404));
                let _ = req.respond(resp);
            }
        }
    }
}

fn list_drives() -> Vec<serde_json::Value> {
    use serde_json::json;
    let mut drives = Vec::new();

    // Windows: probe A-Z
    #[cfg(target_os = "windows")]
    {
        for c in b'A'..=b'Z' {
            let p = format!("{}:\\", c as char);
            if Path::new(&p).exists() {
                drives.push(json!({"label": p, "path": p}));
            }
        }
    }

    // Linux/macOS: common mount points
    #[cfg(not(target_os = "windows"))]
    {
        for p in &["/", "/home", "/tmp", "/var", "/usr", "/opt"] {
            if Path::new(p).exists() {
                drives.push(json!({"label": p, "path": p}));
            }
        }
        // also add current dir and home dir
        if let Ok(cwd) = std::env::current_dir() {
            drives.push(json!({"label": format!("当前目录 ({})", cwd.display()), "path": cwd.to_string_lossy()}));
        }
        if let Some(home) = std::env::var_os("HOME") {
            drives.push(json!({"label": format!("主目录 ({})", home.to_string_lossy()), "path": home.to_string_lossy()}));
        }
    }

    drives
}

// ─── Main ─────────────────────────────────────────────────────────────────────

fn main() {
    let args = Args::parse();

    if args.serve {
        serve(args.port);
        return;
    }

    let path = match &args.path {
        Some(p) => p.canonicalize().unwrap_or(p.clone()),
        None => {
            // No path and no --serve: print help hint, then launch serve
            println!("💡 未指定路径，启动 Web UI 模式 (--serve)");
            println!("   也可以直接指定路径: diskmap C:\\Users");
            println!();
            serve(args.port);
            return;
        }
    };

    if !path.exists() {
        eprintln!("❌ Path not found: {}", path.display());
        std::process::exit(1);
    }

    println!("🔍 Scanning {}…", path.display());
    let t = Instant::now();
    let tree = match scan(&path, args.follow_links) {
        Ok(t) => t, Err(e) => { eprintln!("❌ {}", e); std::process::exit(1); }
    };
    print_summary(&tree, t.elapsed().as_secs_f64());

    match args.format.as_str() {
        "json" => println!("{}", serde_json::to_string_pretty(&tree).unwrap()),
        "list" => print_list(&tree, args.top, args.min_size),
        _ => {
            println!("📁 {}  {}", tree.name, format_size(tree.size, BINARY));
            let shown: Vec<_> = tree.children.iter().filter(|c| c.size >= args.min_size).collect();
            let n = shown.len();
            for (i, c) in shown.iter().enumerate() { print_tree(c, 1, args.depth, args.min_size, "", i == n-1); }
        }
    }

    if let Some(hp) = &args.html {
        let html = build_html(&tree, args.depth);
        match fs::write(hp, &html) {
            Ok(()) => println!("\n✅ HTML report → {}", hp.display()),
            Err(e) => eprintln!("❌ {}", e),
        }
    }
}
