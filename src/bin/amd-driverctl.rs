use std::{
    env,
    error::Error,
    io::{self, Write},
    process::ExitCode,
};

use amd_driver_ubuntu::DisplayColorClient;

const USAGE: &str = "Usage: amd-driverctl list | preview MONITOR PERCENT | reset MONITOR";

enum Command {
    List,
    Preview(String, f64),
    Reset(String),
}

fn main() -> ExitCode {
    let arguments: Vec<_> = env::args().skip(1).collect();
    let command = match arguments.as_slice() {
        [help] if help == "--help" || help == "-h" => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        [list] if list == "list" => Command::List,
        [reset, id] if reset == "reset" => Command::Reset(id.clone()),
        [preview, id, value] if preview == "preview" => match value.parse::<f64>() {
            Ok(percent) if percent.is_finite() => Command::Preview(id.clone(), percent),
            _ => {
                eprintln!("Enter saturation as a finite percentage.");
                return ExitCode::from(2);
            }
        },
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };

    match glib::MainContext::default().block_on(run(command)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

async fn run(command: Command) -> Result<(), Box<dyn Error>> {
    let client = DisplayColorClient::connect().await?;
    match command {
        Command::List => {
            let monitors = client.list_monitors().await?;
            if monitors.is_empty() {
                println!("No active displays.");
            }
            for monitor in monitors {
                println!("{}  {}", monitor.id, monitor.label);
                if monitor.available {
                    println!(
                        "  {:.0}% active, {:.0}% confirmed (range {:.0}–{:.0}%)",
                        monitor.effective, monitor.confirmed, monitor.min, monitor.max
                    );
                } else {
                    println!("  Unavailable: {}", monitor.reason);
                }
            }
        }
        Command::Preview(id, percent) => {
            if !io::IsTerminal::is_terminal(&io::stdin()) {
                return Err("Preview requires an interactive terminal.".into());
            }

            let preview = client.preview(&id, percent).await?;
            print!(
                "Keep {percent}% saturation? Confirm within {} seconds [y/N] ",
                preview.timeout_seconds
            );
            io::stdout().flush()?;

            let mut answer = String::new();
            io::stdin().read_line(&mut answer)?;
            if answer.trim().eq_ignore_ascii_case("y") {
                client.confirm(preview.token).await?;
                println!("Saturation confirmed.");
            } else {
                client.cancel(preview.token).await?;
                println!("Preview canceled.");
            }
        }
        Command::Reset(id) => {
            client.reset(&id).await?;
            println!("Desktop color baseline restored.");
        }
    }
    Ok(())
}
