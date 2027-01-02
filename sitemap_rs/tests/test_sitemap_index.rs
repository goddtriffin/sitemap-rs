use jiff::Zoned;
use jiff::civil::date;
use jiff::tz::{Offset, TimeZone, offset};
use sitemap_rs::sitemap::Sitemap;
use sitemap_rs::sitemap_index::SitemapIndex;
use sitemap_rs::sitemap_index_error::SitemapIndexError;

#[test]
fn test_write_all_fields() {
    let sitemaps: Vec<Sitemap> = vec![Sitemap::new(
        String::from("https://www.toddgriffin.me/sitemap.xml.gz"),
        Some(
            date(1998, 1, 15)
                .at(4, 20, 0, 0)
                .to_zoned(TimeZone::UTC)
                .unwrap(),
        ),
    )];
    let index_sitemap: SitemapIndex = SitemapIndex::new(sitemaps).unwrap();

    let mut buf: Vec<u8> = Vec::<u8>::new();
    index_sitemap.write(&mut buf).unwrap();
    let actual: String = String::from_utf8(buf).unwrap();

    let expected: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
	<sitemap>
		<loc>https://www.toddgriffin.me/sitemap.xml.gz</loc>
		<lastmod>1998-01-15T04:20:00+00:00</lastmod>
	</sitemap>
</sitemapindex>
"#;
    assert_eq!(expected, actual);
}

#[test]
fn test_write_escapes_special_characters() {
    let sitemaps: Vec<Sitemap> = vec![Sitemap::new(
        String::from("https://www.toddgriffin.me/sitemap.xml?page=1&lang=en"),
        None,
    )];
    let index_sitemap: SitemapIndex = SitemapIndex::new(sitemaps).unwrap();

    let mut buf: Vec<u8> = Vec::<u8>::new();
    index_sitemap.write(&mut buf).unwrap();
    let actual: String = String::from_utf8(buf).unwrap();

    let expected: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
	<sitemap>
		<loc>https://www.toddgriffin.me/sitemap.xml?page=1&amp;lang=en</loc>
	</sitemap>
</sitemapindex>
"#;
    assert_eq!(expected, actual);
}

#[test]
fn test_write_empty() {
    let sitemap = Sitemap::new(String::from("https://www.toddgriffin.me/sitemap.xml"), None);
    let mut index_sitemap = SitemapIndex::new(vec![sitemap]).unwrap();
    index_sitemap.sitemaps.clear();

    let mut buf: Vec<u8> = Vec::<u8>::new();
    index_sitemap.write(&mut buf).unwrap();
    let actual: String = String::from_utf8(buf).unwrap();

    let expected: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" />
"#;
    assert_eq!(expected, actual);
}

#[test]
fn test_constructor_empty() {
    assert!(matches!(
        SitemapIndex::new(vec![]),
        Err(SitemapIndexError::Empty)
    ));
}

#[test]
fn test_constructor_only_required_fields() {
    let sitemaps: Vec<Sitemap> = vec![Sitemap::new(
        String::from("https://www.toddgriffin.me/sitemap.xml"),
        None,
    )];

    let sitemap_index_result: Result<SitemapIndex, SitemapIndexError> = SitemapIndex::new(sitemaps);
    assert!(sitemap_index_result.is_ok());
}

#[test]
fn test_constructor_too_many_sitemaps() {
    let mut sitemaps: Vec<Sitemap> = vec![];
    for _ in 0..50_001 {
        sitemaps.push(Sitemap::new(
            String::from("https://www.toddgriffin.me/sitemap.xml"),
            None,
        ));
    }

    let sitemap_index_result: Result<SitemapIndex, SitemapIndexError> = SitemapIndex::new(sitemaps);
    match sitemap_index_result {
        Ok(_) => panic!("Returned a SitemapIndex!"),
        Err(e) => match e {
            SitemapIndexError::Empty => panic!("Returned Empty!"),
            SitemapIndexError::TooManySitemaps(count) => assert_eq!(50_001, count),
        },
    }
}

#[test]
fn test_write() {
    let sitemaps: Vec<Sitemap> = vec![Sitemap::new(
        String::from("https://www.toddgriffin.me/sitemap.xml"),
        None,
    )];

    let sitemap_index: SitemapIndex = SitemapIndex::new(sitemaps).unwrap();

    let mut buf = Vec::<u8>::new();
    sitemap_index.write(&mut buf).unwrap();
}

/// Writes a `SitemapIndex` with a single `<lastmod>` and returns the `<lastmod>` text.
fn written_last_modified(last_modified: Zoned) -> String {
    let sitemaps: Vec<Sitemap> = vec![Sitemap::new(
        String::from("https://www.toddgriffin.me/sitemap.xml"),
        Some(last_modified),
    )];
    let mut buf: Vec<u8> = Vec::<u8>::new();
    SitemapIndex::new(sitemaps)
        .unwrap()
        .write(&mut buf)
        .unwrap();
    let xml: String = String::from_utf8(buf).unwrap();

    let start: usize = xml.find("<lastmod>").unwrap() + "<lastmod>".len();
    let end: usize = xml.find("</lastmod>").unwrap();
    xml[start..end].to_owned()
}

#[test]
fn test_write_date_truncates_fractional_seconds() {
    let last_modified: Zoned = date(1998, 1, 15)
        .at(4, 20, 0, 999_999_999)
        .to_zoned(TimeZone::UTC)
        .unwrap();
    assert_eq!(
        "1998-01-15T04:20:00+00:00",
        written_last_modified(last_modified)
    );
}

#[test]
fn test_write_date_negative_offset() {
    let last_modified: Zoned = date(1998, 1, 15)
        .at(4, 20, 0, 0)
        .to_zoned(TimeZone::fixed(offset(-5)))
        .unwrap();
    assert_eq!(
        "1998-01-15T04:20:00-05:00",
        written_last_modified(last_modified)
    );
}

#[test]
fn test_write_date_non_hour_offset() {
    let last_modified: Zoned = date(1998, 1, 15)
        .at(4, 20, 0, 0)
        .to_zoned(TimeZone::fixed(
            Offset::from_seconds(5 * 3600 + 30 * 60).unwrap(),
        ))
        .unwrap();
    assert_eq!(
        "1998-01-15T04:20:00+05:30",
        written_last_modified(last_modified)
    );
}

#[test]
fn test_write_date_iana_time_zone() {
    let last_modified: Zoned = date(2024, 7, 4)
        .at(12, 0, 0, 0)
        .in_tz("America/New_York")
        .unwrap();
    assert_eq!(
        "2024-07-04T12:00:00-04:00",
        written_last_modified(last_modified)
    );
}

#[test]
fn test_write_date_subminute_offset_positive() {
    let last_modified: Zoned = date(1998, 1, 15)
        .at(4, 20, 0, 0)
        .to_zoned(TimeZone::fixed(Offset::from_seconds(3600 + 30).unwrap()))
        .unwrap();
    let written: String = written_last_modified(last_modified.clone());
    assert_eq!("1998-01-15T03:19:30+00:00", written);
    assert_eq!(
        last_modified.timestamp(),
        written.parse::<jiff::Timestamp>().unwrap()
    );
}

#[test]
fn test_write_date_subminute_offset_negative_crossing_midnight() {
    let last_modified: Zoned = date(1998, 1, 15)
        .at(23, 30, 0, 0)
        .to_zoned(TimeZone::fixed(Offset::from_seconds(-(3600 + 30)).unwrap()))
        .unwrap();
    let written: String = written_last_modified(last_modified.clone());
    assert_eq!("1998-01-16T00:30:30+00:00", written);
    assert_eq!(
        last_modified.timestamp(),
        written.parse::<jiff::Timestamp>().unwrap()
    );
}

#[test]
fn test_write_date_subminute_offset_crossing_year() {
    let last_modified: Zoned = date(1998, 1, 1)
        .at(0, 30, 0, 0)
        .to_zoned(TimeZone::fixed(Offset::from_seconds(3600 + 30).unwrap()))
        .unwrap();
    let written: String = written_last_modified(last_modified.clone());
    assert_eq!("1997-12-31T23:29:30+00:00", written);
    assert_eq!(
        last_modified.timestamp(),
        written.parse::<jiff::Timestamp>().unwrap()
    );
}

#[test]
fn test_write_date_tiny_second_offsets() {
    for (seconds, expected) in [
        (1, "1998-01-15T04:19:59+00:00"),
        (-1, "1998-01-15T04:20:01+00:00"),
        (-30, "1998-01-15T04:20:30+00:00"),
    ] {
        let last_modified: Zoned = date(1998, 1, 15)
            .at(4, 20, 0, 0)
            .to_zoned(TimeZone::fixed(Offset::from_seconds(seconds).unwrap()))
            .unwrap();
        let written: String = written_last_modified(last_modified.clone());
        assert_eq!(expected, written);
        assert_eq!(
            last_modified.timestamp(),
            written.parse::<jiff::Timestamp>().unwrap()
        );
    }
}

#[test]
fn test_write_date_historical_lmt_offsets() {
    let new_york: Zoned = date(1880, 1, 1)
        .at(12, 0, 0, 0)
        .in_tz("America/New_York")
        .unwrap();
    assert_eq!(-17_762, new_york.offset().seconds());
    let ny_written: String = written_last_modified(new_york.clone());
    assert_eq!("1880-01-01T16:56:02+00:00", ny_written);
    assert_eq!(
        new_york.timestamp(),
        ny_written.parse::<jiff::Timestamp>().unwrap()
    );

    let paris: Zoned = date(1880, 1, 1)
        .at(12, 0, 0, 0)
        .in_tz("Europe/Paris")
        .unwrap();
    assert_eq!(561, paris.offset().seconds());
    let paris_written: String = written_last_modified(paris.clone());
    assert_eq!("1880-01-01T11:50:39+00:00", paris_written);
    assert_eq!(
        paris.timestamp(),
        paris_written.parse::<jiff::Timestamp>().unwrap()
    );
}

#[test]
fn test_write_date_subminute_offset_truncates_fractional_seconds() {
    let last_modified: Zoned = date(1998, 1, 15)
        .at(4, 20, 0, 999_999_999)
        .to_zoned(TimeZone::fixed(Offset::from_seconds(3600 + 30).unwrap()))
        .unwrap();
    let written: String = written_last_modified(last_modified.clone());
    assert_eq!("1998-01-15T03:19:30+00:00", written);
    let parsed: jiff::Timestamp = written.parse().unwrap();
    assert_eq!(last_modified.timestamp().as_second(), parsed.as_second());
    assert_eq!(0, parsed.subsec_nanosecond());
}

#[test]
fn test_write_date_subminute_offset_before_epoch_with_subsec() {
    let last_modified: Zoned = date(1969, 12, 31)
        .at(23, 59, 59, 500_000_000)
        .to_zoned(TimeZone::fixed(Offset::from_seconds(1).unwrap()))
        .unwrap();
    assert_eq!(
        "1969-12-31T23:59:58+00:00",
        written_last_modified(last_modified)
    );
}

#[test]
fn test_write_date_whole_minute_offsets_unchanged() {
    for (minutes, expected) in [
        (5 * 60 + 30, "1998-01-15T04:20:00+05:30"),
        (5 * 60 + 45, "1998-01-15T04:20:00+05:45"),
        (-5 * 60, "1998-01-15T04:20:00-05:00"),
        (0, "1998-01-15T04:20:00+00:00"),
    ] {
        let last_modified: Zoned = date(1998, 1, 15)
            .at(4, 20, 0, 0)
            .to_zoned(TimeZone::fixed(Offset::from_seconds(minutes * 60).unwrap()))
            .unwrap();
        assert_eq!(expected, written_last_modified(last_modified));
    }
}
