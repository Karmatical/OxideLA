use super::*;
#[test]
fn hidden_windows_have_no_frame_deadline() {
    let last = Instant::now();
    let now = last + Duration::from_secs(1);
    assert_eq!(frame_deadline(false, 0, last, now), None);
    assert_eq!(frame_deadline(false, 60, last, now), None);
    assert_eq!(frame_deadline(true, 0, last, now), Some(now));
    assert_eq!(
        frame_deadline(true, 60, last, now),
        Some(last + Duration::from_secs_f64(1. / 60.)),
    );
}

#[test]
fn backend_override_keeps_saved_preference() {
    use settings::GraphicsBackend;
    let saved = settings::Settings {
        graphics_backend: GraphicsBackend::Vulkan,
        ..Default::default()
    };
    let options = Options::try_parse_from(["oxide-client"]).unwrap();
    assert_eq!(
        options.effective_graphics_backend(&saved),
        GraphicsBackend::Vulkan
    );
    for (argument, expected) in [
        ("auto", GraphicsBackend::Auto),
        ("vulkan", GraphicsBackend::Vulkan),
        ("dx12", GraphicsBackend::Dx12),
        ("DX12", GraphicsBackend::Dx12),
        ("metal", GraphicsBackend::Metal),
        ("OpenGL", GraphicsBackend::OpenGl),
        ("gl", GraphicsBackend::OpenGl),
    ] {
        let options =
            Options::try_parse_from(["oxide-client", "--graphics-backend", argument]).unwrap();
        assert_eq!(options.effective_graphics_backend(&saved), expected);
        assert_eq!(saved.graphics_backend, GraphicsBackend::Vulkan);
    }
    assert!(Options::try_parse_from(["oxide-client", "--graphics-backend", "unknown"]).is_err());
}

#[test]
fn launch_username_is_validated() {
    let launcher = Options::try_parse_from([
        "oxide-client",
        "--username",
        "Launcher_Test",
        "--width",
        "1280",
        "--height",
        "800",
        "--server",
        "example.test:25565",
        "--singleplayer-server",
        "/test/server.jar",
        "--assets",
        "/test/game.zip",
        "--sounds",
        "/test/resources",
        "--mute",
        "--smooth-lighting",
        "false",
        "--animation-preset",
        "hydra",
    ])
    .unwrap();
    assert_eq!(launcher.smooth_lighting, Some(false));
    assert!(launcher.mute);
    let options = Options::try_parse_from(["oxide-client", "--username", "Player_173"]).unwrap();
    assert_eq!(options.username, "Player_173");
    assert!(options.server.is_none());
    for name in ["", "Player Name", "12345678901234567", "café"] {
        assert!(Options::try_parse_from(["oxide-client", "--username", name]).is_err());
    }
}
