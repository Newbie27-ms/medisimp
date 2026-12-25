use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Command, Output, Stdio};

fn run(args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_medisimp"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // The program may stop before it reads its input, for example on a wrong option
    let _ = child.stdin.take().unwrap().write_all(input);
    child.wait_with_output().unwrap()
}

#[test]
fn cleans_piped_text() {
    let out = run(&[], b"Patient: Anna Schmidt\nHTN");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(out.status.success());
    assert!(text.contains("Patient: [REDACTED]\nHTN\n"), "{text}");
}

#[test]
fn reads_files_from_windows() {
    let report = "Patient: Jörg\nHTN";
    let mut utf16 = vec![0xFF, 0xFE];
    utf16.extend(report.encode_utf16().flat_map(u16::to_le_bytes));
    let latin1: Vec<u8> = report.chars().map(|c| c as u8).collect();
    for bytes in [utf16, latin1] {
        let text = String::from_utf8(run(&["-"], &bytes).stdout).unwrap();
        assert!(text.contains("Patient: [REDACTED]\nHTN"), "{text}");
    }
}

#[test]
fn rejects_wrong_usage() {
    for args in [
        &["--no-redcat"][..],
        &["-o"],
        &["a.txt", "b.txt"],
        &["missing.txt"],
        &[],
    ] {
        let out = run(args, b"");
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        assert!(out.stderr.starts_with(b"Error: "), "{args:?}");
    }
}

#[test]
fn web_page_answers() {
    let mut server = Command::new(env!("CARGO_BIN_EXE_medisimp"))
        .args(["--ui", "--port", "0"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut first_line = String::new();
    let mut stdout = std::io::BufReader::new(server.stdout.take().unwrap());
    std::io::BufRead::read_line(&mut stdout, &mut first_line).unwrap();
    let address = first_line.trim().rsplit('/').next().unwrap().to_string();

    let send = |request: &str| {
        let mut stream = TcpStream::connect(&address).unwrap();
        stream.write_all(request.as_bytes()).unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        answer
    };
    // A browser often opens a spare connection first. It must not block the next one.
    let _idle = TcpStream::connect(&address).unwrap();
    let page = send("GET / HTTP/1.1\r\n\r\n");
    let missing = send("GET /favicon.ico HTTP/1.1\r\n\r\n");
    let body = "Patient: Anna\nHTN";
    let post = |query: &str| {
        let length = body.len();
        send(&format!(
            "POST /api/simplify{query} HTTP/1.1\r\nContent-Length: {length}\r\n\r\n{body}"
        ))
    };
    let (cleaned, kept) = (post("?redact=1"), post("?redact=0"));
    server.kill().unwrap();
    server.wait().unwrap();

    assert!(page.contains("<title>medisimp"));
    assert!(missing.starts_with("HTTP/1.1 404"));
    assert!(cleaned.contains("Patient: [REDACTED]") && cleaned.contains("**HTN**"));
    assert!(kept.contains("Patient: Anna"));
}
