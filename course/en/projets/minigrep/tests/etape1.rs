use minigrep::{search, search_case_insensitive};

const POEM: &str = "Rust is fast.\nThe crab is red.\nrust does not rust.\nCrabs love RUST.";

#[test]
fn finds_lines_and_their_number() {
    assert_eq!(search("is", POEM), vec![(1, "Rust is fast."), (2, "The crab is red.")]);
    assert_eq!(search("crab", POEM), vec![(2, "The crab is red.")]);
}

#[test]
fn respects_case() {
    assert_eq!(search("Rust", POEM), vec![(1, "Rust is fast.")]);
    assert_eq!(search("python", POEM), vec![]);
}

#[test]
fn case_insensitive() {
    assert_eq!(
        search_case_insensitive("rUsT", POEM),
        vec![(1, "Rust is fast."), (3, "rust does not rust."), (4, "Crabs love RUST.")]
    );
}

#[test]
fn lines_borrow_the_text() {
    let text = String::from("one\ntwo\nthree");
    let found = search("w", &text);
    // the returned line points into `text`: no copy
    assert_eq!(found[0].1.as_ptr(), text["one\n".len()..].as_ptr());
}
