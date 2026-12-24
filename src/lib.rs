pub fn simplify_report(input: &str, redact_pii: bool) -> String {
    let mut output_lines = Vec::new();
    let mut found_terms: Vec<(&str, &str)> = Vec::new();

    // Comprehensive clinical dictionary covering labs, vitals, diagnoses, and prescriptions
    let glossary = [
        ("BP", "Blood Pressure (force of blood against artery walls)"),
        ("HR", "Heart Rate (beats per minute)"),
        ("SpO2", "Peripheral Oxygen Saturation (percentage of oxygen in the blood)"),
        ("BMI", "Body Mass Index (body fat estimate based on height and weight)"),
        ("HTN", "Hypertension (high blood pressure)"),
        ("DM", "Diabetes Mellitus (chronic high blood sugar condition)"),
        ("T2DM", "Type 2 Diabetes Mellitus (adult-onset insulin resistance)"),
        ("COPD", "Chronic Obstructive Pulmonary Disease (long-term lung airflow blockage)"),
        ("MI", "Myocardial Infarction (heart attack)"),
        ("CVA", "Cerebrovascular Accident (stroke)"),
        ("SOB", "Shortness of Breath (dyspnea)"),
        ("Hx", "Medical History (past health background)"),
        ("Dx", "Diagnosis (identified medical condition)"),
        ("Rx", "Prescription (ordered medication or treatment)"),
        ("Tx", "Treatment (medical management plan)"),
        ("CBC", "Complete Blood Count (broad panel measuring blood cells)"),
        ("WBC", "White Blood Cells (immune cells that fight infection)"),
        ("RBC", "Red Blood Cells (cells that carry oxygen throughout the body)"),
        ("HGB", "Hemoglobin (oxygen-carrying protein in red blood cells)"),
        ("PLT", "Platelets (blood cells responsible for clotting)"),
        ("MCV", "Mean Corpuscular Volume (average size of red blood cells)"),
        ("HbA1c", "Glycated Hemoglobin (3-month average blood sugar level)"),
        ("LDL", "Low-Density Lipoprotein ('bad' cholesterol that can build up in arteries)"),
        ("HDL", "High-Density Lipoprotein ('good' cholesterol that helps clear arteries)"),
        ("TSH", "Thyroid-Stimulating Hormone (regulates thyroid gland function)"),
        ("ALT", "Alanine Aminotransferase (liver enzyme checked for liver health)"),
        ("AST", "Aspartate Aminotransferase (enzyme checked for liver or muscle injury)"),
        ("eGFR", "Estimated Glomerular Filtration Rate (measures kidney filtering efficiency)"),
        ("CRP", "C-Reactive Protein (blood marker indicating inflammation)"),
        ("ECG", "Electrocardiogram (test recording electrical signals in the heart)"),
        ("EKG", "Electrocardiogram (test recording electrical signals in the heart)"),
        ("CXR", "Chest X-Ray (imaging scan of the heart, lungs, and chest bones)"),
        ("MRI", "Magnetic Resonance Imaging (detailed magnetic scan of soft tissues)"),
        ("CT", "Computed Tomography (cross-sectional X-ray imaging scan)"),
        ("PO", "Per Os (medication taken by mouth)"),
        ("IV", "Intravenous (medication delivered directly into a vein)"),
        ("BID", "Bis in Die (take twice a day)"),
        ("TID", "Ter in Die (take three times a day)"),
        ("QID", "Quater in Die (take four times a day)"),
        ("PRN", "Pro Re Nata (take only as needed)"),
    ];

    for line in input.lines() {
        let trimmed = line.trim();

        // 1. Redact explicit patient header lines
        if redact_pii && is_sensitive_header(trimmed) {
            let label = trimmed.split(':').next().unwrap_or("Field").trim();
            output_lines.push(format!("{}: [REDACTED]", label));
            continue;
        }

        // 2. Redact inline emails, dates (DD.MM.YYYY or YYYY-MM-DD), and phone/ID numbers
        let processed_line = if redact_pii {
            redact_inline_tokens(line)
        } else {
            line.to_string()
        };

        // 3. Whole-word scan for medical abbreviations
        for &(term, explanation) in &glossary {
            if contains_whole_word(&processed_line, term)
                && !found_terms.iter().any(|&(t, _)| t == term)
            {
                found_terms.push((term, explanation));
            }
        }

        output_lines.push(processed_line);
    }

    let mut result = String::from("## Cleaned Medical Report\n\n");
    result.push_str(&output_lines.join("\n"));

    if !found_terms.is_empty() {
        result.push_str("\n\n## Plain-Language Glossary\n");
        for (term, explanation) in found_terms {
            result.push_str(&format!("- **{}**: {}\n", term, explanation));
        }
    }

    result
}

fn is_sensitive_header(trimmed: &str) -> bool {
    let Some((label, _)) = trimmed.split_once(':') else {
        return false;
    };
    let labels = [
        // English
        "patient", "patient name", "name", "full name", "dob", "date of birth", "birth",
        "birth date", "id", "patient id", "mrn", "address", "phone", "telephone", "mobile",
        "email", "e-mail", "insurance", "insurance number",
        // German
        "patientin", "vorname", "nachname", "geburtsdatum", "geb.", "adresse", "anschrift",
        "telefon", "handy", "versicherung", "versichertennummer",
    ];
    labels.contains(&label.trim().to_lowercase().as_str())
}

/// Removes punctuation around a word: "(22.08.1975)," becomes "22.08.1975"
fn core(word: &str) -> &str {
    word.trim_matches(|c: char| !c.is_alphanumeric() && c != '+')
}

/// Swaps the middle of a word for a label and keeps the punctuation around it
fn mask(word: &str, label: &str) -> String {
    word.replacen(core(word), label, 1)
}

fn redact_inline_tokens(line: &str) -> String {
    let words: Vec<&str> = line.split_whitespace().collect();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;

    while i < words.len() {
        let word = words[i];
        let clean = core(word);

        if clean.contains('@') && clean.contains('.') {
            out.push(mask(word, "[REDACTED-EMAIL]"));
            i += 1;
        } else if is_date_like(clean) {
            out.push(mask(word, "[REDACTED-DATE]"));
            i += 1;
        } else if let Some(used) = written_date(&words[i..]) {
            let end = words[i + used - 1];
            let tail = &end[end.trim_end_matches(|c: char| !c.is_alphanumeric()).len()..];
            out.push(format!("[REDACTED-DATE]{}", tail));
            i += used;
        } else if let Some(used) = phone_length(&words[i..]) {
            let end = words[i + used - 1];
            let tail = &end[end.trim_end_matches(|c: char| !c.is_alphanumeric()).len()..];
            out.push(format!("[REDACTED-ID]{}", tail));
            i += used;
        } else if clean.starts_with("PAT-") && clean.chars().filter(|c| c.is_ascii_digit()).count() >= 4 {
            out.push(mask(word, "[REDACTED-ID]"));
            i += 1;
        } else if is_title(word) {
            out.push(word.to_string());
            i += 1;
            // Hide up to 3 capitalised words that follow a title such as "Mrs."
            let mut hidden = 0;
            while i < words.len() && hidden < 3 && looks_like_name(core(words[i])) {
                let ends_here = words[i].ends_with([',', '.', ';', ':', ')']);
                if hidden == 0 {
                    out.push(mask(words[i], "[REDACTED-NAME]"));
                } else if ends_here {
                    let tail = &words[i][words[i].len() - 1..];
                    if let Some(last) = out.last_mut() {
                        last.push_str(tail);
                    }
                }
                hidden += 1;
                i += 1;
                if ends_here {
                    break;
                }
            }
        } else {
            out.push(word.to_string());
            i += 1;
        }
    }

    let indent = &line[..line.len() - line.trim_start().len()];
    format!("{}{}", indent, out.join(" "))
}

fn is_title(word: &str) -> bool {
    ["Mr", "Mr.", "Mrs", "Mrs.", "Ms", "Ms.", "Dr", "Dr.", "Herr", "Frau"].contains(&word)
}

fn looks_like_name(word: &str) -> bool {
    word.chars().next().is_some_and(|c| c.is_uppercase()) && word.chars().any(|c| c.is_lowercase())
}

fn is_number(s: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&s.len()) && s.chars().all(|c| c.is_ascii_digit())
}

/// Matches 22.08.1975, 22/08/1975, 22-08-75 and 1975-08-22
fn is_date_like(s: &str) -> bool {
    ['.', '/', '-'].iter().any(|&sep| {
        let p: Vec<&str> = s.split(sep).collect();
        p.len() == 3
            && ((is_number(p[0], 1, 2) && is_number(p[1], 1, 2) && (is_number(p[2], 2, 2) || is_number(p[2], 4, 4)))
                || (is_number(p[0], 4, 4) && is_number(p[1], 1, 2) && is_number(p[2], 1, 2)))
    })
}

fn is_month(s: &str) -> bool {
    [
        "january", "february", "march", "april", "may", "june", "july", "august", "september",
        "october", "november", "december", "januar", "februar", "märz", "mai", "juni", "juli",
        "oktober", "dezember",
    ]
    .contains(&s.to_lowercase().as_str())
}

/// Matches "3 November 2026" and "November 3, 2026". Returns how many words were used.
fn written_date(words: &[&str]) -> Option<usize> {
    if words.len() < 3 {
        return None;
    }
    let (a, b, c) = (core(words[0]), core(words[1]), core(words[2]));
    let day = |s: &str| is_number(s.trim_end_matches(['s', 't', 'n', 'd', 'r', 'h']), 1, 2);
    let matches = is_number(c, 4, 4) && ((day(a) && is_month(b)) || (is_month(a) && day(b)));
    matches.then_some(3)
}

/// Matches phone numbers, also with spaces: "+49 170 1234567", "0170 1234567"
fn phone_length(words: &[&str]) -> Option<usize> {
    let first = words[0].trim_start_matches('(');
    let mut chars = first.chars();
    let starts_ok = matches!(
        (chars.next(), chars.next()),
        (Some('+' | '0'), Some(c)) if c.is_ascii_digit()
    );
    if !starts_ok {
        return None;
    }
    let mut digits = 0;
    let mut used = 0;
    for word in words {
        let allowed = word.chars().all(|c| c.is_ascii_digit() || "+-/().,;".contains(c));
        if !allowed || is_date_like(core(word)) {
            break;
        }
        digits += word.chars().filter(|c| c.is_ascii_digit()).count();
        used += 1;
        if word.ends_with([',', ';', '.']) {
            break;
        }
    }
    (7..=15).contains(&digits).then_some(used)
}

/// "ALT" and "Alt text" are different things, so capital letters must match
fn contains_whole_word(line: &str, word: &str) -> bool {
    let upper = word.to_uppercase();
    line.split(|c: char| !c.is_alphanumeric())
        .any(|token| token == word || token == upper)
}
