//! Core engine of medisimp: hides personal data in medical text and explains abbreviations.
//!
//! The command line tool, the local web page and the browser demo all call `simplify_report`,
//! so they always give the same result.

use std::collections::HashSet;

/// Clinical dictionary covering labs, vitals, diagnoses and prescriptions
const GLOSSARY: &[(&str, &str)] = &[
    ("BP", "Blood Pressure (force of blood against artery walls)"),
    ("HR", "Heart Rate (beats per minute)"),
    (
        "SpO2",
        "Peripheral Oxygen Saturation (percentage of oxygen in the blood)",
    ),
    (
        "BMI",
        "Body Mass Index (body fat estimate based on height and weight)",
    ),
    ("HTN", "Hypertension (high blood pressure)"),
    (
        "DM",
        "Diabetes Mellitus (chronic high blood sugar condition)",
    ),
    (
        "T2DM",
        "Type 2 Diabetes Mellitus (adult-onset insulin resistance)",
    ),
    (
        "COPD",
        "Chronic Obstructive Pulmonary Disease (long-term lung airflow blockage)",
    ),
    ("MI", "Myocardial Infarction (heart attack)"),
    ("CVA", "Cerebrovascular Accident (stroke)"),
    ("SOB", "Shortness of Breath (dyspnea)"),
    ("Hx", "Medical History (past health background)"),
    ("Dx", "Diagnosis (identified medical condition)"),
    ("Rx", "Prescription (ordered medication or treatment)"),
    ("Tx", "Treatment (medical management plan)"),
    (
        "CBC",
        "Complete Blood Count (broad panel measuring blood cells)",
    ),
    (
        "WBC",
        "White Blood Cells (immune cells that fight infection)",
    ),
    (
        "RBC",
        "Red Blood Cells (cells that carry oxygen throughout the body)",
    ),
    (
        "HGB",
        "Hemoglobin (oxygen-carrying protein in red blood cells)",
    ),
    ("PLT", "Platelets (blood cells responsible for clotting)"),
    (
        "MCV",
        "Mean Corpuscular Volume (average size of red blood cells)",
    ),
    (
        "HbA1c",
        "Glycated Hemoglobin (3-month average blood sugar level)",
    ),
    (
        "LDL",
        "Low-Density Lipoprotein ('bad' cholesterol that can build up in arteries)",
    ),
    (
        "HDL",
        "High-Density Lipoprotein ('good' cholesterol that helps clear arteries)",
    ),
    (
        "TSH",
        "Thyroid-Stimulating Hormone (regulates thyroid gland function)",
    ),
    (
        "ALT",
        "Alanine Aminotransferase (liver enzyme checked for liver health)",
    ),
    (
        "AST",
        "Aspartate Aminotransferase (enzyme checked for liver or muscle injury)",
    ),
    (
        "eGFR",
        "Estimated Glomerular Filtration Rate (measures kidney filtering efficiency)",
    ),
    (
        "CRP",
        "C-Reactive Protein (blood marker indicating inflammation)",
    ),
    (
        "ECG",
        "Electrocardiogram (test recording electrical signals in the heart)",
    ),
    (
        "EKG",
        "Electrocardiogram (test recording electrical signals in the heart)",
    ),
    (
        "CXR",
        "Chest X-Ray (imaging scan of the heart, lungs, and chest bones)",
    ),
    (
        "MRI",
        "Magnetic Resonance Imaging (detailed magnetic scan of soft tissues)",
    ),
    (
        "CT",
        "Computed Tomography (cross-sectional X-ray imaging scan)",
    ),
    ("PO", "Per Os (medication taken by mouth)"),
    (
        "IV",
        "Intravenous (medication delivered directly into a vein)",
    ),
    ("BID", "Bis in Die (take twice a day)"),
    ("TID", "Ter in Die (take three times a day)"),
    ("QID", "Quater in Die (take four times a day)"),
    ("PRN", "Pro Re Nata (take only as needed)"),
    (
        "Hb",
        "Hemoglobin (oxygen-carrying protein in red blood cells)",
    ),
    (
        "HCT",
        "Hematocrit (share of the blood made up of red blood cells)",
    ),
    (
        "INR",
        "International Normalized Ratio (how long the blood takes to clot)",
    ),
    (
        "BUN",
        "Blood Urea Nitrogen (waste product checked for kidney health)",
    ),
    (
        "CKD",
        "Chronic Kidney Disease (long-term loss of kidney function)",
    ),
    (
        "CHF",
        "Congestive Heart Failure (heart pumps less blood than the body needs)",
    ),
    (
        "CAD",
        "Coronary Artery Disease (narrowed arteries that supply the heart)",
    ),
    ("AF", "Atrial Fibrillation (irregular heartbeat)"),
    (
        "DVT",
        "Deep Vein Thrombosis (blood clot in a deep vein, often in the leg)",
    ),
    (
        "TIA",
        "Transient Ischemic Attack (brief stroke-like episode)",
    ),
    (
        "UTI",
        "Urinary Tract Infection (infection of the bladder, kidneys or urinary tubes)",
    ),
    (
        "GERD",
        "Gastroesophageal Reflux Disease (long-term acid reflux)",
    ),
    (
        "ICU",
        "Intensive Care Unit (ward for seriously ill patients)",
    ),
    ("NPO", "Nil Per Os (nothing to eat or drink)"),
];

/// What kind of value follows a label such as "Patient:" or "DOB:"
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// A person. The name is also hidden in the rest of the report.
    Name,
    /// A short value such as a number or a date
    Code,
    /// An address, which may continue on the next line
    Place,
    /// Any other text
    Text,
}

const LABELS: &[(&str, Kind)] = &[
    // English
    ("patient", Kind::Name),
    ("patient name", Kind::Name),
    ("patient's name", Kind::Name),
    ("name of patient", Kind::Name),
    ("name", Kind::Name),
    ("full name", Kind::Name),
    ("first name", Kind::Name),
    ("last name", Kind::Name),
    ("surname", Kind::Name),
    ("contact", Kind::Name),
    ("emergency contact", Kind::Name),
    ("next of kin", Kind::Name),
    ("doctor", Kind::Name),
    ("physician", Kind::Name),
    ("attending physician", Kind::Name),
    ("signed by", Kind::Name),
    ("dob", Kind::Code),
    ("d.o.b", Kind::Code),
    ("date of birth", Kind::Code),
    ("birth", Kind::Text),
    ("birth date", Kind::Code),
    ("birthdate", Kind::Code),
    ("birthday", Kind::Code),
    ("id", Kind::Code),
    ("patient id", Kind::Code),
    ("mrn", Kind::Code),
    ("medical record number", Kind::Code),
    ("ssn", Kind::Code),
    ("hospital no", Kind::Code),
    ("hospital number", Kind::Code),
    ("nhs number", Kind::Code),
    ("passport", Kind::Code),
    ("address", Kind::Place),
    ("phone", Kind::Code),
    ("phone number", Kind::Code),
    ("telephone", Kind::Code),
    ("tel", Kind::Code),
    ("mobile", Kind::Code),
    ("fax", Kind::Code),
    ("email", Kind::Code),
    ("e-mail", Kind::Code),
    ("mail", Kind::Code),
    ("insurance", Kind::Text),
    ("insurance number", Kind::Code),
    ("insurance id", Kind::Code),
    ("signed", Kind::Name),
    ("from", Kind::Name),
    ("to", Kind::Name),
    ("cc", Kind::Name),
    // Field names in exported data
    ("firstname", Kind::Name),
    ("lastname", Kind::Name),
    ("familyname", Kind::Name),
    ("patientname", Kind::Name),
    ("patientid", Kind::Code),
    ("dateofbirth", Kind::Code),
    ("phonenumber", Kind::Code),
    // German
    ("patientin", Kind::Name),
    ("patientenname", Kind::Name),
    ("vorname", Kind::Name),
    ("nachname", Kind::Name),
    ("arzt", Kind::Name),
    ("ärztin", Kind::Name),
    ("hausarzt", Kind::Name),
    ("geburtsdatum", Kind::Code),
    ("geb", Kind::Code),
    ("geboren", Kind::Code),
    ("adresse", Kind::Place),
    ("anschrift", Kind::Place),
    ("telefon", Kind::Code),
    ("handy", Kind::Code),
    ("versicherung", Kind::Text),
    ("versichertennummer", Kind::Code),
    ("patientennummer", Kind::Code),
];

const TITLES: &[&str] = &[
    "Mr",
    "MR",
    "Mrs",
    "MRS",
    "Ms",
    "Miss",
    "Dr",
    "DR",
    "Prof",
    "PROF",
    "Herr",
    "HERR",
    "Herrn",
    "Hr",
    "Fr",
    "Frau",
    "FRAU",
    "Nurse",
    "Schwester",
];

/// Parts of a title that may stand before the name: "Dr. med. Weber", "Prof. Dr. Weber"
const TITLE_PARTS: &[&str] = &[
    "Dr", "Prof", "Univ", "Dipl", "Med", "med", "rer", "nat", "dent", "phil", "habil", "h", "c",
];

/// Small words inside a name: "Dr. von Weber"
const NAME_PARTICLES: &[&str] = &["von", "van", "de", "der", "den", "zu", "zum", "da", "di"];

/// People who are named after their relation to the patient: "his wife Anna Weber"
const RELATIONS: &[&str] = &[
    "wife", "husband", "daughter", "son", "mother", "father", "sister", "brother", "partner",
    "ehefrau", "ehemann", "tochter", "sohn",
];

/// Lines after which a signature follows
const CLOSINGS: &[&str] = &[
    "kind regards",
    "best regards",
    "regards",
    "sincerely",
    "yours sincerely",
    "mit freundlichen grüßen",
    "mit freundlichen grüssen",
];

/// Last names that are also common words. In lower case they are kept.
const COMMON_WORDS: &[&str] = &[
    "white", "black", "brown", "green", "young", "long", "short", "small", "strong", "rice",
    "stone", "wood", "cook", "baker", "day", "little", "best", "rest", "gross", "klein", "lang",
    "kurz", "weiß", "schwarz", "braun", "roth", "stark", "berg", "house", "hand", "foot", "back",
    "head", "price", "banks", "field", "low", "high", "power", "sharp", "hard", "cross", "case",
    "das", "roy", "and", "the", "not", "was", "has", "her", "his", "for", "with",
];

/// Endings of diseases, so that "father Hypertension" is not read as a name
const DISEASE_ENDINGS: &[&str] = &[
    "tension",
    "itis",
    "osis",
    "emia",
    "betes",
    "cancer",
    "stroke",
    "asthma",
    "pathy",
    "carcinoma",
    "infarkt",
];

/// Capitalised words that can follow "Patient:" without being a name
const NOT_NAMES: &[&str] = &[
    "male", "female", "unknown", "none", "redacted", "name", "date", "email", "address", "patient",
];

/// Common first names, for text such as "Lukas came in today". English, German and
/// other names that are frequent in German and English reports. In lower case.
#[rustfmt::skip]
const FIRST_NAMES: &[&str] = &[
    "abdul", "abdullah", "adam", "adrian", "ahmed", "ahmet", "aisha", "alan", "albert",
    "alejandro", "aleksandra", "alessandro", "alex", "alexander", "alexandra", "alfred", "ali",
    "alice", "alina", "amanda", "amelia", "amina", "amir", "amy", "ana", "anastasia", "andrea",
    "andreas", "andrew", "andrzej", "andré", "angela", "angelika", "anil", "anita", "anja",
    "ann", "anna", "anne", "annette", "annika", "anthony", "antje", "anton", "antonia",
    "antonio", "arthur", "ashley", "astrid", "ayesha", "ayse", "barbara", "beate", "ben",
    "benjamin", "bernd", "bernhard", "bettina", "bianca", "birgit", "björn", "brandon",
    "brenda", "brian", "brigitte", "bruno", "carina", "carl", "carla", "carlos", "carmen",
    "carol", "caroline", "catherine", "cem", "charles", "charlotte", "chiara", "chloe", "chloé",
    "christian", "christiane", "christina", "christine", "christoph", "christopher", "clara",
    "claudia", "claus", "cornelia", "cynthia", "dagmar", "daniel", "daniela", "david",
    "deborah", "deepak", "denise", "dennis", "derya", "diana", "diego", "dieter", "dirk",
    "dmitri", "dominik", "donald", "donna", "dorothea", "eduard", "edward", "elena", "elias",
    "elif", "elisabeth", "elizabeth", "elke", "ella", "ellen", "emil", "emily", "emine", "emma",
    "eric", "erich", "erik", "erika", "ernst", "esra", "esther", "eva", "evelyn", "fabian",
    "fahim", "farhan", "fatima", "fatma", "felix", "ferdinand", "finn", "florian", "francesca",
    "francesco", "franz", "franziska", "friedrich", "fritz", "gabriel", "gabriela", "gabriele",
    "georg", "george", "gerda", "gerhard", "gertrud", "giovanni", "gisela", "giulia",
    "giuseppe", "gregor", "gudrun", "gustav", "günter", "günther", "hamza", "hanna", "hannah",
    "hannelore", "hans", "harald", "hasan", "hassan", "heidi", "heike", "heiko", "heinrich",
    "heinz", "helena", "helene", "helga", "helmut", "hendrik", "henry", "herbert", "hermann",
    "holger", "horst", "hubert", "huseyin", "hussein", "hüseyin", "ibrahim", "ilse", "imran",
    "ines", "inge", "ingeborg", "ingrid", "irena", "irene", "irina", "isabel", "isabella",
    "isabelle", "ivan", "jacob", "jakob", "jakub", "jamal", "james", "jana", "janine", "jason",
    "javier", "jeffrey", "jennifer", "jens", "jessica", "jessika", "joachim", "joan", "joanna",
    "johann", "johanna", "johannes", "john", "jonas", "jonathan", "jorge", "jose", "josef",
    "josefine", "joseph", "joshua", "juan", "judith", "julia", "julian", "juliane", "jutta",
    "jörg", "jörn", "jürgen", "kai", "karen", "karim", "karima", "karin", "karl", "karolina",
    "katarzyna", "katharina", "katherine", "kathleen", "kathrin", "katja", "katrin", "kemal",
    "kenneth", "kerstin", "kevin", "khadija", "khalid", "kimberly", "klaus", "konrad",
    "konstantin", "kristin", "kristina", "krzysztof", "kumar", "kurt", "lara", "larissa",
    "lars", "laura", "lea", "lena", "leon", "leonard", "leonie", "leyla", "lieselotte", "lina",
    "linda", "lisa", "lorenz", "lothar", "louis", "louisa", "louise", "luca", "lucas", "lucia",
    "luis", "luisa", "lukas", "lutz", "lydia", "magdalena", "malte", "manfred", "manuel",
    "manuela", "marcel", "marco", "marcus", "margaret", "margarete", "maria", "marianne",
    "marie", "marina", "mario", "marion", "markus", "marlene", "marta", "martha", "martin",
    "martina", "mary", "maryam", "mateo", "mathias", "matteo", "matthew", "matthias",
    "maximilian", "mehmet", "melanie", "melissa", "mia", "michael", "michaela", "michal",
    "michelle", "miguel", "mila", "miriam", "mohamed", "mohammad", "mohammed", "monika",
    "moritz", "muhammad", "murat", "mustafa", "nadine", "nadja", "nancy", "natalia", "natalie",
    "nathan", "neha", "nele", "nicholas", "nicola", "nicolas", "nicole", "niklas", "nikolai",
    "nina", "noah", "nora", "norbert", "nusrat", "olaf", "oleg", "olga", "oliver", "olivia",
    "omar", "oskar", "otto", "pablo", "pamela", "patricia", "patrick", "patrizia", "paul",
    "paula", "pawel", "pedro", "peter", "petra", "philip", "philipp", "pierre", "piotr",
    "priya", "rachel", "rafiq", "rahim", "rahul", "rainer", "raj", "ralf", "ralph", "ramona",
    "raphael", "rebecca", "regina", "reinhard", "reinhold", "renate", "rené", "richard", "rita",
    "robert", "roberto", "roland", "rolf", "ronald", "rosemarie", "rudolf", "ruth", "ryan",
    "sabine", "sabrina", "sadia", "sala", "samantha", "samira", "samuel", "sandra", "sara",
    "sarah", "sascha", "sebastian", "selina", "sergej", "sergio", "sharon", "sigrid", "silke",
    "silvia", "simon", "simone", "sofia", "sofie", "sonja", "sophia", "sophie", "stefan",
    "stefanie", "stephan", "stephanie", "stephen", "steven", "susan", "susanne", "sven",
    "svenja", "svetlana", "sylvia", "sören", "tamara", "tanja", "tanjib", "tariq", "tatjana",
    "theodor", "theresa", "theresia", "thomas", "thorsten", "timothy", "tobias", "torsten",
    "udo", "ulrich", "ulrike", "ursula", "ute", "uwe", "valentina", "vanessa", "vera", "verena",
    "veronika", "victoria", "viktor", "viktoria", "vincent", "virginia", "vladimir", "volker",
    "walter", "waltraud", "werner", "wilhelm", "william", "winfried", "wolfgang", "yasmin",
    "yusuf", "yvonne", "zainab", "zeynep", "zofia", "zoë",
];

/// First names that are also words or abbreviations. They need a last name: "Mark Weber".
const UNCLEAR_FIRST_NAMES: &[&str] = &[
    "art", "bill", "dawn", "faith", "frank", "grace", "heather", "hope", "jack", "jan", "joy",
    "kim", "lily", "mark", "max", "mike", "rose", "ruby", "sam", "tim", "tom", "will",
];

/// Capitalised words that start a heading, as in "Patient Discharge Summary"
const NOT_LAST_NAMES: &[&str] = &[
    "admission",
    "care",
    "data",
    "details",
    "discharge",
    "education",
    "follow",
    "history",
    "information",
    "medical",
    "record",
    "report",
    "reports",
    "summary",
    "the",
    "was",
    "has",
    "is",
    "presents",
    "denies",
    "states",
    "complains",
    "blood",
    "heart",
    "lab",
    "labs",
    "hospital",
    "klinik",
    "clinic",
    "syndrome",
    "disease",
    "test",
    "score",
    "scale",
];

/// Turns a raw report into Markdown: the cleaned text, then a glossary of the terms it uses
pub fn simplify_report(input: &str, redact_pii: bool) -> String {
    // A byte order mark would hide the first label ("Patient:") from the checks below
    let input = input.trim_start_matches('\u{feff}').trim_end();

    let lines: Vec<String> = if redact_pii {
        redact(input)
    } else {
        input.lines().map(str::to_string).collect()
    };

    let mut result = String::from("## Cleaned Medical Report\n\n");
    result.push_str(&lines.join("\n"));
    result.push('\n');

    let terms = find_terms(&lines);
    if !terms.is_empty() {
        result.push_str("\n## Plain-Language Glossary\n");
        for (term, explanation) in terms {
            result.push_str(&format!("- **{term}**: {explanation}\n"));
        }
    }
    result
}

/// Lists the known abbreviations in the order in which the report uses them
fn find_terms(lines: &[String]) -> Vec<(&'static str, &'static str)> {
    let mut found: Vec<(&str, &str)> = Vec::new();
    for line in lines {
        let mut previous = String::new();
        for token in line.split(|c: char| !c.is_alphanumeric()) {
            if token.is_empty() {
                continue;
            }
            // "Stage IV" is the number four, not an infusion
            let is_numeral = token == "IV"
                && ["stage", "grade", "class", "type", "nyha", "stadium", "grad"]
                    .contains(&previous.as_str());
            if let Some(entry) = lookup(token)
                && !is_numeral
                && !found.contains(&entry)
            {
                found.push(entry);
            }
            previous = token.to_lowercase();
        }
    }
    found
}

/// "ALT" and "Alt text" are different things, so capital letters must match.
/// Only terms with a digit, such as HbA1c, may be written in any case.
fn lookup(token: &str) -> Option<(&'static str, &'static str)> {
    GLOSSARY.iter().copied().find(|(term, _)| {
        token == *term
            || token == term.to_uppercase()
            || (term.contains(|c: char| c.is_ascii_digit()) && token.eq_ignore_ascii_case(term))
    })
}

// ---------------------------------------------------------------------------
// Redaction
// ---------------------------------------------------------------------------

/// What the previous line says about the next one
#[derive(Clone, Copy, PartialEq)]
enum Carry {
    Nothing,
    /// The label stood alone, so its value is on the next line
    Value(Kind),
    /// An address ended, so a line such as "94032 Passau" may follow
    Postcode,
}

fn redact(input: &str) -> Vec<String> {
    let mut names = HashSet::new();
    let mut carry = Carry::Nothing;
    let mut table: Option<Table> = None;
    let mut lines = Vec::new();

    let mut rest = input.lines().peekable();
    while let Some(line) = rest.next() {
        if let Some(row) = table.as_ref().and_then(|t| t.redact_row(line, &mut names)) {
            lines.push(row);
            continue;
        }
        table = rest.peek().and_then(|next| Table::from_header(line, next));
        if table.is_some() {
            lines.push(line.to_string());
        } else {
            lines.push(redact_line(line, &mut carry, &mut names));
        }
    }

    // Names are only known after the whole report was read, so they need a second pass
    lines.iter().map(|line| hide_names(line, &names)).collect()
}

/// A table whose first row holds the labels, such as a CSV export
struct Table {
    separator: char,
    columns: Vec<Option<Kind>>,
}

impl Table {
    fn from_header(line: &str, next: &str) -> Option<Table> {
        if line.contains(':') {
            return None;
        }
        [',', ';', '\t', '|'].into_iter().find_map(|separator| {
            let columns: Vec<Option<Kind>> = split_cells(line, separator)
                .into_iter()
                .map(label_kind)
                .collect();
            let is_header = if separator == ',' || separator == ';' {
                columns.len() >= 3 && columns.iter().any(Option::is_some)
            } else {
                // Two labels side by side. In "Patient | Lukas | DOB | 1968" they alternate.
                columns
                    .windows(2)
                    .any(|pair| pair[0].is_some() && pair[1].is_some())
            };
            let fits = split_cells(next, separator).len() == columns.len();
            (is_header && fits).then_some(Table { separator, columns })
        })
    }

    fn redact_row(&self, line: &str, names: &mut HashSet<String>) -> Option<String> {
        let cells = split_cells(line, self.separator);
        if cells.len() != self.columns.len() {
            return None;
        }
        let is_rule = |cell: &str| cell.chars().all(|c| " -:".contains(c));
        let row: Vec<String> = cells
            .into_iter()
            .zip(&self.columns)
            .map(|(cell, column)| match column {
                Some(kind) if !is_rule(cell) => {
                    if *kind == Kind::Name {
                        learn_names(cell, names);
                    }
                    hide_value(cell)
                }
                _ => redact_inline(cell, names),
            })
            .collect();
        Some(row.join(&self.separator.to_string()))
    }
}

/// Splits a table row. A separator inside quotes belongs to the cell.
fn split_cells(line: &str, separator: char) -> Vec<&str> {
    let mut in_quotes = false;
    line.split(|c: char| {
        in_quotes ^= c == '"';
        c == separator && !in_quotes
    })
    .collect()
}

/// Splits a line into its fields: "Patient: ... | DOB: ..." or columns with wide gaps.
/// Returns each field and the separator after it.
fn split_fields(line: &str) -> Vec<(&str, &str)> {
    let mut fields = Vec::new();
    let mut start = 0;
    let mut at = 0;
    while at < line.len() {
        let rest = &line[at..];
        let spaces = rest.len() - rest.trim_start_matches(' ').len();
        let field = line[start..at].trim_end();
        let end = if rest.starts_with(['|', '\t']) {
            at + 1
        } else if spaces >= 3
            && !field.is_empty()
            && !field.ends_with(':')
            && !rest[spaces..].starts_with([':', '|', '\t'])
        {
            at + spaces
        } else {
            at += spaces.max(rest.chars().next().map_or(1, char::len_utf8));
            continue;
        };
        fields.push((&line[start..at], &line[at..end]));
        start = end;
        at = end;
    }
    fields.push((&line[start..], ""));
    fields
}

fn redact_line(line: &str, carry: &mut Carry, names: &mut HashSet<String>) -> String {
    if line.trim().is_empty() {
        return line.to_string();
    }
    let bare = line.trim().trim_end_matches([',', '.', '!']).to_lowercase();
    if CLOSINGS.contains(&bare.as_str()) {
        *carry = Carry::Value(Kind::Name);
        return line.to_string();
    }
    match std::mem::replace(carry, Carry::Nothing) {
        Carry::Value(kind) if !line.contains(':') && line.split_whitespace().count() <= 8 => {
            if kind == Kind::Name {
                learn_names(line, names);
            }
            if kind == Kind::Place {
                *carry = Carry::Postcode;
            }
            return hide_value(line);
        }
        Carry::Postcode if starts_with_postcode(line.trim()) => return hide_value(line),
        _ => {}
    }

    let mut out = String::new();
    let mut hiding = false; // inside the value of a label such as "Patient:"
    let mut label_cell = None; // after a table cell that holds only a label
    let mut last_kind = None;
    let fields = split_fields(line);
    for (index, &(text, delimiter)) in fields.iter().enumerate() {
        let is_last = index + 1 == fields.len();

        if !delimiter.is_empty() && label_kind(text).is_some() {
            out.push_str(text);
            hiding = false;
            label_cell = label_kind(text);
            last_kind = label_cell;
        } else if (hiding || label_cell.is_some()) && !text.contains(':') {
            if last_kind == Some(Kind::Name) {
                learn_names(text, names);
            }
            out.push_str(&hide_value(text));
            if !text.trim().is_empty() {
                label_cell = None;
            }
        } else {
            last_kind = None;
            hiding = redact_segment(text, is_last, carry, names, &mut out);
        }
        out.push_str(delimiter);
    }
    out
}

/// Handles one field, which may hold several labels. Returns true if the field had a label whose value was hidden.
fn redact_segment(
    mut text: &str,
    is_last: bool,
    carry: &mut Carry,
    names: &mut HashSet<String>,
    out: &mut String,
) -> bool {
    while let Some((colon, kind, at_start)) = find_label(text) {
        // Keep Markdown such as "**Patient:** ..." intact
        let after = &text[colon + 1..];
        let marks = after.len() - after.trim_start_matches(['*', '_']).len();
        let (before, value) = text.split_at(colon + 1 + marks);
        out.push_str(&redact_inline(before, names));

        // JSON: hide only this value, so that the rest stays readable
        if before.trim_end_matches([':', ' ']).ends_with('"') {
            let end = json_value_end(value);
            if kind == Kind::Name {
                learn_names(value[..end].trim_matches(['"', ' ']), names);
            }
            out.push_str(&hide_json_value(&value[..end]));
            text = &value[end..];
            continue;
        }

        if value.trim().is_empty() {
            out.push_str(value);
            if is_last {
                *carry = Carry::Value(kind);
            }
            return true;
        }

        // "Seen today, DOB: 19.04.1968, stable" keeps the text after a short value.
        // In all other cases the whole field is hidden, to be on the safe side.
        if !at_start
            && kind == Kind::Code
            && let Some(end) = short_value_end(value)
        {
            out.push_str(&hide_value(&value[..end]));
            text = &value[end..];
            continue;
        }

        if kind == Kind::Name {
            learn_names(value, names);
        }
        if kind == Kind::Place && is_last {
            *carry = Carry::Postcode;
        }
        out.push_str(&hide_value(value));
        return true;
    }
    out.push_str(&redact_inline(text, names));
    false
}

/// Position after a JSON text or number. Zero for a list or an object, which holds more fields.
fn json_value_end(value: &str) -> usize {
    let start = value.len() - value.trim_start().len();
    let rest = &value[start..];
    if rest.starts_with(['{', '[']) {
        return 0;
    }
    if let Some(inner) = rest.strip_prefix('"') {
        let mut escaped = false;
        for (at, c) in inner.char_indices() {
            if c == '"' && !escaped {
                return start + 1 + at + 1;
            }
            escaped = c == '\\' && !escaped;
        }
        return value.len();
    }
    start + rest.find([',', '}', ']']).unwrap_or(rest.len())
}

fn hide_json_value(value: &str) -> String {
    if value.trim().is_empty() || value.trim() == "null" {
        value.to_string()
    } else {
        value.replacen(value.trim(), "\"[REDACTED]\"", 1)
    }
}

fn short_value_end(value: &str) -> Option<usize> {
    let mut chars = value.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        if c == ',' || c == ';' || (c == '.' && chars.peek().is_some_and(|(_, n)| *n == ' ')) {
            return Some(at);
        }
    }
    None
}

/// Finds the first colon that ends a sensitive label.
/// Returns its position, the kind of label and whether the label starts the text.
fn find_label(text: &str) -> Option<(usize, Kind, bool)> {
    for (colon, _) in text.match_indices(':') {
        // No label is longer than this, and it keeps very long lines fast
        let window = text.floor_char_boundary(colon.saturating_sub(80));
        let before = &text[window..colon];
        // The last dot of "D.O.B. :" is part of the label
        let label = before.trim_end_matches([' ', '.']);
        let start = [",", ";", ". ", "{"]
            .iter()
            .filter_map(|s| label.rfind(s).map(|p| p + s.len()))
            .max()
            .unwrap_or(0);
        if let Some(kind) = label_kind(&before[start..]) {
            return Some((colon, kind, window + start == 0));
        }
        // "Seen today DOB: ..." has text before the label. Words such as "name" are too
        // common for this check, for example in "Drug name: Metformin".
        let lower = clean_label(before);
        for &(label, kind) in LABELS {
            let is_clear = matches!(kind, Kind::Code | Kind::Place) || label.contains(' ');
            if is_clear
                && let Some(rest) = lower.strip_suffix(label)
                && rest.ends_with(|c: char| !c.is_alphanumeric())
            {
                return Some((colon, kind, false));
            }
        }
    }
    None
}

fn clean_label(text: &str) -> String {
    let words: Vec<&str> = text
        .trim_matches(|c: char| !c.is_alphabetic())
        .split(|c: char| c.is_whitespace() || c == '_')
        .filter(|word| !word.is_empty())
        .collect();
    words.join(" ").to_lowercase()
}

fn label_kind(text: &str) -> Option<Kind> {
    let label = clean_label(text);
    LABELS.iter().find(|(l, _)| *l == label).map(|&(_, k)| k)
}

/// Replaces a value and keeps the spaces around it
fn hide_value(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        value.to_string()
    } else {
        value.replacen(trimmed, "[REDACTED]", 1)
    }
}

fn starts_with_postcode(line: &str) -> bool {
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    let rest = &line[digits..];
    (4..=5).contains(&digits)
        && rest.starts_with(' ')
        && rest.trim().starts_with(|c: char| c.is_uppercase())
}

/// Remembers "Lukas" and "Weber" from "Patient: Lukas Weber"
fn learn_names(value: &str, names: &mut HashSet<String>) {
    let mut found = Vec::new();
    let mut ends_in_text = false;
    for word in value.split([' ', ',', '\t']).filter(|w| !w.is_empty()) {
        let clean = word.trim_matches(|c: char| !c.is_alphanumeric());
        if TITLES.contains(&clean)
            || TITLE_PARTS.contains(&clean)
            || NAME_PARTICLES.contains(&clean)
        {
            continue;
        }
        if found.len() == 4 || !clean.starts_with(|c: char| c.is_uppercase()) {
            ends_in_text = clean.starts_with(|c: char| c.is_lowercase());
            break;
        }
        found.push(clean);
    }
    // "Patient: Reports mild pain" is a sentence, not a name
    if ends_in_text && found.len() < 2 {
        return;
    }
    found.iter().for_each(|name| learn_name(name, names));
}

fn learn_name(name: &str, names: &mut HashSet<String>) {
    for part in name.split(|c: char| !c.is_alphanumeric()) {
        let lower = part.to_lowercase();
        if part.chars().count() >= 3
            && part.chars().all(char::is_alphabetic)
            && lookup(part).is_none()
            && !NOT_NAMES.contains(&lower.as_str())
        {
            names.insert(lower);
        }
    }
}

/// Hides the names that were found elsewhere in the report
fn hide_names(line: &str, names: &HashSet<String>) -> String {
    const HIDDEN: &str = "[REDACTED-NAME]";
    let mut out = String::new();
    let mut rest = line;
    while let Some(start) = rest.find(char::is_alphanumeric) {
        let word_len = rest[start..]
            .find(|c: char| !c.is_alphanumeric())
            .unwrap_or(rest.len() - start);
        let word = &rest[start..start + word_len];
        let gap = &rest[..start];
        let lower = word.to_lowercase();
        let is_word = COMMON_WORDS.contains(&word) || UNCLEAR_FIRST_NAMES.contains(&word);
        if names.contains(&lower) && !is_word {
            // "Lukas Weber" becomes one mark, not two
            if !(out.ends_with(HIDDEN) && [" ", "-", ", "].contains(&gap)) {
                out.push_str(gap);
                // "van der Berg" is one name
                for particle in [
                    "van der ", "van den ", "van de ", "van ", "von der ", "von ",
                ] {
                    if out.ends_with(particle) {
                        out.truncate(out.len() - particle.len());
                    }
                }
                out.push_str(HIDDEN);
            }
        } else {
            out.push_str(gap);
            out.push_str(word);
        }
        rest = &rest[start + word_len..];
    }
    out.push_str(rest);
    out
}

// ---------------------------------------------------------------------------
// Patterns inside running text
// ---------------------------------------------------------------------------

/// Hides emails, dates, IDs, phone numbers, streets and names after a title.
/// Everything else, including the spacing, stays as it was.
fn redact_inline(text: &str, names: &mut HashSet<String>) -> String {
    // No match is longer than this, and it keeps very long lines fast
    const LONGEST: usize = 200;

    let all: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut last_end = 0;
    let mut i = 0;

    while i < all.len() {
        let c = &all[..all.len().min(i + LONGEST)];
        let after_mark = last_end > 0 && i <= last_end + 1;
        let starts_word = i == 0 || !c[i - 1].is_alphanumeric();
        // Each match is (start, end, mark). Text between i and start is kept.
        let mut hit = date_end(c, i, after_mark).map(|end| (i, end, "[REDACTED-DATE]"));
        if starts_word && hit.is_none() {
            hit = email_end(c, i)
                .map(|end| (i, end, "[REDACTED-EMAIL]"))
                .or_else(|| link_end(c, i).map(|end| (i, end, "[REDACTED-LINK]")))
                .or_else(|| written_date_end(c, i).map(|end| (i, end, "[REDACTED-DATE]")))
                .or_else(|| labelled_id(c, i).map(|(s, end)| (s, end, "[REDACTED-ID]")))
                .or_else(|| id_end(c, i).map(|end| (i, end, "[REDACTED-ID]")))
                .or_else(|| phone_end(c, i).map(|end| (i, end, "[REDACTED-ID]")))
                .or_else(|| address_end(c, i).map(|end| (i, end, "[REDACTED-ADDRESS]")))
                .or_else(|| titled_name(c, i, names).map(|(s, end)| (s, end, "[REDACTED-NAME]")))
                .or_else(|| plain_name(c, i, names).map(|(s, end)| (s, end, "[REDACTED-NAME]")));
        }
        if let Some((start, end, mark)) = hit {
            out.extend(&c[i..start]);
            out.push_str(mark);
            i = end;
            last_end = end;
        } else {
            out.push(c[i]);
            i += 1;
        }
    }
    out
}

/// Position after the characters from `i` on that fulfil the test
fn run(c: &[char], i: usize, test: impl Fn(char) -> bool) -> usize {
    (i..c.len()).find(|&k| !test(c[k])).unwrap_or(c.len())
}

fn is_digit(c: char) -> bool {
    c.is_ascii_digit()
}

fn digit_at(c: &[char], i: usize) -> bool {
    c.get(i).is_some_and(char::is_ascii_digit)
}

fn text(c: &[char]) -> String {
    c.iter().collect()
}

/// Reads a whole number and returns its value, its length and the position after it
fn number(c: &[char], i: usize) -> Option<(u32, usize, usize)> {
    let end = run(c, i, is_digit);
    let value = text(&c[i..end]).parse().ok()?;
    Some((value, end - i, end))
}

fn email_end(c: &[char], i: usize) -> Option<usize> {
    let mut at = run(c, i, |x| x.is_alphanumeric() || "._%+-".contains(x));
    if at == i {
        // An account name such as "@anna_weber"
        let end = run(c, i + 1, |x| x.is_alphanumeric() || x == '_');
        return (c[i] == '@' && end > i + 3).then_some(end);
    }
    // "anna(at)example.de" is a common way to write an address
    if ["(at)", "[at]"].contains(&text(&c[at..c.len().min(at + 4)]).as_str()) {
        at += 3;
    } else if c.get(at) != Some(&'@') {
        return None;
    }
    let mut end = run(c, at + 1, |x| x.is_alphanumeric() || ".-".contains(x));
    while ".-@".contains(c[end - 1]) && end > at + 1 {
        end -= 1;
    }
    c[at + 1..end].contains(&'.').then_some(end)
}

/// Matches 22.08.1975, 22. 8. 1975, 22/08/1975, 22-08-75, 1975-08-22 and 19750822
fn date_end(c: &[char], i: usize, after_mark: bool) -> Option<usize> {
    if !digit_at(c, i) || (i > 0 && c[i - 1].is_ascii_digit()) {
        return None;
    }
    let (a, a_len, sep_at) = number(c, i)?;
    if a_len == 8 {
        let (year, month, day) = (a / 10_000, a / 100 % 100, a % 100);
        let valid = (1900..2100).contains(&year) && is_day_and_month(day, month);
        return valid.then_some(sep_at);
    }
    let sep = *c.get(sep_at).filter(|s| "./-".contains(**s))?;
    // Only German style dates have a space after the separator
    let skip = |at: usize| at + 1 + usize::from(sep == '.' && c.get(at + 1) == Some(&' '));
    let (b, b_len, sep2_at) = number(c, skip(sep_at))?;
    if b_len > 2 || c.get(sep2_at) != Some(&sep) {
        return None;
    }
    let (y, y_len, end) = number(c, skip(sep2_at))?;

    match (a_len, y_len) {
        // A four digit year is clear enough, even if a scan misread the day
        (1..=2, 4) if (1000..3000).contains(&y) => Some(end),
        (4, 1..=2) if is_day_and_month(y, b) => Some(end),
        (1..=2, 2) => {
            let has_space = c[i..end].contains(&' ');
            let before_ok =
                after_mark || i == 0 || !(c[i - 1].is_alphanumeric() || "./-,".contains(c[i - 1]));
            let after_ok = !(c.get(end) == Some(&sep) && digit_at(c, end + 1));
            let valid = is_day_and_month(a, b) || is_day_and_month(b, a);
            // "Apgar 9/10/10" and "version 2.1.10" are not dates
            let before = text(&c[i.saturating_sub(8)..i]).to_lowercase();
            let is_score = ["apgar ", "version "].iter().any(|w| before.ends_with(w));
            let valid = valid && !is_score;
            (valid && !has_space && before_ok && after_ok).then_some(end)
        }
        _ => None,
    }
}

fn is_day_and_month(day: u32, month: u32) -> bool {
    (1..=31).contains(&day) && (1..=12).contains(&month)
}

/// Reads a month name. The flag says if it is clear enough to stand without a year.
fn month(c: &[char], i: usize) -> Option<(usize, bool)> {
    const FULL: &[&str] = &[
        "january",
        "february",
        "march",
        "april",
        "june",
        "july",
        "august",
        "september",
        "october",
        "november",
        "december",
        "januar",
        "jänner",
        "februar",
        "märz",
        "juni",
        "juli",
        "oktober",
        "dezember",
    ];
    const SHORT: &[&str] = &[
        "jan", "feb", "mar", "mär", "mrz", "apr", "may", "mai", "jun", "jul", "aug", "sep", "sept",
        "oct", "okt", "nov", "dec", "dez",
    ];
    let end = run(c, i, char::is_alphabetic);
    let word = text(&c[i..end]).to_lowercase();
    if FULL.contains(&word.as_str()) {
        Some((end, c[i].is_uppercase()))
    } else {
        SHORT.contains(&word.as_str()).then_some((end, false))
    }
}

/// Matches "3 November 2026", "3. Nov. 2026", "19-Apr-1968", "November 3, 2026" and "3 November"
fn written_date_end(c: &[char], i: usize) -> Option<usize> {
    let is_gap = |x: char| " .,-/".contains(x);
    let year_end = |at: usize| {
        let start = run(c, at, is_gap);
        let (_, len, end) = number(c, start)?;
        let dashed = start == at + 1 && "-/".contains(c[at]);
        (len == 4 || (len == 2 && dashed)).then_some(end)
    };
    let day_end = |at: usize| {
        let (day, len, end) = number(c, at)?;
        let suffix = text(&c[end..(end + 2).min(c.len())]);
        let end = end
            + if ["st", "nd", "rd", "th"].contains(&suffix.as_str()) {
                2
            } else {
                0
            };
        (len <= 2 && (1..=31).contains(&day)).then_some(end)
    };

    if digit_at(c, i) {
        // Not the "5" in "0.5 mar"
        if i > 1 && ".,".contains(c[i - 1]) && c[i - 2].is_ascii_digit() {
            return None;
        }
        let mut at = run(c, day_end(i)?, is_gap);
        if text(&c[at..(at + 3).min(c.len())]) == "of " {
            at += 3;
        }
        let (end, is_clear) = month(c, at)?;
        year_end(end).or(is_clear.then_some(end))
    } else {
        let (end, is_clear) = month(c, i)?;
        let start = run(c, end, |x| " .".contains(x));
        if start == end {
            return None;
        }
        let end = day_end(start)?;
        let is_decimal = c.get(end) == Some(&'.') && digit_at(c, end + 1);
        year_end(end).or((is_clear && !is_decimal).then_some(end))
    }
}

/// Matches the number in "MRN 1234567", "Patient ID 883920" and "MRN#445566"
fn labelled_id(c: &[char], i: usize) -> Option<(usize, usize)> {
    const WORDS: &[&str] = &[
        "id",
        "passport",
        "hospital",
        "mrn",
        "ssn",
        "kvnr",
        "insurance",
        "policy",
        "patientennummer",
        "fallnummer",
        "versichertennummer",
    ];
    let mut at = run(c, i, char::is_alphabetic);
    if !WORDS.contains(&text(&c[i..at]).to_lowercase().as_str()) {
        return None;
    }
    for _ in 0..4 {
        at = run(c, at, |x| " #.:=-".contains(x));
        let end = run(c, at, char::is_alphabetic);
        let word = text(&c[at..end]).to_lowercase();
        if !["no", "nr", "number", "nummer", "id", "is"].contains(&word.as_str()) {
            break;
        }
        at = end;
    }
    let end = run(c, at, |x| x.is_alphanumeric() || "-/".contains(x));
    (count_digits(&c[at..end]) >= 4).then_some((at, end))
}

fn count_digits(c: &[char]) -> usize {
    c.iter().filter(|x| x.is_ascii_digit()).count()
}

/// Matches PAT-994821, 123-45-6789 (US social security), A123456789 (German health
/// insurance) and any other number with nine or more digits
fn id_end(c: &[char], i: usize) -> Option<usize> {
    let end = run(c, i, |x| x.is_alphanumeric() || x == '-');
    let token = text(&c[i..end]);
    let digits = count_digits(&c[i..end]);
    let parts: Vec<&str> = token.split('-').collect();
    let all_digits = |s: &str| s.chars().all(is_digit);

    let is_pat = parts[0].eq_ignore_ascii_case("pat") && digits >= 4;
    let is_ssn = parts.iter().map(|p| p.len()).eq([3, 2, 4]) && digits == 9;
    let is_long = digits >= 9
        && parts.len() == 1
        && all_digits(token.trim_start_matches(|x: char| x.is_ascii_uppercase()));
    (is_pat || is_ssn || is_long).then_some(end)
}

/// Matches +49 170 1234567, (0851) 509-1234, 0170/1234567, 555-123-4567
fn phone_end(c: &[char], i: usize) -> Option<usize> {
    // Not the "0234567" in "1.0234567"
    if i > 1 && ".,".contains(c[i - 1]) && c[i - 2].is_ascii_digit() {
        return None;
    }
    let first = i + usize::from(c[i] == '(');
    let is_international = matches!(c.get(first), Some('+' | '0')) && digit_at(c, first + 1);
    if !is_international {
        return us_phone_end(c, first);
    }
    let mut end = first + 1;
    let mut at = first + 1;
    while at < c.len() {
        if c[at].is_ascii_digit() {
            // A date right after the number is a match of its own
            if !c[at - 1].is_ascii_digit() && date_end(c, at, false).is_some() {
                break;
            }
            at += 1;
            end = at;
        } else if " -/().".contains(c[at]) && at - end < 3 {
            at += 1;
        } else {
            break;
        }
    }
    (count_digits(&c[i..end]) >= 7).then_some(end)
}

fn us_phone_end(c: &[char], i: usize) -> Option<usize> {
    let (_, _, mut at) = number(c, i)?;
    at = run(c, at, |x| x == ')');
    let sep = *c.get(at).filter(|s| "-. ".contains(**s))?;
    let (_, _, at2) = number(c, at + 1)?;
    let sep2 = *c.get(at2).filter(|s| "-. ".contains(**s))?;
    let (_, _, end) = number(c, at2 + 1)?;
    let lengths = (at - i, at2 - at - 1, end - at2 - 1);
    let has_area = c[at - 1] == ')';
    let fits = lengths == (3, 3, 4) && sep == sep2 || has_area && (lengths.1, lengths.2) == (3, 4);
    fits.then_some(end)
}

/// Matches "Bahnhofstr. 14a", "Am Stadtpark 12, 94469 Deggendorf", "418 Maple Avenue" and
/// "27 Harbour Road, Bristol BS1 5TY"
fn address_end(c: &[char], i: usize) -> Option<usize> {
    if digit_at(c, i) {
        return english_street_end(c, i);
    }
    if !c[i].is_uppercase() {
        return None;
    }
    if let Some(end) = uk_postcode_end(c, i) {
        return Some(end);
    }
    // Up to three words before the house number
    let mut at = i;
    let mut is_street = false;
    for _ in 0..3 {
        let end = run(c, at, |x| x.is_alphabetic() || x == '-');
        if end == at {
            break;
        }
        let word = text(&c[at..end]).to_lowercase();
        is_street = (word.ends_with("str") && c.get(end) == Some(&'.'))
            || ["strasse", "straße", "gasse", "allee", "platz"]
                .iter()
                .any(|ending| word.ends_with(ending));
        at = run(c, end, |x| " .".contains(x));
        if at == end {
            break;
        }
    }
    let (_, len, mut end) = number(c, at)?;
    if len > 4 {
        return None;
    }
    if c.get(end).is_some_and(char::is_ascii_lowercase)
        && !c.get(end + 1).is_some_and(|x| x.is_alphanumeric())
    {
        end += 1;
    }
    let town = run(c, end, |x| " ,".contains(x));
    if town > end && starts_with_postcode(&text(&c[town..])) {
        let name = run(c, run(c, town, is_digit), |x| x == ' ');
        return Some(run(c, name, |x| x.is_alphabetic() || x == '-'));
    }
    is_street.then_some(end)
}

fn english_street_end(c: &[char], i: usize) -> Option<usize> {
    const STREETS: &[&str] = &[
        "Street",
        "St",
        "Road",
        "Rd",
        "Avenue",
        "Ave",
        "Lane",
        "Drive",
        "Close",
        "Court",
        "Boulevard",
        "Blvd",
        "Crescent",
        "Terrace",
        "Gardens",
    ];
    let mut at = run(c, i, is_digit);
    for count in 0..4 {
        let start = run(c, at, |x| x == ' ');
        let (word, end) = word_at(c, start)?;
        if start == at || !word.starts_with(char::is_uppercase) {
            return None;
        }
        at = end;
        if count > 0 && STREETS.contains(&word.as_str()) {
            // The town belongs to the address if a postcode follows it
            let town = run(c, end, |x| " ,.".contains(x));
            let postcode = word_at(c, town).map(|(_, end)| run(c, end, |x| " ,".contains(x)));
            return postcode
                .and_then(|p| uk_postcode_end(c, p).or_else(|| us_postcode_end(c, p)))
                .or(Some(end));
        }
    }
    None
}

/// Matches "BS1 5TY"
fn uk_postcode_end(c: &[char], i: usize) -> Option<usize> {
    let is_upper = |x: char| x.is_ascii_uppercase();
    let letters = run(c, i, is_upper);
    let space = run(c, letters, |x| x.is_ascii_digit() || is_upper(x));
    let end = space + 4;
    let fits = (1..=2).contains(&(letters - i))
        && digit_at(c, letters)
        && space - letters <= 2
        && c.get(space) == Some(&' ')
        && digit_at(c, space + 1)
        && c.get(space + 2..end)?.iter().all(|x| is_upper(*x))
        && !c.get(end).is_some_and(|x| x.is_alphanumeric());
    fits.then_some(end)
}

/// Matches "IL 62704"
fn us_postcode_end(c: &[char], i: usize) -> Option<usize> {
    let letters = run(c, i, |x| x.is_ascii_uppercase());
    let start = run(c, letters, |x| x == ' ');
    let (_, len, end) = number(c, start)?;
    (letters == i + 2 && start > letters && len == 5).then_some(end)
}

/// Matches a link that carries an ID or leads to a patient page
fn link_end(c: &[char], i: usize) -> Option<usize> {
    let end = run(c, i, |x| !x.is_whitespace() && !"<>\"".contains(x));
    let link = text(&c[i..end]).to_lowercase();
    let is_link = link.starts_with("https://") || link.starts_with("http://");
    let is_personal = link.contains("patient") || count_digits(&c[i..end]) >= 4;
    (is_link && is_personal).then_some(end)
}

/// Finds the name after a title: "Mrs. Anna Schmidt", "Dr. med. A. von Weber"
fn titled_name(c: &[char], i: usize, names: &mut HashSet<String>) -> Option<(usize, usize)> {
    let is_name_char = |x: char| x.is_alphabetic() || "-'’".contains(x);
    let mut at = run(c, i, is_name_char);
    let title = text(&c[i..at]);
    if title == "dr" {
        return dictated_name(c, at, names);
    }
    if !TITLES.contains(&title.as_str()) {
        return None;
    }
    at = run(c, at, |x| x == '.');
    loop {
        let start = run(c, at, |x| " -".contains(x));
        let end = run(c, start, char::is_alphabetic);
        let is_part = TITLE_PARTS.contains(&text(&c[start..end]).as_str());
        if !is_part || c.get(end) != Some(&'.') {
            at = start;
            break;
        }
        at = end + 1;
    }

    let start = at;
    let mut end = at;
    let mut count = 0;
    let mut previous_is_caps = true;
    while count < 3 {
        let word_end = run(c, at, is_name_char);
        let word = text(&c[at..word_end]);
        let has_space = c.get(word_end) == Some(&' ');
        if NAME_PARTICLES.contains(&word.as_str()) && has_space {
            at = word_end + 1;
            continue;
        }
        if !word.starts_with(|x: char| x.is_uppercase()) {
            break;
        }
        // "A." in "Dr. A. Weber"
        if word_end - at == 1 && c.get(word_end) == Some(&'.') {
            end = word_end + 1;
            at = run(c, end, |x| x == ' ');
            continue;
        }
        // "Dr. WEBER" is a name, but the "MRI" in "Dr. Weber MRI" is not
        let is_caps = !word.chars().any(char::is_lowercase);
        if TITLES.contains(&word.as_str())
            || ["Kollegin", "Kollege", "Kollegen", "Practitioner"].contains(&word.as_str())
        {
            break;
        }
        if lookup(&word).is_some() || (is_caps && !previous_is_caps) {
            break;
        }
        previous_is_caps = is_caps;
        learn_name(&word, names);
        end = word_end;
        count += 1;
        if !has_space {
            break;
        }
        at = word_end + 1;
    }
    (end > start).then_some((start, end))
}

/// Dictated text has no capital letters: "spoke with dr okonkwo"
fn dictated_name(c: &[char], at: usize, names: &mut HashSet<String>) -> Option<(usize, usize)> {
    const NOT_AFTER_DR: &[&str] = &[
        "will",
        "said",
        "says",
        "called",
        "wants",
        "visit",
        "visits",
        "office",
        "with",
        "about",
        "from",
        "orders",
        "ordered",
        "recommends",
        "recommended",
        "appointment",
        "notes",
        "please",
    ];
    let start = run(c, at, |x| " .".contains(x));
    let (word, end) = word_at(c, start)?;
    let is_name = start > at && word.chars().count() >= 4 && !NOT_AFTER_DR.contains(&word.as_str());
    if is_name {
        keep_name(c, start, end, names)
    } else {
        None
    }
}

/// Finds a name without a title. It needs one of these signs:
/// a common first name ("Lukas came in"), an introduction ("patient Eryk Nowak came",
/// "a man named Eryk") or a personal detail after it ("Eryk Nowak, 58 years old")
fn plain_name(c: &[char], i: usize, names: &mut HashSet<String>) -> Option<(usize, usize)> {
    let (first, first_end) = word_at(c, i)?;
    let lower = first.to_lowercase();

    // Introductions. The name starts after them.
    let next = run(c, first_end, |x| x == ' ');
    if ["named", "called", "namens"].contains(&lower.as_str()) {
        let (end, _) = capitalised_words(c, next)?;
        return keep_name(c, next, end, names);
    }
    if lower == "name"
        && let Some((verb, verb_end)) = word_at(c, next)
        && ["is", "ist"].contains(&verb.as_str())
    {
        let start = run(c, verb_end, |x| x == ' ');
        let (end, _) = capitalised_words(c, start)?;
        return keep_name(c, start, end, names);
    }
    if RELATIONS.contains(&lower.as_str())
        && let Some((end, _)) = capitalised_words(c, next)
    {
        return keep_name(c, next, end, names);
    }
    if ["patient", "patientin", "patienten"].contains(&lower.as_str())
        && let Some((end, 2..)) = capitalised_words(c, next)
        && c.get(end).is_some_and(|x| " ,('".contains(*x))
        && !in_heading(c, end)
    {
        return keep_name(c, next, end, names);
    }

    if !first.starts_with(char::is_uppercase) {
        return None;
    }
    let part = lower.split(['-', '\'', '’']).next().unwrap_or("");
    let is_caps = !first.chars().any(char::is_lowercase);
    // Three capital letters are more often an abbreviation
    let is_first_name = FIRST_NAMES.contains(&part) && !(is_caps && part.chars().count() < 4);
    let words = capitalised_words(c, i);
    if is_first_name {
        let end = words.map_or(first_end, |(end, _)| end);
        return keep_name(c, i, end, names);
    }
    // "Tanaka, Hiroshi" in quotes or brackets
    if (i == 0 || "(\"".contains(c[i - 1]))
        && text(&c[first_end..c.len().min(first_end + 2)]) == ", "
        && let Some((second, end)) = word_at(c, first_end + 2)
        && FIRST_NAMES.contains(&second.to_lowercase().as_str())
        && c.get(end).is_none_or(|x| ")\";".contains(*x))
    {
        return keep_name(c, i, end, names);
    }
    let (end, count) = words?;
    let is_name = count >= 2
        && ((UNCLEAR_FIRST_NAMES.contains(&part) && !is_caps && !in_heading(c, end))
            || personal_detail(c, end));
    if is_name {
        keep_name(c, i, end, names)
    } else {
        None
    }
}

/// Is the next word capitalised too, as in "Patient Will Need Follow Up"?
fn in_heading(c: &[char], end: usize) -> bool {
    word_at(c, run(c, end, |x| x == ' ')).is_some_and(|(word, _)| {
        word.starts_with(char::is_uppercase) && word.chars().any(char::is_lowercase)
    })
}

fn word_at(c: &[char], i: usize) -> Option<(String, usize)> {
    let mut end = run(c, i, |x| x.is_alphabetic() || "-'’".contains(x));
    while end > i && !c[end - 1].is_alphabetic() {
        end -= 1;
    }
    (end > i).then(|| (text(&c[i..end]), end))
}

/// Reads up to three words that can form a name. Returns the end and the number of words.
fn capitalised_words(c: &[char], i: usize) -> Option<(usize, usize)> {
    let mut end = i;
    let mut count = 0;
    let mut at = i;
    let mut caps = false;
    while count < 3 {
        let Some((word, word_end)) = word_at(c, at) else {
            break;
        };
        let has_space = c.get(word_end) == Some(&' ');
        if count > 0 && has_space && NAME_PARTICLES.contains(&word.as_str()) {
            at = word_end + 1;
            continue;
        }
        // "A." in "Lukas A. Weber"
        if count > 0 && word_end - at == 1 && c.get(word_end) == Some(&'.') {
            at = run(c, word_end + 1, |x| x == ' ');
            continue;
        }
        let lower = word.to_lowercase();
        let is_caps = word_end - at > 1 && !word.chars().any(char::is_lowercase);
        // "Anna Metformin 500 mg" and "Anna Labs:" are not last names
        let next = run(c, word_end, |x| x == ' ');
        let has_value = count > 0 && (digit_at(c, next) || c.get(next) == Some(&':'));
        if !word.starts_with(char::is_uppercase)
            || word_end - at < 2
            || (count > 0 && is_caps != caps)
            || has_value
            || lookup(&word).is_some()
            || TITLES.contains(&word.as_str())
            || DISEASE_ENDINGS.iter().any(|ending| lower.ends_with(ending))
            || NOT_LAST_NAMES.contains(&lower.as_str())
            || NOT_NAMES.contains(&lower.as_str())
        {
            break;
        }
        caps = is_caps;
        end = word_end;
        count += 1;
        if !has_space || word.contains(['\'', '’']) {
            break;
        }
        at = word_end + 1;
    }
    (count > 0).then_some((end, count))
}

/// Is the text after a name about a person's birth or age?
fn personal_detail(c: &[char], i: usize) -> bool {
    let rest = text(&c[i..c.len().min(i + 40)]).to_lowercase();
    let rest = rest.trim_start_matches([' ', ',', '(']);
    if ["was born", "born ", "geb.", "geboren", "wurde am"]
        .iter()
        .any(|sign| rest.starts_with(sign))
    {
        return true;
    }
    let rest = [
        "is a ", "is an ", "is ", "a ", "an ", "ist ", "aged ", "age ",
    ]
    .iter()
    .find_map(|start| rest.strip_prefix(start))
    .unwrap_or(rest);
    let unit = rest.trim_start_matches(|x: char| x.is_ascii_digit());
    (1..=3).contains(&(rest.len() - unit.len()))
        && ["year", "yo", "y/o", "y.o", "jahre", "jährig"]
            .iter()
            .any(|sign| unit.trim_start_matches([' ', '-']).starts_with(sign))
}

fn keep_name(
    c: &[char],
    start: usize,
    end: usize,
    names: &mut HashSet<String>,
) -> Option<(usize, usize)> {
    learn_name(&text(&c[start..end]), names);
    Some((start, end))
}

// ---------------------------------------------------------------------------
// Browser version
// ---------------------------------------------------------------------------

/// Entry points for docs/medisimp.wasm, so the website runs this exact code.
/// Text crosses the border as UTF-8 bytes in the module's own memory.
#[cfg(target_arch = "wasm32")]
mod wasm {
    /// Reserves `len` bytes for the input text
    #[unsafe(no_mangle)]
    pub extern "C" fn alloc(len: usize) -> *mut u8 {
        Box::into_raw(vec![0u8; len].into_boxed_slice()).cast()
    }

    /// Frees a buffer that came from `alloc` or `simplify`
    ///
    /// # Safety
    /// `ptr` and `len` must belong to one such buffer, which was not freed before.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn dealloc(ptr: *mut u8, len: usize) {
        drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) });
    }

    /// Returns a buffer: four bytes with the length of the result, then the result
    ///
    /// # Safety
    /// `ptr` must come from `alloc(len)`.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn simplify(ptr: *const u8, len: usize, redact: u32) -> *mut u8 {
        let input = unsafe { std::slice::from_raw_parts(ptr, len) };
        let result = super::simplify_report(&String::from_utf8_lossy(input), redact != 0);
        let mut buffer = (result.len() as u32).to_le_bytes().to_vec();
        buffer.extend_from_slice(result.as_bytes());
        Box::into_raw(buffer.into_boxed_slice()).cast()
    }
}
