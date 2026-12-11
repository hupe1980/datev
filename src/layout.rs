//! The 125 fields of the booking batch, Formatversion 13, as DATEV's check program defines
//! them (`Format_Buchungsstapel.xml`): number, type, length and decimals. Versions 9–12 are
//! prefixes of this table. Names are the column headings of DATEV's sample file.

/// The type of a field, as DATEV's check program names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// `Betrag`: an amount with a decimal comma.
    Amount,
    /// `Zahl`: a number, possibly with a decimal comma.
    Number,
    /// `Text`: quoted text.
    Text,
    /// `Konto`: an account number.
    Account,
    /// `Datum`: a date, `TTMMJJJJ` (field 10: `TTMM`).
    Date,
}

/// One field of the booking line.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Field {
    pub(crate) name: &'static str,
    pub(crate) kind: Kind,
    /// Maximum characters (Text) or integer digits (Amount, Number, Account).
    pub(crate) len: u8,
    pub(crate) dec: u8,
}

const fn f(name: &'static str, kind: Kind, len: u8, dec: u8) -> Field {
    Field { name, kind, len, dec }
}

/// Field `n` is `FIELDS[n - 1]`.
pub(crate) const FIELDS: [Field; 125] = [
    f("Umsatz (ohne Soll/Haben-Kz)", Kind::Amount, 10, 2),
    f("Soll/Haben-Kennzeichen", Kind::Text, 1, 0),
    f("WKZ Umsatz", Kind::Text, 3, 0),
    f("Kurs", Kind::Number, 5, 6),
    f("Basis-Umsatz", Kind::Amount, 10, 2),
    f("WKZ Basis-Umsatz", Kind::Text, 3, 0),
    f("Konto", Kind::Account, 9, 0),
    f("Gegenkonto (ohne BU-Schlüssel)", Kind::Account, 9, 0),
    f("BU-Schlüssel", Kind::Text, 4, 0),
    f("Belegdatum", Kind::Date, 8, 0),
    f("Belegfeld 1", Kind::Text, 36, 0),
    f("Belegfeld 2", Kind::Text, 12, 0),
    f("Skonto", Kind::Amount, 8, 2),
    f("Buchungstext", Kind::Text, 60, 0),
    f("Postensperre", Kind::Number, 1, 0),
    f("Diverse Adressnummer", Kind::Text, 9, 0),
    f("Geschäftspartnerbank", Kind::Number, 3, 0),
    f("Sachverhalt", Kind::Number, 2, 0),
    f("Zinssperre", Kind::Number, 1, 0),
    f("Beleglink", Kind::Text, 210, 0),
    f("Beleginfo - Art 1", Kind::Text, 20, 0),
    f("Beleginfo - Inhalt 1", Kind::Text, 210, 0),
    f("Beleginfo - Art 2", Kind::Text, 20, 0),
    f("Beleginfo - Inhalt 2", Kind::Text, 210, 0),
    f("Beleginfo - Art 3", Kind::Text, 20, 0),
    f("Beleginfo - Inhalt 3", Kind::Text, 210, 0),
    f("Beleginfo - Art 4", Kind::Text, 20, 0),
    f("Beleginfo - Inhalt 4", Kind::Text, 210, 0),
    f("Beleginfo - Art 5", Kind::Text, 20, 0),
    f("Beleginfo - Inhalt 5", Kind::Text, 210, 0),
    f("Beleginfo - Art 6", Kind::Text, 20, 0),
    f("Beleginfo - Inhalt 6", Kind::Text, 210, 0),
    f("Beleginfo - Art 7", Kind::Text, 20, 0),
    f("Beleginfo - Inhalt 7", Kind::Text, 210, 0),
    f("Beleginfo - Art 8", Kind::Text, 20, 0),
    f("Beleginfo - Inhalt 8", Kind::Text, 210, 0),
    f("KOST1 - Kostenstelle", Kind::Text, 36, 0),
    f("KOST2 - Kostenstelle", Kind::Text, 36, 0),
    f("Kost-Menge", Kind::Number, 12, 4),
    f("EU-Land u. UStID (Bestimmung)", Kind::Text, 15, 0),
    f("EU-Steuersatz (Bestimmung)", Kind::Number, 2, 2),
    f("Abw. Versteuerungsart", Kind::Text, 1, 0),
    f("Sachverhalt L+L", Kind::Number, 3, 0),
    f("Funktionsergänzung L+L", Kind::Number, 3, 0),
    f("BU 49 Hauptfunktionstyp", Kind::Number, 1, 0),
    f("BU 49 Hauptfunktionsnummer", Kind::Number, 2, 0),
    f("BU 49 Funktionsergänzung", Kind::Number, 3, 0),
    f("Zusatzinformation - Art 1", Kind::Text, 20, 0),
    f("Zusatzinformation- Inhalt 1", Kind::Text, 210, 0),
    f("Zusatzinformation - Art 2", Kind::Text, 20, 0),
    f("Zusatzinformation- Inhalt 2", Kind::Text, 210, 0),
    f("Zusatzinformation - Art 3", Kind::Text, 20, 0),
    f("Zusatzinformation- Inhalt 3", Kind::Text, 210, 0),
    f("Zusatzinformation - Art 4", Kind::Text, 20, 0),
    f("Zusatzinformation- Inhalt 4", Kind::Text, 210, 0),
    f("Zusatzinformation - Art 5", Kind::Text, 20, 0),
    f("Zusatzinformation- Inhalt 5", Kind::Text, 210, 0),
    f("Zusatzinformation - Art 6", Kind::Text, 20, 0),
    f("Zusatzinformation- Inhalt 6", Kind::Text, 210, 0),
    f("Zusatzinformation - Art 7", Kind::Text, 20, 0),
    f("Zusatzinformation- Inhalt 7", Kind::Text, 210, 0),
    f("Zusatzinformation - Art 8", Kind::Text, 20, 0),
    f("Zusatzinformation- Inhalt 8", Kind::Text, 210, 0),
    f("Zusatzinformation - Art 9", Kind::Text, 20, 0),
    f("Zusatzinformation- Inhalt 9", Kind::Text, 210, 0),
    f("Zusatzinformation - Art 10", Kind::Text, 20, 0),
    f("Zusatzinformation- Inhalt 10", Kind::Text, 210, 0),
    f("Zusatzinformation - Art 11", Kind::Text, 20, 0),
    f("Zusatzinformation- Inhalt 11", Kind::Text, 210, 0),
    f("Zusatzinformation - Art 12", Kind::Text, 20, 0),
    f("Zusatzinformation- Inhalt 12", Kind::Text, 210, 0),
    f("Zusatzinformation - Art 13", Kind::Text, 20, 0),
    f("Zusatzinformation- Inhalt 13", Kind::Text, 210, 0),
    f("Zusatzinformation - Art 14", Kind::Text, 20, 0),
    f("Zusatzinformation- Inhalt 14", Kind::Text, 210, 0),
    f("Zusatzinformation - Art 15", Kind::Text, 20, 0),
    f("Zusatzinformation- Inhalt 15", Kind::Text, 210, 0),
    f("Zusatzinformation - Art 16", Kind::Text, 20, 0),
    f("Zusatzinformation- Inhalt 16", Kind::Text, 210, 0),
    f("Zusatzinformation - Art 17", Kind::Text, 20, 0),
    f("Zusatzinformation- Inhalt 17", Kind::Text, 210, 0),
    f("Zusatzinformation - Art 18", Kind::Text, 20, 0),
    f("Zusatzinformation- Inhalt 18", Kind::Text, 210, 0),
    f("Zusatzinformation - Art 19", Kind::Text, 20, 0),
    f("Zusatzinformation- Inhalt 19", Kind::Text, 210, 0),
    f("Zusatzinformation - Art 20", Kind::Text, 20, 0),
    f("Zusatzinformation- Inhalt 20", Kind::Text, 210, 0),
    f("Stück", Kind::Number, 8, 0),
    f("Gewicht", Kind::Number, 8, 2),
    f("Zahlweise", Kind::Number, 2, 0),
    f("Forderungsart", Kind::Text, 10, 0),
    f("Veranlagungsjahr", Kind::Number, 4, 0),
    f("Zugeordnete Fälligkeit", Kind::Date, 8, 0),
    f("Skontotyp", Kind::Number, 1, 0),
    f("Auftragsnummer", Kind::Text, 30, 0),
    f("Buchungstyp", Kind::Text, 2, 0),
    f("USt-Schlüssel (Anzahlungen)", Kind::Number, 2, 0),
    f("EU-Land (Anzahlungen)", Kind::Text, 2, 0),
    f("Sachverhalt L+L (Anzahlungen)", Kind::Number, 3, 0),
    f("EU-Steuersatz (Anzahlungen)", Kind::Number, 2, 2),
    f("Erlöskonto (Anzahlungen)", Kind::Account, 9, 0),
    f("Herkunft-Kz", Kind::Text, 2, 0),
    f("Buchungs GUID", Kind::Text, 36, 0),
    f("KOST-Datum", Kind::Date, 8, 0),
    f("SEPA-Mandatsreferenz", Kind::Text, 35, 0),
    f("Skontosperre", Kind::Number, 1, 0),
    f("Gesellschaftername", Kind::Text, 76, 0),
    f("Beteiligtennummer", Kind::Number, 4, 0),
    f("Identifikationsnummer", Kind::Text, 11, 0),
    f("Zeichnernummer", Kind::Text, 20, 0),
    f("Postensperre bis", Kind::Date, 8, 0),
    f("Bezeichnung SoBil-Sachverhalt", Kind::Text, 30, 0),
    f("Kennzeichen SoBil-Buchung", Kind::Number, 2, 0),
    f("Festschreibung", Kind::Number, 1, 0),
    f("Leistungsdatum", Kind::Date, 8, 0),
    f("Datum Zuord. Steuerperiode", Kind::Date, 8, 0),
    f("Fälligkeit", Kind::Date, 8, 0),
    f("Generalumkehr (GU)", Kind::Text, 1, 0),
    f("Steuersatz", Kind::Number, 2, 2),
    f("Land", Kind::Text, 2, 0),
    f("Abrechnungsreferenz", Kind::Text, 50, 0),
    f("BVV-Position", Kind::Number, 1, 0),
    f("EU-Land u. UStID (Ursprung)", Kind::Text, 15, 0),
    f("EU-Steuersatz (Ursprung)", Kind::Number, 2, 2),
    f("Abw. Skontokonto", Kind::Account, 8, 0),
];

/// The header's 31 field names, as DATEV's format description names them.
pub(crate) const HEADER_NAMES: [&str; 31] = [
    "Kennzeichen",
    "Versionsnummer",
    "Formatkategorie",
    "Formatname",
    "Formatversion",
    "Erzeugt am",
    "Importiert",
    "Herkunft",
    "Exportiert von",
    "Importiert von",
    "Beraternummer",
    "Mandantennummer",
    "WJ-Beginn",
    "Sachkontenlänge",
    "Datum vom",
    "Datum bis",
    "Bezeichnung",
    "Diktatkürzel",
    "Buchungstyp",
    "Rechnungslegungszweck",
    "Festschreibung",
    "WKZ",
    "Reserviert",
    "Derivatskennzeichen",
    "Reserviert",
    "Reserviert",
    "Sachkontenrahmen",
    "ID der Branchenlösung",
    "Reserviert",
    "Reserviert",
    "Anwendungsinformation",
];

/// The column headings of Formatversion 13, line 2 of DATEV's sample file.
pub(crate) const HEADINGS: &str = "Umsatz (ohne Soll/Haben-Kz);Soll/Haben-Kennzeichen;WKZ Umsatz;Kurs;Basis-Umsatz;WKZ Basis-Umsatz;Konto;Gegenkonto (ohne BU-Schlüssel);BU-Schlüssel;Belegdatum;Belegfeld 1;Belegfeld 2;Skonto;Buchungstext;Postensperre;Diverse Adressnummer;Geschäftspartnerbank;Sachverhalt;Zinssperre;Beleglink;Beleginfo - Art 1;Beleginfo - Inhalt 1;Beleginfo - Art 2;Beleginfo - Inhalt 2;Beleginfo - Art 3;Beleginfo - Inhalt 3;Beleginfo - Art 4;Beleginfo - Inhalt 4;Beleginfo - Art 5;Beleginfo - Inhalt 5;Beleginfo - Art 6;Beleginfo - Inhalt 6;Beleginfo - Art 7;Beleginfo - Inhalt 7;Beleginfo - Art 8;Beleginfo - Inhalt 8;KOST1 - Kostenstelle;KOST2 - Kostenstelle;Kost-Menge;EU-Land u. UStID (Bestimmung);EU-Steuersatz (Bestimmung);Abw. Versteuerungsart;Sachverhalt L+L;Funktionsergänzung L+L;BU 49 Hauptfunktionstyp;BU 49 Hauptfunktionsnummer;BU 49 Funktionsergänzung;Zusatzinformation - Art 1;Zusatzinformation- Inhalt 1;Zusatzinformation - Art 2;Zusatzinformation- Inhalt 2;Zusatzinformation - Art 3;Zusatzinformation- Inhalt 3;Zusatzinformation - Art 4;Zusatzinformation- Inhalt 4;Zusatzinformation - Art 5;Zusatzinformation- Inhalt 5;Zusatzinformation - Art 6;Zusatzinformation- Inhalt 6;Zusatzinformation - Art 7;Zusatzinformation- Inhalt 7;Zusatzinformation - Art 8;Zusatzinformation- Inhalt 8;Zusatzinformation - Art 9;Zusatzinformation- Inhalt 9;Zusatzinformation - Art 10;Zusatzinformation- Inhalt 10;Zusatzinformation - Art 11;Zusatzinformation- Inhalt 11;Zusatzinformation - Art 12;Zusatzinformation- Inhalt 12;Zusatzinformation - Art 13;Zusatzinformation- Inhalt 13;Zusatzinformation - Art 14;Zusatzinformation- Inhalt 14;Zusatzinformation - Art 15;Zusatzinformation- Inhalt 15;Zusatzinformation - Art 16;Zusatzinformation- Inhalt 16;Zusatzinformation - Art 17;Zusatzinformation- Inhalt 17;Zusatzinformation - Art 18;Zusatzinformation- Inhalt 18;Zusatzinformation - Art 19;Zusatzinformation- Inhalt 19;Zusatzinformation - Art 20;Zusatzinformation- Inhalt 20;Stück;Gewicht;Zahlweise;Forderungsart;Veranlagungsjahr;Zugeordnete Fälligkeit;Skontotyp;Auftragsnummer;Buchungstyp;USt-Schlüssel (Anzahlungen);EU-Land (Anzahlungen);Sachverhalt L+L (Anzahlungen);EU-Steuersatz (Anzahlungen);Erlöskonto (Anzahlungen);Herkunft-Kz;Buchungs GUID;KOST-Datum;SEPA-Mandatsreferenz;Skontosperre;Gesellschaftername;Beteiligtennummer;Identifikationsnummer;Zeichnernummer;Postensperre bis;Bezeichnung SoBil-Sachverhalt;Kennzeichen SoBil-Buchung;Festschreibung;Leistungsdatum;Datum Zuord. Steuerperiode;Fälligkeit;Generalumkehr (GU);Steuersatz;Land;Abrechnungsreferenz;BVV-Position;EU-Land u. UStID (Ursprung);EU-Steuersatz (Ursprung);Abw. Skontokonto";

/// The number of fields of Formatversion `version`, if the crate reads it.
pub(crate) const fn field_count(version: u8) -> Option<usize> {
    match version {
        9 => Some(120),
        10 => Some(121),
        11 => Some(122),
        12 => Some(124),
        13 => Some(125),
        _ => None,
    }
}

/// DATEV's name for booking field `number` (1–125).
pub(crate) fn field_name(number: u8) -> Option<&'static str> {
    FIELDS.get(usize::from(number).checked_sub(1)?).map(|f| f.name)
}

/// DATEV's name for header field `number` (1–31).
pub(crate) fn header_name(number: u8) -> Option<&'static str> {
    HEADER_NAMES.get(usize::from(number).checked_sub(1)?).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// DATEV's check program, Formatversion 9 to 13: type, length and decimals per field.
    const TABLES: [(u8, &str); 5] = [
        (9, include_str!("../tests/data/layout-v9.tsv")),
        (10, include_str!("../tests/data/layout-v10.tsv")),
        (11, include_str!("../tests/data/layout-v11.tsv")),
        (12, include_str!("../tests/data/layout-v12.tsv")),
        (13, include_str!("../tests/data/layout-v13.tsv")),
    ];

    #[test]
    fn matches_datevs_check_program_for_every_version() {
        for (version, table) in TABLES {
            let rows: alloc::vec::Vec<_> = table.lines().skip(1).collect();
            assert_eq!(Some(rows.len()), field_count(version), "version {version}");
            for (i, row) in rows.iter().enumerate() {
                let cols: alloc::vec::Vec<&str> = row.split('\t').collect();
                let field = &FIELDS[i];
                assert_eq!(cols[0], alloc::format!("{}", i + 1));
                let kind = match cols[2] {
                    "Betrag" => Kind::Amount,
                    "Zahl" => Kind::Number,
                    "Text" => Kind::Text,
                    "Konto" => Kind::Account,
                    "Datum" => Kind::Date,
                    other => panic!("type {other}"),
                };
                assert_eq!(field.kind, kind, "v{version} field {}", i + 1);
                assert_eq!(alloc::format!("{}", field.len), cols[3], "v{version} field {} length", i + 1);
                assert_eq!(alloc::format!("{}", field.dec), cols[4], "v{version} field {} decimals", i + 1);
            }
        }
        assert_eq!(field_count(8), None);
        assert_eq!(field_count(14), None);
    }

    #[test]
    fn names_are_the_sample_headings() {
        let names: alloc::vec::Vec<&str> = FIELDS.iter().map(|f| f.name).collect();
        assert_eq!(names.join(";"), HEADINGS);
        assert_eq!(field_name(0), None);
        assert_eq!(field_name(126), None);
        assert_eq!(header_name(21), Some("Festschreibung"));
    }
}
