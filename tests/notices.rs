//! The licences that go in a package with the game.

use std::process::Command;

#[test]
fn every_library_inside_a_game_has_its_licence_listed() {
    let out = Command::new("python3")
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/packaging/notices.py"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    for part in [
        "\nmacroquad ",
        "\nminiquad ",
        "\nkira ",
        "\nsymphonia ",
        "\nProggyClean",
        "Permission is hereby granted",
        "Apache License",
        "Mozilla Public License",
    ] {
        assert!(text.contains(part), "nothing about {part:?}");
    }
}
