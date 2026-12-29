use jiff::Zoned;
use sitemap_rs::news::{News, Publication};
use sitemap_rs::url::{ChangeFrequency, DEFAULT_PRIORITY, Url};
use sitemap_rs::url_builder::UrlBuilder;
use sitemap_rs::url_error::UrlError;
use sitemap_rs::video::Video;
use sitemap_rs::{image::Image, url::Link};

#[test]
fn test_only_required_fields() {
    let url_builder_result: Result<Url, UrlError> =
        UrlBuilder::new(String::from("https://www.toddgriffin.me/")).build();
    assert!(url_builder_result.is_ok());
}

#[test]
fn test_location_character_limits() {
    for character in ["a", "中", "😀"] {
        let prefix = "https://example.com/";
        let location = format!("{prefix}{}", character.repeat(2047 - prefix.len()));
        assert_eq!(
            Url::builder(location.clone()).build().unwrap().location,
            location
        );

        let location = format!("{prefix}{}", character.repeat(2048 - prefix.len()));
        assert!(matches!(
            Url::builder(location.clone()).build(),
            Err(UrlError::LocationTooLong(value)) if value == location
        ));
    }
}

#[test]
fn test_priority_bounds() {
    let mut builder = Url::builder(String::from("https://www.toddgriffin.me/"));
    assert!(builder.priority(0.0).build().is_ok());
    assert!(builder.priority(1.0).build().is_ok());
    assert!(matches!(
        builder.priority(f32::NEG_INFINITY).build(),
        Err(UrlError::PriorityTooLow(_))
    ));
    assert!(matches!(
        builder.priority(f32::INFINITY).build(),
        Err(UrlError::PriorityTooHigh(_))
    ));
    assert!(matches!(
        builder.priority(f32::NAN).build(),
        Err(UrlError::PriorityNaN)
    ));
}

#[test]
fn test_all_normal_fields() {
    let url_builder_result: Result<Url, UrlError> =
        UrlBuilder::new(String::from("https://www.toddgriffin.me/"))
            .last_modified(Zoned::now())
            .change_frequency(ChangeFrequency::Weekly)
            .priority(DEFAULT_PRIORITY)
            .build();
    assert!(url_builder_result.is_ok());
}

#[test]
fn test_all_fields() {
    let url_builder_result: Result<Url, UrlError> =
        UrlBuilder::new(String::from("https://www.toddgriffin.me/"))
            .links(vec![Link::new(
                "de".to_owned(),
                "https://www.toddgriffin.me/de".to_owned(),
            )])
            .last_modified(Zoned::now())
            .change_frequency(ChangeFrequency::Weekly)
            .priority(DEFAULT_PRIORITY)
            .images(vec![Image::new(String::from("https://www.toddgriffin.me/static/image/social/profile-picture.webp"))])
            .videos(vec![Video::builder(
                String::from("http://www.example.com/thumbs/123.jpg"),
                String::from("Grilling steaks for summer"),
                String::from("Alkis shows you how to get perfectly done steaks every time"),
                String::from("http://streamserver.example.com/video123.mp4"),
                String::from("http://www.example.com/videoplayer.php?video=123"),
            ).build().unwrap()])
            .news(News::new(
                Publication::new(String::from("The Todd Times"), String::from("en")),
                Zoned::now(),
                String::from(
                    "Local Software Engineer, Todd, Finally Completes Project He Has Talked About For Years",
                ),
            ))
            .build();
    assert!(url_builder_result.is_ok());
}
