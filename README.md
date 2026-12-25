# medisimp

**Privacy-first medical text redaction and plain-language clinical glossary - built from scratch in Rust.**

`medisimp` is a self-contained, zero-dependency software application designed for Health Informatics workflows, AI agent pipelines, and everyday patients. It runs **100% offline** on your device—stripping sensitive personal identifiable information (PII) locally and translating 50+ dense medical abbreviations into clear, plain-English explanations.

- **Live Product Website & Interactive Browser Sandbox:** https://newbie27-ms.github.io/medisimp/
- **Download Latest Releases (macOS, Linux & Windows):** https://github.com/Newbie27-ms/medisimp/releases/latest
- **Source Code Repository:** https://github.com/Newbie27-ms/medisimp

---

## Table of Contents
1. [The Problem & Solution](#1-the-problem--solution)
2. [Key Users & Workflows](#2-key-users--workflows)
3. [Key Features](#3-key-features)
4. [Tools & Tech Stack](#4-tools--tech-stack)
5. [System Architecture](#5-system-architecture)
6. [Download & Installation (macOS, Linux & Windows)](#6-download--installation-macos-linux--windows)
7. [How to Use (All 3 Modes)](#7-how-to-use-all-3-modes)
8. [Example Input & Output](#8-example-input--output)
9. [Target Groups & Business Model](#9-target-groups--business-model)

---

## 1. The Problem & Solution

### The Problem
Clinical lab results, hospital discharge summaries, and doctor notes are difficult for patients to read because they are filled with specialized abbreviations (`HbA1c`, `eGFR`, `COPD`, `BID`, `PRN`). At the same time, pasting raw medical reports into cloud-based AI tools exposes sensitive personal data (full names, dates of birth, patient IDs, addresses, phone numbers, and email addresses).

### The Solution
`medisimp` acts as a **local privacy firewall and clinical translator**:
- **Before sharing or using AI:** It automatically detects and replaces personal identifiers with `[REDACTED]` locally on your machine.
- **For immediate understanding:** It scans copied or OCR-extracted report text for 50+ common clinical terms and appends a structured, plain-language glossary in clean Markdown.
- **Zero setup overhead:** Instead of heavy Python environments, Docker containers, or external API keys, `medisimp` compiles into a single standalone binary using only the Rust standard library.

---

## 2. Key Users & Workflows

`medisimp` is built as a focused, offline prototype serving two primary user groups who work with copied or OCR-extracted medical text:

1. **Patients & Caregivers (Everyday Offline Use)**
   - **Workflow:** Copy text from a lab report, discharge summary, or image OCR and paste it into the **100% offline local Web UI** (`medisimp --ui` on `http://127.0.0.1:8080`).
   - **Goal:** Decode cryptic lab and prescription abbreviations (`HbA1c`, `eGFR`, `BID`, `PRN`) into plain English immediately without private health data ever leaving their device.

2. **Developers, Health Informatics Students & AI Power Users ("Agentic OS" Workflow)**
   - **Workflow:** Pipe clipboard or file text through `medisimp` in the terminal (`pbpaste | medisimp` or `medisimp report.txt -o clean_report.md`).
   - **Goal:** Strip out sensitive personal identifiers (`[REDACTED]`) and translate clinical jargon into clean Markdown *before* passing medical notes into cloud or local AI agents.

---

## 3. Key Features

- **100% Offline Local Execution:** Zero network requests, zero telemetry, and zero external cloud dependencies. Patient data never leaves your computer.
- **Three-Layer PII Redaction:**
  - **Field Redaction:** Hides the value after labels such as `Patient:`, `Name:`, `DOB:`, `ID:`, `MRN:`, `Address:`, `Phone:` and `Insurance:`, in English and German. It also works with several fields on one line, in tables, and when the value is on the next line.
  - **Inline Pattern Redaction:** Hides email addresses (`[REDACTED-EMAIL]`), dates (`[REDACTED-DATE]`), phone numbers and IDs (`[REDACTED-ID]`), German street addresses (`[REDACTED-ADDRESS]`), and names (`[REDACTED-NAME]`): after a title such as `Dr.` or `Frau`, with a common first name ("Lukas came in today"), or next to a sign such as "patient ..." or "58-year-old".
  - **Repeated Names:** A name that was found once is hidden in the rest of the report too.
- **50+ Clinical Abbreviation Dictionary:** Covers vital signs (`BP`, `HR`, `SpO2`, `BMI`), diagnoses (`HTN`, `DM`, `T2DM`, `COPD`, `CKD`, `DVT`, `MI`, `CVA`, `SOB`), lab panels (`CBC`, `WBC`, `RBC`, `HGB`, `HCT`, `INR`, `PLT`, `MCV`, `HbA1c`, `LDL`, `HDL`, `TSH`, `ALT`, `AST`, `eGFR`, `CRP`), diagnostics (`ECG`, `EKG`, `CXR`, `MRI`, `CT`), and prescriptions (`PO`, `IV`, `BID`, `TID`, `QID`, `PRN`).
- **Three Flexible Modes:**
  1. **Built-in Local Web UI (`--ui`)** served offline on `http://127.0.0.1:8080`.
  2. **Unix Command-Line & Piping Tool (`stdin` / file export)** for developers and AI agents.
  3. **Zero-Install Browser Sandbox** hosted on GitHub Pages. It runs the same Rust code, compiled to WebAssembly.

---

## 4. Tools & Tech Stack

- **Core Language:** Rust (100% standard library — `std::fs`, `std::io`, `std::net::TcpListener` — with **zero** third-party crate dependencies in `Cargo.toml`)
- **Cross-Compilation & Static Linking:**
  - Linux (`aarch64-unknown-linux-musl` & `x86_64-unknown-linux-musl`) statically linked via `cargo-zigbuild` and `musl` libc
  - macOS (`aarch64-apple-darwin` & `x86_64-apple-darwin`) and Windows (`x86_64-pc-windows-msvc`) compiled natively via `cargo`
- **CI/CD & Release Automation:** GitHub Actions (`.github/workflows/main.yml`) runs the tests on every pull request and publishes binaries for every version tag
- **Frontend & Web Hosting:** Embedded zero-dependency HTML/CSS/JS local Web UI (`--ui`) and static GitHub Pages product website & browser sandbox (`docs/index.html`)

---

## 5. System Architecture

`medisimp` is intentionally engineered from scratch with **zero third-party crate dependencies** so every line of logic is transparent, auditable, and easy to maintain:

```text
medisimp/
├── Cargo.toml                  # Package metadata (zero external dependencies)
├── src/
│   ├── lib.rs                  # Core text-processing engine: PII redaction & 50+ term glossary
│   └── main.rs                 # CLI parser, stdin/file I/O, and std::net::TcpListener local web server
├── demo/                       # Ten tough made-up reports and their results
├── tests/                      # Tests for redaction, command line, local web page and browser demo
├── docs/
│   ├── index.html              # GitHub Pages product landing page & live browser sandbox
│   └── medisimp.wasm           # src/lib.rs compiled for the browser
├── build-web.sh                # Rebuilds docs/medisimp.wasm
└── .github/workflows/
    └── main.yml                # Tests, and release builds for macOS, Linux & Windows
```

To work on the code, use Rust 1.91 or newer:

```bash
cargo test                                  # run the tests
./build-web.sh                              # after a change to src/lib.rs
cargo build && node tests/web_demo.mjs      # check the browser demo
```

To publish a release, push a version tag, for example `git tag v0.4.0 && git push origin v0.4.0`.

---

## 6. Download & Installation (macOS, Linux & Windows)

Each file on the [releases page](https://github.com/Newbie27-ms/medisimp/releases/latest) holds one program and needs no installer.

| System | File |
| --- | --- |
| macOS, Apple Silicon | `aarch64-apple-darwin.tar.gz` |
| macOS, Intel | `x86_64-apple-darwin.tar.gz` |
| Linux, ARM | `aarch64-unknown-linux-musl.tar.gz` |
| Linux, x86 | `x86_64-unknown-linux-musl.tar.gz` |
| Windows (from v0.4.0) | `x86_64-pc-windows-msvc.zip` |

On macOS and Linux, unpack it and move it to a folder in your `PATH`:

```bash
tar -xzf aarch64-apple-darwin.tar.gz
sudo mv medisimp /usr/local/bin/
medisimp --help
```

If macOS blocks a file that you downloaded with a browser, run `xattr -d com.apple.quarantine medisimp` first.

To build it yourself instead, run `cargo install --path .` in this folder.

---

## 7. How to Use (All 3 Modes)

**1. Local web page.** Start it, then open http://127.0.0.1:8080. The dashboard cleans the text as you type, counts what it hid and lists the terms. You can also drop a text file on it. Use `--port` if 8080 is taken.

```bash
medisimp --ui
medisimp --ui --port 9000
```

**2. Command line.**

```bash
medisimp report.txt                     # show the result
medisimp report.txt -o clean_report.md  # save the result
pbpaste | medisimp | pbcopy             # clean the clipboard (macOS)
medisimp report.txt --no-redact         # only add the glossary
```

**3. Browser.** Paste text into the [live demo](https://newbie27-ms.github.io/medisimp/). It stays in your browser.

### Limits

medisimp works with fixed rules, not with an AI model. It knows several hundred common first names, but it can miss a rare name that stands alone in running text ("Eryk came in today"), and most addresses outside the German format. It reads plain text, not PDF files or scans. **Read the result before you share it.** The glossary explains terms and is not medical advice.

---

## 8. Example Input & Output

`medisimp discharge_summary.txt` turns this made-up report

```text
Patient: Anna Schmidt
DOB: 22.08.1975
Contact: anna.schmidt@example.de | +491701234567
Admission Date: 03.11.2026 | ID: PAT-883920
Hx: T2DM and mild HTN.
Discharge Dx: Acute SOB ruled out for MI via CXR and ECG.
Labs: HbA1c 7.4%, LDL 145 mg/dL, eGFR 78, CRP slightly elevated, CBC/WBC normal.
Rx: Metformin 500mg PO BID; Lisinopril 10mg PO daily; Ibuprofen PRN.
```

into this:

```markdown
## Cleaned Medical Report

Patient: [REDACTED]
DOB: [REDACTED]
Contact: [REDACTED] | [REDACTED]
Admission Date: [REDACTED-DATE] | ID: [REDACTED]
Hx: T2DM and mild HTN.
Discharge Dx: Acute SOB ruled out for MI via CXR and ECG.
Labs: HbA1c 7.4%, LDL 145 mg/dL, eGFR 78, CRP slightly elevated, CBC/WBC normal.
Rx: Metformin 500mg PO BID; Lisinopril 10mg PO daily; Ibuprofen PRN.

## Plain-Language Glossary
- **Hx**: Medical History (past health background)
- **T2DM**: Type 2 Diabetes Mellitus (adult-onset insulin resistance)
- **HTN**: Hypertension (high blood pressure)
- **Dx**: Diagnosis (identified medical condition)
- **SOB**: Shortness of Breath (dyspnea)
- **MI**: Myocardial Infarction (heart attack)
- **CXR**: Chest X-Ray (imaging scan of the heart, lungs, and chest bones)
- **ECG**: Electrocardiogram (test recording electrical signals in the heart)
- **HbA1c**: Glycated Hemoglobin (3-month average blood sugar level)
- **LDL**: Low-Density Lipoprotein ('bad' cholesterol that can build up in arteries)
- **eGFR**: Estimated Glomerular Filtration Rate (measures kidney filtering efficiency)
- **CRP**: C-Reactive Protein (blood marker indicating inflammation)
- **CBC**: Complete Blood Count (broad panel measuring blood cells)
- **WBC**: White Blood Cells (immune cells that fight infection)
- **Rx**: Prescription (ordered medication or treatment)
- **PO**: Per Os (medication taken by mouth)
- **BID**: Bis in Die (take twice a day)
- **PRN**: Pro Re Nata (take only as needed)
```

---

## 9. Target Groups & Business Model

| Group | What they get |
| --- | --- |
| Patients and caregivers | A report they can understand, without sending personal data to an online service |
| Developers and AI users | A filter in front of any AI agent, so that only cleaned Markdown reaches the model |
| Clinics and health startups | A small program that they can check line by line and run on their own machines |

- **Community Edition (free):** The command-line tool, the local web page and the glossary in this repository.
- **Clinical Pro (planned, €19 / month):** Larger ICD-10 and LOINC dictionaries, redaction rules for HL7/FHIR, and audit logs.
