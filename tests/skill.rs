//! The remembered skill level.

use retro2d::shared::skill::Choice;

#[test]
fn a_missing_or_damaged_file_starts_at_the_easiest() {
    let folder = std::env::temp_dir().join(format!("skill-{}", std::process::id()));
    assert_eq!(Choice::open(None, Some(&folder)).level(), 1);

    std::fs::create_dir_all(&folder).unwrap();
    for text in [
        &b""[..],
        b"0",
        b"6",
        b"-1",
        b"easy",
        b"\xff\xfe",
        b"4 or so, I think",
    ] {
        std::fs::write(folder.join("skill.txt"), text).unwrap();
        assert_eq!(Choice::open(None, Some(&folder)).level(), 1, "{text:?}");
    }
    std::fs::write(folder.join("skill.txt"), "4\n").unwrap();
    let kept = Choice::open(None, Some(&folder)).level();
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(kept, 4);
}

#[test]
fn a_test_run_remembers_nothing() {
    let mut choice = Choice::open(None, None);
    choice.choose(3);
    assert_eq!(choice.level(), 3);
    assert_eq!(Choice::open(None, None).level(), 1);
}
