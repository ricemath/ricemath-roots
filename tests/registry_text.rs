//! Given the user pages that name a package as published, when their text is read,
//! then no page says that the package is not on CPAN or not published,
//! and the Perl page gives the `cpanm` install command.

use std::fs;
use std::path::PathBuf;

const PAGES: [&str; 6] = [
    "README.md",
    "docs/go.md",
    "go/README.md",
    "go/INSTALL.md",
    "docs/perl.md",
    "perl/README.md",
];

fn read(rel: &str) -> Option<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel);
    fs::read_to_string(&path).ok()
}

#[test]
fn no_user_page_says_a_published_package_is_not_on_cpan_or_not_published() {
    for page in PAGES {
        if let Some(text) = read(page) {
            for banned in ["not on CPAN", "not published", "not on cpan"] {
                assert!(!text.contains(banned), "{page} says {banned:?}");
            }
        }
    }
}

#[test]
fn the_perl_page_gives_the_cpanm_install_command_before_the_checkout_build() {
    let text = read("docs/perl.md").expect("docs/perl.md is missing");
    let line = text
        .lines()
        .find(|l| l.contains("is on CPAN"))
        .expect("no line says the module is on CPAN");
    let install = line
        .find("cpanm Math::RiceMath::Roots")
        .expect("the line has no cpanm install command");
    let build = line
        .find("checkout")
        .expect("the line has no checkout build");
    assert!(
        install < build,
        "install must come before the checkout build: {line}"
    );
}
