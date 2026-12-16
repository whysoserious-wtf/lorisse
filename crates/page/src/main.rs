//! `lorisse-page`: serves one page on the machine; each sentence written there
//! goes to one script, on its input, and the script's output comes back as text.
//! Started with a folder of apps instead, it serves each app and a home.

#[path = "apps/mod.rs"]
mod apps;
mod ask;
mod http;
mod options;
mod random;
mod server;

fn main() {
    let options = match options::parse(std::env::args().skip(1)) {
        Ok(options) => options,
        Err(line) => {
            eprintln!("{line}");
            std::process::exit(2);
        }
    };
    if let Err(line) = server::run(options) {
        eprintln!("{line}");
        std::process::exit(1);
    }
}
