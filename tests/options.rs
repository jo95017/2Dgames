use retro2d::shared::options::Options;

fn parse(line: &str) -> Result<Options, String> {
    let args: Vec<String> = line.split_whitespace().map(str::to_owned).collect();
    Options::parse(&args)
}

#[test]
fn no_arguments_gives_the_defaults() {
    assert_eq!(parse(""), Ok(Options::default()));
}

#[test]
fn capture_times_are_sorted() {
    let options = parse("--capture a.png --at 9,1.5,4").unwrap();
    assert_eq!(options.capture_at, [1.5, 4.0, 9.0]);
}

#[test]
fn bad_arguments_are_refused() {
    for line in [
        "--at",
        "--at 1,x",
        "--at -1",
        "--at inf",
        "--render-scale 9",
        "--seed 1.5",
        "--skill 0",
        "--skill 6",
        "--screen",
        "--bogus",
    ] {
        assert!(parse(line).is_err(), "{line} was accepted");
    }
}

#[test]
fn a_picture_must_be_a_png() {
    let capture = |file: &str| Options::parse(&["--capture".to_owned(), file.to_owned()]);
    for file in ["shot.png", "shots/shot.PNG"] {
        assert_eq!(capture(file).unwrap().capture, Some(file.into()));
    }
    for file in ["shot", "shot.txt", "shot.jpg", "shots/", ".png", ""] {
        let error = capture(file).unwrap_err();
        assert!(error.contains(".png"), "{file}: {error}");
    }
}

/// An argument that is not text is refused like any other wrong one, before a window opens.
#[cfg(unix)]
#[test]
fn an_argument_that_is_not_text_is_refused() {
    use std::os::unix::ffi::OsStrExt;

    let out = std::process::Command::new(env!("CARGO_BIN_EXE_gem-drop"))
        .arg(std::ffi::OsStr::from_bytes(b"\xff\xfe"))
        .output()
        .unwrap();
    let error = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{error}");
    assert!(error.contains("Options:"), "{error}");
}
