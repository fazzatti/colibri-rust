//! Record a Rust test run or aggregate previously saved execution evidence.
fn main() {
    let code =
        stellar_colibri_testkit::recorder::cli::main(&std::env::args().skip(1).collect::<Vec<_>>())
            .unwrap_or_else(|err| {
                eprintln!("{err}");
                1
            });
    std::process::exit(code);
}
