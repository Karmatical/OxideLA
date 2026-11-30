use super::*;
#[test]
fn achievements_need_parents_and_persist() -> Result<()> {
    let p = std::env::temp_dir().join(format!("oxide-stats-{}.json", std::process::id()));
    let mut s = Statistics::from_path(&p);
    s.crafted(270, 1, false);
    assert!(!s.achieved(3));
    s.unlock(0);
    s.mined(17);
    s.crafted(58, 1, false);
    s.crafted(270, 1, false);
    assert!(s.achieved(3));
    s.save()?;
    assert!(Statistics::from_path(&p).achieved(3));
    drop(s);
    std::fs::remove_file(p)?;
    Ok(())
}
