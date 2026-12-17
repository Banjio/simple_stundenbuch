use crate::{
    domain::{Error, Result},
    reports::{Group, Report},
};
use rust_xlsxwriter::{Format, Workbook};
use serde::Deserialize;
use std::{io::Write, path::Path};

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Output {
    Csv,
    Xlsx,
}
const HEAD: [&str; 9] = [
    "Datum",
    "Mitarbeiter-ID",
    "Mitarbeiter",
    "Archiviert",
    "Beginn",
    "Ende",
    "Pause (Min.)",
    "Netto (Min.)",
    "Netto (h:mm)",
];

fn status(g: &Group) -> &'static str {
    if g.archived {
        "Ja"
    } else {
        "Nein"
    }
}
fn safe_name(s: &str) -> String {
    if s.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
        .starts_with(['=', '+', '-', '@'])
    {
        format!("'{s}")
    } else {
        s.into()
    }
}
fn csv_data(report: &Report) -> Result<Vec<u8>> {
    let mut w = csv::WriterBuilder::new()
        .delimiter(b';')
        .terminator(csv::Terminator::CRLF)
        .from_writer(vec![0xef, 0xbb, 0xbf]);
    w.write_record(HEAD).map_err(|_| Error::Storage)?;
    for g in &report.groups {
        let name = safe_name(&g.name);
        for e in &g.entries {
            w.serialize((
                &e.date,
                &g.id,
                &name,
                status(g),
                &e.start,
                &e.end,
                e.pause,
                e.net,
                format!("{}:{:02}", e.net / 60, e.net % 60),
            ))
            .map_err(|_| Error::Storage)?;
        }
    }
    w.into_inner().map_err(|_| Error::Storage)
}
fn excel(report: &Report) -> std::result::Result<Vec<u8>, rust_xlsxwriter::XlsxError> {
    let mut book = Workbook::new();
    let sheet = book.add_worksheet();
    sheet.set_name("Stundenbuch")?.set_freeze_panes(1, 0)?;
    let header = Format::new()
        .set_bold()
        .set_font_color("#FFFFFF")
        .set_background_color("#00695C");
    let duration = Format::new().set_num_format("[h]:mm");
    for (col, title) in HEAD.iter().enumerate() {
        let c = col as u16;
        sheet
            .set_column_width(c, if c == 2 { 36 } else { 18 })?
            .write_string_with_format(0, c, *title, &header)?;
    }
    let mut i = 0;
    for g in &report.groups {
        for e in &g.entries {
            i += 1;
            sheet
                .write_string(i, 0, &e.date)?
                .write_string(i, 1, &g.id)?
                .write_string(i, 2, &g.name)?
                .write_string(i, 3, status(g))?
                .write_string(i, 4, &e.start)?
                .write_string(i, 5, &e.end)?
                .write_number(i, 6, e.pause as f64)?
                .write_number(i, 7, e.net as f64)?
                .write_number_with_format(i, 8, e.net as f64 / 1440., &duration)?;
        }
    }
    sheet.autofilter(0, 0, i, 8)?;
    book.save_to_buffer()
}
pub fn write(dir: &Path, report: &Report, format: Output) -> Result<String> {
    let (ext, data) = match format {
        Output::Csv => ("csv", csv_data(report)?),
        Output::Xlsx => ("xlsx", excel(report).map_err(|_| Error::Storage)?),
    };
    std::fs::create_dir_all(dir).map_err(|_| Error::Storage)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(|_| Error::Storage)?;
    tmp.write_all(&data)
        .and_then(|_| tmp.as_file().sync_all())
        .map_err(|_| Error::Storage)?;
    let stem = format!("Stundenbuch_{}_{}", report.start, report.end);
    for i in 0..10000 {
        let suffix = if i == 0 {
            String::new()
        } else {
            format!("_{i}")
        };
        let dest = dir.join(format!("{stem}{suffix}.{ext}"));
        match tmp.persist_noclobber(&dest) {
            Ok(_) => return Ok(dest.to_string_lossy().into_owned()),
            Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => tmp = e.file,
            Err(_) => return Err(Error::Storage),
        }
    }
    Err(Error::Storage)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reports::Booking;
    #[test]
    fn csv_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let r = Report {
            start: "2025-01-01".into(),
            end: "2025-01-02".into(),
            total: 480,
            groups: vec![Group {
                id: "2".into(),
                name: "=Müller; \"A\"".into(),
                archived: true,
                total: 480,
                entries: vec![Booking {
                    date: "2025-01-01".into(),
                    start: "07:00".into(),
                    end: "16:00".into(),
                    pause: 60,
                    net: 480,
                }],
            }],
        };
        let a = write(dir.path(), &r, Output::Csv).unwrap();
        let b = write(dir.path(), &r, Output::Csv).unwrap();
        assert_ne!(a, b);
        let mut reader = csv::ReaderBuilder::new()
            .delimiter(b';')
            .from_path(&a)
            .unwrap();
        let row = reader.records().next().unwrap().unwrap();
        assert_eq!(&row[2], "'=Müller; \"A\"");
        assert_eq!(&row[7], "480");
        assert_eq!(&row[8], "8:00");
        assert_eq!(write(Path::new(&a), &r, Output::Xlsx), Err(Error::Storage));
    }
}
