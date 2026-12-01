//! Export tests over fixture pages. The snapshots pin the whole documents; the
//! assertions check what must hold whatever the layout.

use openseo_core::crawl::{Crawl, RobotsReport, RobotsStatus, SitemapReport};
use openseo_core::export::{self, ExportInput, Format};
use openseo_core::fetch::{Fetched, HttpHeader, Redirect};
use openseo_core::pagespeed::{Strategy, parse_report};
use openseo_core::{Review, analyze, rules};
use url::Url;

fn fixture(name: &str) -> String {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn review(html: &str, url: &str) -> Review {
    let url = Url::parse(url).unwrap();
    let http = Fetched {
        requested_url: Url::parse("http://shop.example/").unwrap(),
        final_url: url.clone(),
        status: 200,
        redirects: vec![Redirect {
            url: "http://shop.example/".into(),
            status: 301,
            location: url.to_string(),
        }],
        headers: vec![
            HttpHeader {
                name: "content-type".into(),
                values: vec!["text/html; charset=utf-8".into()],
            },
            HttpHeader {
                name: "x-robots-tag".into(),
                values: vec!["noarchive".into()],
            },
        ],
        media_type: Some("text/html".into()),
        size_kb: 12.5,
        elapsed_ms: 321,
        html: None,
    };
    let http_issues = rules::review_response(&http);
    Review {
        content: analyze(html, &url),
        http,
        http_issues,
    }
}

fn crawl() -> Crawl {
    Crawl {
        robots: RobotsReport {
            url: "https://shop.example/robots.txt".into(),
            status: RobotsStatus::Found,
            allowed: true,
            rule: Some("Allow: /".into()),
            rule_line: Some(2),
            sitemaps: vec!["https://shop.example/sitemap.xml".into()],
        },
        sitemaps: SitemapReport {
            files: vec![],
            listed_in: Some("https://shop.example/sitemap.xml".into()),
            urls_checked: 10,
            truncated: false,
        },
        issues: vec![],
    }
}

fn input<'a>(review: &'a Review, crawl: Option<&'a Crawl>) -> ExportInput<'a> {
    ExportInput {
        crawl,
        user_agent: Some("OpenSEO"),
        generated_at: Some("2026-12-01 12:00 UTC"),
        top_keywords: 5,
        ..ExportInput::new(review)
    }
}

#[test]
fn full_report_markdown_and_html() {
    let r = review(
        &fixture("violations.html"),
        "https://shop.example/?a=1&b=2&c=3&d=4&e=5",
    );
    let c = crawl();
    let json: serde_json::Value = serde_json::from_str(&fixture("pagespeed-mobile.json")).unwrap();
    let speed = parse_report(&json, Strategy::Mobile).unwrap();
    let speed = [&speed];
    let input = ExportInput {
        speed: &speed,
        ..input(&r, Some(&c))
    };

    let md = export::markdown(&input);
    for section in [
        "## HTTP",
        "## Page",
        "## Indexing",
        "## Issues",
        "## Headings",
        "## Keywords",
        "## Links",
        "## PageSpeed (mobile)",
        "## HTTP headers",
    ] {
        assert!(md.contains(section), "missing {section}");
    }
    assert!(md.contains("allows Googlebot"));
    assert!(
        !md.contains("## JavaScript"),
        "no render, no JavaScript section"
    );
    insta::assert_snapshot!("violations_md", md);

    let html = export::render(&input, Format::Html);
    assert!(html.starts_with("<!doctype html>"));
    assert!(
        !html.contains("<script"),
        "page content must never become markup"
    );
    assert!(!html.contains("src=\"http"), "no external resources");
    insta::assert_snapshot!("violations_html", html);
}

#[test]
fn minimal_report() {
    let r = review(&fixture("missing.html"), "https://shop.example/");
    let md = export::markdown(&input(&r, None));
    assert!(md.contains("- **robots.txt:** _not checked_"));
    assert!(!md.contains("PageSpeed"));
    insta::assert_snapshot!("missing_md", md);
}

#[test]
fn page_data_is_escaped() {
    let html = "<!doctype html><html><head>\
        <title>Evil | <script>alert(1)</script>\n# not a heading</title></head>\
        <body><h1>**bold** [x](javascript:alert(1))</h1>\
        <a href=\"javascript:alert(1)\">click</a></body></html>";
    let r = review(html, "https://shop.example/");
    let input = input(&r, None);

    let out = export::html(&input);
    assert!(!out.contains("<script>"));
    assert!(out.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
    assert!(!out.contains("href=\"javascript:"));

    let md = export::markdown(&input);
    assert!(md.contains("Evil \\| \\<script\\>alert(1)\\</script\\> \\# not a heading"));
    assert!(md.contains("\\*\\*bold\\*\\* \\[x\\](javascript:alert(1))"));
    assert!(!md.contains("<script>"));
}

#[test]
fn issues_are_merged_and_ordered() {
    let r = review(&fixture("violations.html"), "https://shop.example/");
    let all = export::all_issues(&r, None, &r.content);
    let expected = r.http_issues.len()
        + r.content.errors.len()
        + r.content.warnings.len()
        + r.content.notices.len();
    assert_eq!(all.len(), expected);
    assert!(all.windows(2).all(|w| {
        let rank = |l| match l {
            rules::Level::Error => 0,
            rules::Level::Warning => 1,
            rules::Level::Notice => 2,
        };
        rank(w[0].level) <= rank(w[1].level)
    }));
}

#[test]
fn format_names() {
    assert_eq!("md".parse::<Format>(), Ok(Format::Markdown));
    assert_eq!("HTML".parse::<Format>(), Ok(Format::Html));
    assert!("pdf".parse::<Format>().is_err());
    assert_eq!(Format::Html.extension(), "html");
}
