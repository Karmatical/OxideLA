use super::*;

#[test]
fn interrupted_startup_recovers() -> io::Result<()> {
    let path = std::env::temp_dir().join(format!("oxide-vulkan-startup-{}", std::process::id()));
    let mut first = VulkanStartup::open(&path, false)?.unwrap();
    assert!(!first.should_recover());
    first.begin();
    assert!(VulkanStartup::open(&path, false)?.is_none());
    first.cancel();
    drop(first);

    let mut interrupted = VulkanStartup::open(&path, false)?.unwrap();
    assert!(!interrupted.should_recover());
    interrupted.begin();
    let now = Instant::now();
    assert!(!interrupted.presented(now));
    drop(interrupted);

    let fallback = VulkanStartup::open(&path, false)?.unwrap();
    assert!(fallback.should_recover());
    drop(fallback);

    let mut retry = VulkanStartup::open(&path, true)?.unwrap();
    assert!(!retry.should_recover());
    retry.begin();
    retry.cancel();
    drop(retry);
    assert!(VulkanStartup::open(&path, false)?.unwrap().should_recover());

    let mut retry = VulkanStartup::open(&path, true)?.unwrap();
    retry.begin();
    assert!(!retry.presented(now));
    assert!(retry.presented(now + Duration::from_secs(1)));
    drop(retry);
    assert!(!VulkanStartup::open(&path, false)?.unwrap().should_recover());
    std::fs::remove_file(path)
}
