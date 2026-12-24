use medisimp::simplify_report;

fn assert_hidden(input: &str, secret: &str) {
    let out = simplify_report(input, true);
    assert!(!out.contains(secret), "'{secret}' leaked from: {input}\n{out}");
}

#[test]
fn hides_labelled_lines() {
    assert_hidden("Patient Name: Anna Schmidt", "Anna");
    assert_hidden("Patientin: Anna Schmidt", "Anna");
    assert_hidden("Date of Birth: 22/08/1975", "1975");
}

#[test]
fn hides_names_after_titles() {
    assert_hidden("Mrs. Anna Schmidt seen today.", "Schmidt");
    assert_hidden("Seen by Dr. Weber, stable.", "Weber");
}

#[test]
fn hides_dates() {
    assert_hidden("Seen on 3 November 2026.", "November");
    assert_hidden("Seen on November 3, 2026.", "2026");
    assert_hidden("Born (22.08.1975): fine", "1975");
    assert_hidden("Born 22/08/1975", "1975");
}

#[test]
fn hides_phone_numbers() {
    assert_hidden("Call +49 170 1234567, please", "1234567");
    assert_hidden("Mobile 0170 1234567", "1234567");
    assert_hidden("Tel (0851) 509-1234", "509");
}

#[test]
fn keeps_medical_values() {
    let line = "BP 158/94, HbA1c 7.9%, WBC 11.4, Metformin 1000 mg, dose 0.5 mg";
    assert!(simplify_report(line, true).contains(line));
}

#[test]
fn ignores_normal_words() {
    assert!(!simplify_report("Alt text: mi casa, po box", true).contains("Glossary"));
}
