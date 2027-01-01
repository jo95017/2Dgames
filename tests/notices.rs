//! The licences that go in a package with the game.

use std::process::Command;

/// The list for the package of `target`, or for the Raspberry Pi's if there is none.
fn list(target: Option<&str>) -> String {
    let out = Command::new("python3")
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/packaging/notices.py"))
        .args(target)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn every_library_inside_a_game_has_its_licence_listed() {
    let text = list(None);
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

#[test]
fn the_mac_package_lists_the_libraries_that_only_a_mac_needs() {
    let text = list(Some("aarch64-apple-darwin"));
    for part in [
        "\nmacroquad ",
        "\nobjc2-core-audio ",
        "Mads Marquart",
        "Steven Sheldon",
    ] {
        assert!(text.contains(part), "nothing about {part:?}");
    }
    assert!(!list(None).contains("\nobjc2"));
}
