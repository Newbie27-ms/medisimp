use medisimp::simplify_report;

fn assert_hidden(input: &str, secret: &str) {
    let out = simplify_report(input, true);
    assert!(
        !out.contains(secret),
        "'{secret}' leaked from: {input}\n{out}"
    );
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

#[test]
fn hides_several_fields_on_one_line() {
    assert_hidden("Patient: Lukas Weber | DOB: 19.04.1968", "1968");
    assert_hidden("Discharged today | Name: Anna Schmidt", "Schmidt");
    assert_hidden("Patient: Weber | Lukas", "Lukas");
    assert_hidden("| Patient | Eva Lindt | HR 88 |", "Lindt");
    assert_hidden("**Patient:** Karl Braun", "Braun");
    let out = simplify_report("Seen today, DOB: 19.04.1968, HTN known", true);
    assert!(
        out.contains("Seen today, DOB: [REDACTED], HTN known"),
        "{out}"
    );
}

#[test]
fn hides_values_on_the_next_line() {
    assert_hidden("Patient:\nLukas Weber\nHTN", "Weber");
    assert_hidden("Address:\nHauptweg 3\n94032 Passau", "Passau");
    assert_hidden("Address: Hauptweg 3\n94032 Passau", "Passau");
}

#[test]
fn hides_known_names_everywhere() {
    let report = "Patient: Lukas Weber\nWeber reports pain. LUKAS agrees. Weber's BP is high.";
    assert_hidden(report, "Weber");
    assert_hidden(report, "LUKAS");
    assert_hidden("Mrs. Schmidt came.\nSchmidt left.", "Schmidt");
}

#[test]
fn hides_unusual_names_after_titles() {
    assert_hidden("Dr. med. Hans Müller", "Müller");
    assert_hidden("Prof. Dr. Weber", "Weber");
    assert_hidden("Dr. A. Becker", "Becker");
    assert_hidden("Dr. von Hagen", "Hagen");
    assert_hidden("Mr. SCHMITZ", "SCHMITZ");
    assert!(simplify_report("Dr. Weber MRI ordered", true).contains("MRI ordered"));
}

#[test]
fn hides_short_and_joined_dates() {
    assert_hidden("Seen 12 Nov 2026", "Nov");
    assert_hidden("Seen 3. Nov. 2026", "2026");
    assert_hidden("Born 19-Apr-1968", "1968");
    assert_hidden("Born 19. 04. 1968", "1968");
    assert_hidden("Stay 08.11.2026-12.11.2026", "2026");
    assert_hidden("Stay 08.11.26-12.11.26", "11.26");
    assert_hidden("DOB:19.04.1968", "1968");
    assert_hidden("Seen on 3 November", "November");
}

#[test]
fn hides_ids_and_addresses_in_text() {
    assert_hidden("Patient ID 883920", "883920");
    assert_hidden("MRN#445566", "445566");
    assert_hidden("Insurance number 12345", "12345");
    assert_hidden("see pat-994821", "994821");
    assert_hidden("SSN 123-45-6789", "6789");
    assert_hidden("KVNR A123456789", "A123");
    assert_hidden("Call 555-123-4567", "4567");
    assert_hidden("Mail:anna@example.de;tel:+491701234567", "anna");
    assert_hidden("Mail:anna@example.de;tel:+491701234567", "1234567");
    assert_hidden("Lives at Bahnhofstraße 14, 94032 Passau.", "Passau");
}

#[test]
fn hides_the_first_line_after_a_byte_order_mark() {
    assert_hidden("\u{feff}Patient: Anna Schmidt", "Anna");
}

#[test]
fn keeps_clinical_text_as_it_was() {
    for line in [
        "Drug name: Metformin",
        "Ibuprofen 400 mg 1-0-1, may cause 5 may-type reactions",
        "Hb\t12.1   (12.0-15.0)",
        "Range 0.500 0.750 1.234, 1000000 units at 08:30",
    ] {
        let out = simplify_report(line, true);
        assert!(out.contains(line), "{line}\n{out}");
    }
}

#[test]
fn explains_terms_in_reading_order() {
    let out = simplify_report("hba1c 7, then BP and stage IV cancer", true);
    assert!(out.find("**HbA1c**").unwrap() < out.find("**BP**").unwrap());
    assert!(!out.contains("**IV**"));
    assert!(simplify_report("IV fluids", true).contains("**IV**"));
}

#[test]
fn no_redact_keeps_the_text() {
    assert!(simplify_report("Patient: Anna Schmidt", false).contains("Patient: Anna Schmidt"));
}

#[test]
fn hides_names_without_label_or_title() {
    assert_hidden("Lukas came in today.", "Lukas");
    assert_hidden("Today Anna Schmidt was seen. Schmidt is well.", "Schmidt");
    assert_hidden("Spoke to Mohammed A. Rahman about HTN", "Rahman");
    assert_hidden("Anna-Lena's BP is high", "Lena");
    assert_hidden("LUKAS WEBER WAS SEEN", "WEBER");
    assert_hidden("Mark Weber called", "Weber");
    assert_hidden("The patient Eryk Nowak came in.", "Nowak");
    assert_hidden("a man named Eryk with HTN", "Eryk");
    assert_hidden("Eryk Nowak is a 58-year-old man. Nowak smokes.", "Nowak");
    assert_hidden("Eryk Nowak, 58 Jahre, HTN", "Eryk");
}

#[test]
fn keeps_clinical_words_that_look_like_names() {
    for line in [
        "Patient Discharge Summary",
        "Patient reports pain. Patient Denies fever.",
        "Chest Pain, 58 mmHg. Heart Rate 80.",
        "Will follow up. Mark the site. Hope for recovery. Max dose 40 mg.",
        "Parkinson, Crohn and Alzheimer disease; Aspirin 100 mg",
        "ALI and EVA ruled out",
        "Start Metformin and Salbutamol on Monday in Passau",
    ] {
        let out = simplify_report(line, true);
        assert!(out.contains(line), "{line}\n{out}");
    }
    let out = simplify_report("Anna Metformin 500 mg, Metformin again", true);
    assert!(out.contains("Metformin 500 mg, Metformin again"), "{out}");
}
