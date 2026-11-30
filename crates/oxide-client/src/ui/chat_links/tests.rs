#[test]
fn links_reject_schemes_and_formatting() {
    let text = super::plain(
        "§aSee https://example.com/test, www.example.org. javascript:alert(1) file:///tmp/a",
    );
    let links = super::links(&text);
    assert_eq!(links.len(), 2);
    assert_eq!(&text[links[0].0.clone()], "https://example.com/test");
    assert_eq!(links[1].1, "https://www.example.org/");
    assert!(super::web_url("https://user:pass@example.com").is_none());
    assert!(super::web_url("https://example.com\n").is_none());
}

#[test]
fn link_colors_follow_codes_before_and_inside_the_link() {
    let (white, green, red) = ([1.; 3], [1. / 3., 1., 1. / 3.], [1., 1. / 3., 1. / 3.]);
    assert_eq!(super::colors("see a.io", 4..8), [(4..8, white)]);
    assert_eq!(super::colors("§asee a.io now", 4..8), [(4..8, green)]);
    assert_eq!(
        super::colors("§asee a§c.io§f now", 4..8),
        [(4..5, green), (5..8, red)]
    );
}
