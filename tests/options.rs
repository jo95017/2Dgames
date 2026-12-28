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
