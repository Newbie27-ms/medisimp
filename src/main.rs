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

const UI_HTML: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>medisimp — Local Offline Medical Simplifier</title>
  <style>
    :root { --bg: #0f172a; --card: #1e293b; --border: #334155; --text: #f8fafc; --muted: #94a3b8; --accent: #3b82f6; --green: #10b981; }
    * { box-sizing: border-box; }
    body { font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; margin: 0; padding: 28px 20px; background: var(--bg); color: var(--text); }
    .wrap { max-width: 1040px; margin: 0 auto; }
    header { display: flex; justify-content: space-between; align-items: center; flex-wrap: wrap; gap: 12px; border-bottom: 1px solid var(--border); padding-bottom: 16px; margin-bottom: 24px; }
    h1 { margin: 0; font-size: 1.75rem; }
    .pill { background: rgba(16,185,129,0.15); color: var(--green); border: 1px solid rgba(16,185,129,0.4); padding: 4px 12px; border-radius: 999px; font-size: 0.82rem; font-weight: 600; }
    .split { display: grid; grid-template-columns: 1fr 1fr; gap: 20px; }
    @media (max-width: 768px) { .split { grid-template-columns: 1fr; } }
    .panel { background: var(--card); border: 1px solid var(--border); border-radius: 12px; padding: 18px; }
    label { display: block; font-size: 0.85rem; text-transform: uppercase; letter-spacing: 0.05em; color: var(--muted); margin-bottom: 10px; font-weight: 600; }
    textarea, pre { width: 100%; height: 360px; background: #0b1120; color: #e2e8f0; border: 1px solid var(--border); border-radius: 8px; padding: 14px; font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 0.9rem; line-height: 1.5; margin: 0; }
    pre { overflow-y: auto; white-space: pre-wrap; }
    .bar { display: flex; justify-content: space-between; align-items: center; margin-top: 14px; flex-wrap: wrap; gap: 10px; }
    button { background: var(--accent); color: #fff; border: none; padding: 10px 20px; border-radius: 8px; font-weight: 600; cursor: pointer; font-size: 0.95rem; }
    button.sec { background: #334155; }
    button:focus-visible, textarea:focus-visible, pre:focus-visible, input:focus-visible { outline: 2px solid #93c5fd; outline-offset: 2px; }
    .note { color: var(--muted); font-size: 0.9rem; line-height: 1.5; margin: 20px 0 0; }
  </style>
</head>
<body>
  <div class="wrap">
    <header>
      <div>
        <h1>medisimp — Local Medical Report Simplifier</h1>
        <small style="color: var(--muted);">Runs on this computer only. Nothing you paste leaves it.</small>
      </div>
      <span class="pill">Offline Local Server</span>
    </header>
    <div class="split">
      <div class="panel">
        <label for="input">Raw Medical Report / Lab Note</label>
        <textarea id="input" placeholder="Paste any lab report or discharge summary here...">Patient: Lukas Weber
DOB: 19.04.1968
ID: PAT-449102
Email: lukas.weber@example.de
Hx: T2DM, HTN, and mild COPD.
Labs: HbA1c 7.9%, LDL 148 mg/dL, eGFR 74, WBC 11.4.
Rx: Metformin 1000 mg PO BID; Salbutamol PRN for SOB.</textarea>
        <div class="bar">
          <label style="margin:0; text-transform:none; letter-spacing:0; color:var(--text); cursor:pointer;">
            <input type="checkbox" id="redact" checked onchange="processText()"> Redact Personal Info (PII)
          </label>
          <button onclick="processText()">Simplify Report</button>
        </div>
      </div>
      <div class="panel">
        <label id="output-title">Cleaned Report &amp; Plain-Language Glossary</label>
        <pre id="output" tabindex="0" role="region" aria-labelledby="output-title"></pre>
        <div class="bar">
          <span style="font-size:0.82rem; color:var(--muted);">Processed locally by medisimp</span>
          <button class="sec" id="copy" onclick="copyOutput()">Copy Markdown</button>
        </div>
      </div>
    </div>
    <p class="note">Read the result before you share it. medisimp works with fixed rules, so it can miss a name in running text that has no label or title. The glossary explains terms and is not medical advice.</p>
  </div>
  <script>
    const output = document.getElementById('output');
    async function processText() {
      const text = document.getElementById('input').value;
      const redact = document.getElementById('redact').checked ? '1' : '0';
      try {
        const res = await fetch('/api/simplify?redact=' + redact, { method: 'POST', body: text });
        output.textContent = await res.text();
      } catch {
        output.textContent = 'medisimp is not running any more. Start it again with: medisimp --ui';
      }
    }
    async function copyOutput() {
      const button = document.getElementById('copy');
      try {
        await navigator.clipboard.writeText(output.textContent);
        button.textContent = 'Copied';
      } catch {
        button.textContent = 'Copy failed';
      }
      setTimeout(() => { button.textContent = 'Copy Markdown'; }, 1500);
    }
    window.onload = processText;
  </script>
</body>
</html>"#;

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
