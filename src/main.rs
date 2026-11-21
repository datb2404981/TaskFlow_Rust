use std::process::ExitCode;

mod library;
#[cfg(test)]
mod student;

fn main() -> ExitCode {
    match library::run("library.json") {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}
