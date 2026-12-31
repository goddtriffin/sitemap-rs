use std::collections::BTreeSet;

use jiff::Zoned;
use jiff::civil::date;
use jiff::tz::{TimeZone, offset};
use sitemap_rs::{
    image::Image,
    url::Url,
    video::{PlatformType, Uploader},
};
use sitemap_rs::{
    news::{News, Publication},
    url::{ChangeFrequency, Link},
};
use sitemap_rs::{url_set::UrlSet, video::Video};
use sitemap_rs::{
    url_set_error::UrlSetError,
    video::{Platform, Relationship, Restriction},
};

#[expect(clippy::too_many_lines)]
#[test]
fn test_write_all_fields() {
    let images: Vec<Image> = vec![Image::new(String::from(
        "https://www.toddgriffin.me/picture.webp",
    ))];
    let videos: Vec<Video> = vec![
        Video::builder(
            String::from("https://www.toddgriffin.me/thumbs/123.jpg"),
            String::from("Grilling steaks for summer"),
            String::from("Alkis shows you how to get perfectly done steaks every time"),
            String::from("https://www.toddgriffin.me/video123.mp4"),
            String::from("https://www.toddgriffin.me/videoplayer.php?video=123"),
        )
        .duration(600)
        .expiration_date(
            date(2021, 11, 5)
                .at(19, 20, 30, 0)
                .to_zoned(TimeZone::fixed(offset(8)))
                .unwrap(),
        )
        .rating(4.2)
        .view_count(8633)
        .publication_date(
            date(1998, 1, 15)
                .at(12, 20, 0, 0)
                .to_zoned(TimeZone::fixed(offset(8)))
                .unwrap(),
        )
        .family_friendly(true)
        .restriction(Restriction::new(
            BTreeSet::from([
                String::from("IE"),
                String::from("GB"),
                String::from("US"),
                String::from("CA"),
            ]),
            Relationship::Allow,
        ))
        .platform(Platform::new(
            BTreeSet::from([PlatformType::Web, PlatformType::Tv]),
            Relationship::Allow,
        ))
        .requires_subscription(true)
        .uploader(Uploader::new(
            String::from("GrillyMcGrillserson"),
            Some(String::from(
                "https://www.toddgriffin.me/users/grillymcgrillerson",
            )),
        ))
        .live(false)
        .tags(vec![
            String::from("steak"),
            String::from("meat"),
            String::from("summer"),
            String::from("outdoor"),
        ])
        .build()
        .unwrap(),
    ];
    let news: News = News::new(
        Publication::new(String::from("The Example Times"), String::from("en")),
        date(1998, 1, 15)
            .at(4, 20, 0, 0)
            .to_zoned(TimeZone::UTC)
            .unwrap(),
        String::from("Companies A, B in Merger Talks"),
    );
    let urls: Vec<Url> = vec![
        Url::builder(String::from("https://www.toddgriffin.me/"))
            .links(vec![Link::new(
                "de".to_owned(),
                "https://www.toddgriffin.me/de".to_owned(),
            )])
            .last_modified(
                date(1998, 1, 15)
                    .at(4, 20, 0, 0)
                    .to_zoned(TimeZone::UTC)
                    .unwrap(),
            )
            .change_frequency(ChangeFrequency::Monthly)
            .priority(0.69)
            .images(images)
            .videos(videos)
            .news(news)
            .build()
            .unwrap(),
    ];
    let url_set: UrlSet = UrlSet::new(urls).unwrap();

    let mut buf: Vec<u8> = Vec::<u8>::new();
    url_set.write(&mut buf).unwrap();
    let actual: String = String::from_utf8(buf).unwrap();

    let expected: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml" xmlns:image="http://www.google.com/schemas/sitemap-image/1.1" xmlns:video="http://www.google.com/schemas/sitemap-video/1.1" xmlns:news="http://www.google.com/schemas/sitemap-news/0.9">
	<url>
		<loc>https://www.toddgriffin.me/</loc>
		<lastmod>1998-01-15T04:20:00+00:00</lastmod>
		<changefreq>monthly</changefreq>
		<priority>0.69</priority>
		<xhtml:link rel="alternate" hreflang="de" href="https://www.toddgriffin.me/de" />
		<image:image>
			<image:loc>https://www.toddgriffin.me/picture.webp</image:loc>
		</image:image>
		<video:video>
			<video:thumbnail_loc>https://www.toddgriffin.me/thumbs/123.jpg</video:thumbnail_loc>
			<video:title>Grilling steaks for summer</video:title>
			<video:description>Alkis shows you how to get perfectly done steaks every time</video:description>
			<video:content_loc>https://www.toddgriffin.me/video123.mp4</video:content_loc>
			<video:player_loc>https://www.toddgriffin.me/videoplayer.php?video=123</video:player_loc>
			<video:duration>600</video:duration>
			<video:expiration_date>2021-11-05T19:20:30+08:00</video:expiration_date>
			<video:rating>4.2</video:rating>
			<video:view_count>8633</video:view_count>
			<video:publication_date>1998-01-15T12:20:00+08:00</video:publication_date>
			<video:tag>steak</video:tag>
			<video:tag>meat</video:tag>
			<video:tag>summer</video:tag>
			<video:tag>outdoor</video:tag>
			<video:family_friendly>yes</video:family_friendly>
			<video:restriction relationship="allow">CA GB IE US</video:restriction>
			<video:requires_subscription>yes</video:requires_subscription>
			<video:uploader info="https://www.toddgriffin.me/users/grillymcgrillerson">GrillyMcGrillserson</video:uploader>
			<video:platform relationship="allow">tv web</video:platform>
			<video:live>no</video:live>
		</video:video>
		<news:news>
			<news:publication>
				<news:name>The Example Times</news:name>
				<news:language>en</news:language>
			</news:publication>
			<news:publication_date>1998-01-15T04:20:00+00:00</news:publication_date>
			<news:title>Companies A, B in Merger Talks</news:title>
		</news:news>
	</url>
</urlset>
"#;
    assert_eq!(expected, actual);
}

#[test]
fn test_video_children_follow_xsd_sequence() {
    let video: Video = Video::builder(
        String::from("https://www.toddgriffin.me/thumbs/123.jpg"),
        String::from("Grilling steaks for summer"),
        String::from("Alkis shows you how to get perfectly done steaks every time"),
        String::from("https://www.toddgriffin.me/video123.mp4"),
        String::from("https://www.toddgriffin.me/videoplayer.php?video=123"),
    )
    .duration(600)
    .expiration_date(
        date(2021, 11, 5)
            .at(19, 20, 30, 0)
            .to_zoned(TimeZone::UTC)
            .unwrap(),
    )
    .rating(4.2)
    .view_count(8633)
    .publication_date(
        date(1998, 1, 15)
            .at(12, 20, 0, 0)
            .to_zoned(TimeZone::UTC)
            .unwrap(),
    )
    .family_friendly(true)
    .restriction(Restriction::new(
        BTreeSet::from([String::from("US")]),
        Relationship::Allow,
    ))
    .platform(Platform::new(
        BTreeSet::from([PlatformType::Web]),
        Relationship::Allow,
    ))
    .requires_subscription(true)
    .uploader(Uploader::new(String::from("Grilly"), None))
    .live(false)
    .tags(vec![String::from("steak"), String::from("meat")])
    .build()
    .unwrap();
    let url: Url = Url::builder(String::from("https://www.toddgriffin.me/"))
        .videos(vec![video])
        .build()
        .unwrap();

    let mut buf: Vec<u8> = Vec::<u8>::new();
    UrlSet::new(vec![url]).unwrap().write(&mut buf).unwrap();
    let actual: String = String::from_utf8(buf).unwrap();

    // element names, in document order, from the sitemap-video XSD sequence
    let names: Vec<&str> = actual
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("<video:"))
        .filter(|rest| !rest.starts_with("video"))
        .filter_map(|rest| rest.split([' ', '>']).next())
        .collect();
    assert_eq!(
        vec![
            "thumbnail_loc",
            "title",
            "description",
            "content_loc",
            "player_loc",
            "duration",
            "expiration_date",
            "rating",
            "view_count",
            "publication_date",
            "tag",
            "tag",
            "family_friendly",
            "restriction",
            "requires_subscription",
            "uploader",
            "platform",
            "live",
        ],
        names
    );
}

#[test]
fn test_write_escapes_special_characters() {
    let videos: Vec<Video> = vec![
        Video::builder(
            String::from("https://www.toddgriffin.me/thumbs/123.jpg?w=1&h=2"),
            String::from("Steaks & \"Ribs\" <live>"),
            String::from("Alkis's guide"),
            String::from("https://www.toddgriffin.me/video123.mp4"),
            String::from("https://www.toddgriffin.me/videoplayer.php?video=123&autoplay=1"),
        )
        .uploader(Uploader::new(
            String::from("Grilly & Co"),
            Some(String::from(
                "https://www.toddgriffin.me/users?name=grilly&id=1",
            )),
        ))
        .tags(vec![String::from("<steak>")])
        .build()
        .unwrap(),
    ];
    let news: News = News::new(
        Publication::new(String::from("Times & Co"), String::from("en")),
        date(1998, 1, 15)
            .at(4, 20, 0, 0)
            .to_zoned(TimeZone::UTC)
            .unwrap(),
        String::from("A & B <merge>"),
    );
    let urls: Vec<Url> = vec![
        Url::builder(String::from("https://www.toddgriffin.me/?a=1&b=2"))
            .links(vec![Link::new(
                "de".to_owned(),
                "https://www.toddgriffin.me/?lang=de&a=1".to_owned(),
            )])
            .images(vec![Image::new(String::from(
                "https://www.toddgriffin.me/picture.webp?w=1&h=2",
            ))])
            .videos(videos)
            .news(news)
            .build()
            .unwrap(),
    ];
    let url_set: UrlSet = UrlSet::new(urls).unwrap();

    let mut buf: Vec<u8> = Vec::<u8>::new();
    url_set.write(&mut buf).unwrap();
    let actual: String = String::from_utf8(buf).unwrap();

    let expected: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml" xmlns:image="http://www.google.com/schemas/sitemap-image/1.1" xmlns:video="http://www.google.com/schemas/sitemap-video/1.1" xmlns:news="http://www.google.com/schemas/sitemap-news/0.9">
	<url>
		<loc>https://www.toddgriffin.me/?a=1&amp;b=2</loc>
		<xhtml:link rel="alternate" hreflang="de" href="https://www.toddgriffin.me/?lang=de&amp;a=1" />
		<image:image>
			<image:loc>https://www.toddgriffin.me/picture.webp?w=1&amp;h=2</image:loc>
		</image:image>
		<video:video>
			<video:thumbnail_loc>https://www.toddgriffin.me/thumbs/123.jpg?w=1&amp;h=2</video:thumbnail_loc>
			<video:title>Steaks &amp; &quot;Ribs&quot; &lt;live&gt;</video:title>
			<video:description>Alkis&apos;s guide</video:description>
			<video:content_loc>https://www.toddgriffin.me/video123.mp4</video:content_loc>
			<video:player_loc>https://www.toddgriffin.me/videoplayer.php?video=123&amp;autoplay=1</video:player_loc>
			<video:tag>&lt;steak&gt;</video:tag>
			<video:uploader info="https://www.toddgriffin.me/users?name=grilly&amp;id=1">Grilly &amp; Co</video:uploader>
		</video:video>
		<news:news>
			<news:publication>
				<news:name>Times &amp; Co</news:name>
				<news:language>en</news:language>
			</news:publication>
			<news:publication_date>1998-01-15T04:20:00+00:00</news:publication_date>
			<news:title>A &amp; B &lt;merge&gt;</news:title>
		</news:news>
	</url>
</urlset>
"#;
    assert_eq!(expected, actual);
}

#[test]
fn test_write_empty() {
    let url = Url::builder(String::from("https://www.toddgriffin.me/"))
        .build()
        .unwrap();
    let mut url_set = UrlSet::new(vec![url]).unwrap();
    url_set.urls.clear();

    let mut buf: Vec<u8> = Vec::<u8>::new();
    url_set.write(&mut buf).unwrap();
    let actual: String = String::from_utf8(buf).unwrap();

    let expected: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" />
"#;
    assert_eq!(expected, actual);
}

#[test]
fn test_constructor_empty() {
    assert!(matches!(UrlSet::new(vec![]), Err(UrlSetError::Empty)));
}

#[test]
fn test_constructor_only_required_fields() {
    let urls: Vec<Url> = vec![
        Url::builder(String::from("https://www.toddgriffin.me/"))
            .build()
            .unwrap(),
    ];

    let url_set_result: Result<UrlSet, UrlSetError> = UrlSet::new(urls);
    assert!(url_set_result.is_ok());
}

#[test]
fn test_constructor_too_many_urls() {
    let mut urls: Vec<Url> = vec![];
    for _ in 0..50_001 {
        let url: Url = Url::builder(String::from("https://www.toddgriffin.me/"))
            .build()
            .unwrap();
        urls.push(url);
    }

    let url_set_result: Result<UrlSet, UrlSetError> = UrlSet::new(urls);
    match url_set_result {
        Ok(_) => panic!("Returned a UrlSet!"),
        Err(e) => match e {
            UrlSetError::Empty => panic!("Returned Empty!"),
            UrlSetError::TooManyUrls(count) => assert_eq!(50_001, count),
            UrlSetError::TooMuchNews(_) => panic!("Returned TooMuchNews!"),
        },
    }
}

#[test]
fn test_constructor_too_much_news() {
    let news: News = News::new(
        Publication::new(String::from("The Todd Times"), String::from("en")),
        Zoned::now(),
        String::from(
            "Local Software Engineer, Todd, Finally Completes Project He Has Talked About For Years",
        ),
    );

    let mut urls: Vec<Url> = vec![];
    for _ in 0..1001 {
        let url: Url = Url::builder(String::from("https://www.toddgriffin.me/"))
            .news(news.clone())
            .build()
            .unwrap();
        urls.push(url);
    }

    let url_set_result: Result<UrlSet, UrlSetError> = UrlSet::new(urls);
    match url_set_result {
        Ok(_) => panic!("Returned a UrlSet!"),
        Err(e) => match e {
            UrlSetError::Empty => panic!("Returned Empty!"),
            UrlSetError::TooManyUrls(_) => panic!("Returned TooManyUrls!"),
            UrlSetError::TooMuchNews(count) => assert_eq!(1001, count),
        },
    }
}

#[test]
fn test_constructor_news_limit_ignores_other_urls() {
    let news: News = News::new(
        Publication::new(String::from("The Todd Times"), String::from("en")),
        Zoned::now(),
        String::from("Sitemap Finds Room for Both News and Regular Pages"),
    );
    let url: Url = Url::builder(String::from("https://www.toddgriffin.me/"))
        .build()
        .unwrap();
    let news_url: Url = Url::builder(String::from("https://www.toddgriffin.me/news"))
        .news(news)
        .build()
        .unwrap();

    // exactly 1,000 news URLs are allowed, next to any number of regular ones
    let mut urls: Vec<Url> = vec![url; 2000];
    urls.extend(vec![news_url.clone(); 1000]);
    assert!(UrlSet::new(urls.clone()).is_ok());

    // the error reports the number of news URLs, not of all URLs
    urls.push(news_url);
    assert!(matches!(
        UrlSet::new(urls),
        Err(UrlSetError::TooMuchNews(1001))
    ));
}
