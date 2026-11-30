use super::*;
#[test]
fn api_adds_no_unrequested_servers() {
    let directory = crate::server_directory::parse_api(
        r#"{"error":false,"servers":[
            {"serverIP":"os-mc.net","serverPort":25565,"onlinePlayers":12},
            {"serverIP":"alphaplace.net","serverPort":25565,"onlinePlayers":8},
            {"serverIP":"saved.net","numericalIP":"127.0.0.2","serverPort":25565},
            {"serverIP":"unrequested.net","serverPort":25565,"onlinePlayers":100}
        ]}"#,
    )
    .unwrap();
    let mut browser = Browser::default();
    browser.saved = vec![Server::new("Saved", "127.0.0.2")];
    let (tx, rx) = mpsc::channel();
    browser.receiver = Some(rx);
    tx.send(metadata(&directory, &browser.featured, &browser.saved))
        .unwrap();
    assert!(browser.poll());
    assert_eq!(browser.len(), 3);
    assert_eq!(
        browser
            .entries()
            .map(|s| s.address.as_str())
            .collect::<Vec<_>>(),
        vec!["os-mc.net", "alphaplace.net", "127.0.0.2"]
    );
    assert!(
        browser
            .statuses
            .iter()
            .all(|s| matches!(s, Status::Profile(_)))
    );
}
#[test]
fn featured_server_address_is_preserved() {
    let featured = featured();
    assert_eq!(featured[0].address, "os-mc.net");
    assert_eq!(featured[1].address, "alphaplace.net");
    assert_eq!(
        featured.iter().map(|s| s.version).collect::<Vec<_>>(),
        [None, Some(crate::protocol::Version::Beta11)]
    );
}
#[test]
fn endpoints() {
    assert_eq!(address(" os-mc.net ").unwrap(), "os-mc.net:25565");
    assert_eq!(address("localhost:25566").unwrap(), "localhost:25566");
    assert_eq!(address("::1").unwrap(), "[::1]:25565");
    assert_eq!(address("[::1]:25566").unwrap(), "[::1]:25566");
    for bad in [
        "",
        "host:0",
        "host:65536",
        "http://host",
        "host name",
        "[bad]",
    ] {
        assert!(address(bad).is_err(), "{bad}");
    }
}
#[test]
fn persistence_and_corruption() {
    let dir = std::env::temp_dir().join(format!("oxide-servers-{}", std::process::id()));
    let path = dir.join("servers.json");
    assert!(load(&path).unwrap().is_empty());
    let mut rows = vec![Server::new("Test", "localhost:25566")];
    save(&path, &rows).unwrap();
    assert_eq!(load(&path).unwrap(), rows);
    rows[0].name = "Edited".into();
    rows[0].version = Some(crate::protocol::Version::Beta11);
    save(&path, &rows).unwrap();
    assert!(
        fs::read_to_string(&path)
            .unwrap()
            .contains(r#""version": "b1.1_02""#)
    );
    assert_eq!(load(&path).unwrap(), rows);
    save(&path, &[]).unwrap();
    assert!(load(&path).unwrap().is_empty());
    fs::write(
        &path,
        br#"[{"name":"Legacy entry","address":"localhost","ping":true}]"#,
    )
    .unwrap();
    let migrated = load(&path).unwrap();
    save(&path, &migrated).unwrap();
    assert!(!fs::read_to_string(&path).unwrap().contains("ping"));
    fs::write(&path, b"broken").unwrap();
    assert!(load(&path).is_err());
    fs::remove_dir_all(dir).unwrap();
}
