//! Runs the tough reports in demo/ and compares them with demo/results/.
//! After a wanted change: UPDATE_DEMO=1 cargo test --test demo, then read the diff.

use medisimp::simplify_report;
use std::fs;

/// Words that must never be visible in the result
const SECRETS: &[(&str, &[&str])] = &[
    (
        "01_german_discharge_letter.txt",
        &[
            "Brandner",
            "Jürgen",
            "Hölzl",
            "1951",
            "Stadtpark",
            "Deggendorf",
            "Dezember",
            "Renate",
            "4471",
            "23456789",
            "K482915037",
            "Aschenbrenner",
            "Nguyen",
        ],
    ),
    (
        "02_er_dictation.txt",
        &[
            "Dariusz",
            "ojcik",
            "1979",
            "Malgorzata",
            "5309",
            "okonkwo",
            "Maple",
            "00482913",
        ],
    ),
    (
        "03_scanned_form_ocr.txt",
        &[
            "BRIEN", "O'Brien", "SIOBHAN", "Siobhan", "1964", "77812", "8890", "Declan", "Venkat",
        ],
    ),
    (
        "04_lab_export.csv",
        &[
            "Kowalski",
            "Piotr",
            "1988",
            "0093412",
            "kowalski",
            "Haddad",
            "Layla",
            "19901130",
            "layla",
            "900123",
            "Smith",
            "Will\"",
            "1975",
            "will.smith",
        ],
    ),
    (
        "05_ward_chat.txt",
        &[
            "Kim",
            "Berg",
            "van der",
            "Osei",
            "Femke",
            "femke",
            "5678",
            "Abdulrahman",
            "Yusuf",
        ],
    ),
    (
        "07_referral_email.txt",
        &[
            "Adeyemi", "adeyemi", "Fatou", "Diallo", "diallo", "1993", "Ngozi", "Harbour", "5TY",
            "0321", "5919", "88341", "2026",
        ],
    ),
    (
        "08_markdown_and_json.txt",
        &["Hiroshi", "Tanaka", "1960", "5678", "7781", "2027"],
    ),
    (
        "09_unseen_nursing_home_report.txt",
        &[
            "Korbinian",
            "0160",
            "Yilmaz",
            "Obermeier",
            "Szymanski",
            "Huber",
            "Marktplatz",
            "Zwiesel",
            "Achterberg",
            "C01X00T47",
        ],
    ),
    (
        "10_unseen_discharge_note.txt",
        &[
            "77-31-90",
            "Chukwuemeka",
            "Obi",
            "1948",
            "Fairweather",
            "Thornhill",
            "2QT",
            "Raghunathan",
            "emeka_obi",
            "4960",
        ],
    ),
];

#[test]
fn demo_reports_hide_their_secrets() {
    for (file, secrets) in SECRETS {
        let input = fs::read_to_string(format!("demo/{file}")).unwrap();
        let out = simplify_report(&input, true);
        for secret in *secrets {
            assert!(input.contains(secret), "{file} has no '{secret}'");
            assert!(
                !out.contains(secret),
                "'{secret}' leaked from {file}\n{out}"
            );
        }
    }
}

#[test]
fn look_alikes_stay() {
    let input = fs::read_to_string("demo/06_look_alikes.txt").unwrap();
    assert!(simplify_report(&input, true).contains(input.trim()));
}

#[test]
fn demo_results_are_up_to_date() {
    for entry in fs::read_dir("demo").unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_stem().unwrap().to_str().unwrap().to_string();
        if path.is_dir() || name == "README" {
            continue;
        }
        let out = simplify_report(&fs::read_to_string(&path).unwrap(), true);
        let result = format!("demo/results/{name}.md");
        if std::env::var_os("UPDATE_DEMO").is_some() {
            fs::create_dir_all("demo/results").unwrap();
            fs::write(&result, &out).unwrap();
        }
        assert_eq!(out, fs::read_to_string(&result).unwrap(), "{result}");
    }
}
