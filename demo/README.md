# Tough demo reports

Ten made-up reports that are hard to clean. All people, numbers and addresses are invented.
The cleaned versions are in [`results/`](results). To try one yourself, run this in the main folder:

```bash
medisimp demo/05_ward_chat.txt
```

| File | What makes it hard | Still visible |
| --- | --- | --- |
| `01_german_discharge_letter.txt` | German letter, names and address inside sentences | The start of the stay ("vom 2. bis") |
| `02_er_dictation.txt` | Dictated, almost no capital letters or punctuation | "apartment 6 springfield"; abbreviations in lower case (sob, bp, ekg) are not explained |
| `03_scanned_form_ocr.txt` | Columns, odd spacing, a scan error in the birth date | Nothing found |
| `04_lab_export.csv` | Table with the labels only in the first row | Nothing found |
| `05_ward_chat.txt` | Chat with nicknames, "(at)" address, foreign phone number | Birth year and age |
| `06_look_alikes.txt` | Looks like personal data, but is not | Everything, as it should be |
| `07_referral_email.txt` | Email header, signature, link, UK address | "Flat 3", age and job |
| `08_markdown_and_json.txt` | Markdown table, JSON and HTML in one file | Nothing found |
| `09_unseen_nursing_home_report.txt` | See below | "Edeltraud Finkenzeller", "Ottokar", "15/12", the number plate |
| `10_unseen_discharge_note.txt` | See below | "Bronagh Quill", "Emeka", "Leeds", "the 4th", the work extension |

Files 1 to 8 were used to improve the rules, so their good results are no surprise. Files 9 and 10
were written afterwards, as a fairer test. On the first run, 12 of their 24 personal details were
fully hidden. After a few general fixes it is 18 of 24. Expect a similar gap with your own reports,
and **read the result before you share it**.
