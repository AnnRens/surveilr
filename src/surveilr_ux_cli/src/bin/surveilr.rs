use clap::Parser;
use surveilr::{exit_codes::{ExitCode, ErrorExt}, service_management, Cli};

#[tokio::main]
async fn main() {
    let exit_code = run().await;
    std::process::exit(exit_code.code());
}

async fn run() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(err) => {
            // Use err.print() to output to correct stream (stdout for help/version, stderr for errors)
            let _ = err.print();
            // --help and --version exit successfully
            if err.kind() == clap::error::ErrorKind::DisplayHelp
                || err.kind() == clap::error::ErrorKind::DisplayVersion
            {
                return ExitCode::Success;
            }
            return ExitCode::UsageError;
        }
    };

    match service_management::start(&cli) {
        Ok(Some(_)) => {
            if let Err(err) = surveilr::execute(&cli).await {
                eprintln!("Error: {:#}", err);
                return err.exit_code();
            }
        }
        Ok(None) => {
            if let Err(err) = surveilr::execute(&cli).await {
                eprintln!("Error: {:#}", err);
                return err.exit_code();
            }
        }
        Err(err) => {
            eprintln!("Error: {:#}", err);
            return err.exit_code();
        }
    }

    ExitCode::Success
}
