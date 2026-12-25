use std::env;
use std::fs;
use std::io::{self, IsTerminal, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process;
use std::thread;
use std::time::Duration;

const HELP: &str = "\
medisimp - Hides personal data in medical text and explains abbreviations

USAGE:
  medisimp <report.txt> [-o clean.md]     Clean a file
  cat report.txt | medisimp               Clean text from another program
  medisimp --ui [--port 8080]             Open the offline web page

OPTIONS:
  -o, --output <file>   Save the result to a file
      --no-redact       Keep personal data and only add the glossary
      --ui              Start the web page on this computer
      --port <number>   Port for the web page (default 8080)
  -h, --help            Show this help
  -V, --version         Show the version

Read the result before you share it: fixed rules cannot find every name.";

/// The dashboard. It lives in this file so that src/ is all that is needed to build medisimp.
const UI_HTML: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>medisimp dashboard</title>
<style>
:root { color-scheme: light dark;
  --bg: light-dark(#f4f1ff, #121019); --panel: light-dark(#ffffff, #1c1929); --soft: light-dark(#faf9ff, #171421); --line: light-dark(#ddd6f7, #37314d);
  --ink: light-dark(#1b1533, #f3f0ff); --muted: light-dark(#625b7d, #aca5c6); --accent: light-dark(#5a35e0, #b3a1ff); --on-accent: light-dark(#ffffff, #1b1533);
  --band: light-dark(#4a27c9, #35209a); --sun: #ffd23f;
  --field: light-dark(#257de0, #338ced); --name: light-dark(#f47230, #e76624); --date: light-dark(#00b894, #00a888); --id: light-dark(#f2a600, #d28e05);
  --email: light-dark(#ee7fac, #e24d8b); --address: light-dark(#008a17, #0aac23); --link: light-dark(#6a4ce2, #9887ef); }
* { box-sizing: border-box; min-width: 0; }
body { margin: 0; background: var(--bg); color: var(--ink); font: 15px/1.55 system-ui, -apple-system, "Segoe UI", Roboto, sans-serif; }
.wide { padding-inline: max(clamp(16px, 3vw, 40px), calc((100% - 1360px) / 2)); }
.band { background: var(--band); color: #ffffff; padding-bottom: 28px; }
header { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px 24px; padding-block: 20px; }
h1 { font-size: 20px; letter-spacing: -0.02em; margin: 0; }
h2 { font-size: 15px; font-weight: 600; margin: 0; }
p { margin: 0; }
.muted, footer { color: var(--muted); font-size: 14px; }
.band .muted { color: #ded6ff; }
.summary { display: grid; grid-template-columns: auto auto minmax(0, 1fr); gap: 24px 48px; align-items: center; padding-top: 8px; }
.figure strong { display: block; font-size: 68px; line-height: 1; letter-spacing: -0.04em; font-weight: 700; }
.figure:first-child strong { color: var(--sun); }
.breakdown { background: var(--panel); color: var(--ink); border-radius: 12px; padding: 18px 20px; }
.share { display: flex; gap: 2px; height: 12px; border-radius: 6px; overflow: hidden; background: var(--line); }
.share i { background: var(--kind); }
.kinds { list-style: none; margin: 14px 0 0; padding: 0; display: flex; flex-wrap: wrap; gap: 6px 22px; font-size: 14px; }
.kinds li { display: flex; align-items: center; gap: 7px; white-space: nowrap; }
.kinds li::before { content: ""; width: 10px; height: 10px; border-radius: 3px; background: var(--kind); }
.kinds b { font-variant-numeric: tabular-nums; }
.zero { color: var(--muted); }
.work { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1.15fr) minmax(0, .7fr); gap: 28px; padding-block: 24px; }
section { display: flex; flex-direction: column; gap: 12px; }
.bar { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px; min-height: 40px; }
.tools { display: flex; flex-wrap: wrap; gap: 8px; }
textarea, .report, .terms { height: max(420px, calc(100vh - 370px)); overflow: auto; margin: 0; }
textarea, .report { width: 100%; padding: 16px; border: 1px solid var(--line); border-radius: 12px; font: 14px/1.8 ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; color: inherit; white-space: pre-wrap; overflow-wrap: anywhere; }
textarea { background: var(--soft); resize: none; font-size: 14px; }
.report { background: var(--panel); }
.drop textarea { border-color: var(--accent); outline: 2px solid var(--accent); }
mark { background: color-mix(in srgb, var(--kind) 26%, var(--panel)); color: var(--ink); border-left: 4px solid var(--kind); border-radius: 4px; padding: 1px 7px; font: 600 12px/1.5 system-ui, sans-serif; white-space: nowrap; }
.term { color: var(--accent); text-decoration: underline; text-decoration-thickness: 1px; text-underline-offset: 3px; }
.term.on { background: var(--accent); color: var(--on-accent); text-decoration: none; border-radius: 2px; }
.terms { list-style: none; padding: 0 14px; background: var(--panel); border: 1px solid var(--line); border-radius: 12px; }
.terms li:last-child button { border-bottom: 0; }
.terms button { width: 100%; height: auto; display: block; text-align: left; border: 0; border-bottom: 1px solid var(--line); border-radius: 0; padding: 10px 6px; background: none; font-weight: 400; }
.terms b { display: block; color: var(--accent); }
.terms button[aria-pressed=true] { background: color-mix(in srgb, var(--accent) 14%, var(--panel)); }
button, select, .file { height: 40px; padding: 0 14px; border: 1px solid var(--line); border-radius: 8px; background: var(--panel); color: var(--ink); font: inherit; font-size: 14px; font-weight: 500; cursor: pointer; }
select { width: 116px; padding: 0 8px; }
.file { display: inline-flex; align-items: center; }
button:disabled { opacity: .45; cursor: default; }
button:hover, select:hover, .file:hover { border-color: var(--accent); }
button.main { background: var(--accent); border-color: var(--accent); color: var(--on-accent); }
:focus-visible, .file:focus-within { outline: 2px solid var(--accent); outline-offset: 2px; }
.switch { display: inline-flex; align-items: center; gap: 8px; min-height: 40px; cursor: pointer; font-size: 14px; }
.switch input { width: 18px; height: 18px; accent-color: var(--accent); margin: 0; }
.hidden { position: absolute; width: 1px; height: 1px; opacity: 0; }
.empty { color: var(--muted); padding: 10px 0; }
footer { padding-block: 4px 28px; }
@media (max-width: 1100px) { .work { grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); } .glossary { grid-column: 1 / -1; } .terms { height: auto; } .summary { grid-template-columns: auto minmax(0, 1fr); } .breakdown { grid-column: 1 / -1; } }
@media (max-width: 700px) { .work { grid-template-columns: minmax(0, 1fr); } textarea { height: 260px; font-size: 16px; } .report { height: auto; min-height: 200px; } .summary { gap: 20px 32px; } .figure strong { font-size: 52px; } button, select, .file { height: 44px; } }
</style>
</head>
<body>
<div class="band wide">
  <header>
    <h1>medisimp</h1>
    <p class="muted">Runs only on this computer. Nothing you paste leaves it.</p>
  </header>
  <div class="summary" aria-live="polite">
    <p class="figure"><strong id="hidden-count">0</strong> <span id="hidden-label">details hidden</span></p>
    <p class="figure"><strong id="term-count">0</strong> <span id="term-label">terms explained</span></p>
    <div class="breakdown">
      <div class="share" id="share" aria-hidden="true"></div>
      <ul class="kinds" id="kinds"></ul>
    </div>
  </div>
</div>
<main class="wide">
  <div class="work">
    <section id="source">
      <div class="bar">
        <h2><label for="input">Original report</label></h2>
        <div class="tools">
          <select id="sample" aria-label="Load an example">
            <option value="">Examples</option>
          </select>
          <label class="file">Open file<input class="hidden" id="file" type="file" accept=".txt,.md,.csv,.json,.log,text/*"></label>
          <button id="clear" type="button">Clear</button>
        </div>
      </div>
      <textarea id="input" spellcheck="false" placeholder="Paste a report here, or drop a text file"></textarea>
    </section>
    <section>
      <div class="bar">
        <h2 id="report-title">Cleaned report</h2>
        <div class="tools">
          <label class="switch"><input type="checkbox" id="redact" checked> Hide personal data</label>
          <button id="save" type="button">Save</button>
          <button id="copy" class="main" type="button">Copy</button>
        </div>
      </div>
      <div class="report" id="report" tabindex="0" role="region" aria-labelledby="report-title"></div>
    </section>
    <section class="glossary">
      <div class="bar"><h2>Glossary</h2></div>
      <ul class="terms" id="terms"></ul>
    </section>
  </div>
</main>
<footer class="wide">Read the result before you share it. medisimp works with fixed rules, so it can miss a rare name that stands alone in running text. The glossary is not medical advice.</footer>
<script>
{
  const SAMPLES = {
    "Discharge summary": `Patient: Lukas Weber | DOB: 19.04.1968
ID: PAT-449102
Address: Bahnhofstrasse 14, 94032 Passau
Phone: +49 151 29483710
Admission Date: 08.11.2026 | Discharge Date: 12.11.2026

Hx: T2DM, HTN, and mild COPD.
Mr. Weber came to the ER with acute SOB. His wife Anna called.
Vitals: BP 158/94 mmHg, HR 102 bpm, SpO2 91%, BMI 29.4.
ECG ruled out MI; CXR showed mild hyperinflation.
Labs: HbA1c 7.9%, LDL 148 mg/dL, eGFR 74, WBC 11.4.
Rx: Metformin 1000 mg PO BID; Salbutamol PRN for SOB.

Follow-up with Dr. med. Hans Brandner on 3 December.
Questions: lukas.weber@example.de`,
    "Ward chat": `[08:14] Nurse Kim: Bed 7, Mr. van der Berg, BP dropped to 88/52. IV fluids started.
[08:17] Nurse Kim: CRP 212, WBC 19.4. Daughter Femke is here, +31 6 1234 5678
[08:21] Dr. Osei: Start cefuroxime 1.5 g IV TID. Possible UTI. Ask Femke about allergies
[08:40] Dr. Osei: Move Bed 9 (Abdulrahman, Yusuf) to ICU, CT at 9:15`,
    "German letter": `Sehr geehrte Frau Kollegin Dr. med. Brandner,

wir berichten über Ihren Patienten Herrn Jürgen Hölzl, geb. am 07.03.1951,
wohnhaft Am Stadtpark 12, 94469 Deggendorf.

Diagnosen: Akuter MI, HTN, T2DM, CKD Stadium IV
Labor: HbA1c 8,1 %, LDL 162 mg/dl, eGFR 28
Herr Hölzl wurde am 09.12.2026 in gutem Zustand entlassen.

Mit freundlichen Grüßen
Prof. Dr. K. Aschenbrenner`
  };
  // The marks that src/lib.rs writes. A plain [REDACTED] is the value after a label.
  const KINDS = [["FIELD", "Labelled fields"], ["NAME", "Names"], ["DATE", "Dates"], ["ID", "Numbers"], ["EMAIL", "Emails"], ["ADDRESS", "Addresses"], ["LINK", "Links"]];
  const MARK = /(\[REDACTED(?:-[A-Z]+)?\])/;
  const $ = id => document.getElementById(id);
  const make = (tag, text, className) => {
    const element = document.createElement(tag);
    element.textContent = text;
    if (className) element.className = className;
    return element;
  };
  let markdown = "", latest = 0, timer;

  async function clean() {
    const run = ++latest;
    const text = $("input").value;
    if (!text.trim()) return show("");
    try {
      const response = await fetch("/api/simplify?redact=" + ($("redact").checked ? 1 : 0), { method: "POST", body: text });
      const result = await response.text();
      if (run !== latest) return; // a newer text is already on its way
      if (response.ok) show(result); else fail(result);
    } catch {
      if (run === latest) fail("medisimp is not running any more. Start it again with: medisimp --ui");
    }
  }

  function fail(message) {
    show("");
    $("report").replaceChildren(make("p", message, "empty"));
  }

  function show(result) {
    markdown = result;
    const [, body = "", list = ""] = result.match(/^## Cleaned Medical Report\n\n([\s\S]*?)(?:\n## Plain-Language Glossary\n((?:- \*\*.*\n)+))?$/) || [];
    const terms = [...list.matchAll(/^- \*\*(.+?)\*\*: (.*)$/gm)].map(m => [m[1], m[2]]);
    const counts = {};
    const known = new Set(terms.flatMap(([t]) => /\d/.test(t) ? [t.toLowerCase()] : [t, t.toUpperCase()]));

    const report = document.createDocumentFragment();
    for (const part of body.split(MARK)) {
      if (MARK.test(part)) {
        const kind = part.slice(10, -1) || "FIELD";
        counts[kind] = (counts[kind] || 0) + 1;
        const mark = make("mark", kind === "FIELD" ? "hidden" : kind.toLowerCase());
        mark.style.setProperty("--kind", `var(--${kind.toLowerCase()})`);
        report.append(mark);
        continue;
      }
      for (const word of part.split(/([\p{L}\p{N}]+)/u)) {
        const isTerm = known.has(word) || (/\d/.test(word) && known.has(word.toLowerCase()));
        if (isTerm) {
          const span = make("span", word, "term");
          span.dataset.term = word.toUpperCase();
          report.append(span);
        } else report.append(word);
      }
    }
    if (body) $("report").replaceChildren(report);
    else $("report").replaceChildren(make("p", "The cleaned report appears here.", "empty"));

    const total = Object.values(counts).reduce((a, b) => a + b, 0);
    $("hidden-count").textContent = total;
    $("hidden-label").textContent = total === 1 ? "detail hidden" : "details hidden";
    $("term-count").textContent = terms.length;
    $("term-label").textContent = terms.length === 1 ? "term explained" : "terms explained";
    // One bar for all hidden details, split by kind. The list below it names the colors.
    $("share").replaceChildren(...KINDS.filter(([kind]) => counts[kind]).map(([kind]) => {
      const part = make("i", "");
      part.style.cssText = `--kind: var(--${kind.toLowerCase()}); flex: ${counts[kind]}`;
      return part;
    }));
    $("kinds").replaceChildren(...KINDS.map(([kind, label]) => {
      const row = make("li", label, counts[kind] ? "" : "zero");
      row.style.setProperty("--kind", `var(--${kind.toLowerCase()})`);
      row.append(make("b", counts[kind] || 0));
      return row;
    }));

    $("terms").replaceChildren(...terms.map(([term, meaning]) => {
      const button = make("button", "");
      button.type = "button";
      button.setAttribute("aria-pressed", "false");
      button.append(make("b", term), meaning);
      button.onclick = () => find(term, button);
      const item = make("li", "");
      item.append(button);
      return item;
    }));
    if (!terms.length) $("terms").append(make("li", "Known abbreviations are explained here.", "empty"));
    $("copy").disabled = $("save").disabled = !body;
  }

  // Shows where the report uses a term
  function find(term, button) {
    const turnOn = button.getAttribute("aria-pressed") === "false";
    for (const other of $("terms").querySelectorAll("button")) other.setAttribute("aria-pressed", String(other === button && turnOn));
    let first;
    for (const span of $("report").querySelectorAll(".term")) {
      const isMatch = turnOn && span.dataset.term === term.toUpperCase();
      span.classList.toggle("on", isMatch);
      if (isMatch) first ||= span;
    }
    first?.scrollIntoView({ block: "nearest" });
  }

  async function open(file) {
    if (!file) return;
    const bytes = new Uint8Array(await file.arrayBuffer());
    let text;
    if (bytes[0] === 0xFF && bytes[1] === 0xFE) text = new TextDecoder("utf-16le").decode(bytes);
    else try {
      text = new TextDecoder("utf-8", { fatal: true }).decode(bytes);
    } catch {
      text = new TextDecoder("windows-1252").decode(bytes);
    }
    load(text.includes("\0") ? "" : text);
    if (text.includes("\0")) { latest++; fail("This is not a text file. medisimp cannot read PDF files or scans."); }
  }

  function load(text) {
    $("input").value = text;
    $("input").scrollTop = $("report").scrollTop = 0;
    clean();
  }

  for (const name of Object.keys(SAMPLES)) $("sample").append(new Option(name, name));
  $("sample").onchange = event => { if (event.target.value) load(SAMPLES[event.target.value]); event.target.value = ""; };
  $("input").oninput = () => { clearTimeout(timer); timer = setTimeout(clean, 150); };
  $("redact").onchange = clean;
  $("clear").onclick = () => { load(""); $("input").focus(); };
  $("file").onchange = event => { open(event.target.files[0]); event.target.value = ""; };
  addEventListener("dragover", event => { event.preventDefault(); $("source").classList.add("drop"); });
  addEventListener("dragleave", event => { if (!event.relatedTarget) $("source").classList.remove("drop"); });
  addEventListener("drop", event => { event.preventDefault(); $("source").classList.remove("drop"); open(event.dataTransfer.files[0]); });
  $("copy").onclick = async () => {
    try { await navigator.clipboard.writeText(markdown); $("copy").textContent = "Copied"; }
    catch { $("copy").textContent = "Copy failed"; }
    setTimeout(() => { $("copy").textContent = "Copy"; }, 1500);
  };
  $("save").onclick = () => {
    const link = make("a", "");
    link.href = URL.createObjectURL(new Blob([markdown], { type: "text/markdown" }));
    link.download = "clean_report.md";
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 1000);
  };
  load(SAMPLES["Discharge summary"]);
}
</script>
</body>
</html>
"##;

/// Largest report the web page accepts, in bytes
const MAX_BODY: usize = 5_000_000;
const MAX_HEADERS: usize = 64_000;

struct Request {
    first_line: String,
    body: Vec<u8>,
}

/// Reads one request, even if it arrives in pieces. An error is the HTTP status to send.
fn read_request(stream: &mut TcpStream) -> Result<Request, &'static str> {
    const BAD: &str = "400 Bad Request";
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut data = Vec::new();
    let mut chunk = [0u8; 8192];

    let header_end = loop {
        if let Some(end) = data.windows(4).position(|w| w == b"\r\n\r\n") {
            break end;
        }
        if data.len() > MAX_HEADERS {
            return Err("431 Request Header Fields Too Large");
        }
        match stream.read(&mut chunk) {
            Ok(n) if n > 0 => data.extend_from_slice(&chunk[..n]),
            _ => return Err(BAD),
        }
    };

    let headers = String::from_utf8_lossy(&data[..header_end]).into_owned();
    let length: usize = headers
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
        .map_or(Ok(0), |(_, value)| value.trim().parse())
        .map_err(|_| BAD)?;

    let mut body = data.split_off(header_end + 4);
    let is_too_large = length > MAX_BODY;
    // A body that is too large is still read (but not kept), or the browser never sees the answer
    let mut received = body.len();
    while received < length.min(MAX_BODY * 10) {
        match stream.read(&mut chunk) {
            Ok(n) if n > 0 => {
                received += n;
                if !is_too_large {
                    body.extend_from_slice(&chunk[..n]);
                }
            }
            _ => return Err(BAD),
        }
    }
    if is_too_large {
        return Err("413 Content Too Large");
    }
    body.truncate(length);
    Ok(Request {
        first_line: headers.lines().next().unwrap_or("").to_string(),
        body,
    })
}

fn respond(stream: &mut TcpStream, status: &str, content_type: &str, body: &str) {
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}; charset=utf-8\r\n\
         Content-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    // The browser may have closed the connection, which is fine
    let _ = stream
        .write_all(head.as_bytes())
        .and_then(|()| stream.write_all(body.as_bytes()));
}

fn handle(mut stream: TcpStream) {
    let request = match read_request(&mut stream) {
        Ok(request) => request,
        Err("413 Content Too Large") => {
            let message = "This text is too long for the web page (limit: 5 MB). \
                           Save it as a file and run: medisimp report.txt -o clean.md";
            return respond(&mut stream, "413 Content Too Large", "text/plain", message);
        }
        Err(status) => return respond(&mut stream, status, "text/plain", status),
    };

    let mut parts = request.first_line.split(' ');
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("");
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    match (method, path) {
        ("GET", "/") => respond(&mut stream, "200 OK", "text/html", UI_HTML),
        ("POST", "/api/simplify") => {
            let redact = !query.split('&').any(|q| q == "redact=0");
            let result = medisimp::simplify_report(&decode(&request.body), redact);
            respond(&mut stream, "200 OK", "text/plain", &result);
        }
        _ => respond(&mut stream, "404 Not Found", "text/plain", "Not found"),
    }
}

fn run_local_ui(port: u16) {
    // 127.0.0.1 means that other devices in the network cannot connect
    let listener = TcpListener::bind(("127.0.0.1", port)).unwrap_or_else(|err| {
        fail(&format!(
            "Could not start the web page on port {port}: {err}\n\
             Try another port: medisimp --ui --port {}",
            port.checked_add(1).unwrap_or(8081)
        ))
    });
    let port = listener.local_addr().map_or(port, |addr| addr.port());

    println!("medisimp is running at http://127.0.0.1:{port}");
    println!("Open that link in your browser. Press Ctrl+C to stop.");

    // Browsers open spare connections, so each one gets its own thread
    for stream in listener.incoming().flatten() {
        thread::spawn(move || handle(stream));
    }
}

/// Turns bytes into text. Files from Windows are often UTF-16 or Latin-1 instead of UTF-8.
fn decode(bytes: &[u8]) -> String {
    let utf16 = |read: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = bytes[2..].as_chunks().0.iter().map(|&p| read(p)).collect();
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xFF, 0xFE, ..] => utf16(u16::from_le_bytes),
        [0xFE, 0xFF, ..] => utf16(u16::from_be_bytes),
        _ => match std::str::from_utf8(bytes) {
            Ok(text) => text.to_string(),
            Err(_) => bytes.iter().map(|&b| char::from(b)).collect(),
        },
    }
}

fn fail(message: &str) -> ! {
    eprintln!("Error: {message}");
    process::exit(1);
}

#[derive(Default)]
struct Options {
    input: Option<String>,
    output: Option<String>,
    port: Option<u16>,
    keep_personal_data: bool,
    ui: bool,
}

fn parse_args(args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut options = Options::default();
    let mut args = args;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                println!("{HELP}");
                process::exit(0);
            }
            "-V" | "--version" => {
                println!("medisimp {}", env!("CARGO_PKG_VERSION"));
                process::exit(0);
            }
            "--ui" => options.ui = true,
            "--no-redact" => options.keep_personal_data = true,
            "-o" | "--output" => {
                options.output = Some(args.next().ok_or(format!("{arg} needs a file name"))?);
            }
            "--port" => {
                let value = args.next().ok_or("--port needs a number")?;
                let port = value
                    .parse()
                    .map_err(|_| format!("'{value}' is not a port"))?;
                options.port = Some(port);
            }
            _ if arg.starts_with('-') && arg != "-" => {
                return Err(format!("Unknown option '{arg}'. See medisimp --help"));
            }
            _ if options.input.is_some() => {
                return Err(format!("Only one file at a time, but got '{arg}' as well"));
            }
            _ => options.input = Some(arg),
        }
    }
    Ok(options)
}

fn main() {
    let options = parse_args(env::args().skip(1)).unwrap_or_else(|err| fail(&err));
    if options.ui {
        return run_local_ui(options.port.unwrap_or(8080));
    }

    let bytes = match options.input.as_deref() {
        Some(path) if path != "-" => {
            fs::read(path).unwrap_or_else(|err| fail(&format!("Cannot read '{path}': {err}")))
        }
        None if io::stdin().is_terminal() => {
            fail("Give a file, pipe text in, or run medisimp --ui. See medisimp --help")
        }
        _ => {
            let mut buffer = Vec::new();
            if let Err(err) = io::stdin().read_to_end(&mut buffer) {
                fail(&format!("Cannot read the piped text: {err}"));
            }
            buffer
        }
    };
    let content = decode(&bytes);
    if content.trim().is_empty() {
        fail("The report is empty");
    }

    let result = medisimp::simplify_report(&content, !options.keep_personal_data);
    if let Some(path) = options.output {
        if let Err(err) = fs::write(&path, result) {
            fail(&format!("Cannot write '{path}': {err}"));
        }
        eprintln!("Saved the cleaned report to '{path}'");
    } else if let Err(err) = io::stdout().write_all(result.as_bytes())
        // "medisimp report.txt | head" closes the pipe early, which is fine
        && err.kind() != io::ErrorKind::BrokenPipe
    {
        fail(&format!("Cannot write the result: {err}"));
    }
}
