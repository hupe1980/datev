+++
title = "datev"
template = "index.html"

[[extra.stats]]
value = "125"
label = "fields per booking, each checked by type and length"

[[extra.stats]]
value = "9–13"
label = "Formatversions read, EXTF and DTVF"

[[extra.stats]]
value = "0"
label = "dependencies, floats and unsafe blocks"

[[extra.stats]]
value = "< 1 s"
label = "to read 99 999 bookings, DATEV's maximum per batch"

[[extra.faq]]
q = "What is a DATEV booking batch?"
a = "A CSV file in the DATEV format (EXTF Buchungsstapel, Formatkategorie 21) that DATEV's accounting software imports: a header line with the client, fiscal year and period, a line of column headings, then one line per booking from an account to a contra account. It is how billing systems, shops and sub-ledgers hand bookings to a German tax adviser."

[[extra.faq]]
q = "How do I create a DATEV EXTF export in Rust?"
a = "Add the datev crate, build a Header with the client, fiscal year start, account length, period, Festschreibung and creation time, create a Batch, push one Booking per line and write batch.to_bytes() to a file named EXTF_….csv. Every value is checked when it is pushed, so the file is complete when it is written."

[[extra.faq]]
q = "How do I know whether DATEV takes a Belegfeld 1 or a Buchungstext?"
a = "Ask the batch: batch.check(11, reference) applies the rule push applies to Belegfeld 1 (at most 36 of A–Z a–z 0–9 _ $ & % * + - /), batch.check(14, text) the Buchungstext's (at most 60 characters, all in Windows-1252). Use your own reference when it refuses."

[[extra.faq]]
q = "Which encoding does DATEV expect?"
a = "Windows-1252 without a byte order mark, which this crate writes. DATEV also reads UTF-8 when the file starts with the UTF-8 byte order mark; without it, DATEV reads the bytes as Windows-1252, and so does this crate."

[[extra.faq]]
q = "Does the crate set Festschreibung for me?"
a = "No. Locked bookings can only be reversed in DATEV, never edited, so Header::new requires Lock::Final or Lock::Open. Agree the choice with the tax adviser."

[[extra.faq]]
q = "Can it read files exported by DATEV?"
a = "Yes: DTVF and EXTF booking batches in Formatversion 9 to 13, in Windows-1252 or UTF-8 with a byte order mark. Fields the crate has no method for stay readable by number and are written back unchanged."

[[extra.faq]]
q = "Does it upload to DATEV?"
a = "No. The crate makes and reads the file; uploading through DATEV Unternehmen online or the DATEV API is up to the caller. It has no network or file access, so it runs anywhere, including no_std and WebAssembly."

[[extra.faq]]
q = "Is it affiliated with DATEV?"
a = "No. It follows DATEV's public format description and check program. DATEV is a trademark of DATEV eG."
+++
