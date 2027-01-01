//! What the player asked for from the script that installs every game on a Raspberry Pi.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A computer that says it is a Raspberry Pi, with a stand-in for GitHub. Nothing outside
/// its folder is touched: what would be in `/opt` is in `home/opt`.
struct Pi(PathBuf);

impl Pi {
    /// `released` is the tags on GitHub, and `installed` the games already on the Pi, each
    /// with an icon on the desktop, where earlier installers put it.
    fn new(name: &str, released: &[&str], installed: &[(&str, &str)]) -> Self {
        let folder = std::env::temp_dir().join(format!("installer-{name}-{}", std::process::id()));
        let pi = Self(folder);
        fs::create_dir_all(pi.0.join("bin")).unwrap();
        fs::create_dir_all(pi.home("Desktop")).unwrap();

        let tags: String = released
            .iter()
            .map(|tag| format!("003f0123456789012345678901234567890123456789 refs/tags/{tag}\n"))
            .collect();
        fs::write(pi.home("tags"), tags).unwrap();
        for (game, version) in installed {
            fs::create_dir_all(pi.home(&format!("opt/{game}"))).unwrap();
            fs::write(pi.home(&format!("opt/{game}/VERSION")), version).unwrap();
            let icon = format!("[Desktop Entry]\nType=Link\nName={game}\n");
            fs::write(pi.home(&format!("Desktop/{game}.desktop")), icon).unwrap();
        }

        pi.program("uname", "[ \"$1\" = -s ] && echo Linux || echo aarch64");
        pi.program("id", "echo 1000");
        pi.program("sudo", "exit 0");
        pi.program("xdg-user-dir", "echo \"$HOME/Desktop\"");
        pi.program(
            "cat",
            r#"case "${1:-}" in /opt/*) set -- "$HOME$1" ;; esac
exec /bin/cat "$@""#,
        );
        // Serves the list of tags, the updater's picture, and a package of any game, whose
        // installer puts an icon on the desktop as the real one does.
        pi.program(
            "wget",
            r#"for last; do :; done
while [ "$1" != -O ]; do shift; done
file="$2"
[ ! -e "$HOME/offline" ] || exit 4
case "$last" in
  */info/refs*) cp "$HOME/tags" "$file"; exit ;;
  *-pi5.tar.gz) ;;
  *) echo picture > "$file"; exit ;;
esac
game="$(basename "$last" -pi5.tar.gz)"
echo "$game" >> "$HOME/downloaded"
mkdir -p "$HOME/made/$game"
echo "$game new" > "$HOME/made/$game/VERSION"
cat > "$HOME/made/$game/install.sh" <<INSTALL
#!/bin/sh
echo "$game" >> "\$HOME/installed"
mkdir -p "\$HOME/Desktop"
echo "Type=Link" > "\$HOME/Desktop/$game.desktop"
INSTALL
chmod +x "$HOME/made/$game/install.sh"
tar -C "$HOME/made" -czf "$file" "$game""#,
        );
        pi
    }

    fn home(&self, name: &str) -> PathBuf {
        self.0.join("home").join(name)
    }

    fn program(&self, name: &str, script: &str) {
        let file = self.0.join("bin").join(name);
        fs::write(&file, format!("#!/bin/sh\n{script}\n")).unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn install(&self) -> Output {
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("packaging/install-all.sh");
        let path = std::env::var("PATH").unwrap();
        Command::new(script)
            .env("HOME", self.0.join("home"))
            .env("PATH", format!("{}:{path}", self.0.join("bin").display()))
            .output()
            .unwrap()
    }

    /// The games written down in `name`, in alphabetical order.
    fn noted(&self, name: &str) -> Vec<String> {
        let mut games: Vec<String> = fs::read_to_string(self.home(name))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect();
        games.sort_unstable();
        games
    }

    fn icons(&self, folder: &str) -> Vec<String> {
        let Ok(files) = fs::read_dir(self.home(folder)) else {
            return Vec::new();
        };
        let mut icons: Vec<String> = files
            .map(|file| file.unwrap().file_name().into_string().unwrap())
            .filter(|name| name.ends_with(".desktop"))
            .collect();
        icons.sort_unstable();
        icons
    }
}

impl Drop for Pi {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn only_new_games_and_newer_versions_are_downloaded() {
    let pi = Pi::new(
        "newer",
        &[
            "clean-plate-v0.1.3",
            "gem-drop-v0.1.2",
            "gem-drop-v0.1.3",
            "moon-guard-v0.1.0",
        ],
        &[
            ("clean-plate", "Clean Plate v0.1.3\n"),
            ("gem-drop", "Gem Drop v0.1.2\n"),
        ],
    );
    assert!(pi.install().status.success());
    assert_eq!(pi.noted("downloaded"), ["gem-drop", "moon-guard"]);
    assert_eq!(pi.noted("installed"), ["gem-drop", "moon-guard"]);
}

#[test]
fn version_10_is_newer_than_version_9() {
    let pi = Pi::new(
        "ten",
        &[
            "clean-plate-v0.1.10",
            "clean-plate-v0.1.9",
            "gem-drop-v0.1.10",
            "gem-drop-v0.1.9",
        ],
        &[
            ("clean-plate", "Clean Plate v0.1.10\n"),
            ("gem-drop", "Gem Drop v0.1.9\n"),
        ],
    );
    assert!(pi.install().status.success());
    assert_eq!(pi.noted("installed"), ["gem-drop"]);
}

#[test]
fn every_game_has_its_icon_in_the_games_folder_and_none_on_the_desktop() {
    let pi = Pi::new(
        "folder",
        &["clean-plate-v0.1.3", "gem-drop-v0.1.3", "moon-guard-v0.1.0"],
        &[
            ("clean-plate", "Clean Plate v0.1.3\n"),
            ("gem-drop", "Gem Drop v0.1.2\n"),
        ],
    );
    let all = [
        "clean-plate.desktop",
        "gem-drop.desktop",
        "moon-guard.desktop",
    ];
    for _ in 0..2 {
        assert!(pi.install().status.success());
        assert_eq!(pi.icons("Desktop/games"), all);
        assert_eq!(pi.icons("Desktop"), ["2dgames-update.desktop"]);
    }
}

#[test]
fn a_missing_icon_is_put_back_without_downloading_the_game() {
    let pi = Pi::new(
        "missing",
        &["clean-plate-v0.1.3"],
        &[("clean-plate", "Clean Plate v0.1.3\n")],
    );
    fs::remove_file(pi.home("Desktop/clean-plate.desktop")).unwrap();
    assert!(pi.install().status.success());

    let icon = fs::read_to_string(pi.home("Desktop/games/clean-plate.desktop")).unwrap();
    let menu = "/usr/local/share/applications/clean-plate.desktop";
    assert!(icon.contains("Name=Clean Plate\n"), "{icon}");
    assert!(icon.contains("Type=Link\n"), "{icon}");
    assert!(icon.contains(&format!("URL={menu}\n")), "{icon}");
    assert!(pi.noted("downloaded").is_empty());
}

#[test]
fn without_the_internet_it_says_so_and_changes_nothing() {
    let pi = Pi::new(
        "offline",
        &["clean-plate-v0.1.4"],
        &[("clean-plate", "Clean Plate v0.1.3\n")],
    );
    fs::write(pi.home("offline"), "").unwrap();
    let output = pi.install();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("internet connection"));
    assert!(pi.noted("installed").is_empty());
    assert_eq!(pi.icons("Desktop"), ["clean-plate.desktop"]);
}
