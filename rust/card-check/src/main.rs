//! Command line of `card-check`. The work is in the library.

use std::io::{self, BufRead, Write};
use std::path::Path;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use card_check::{measure, Beyond, DeviceCard, Report, SimCard, Verdict, BLOCK};

const USAGE: &str = "usage: card-check [--yes] [--edn] DEVICE
       card-check [--edn] --demo

Finds the real size of an SD card. Each tested MiB is saved and written back.

  --yes    do not ask before writing to the card
  --edn    print one EDN map, for Clojure and Babashka
  --demo   test a pretend counterfeit card, no hardware needed

Exit code: 0 genuine, 1 counterfeit, 2 could not measure.
On Linux a real card needs sudo. Unmount it first.";

fn main() -> ExitCode {
    match run() {
        Ok(Some(report)) if report.verdict != Verdict::Genuine => ExitCode::from(1),
        Ok(_) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("card-check: {message}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<Option<Report>, String> {
    let (mut yes, mut edn, mut demo, mut device) = (false, false, false, None);
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--yes" => yes = true,
            "--edn" => edn = true,
            "--demo" => demo = true,
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(None);
            }
            other if other.starts_with('-') || device.is_some() => return Err(USAGE.into()),
            _ => device = Some(arg),
        }
    }
    // Nanoseconds since 1970: different in each run, and it needs no secrecy.
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(1, |d| d.as_nanos() as u64);

    let report = match (demo, device) {
        (true, None) => measure(&mut SimCard::new(60_000, 16_384, Beyond::Wraps), seed),
        (false, Some(path)) => {
            let mut card =
                DeviceCard::open(Path::new(&path)).map_err(|e| format!("{path}: {e}"))?;
            if !yes && !confirm(&path)? {
                return Err("stopped, nothing was written".into());
            }
            measure(&mut card, seed)
        }
        _ => return Err(USAGE.into()),
    }
    .map_err(|e| e.to_string())?;

    if edn {
        println!("{}", report.to_edn());
    } else {
        print_report(&report);
    }
    Ok(Some(report))
}

fn confirm(path: &str) -> Result<bool, String> {
    eprint!(
        "This writes test data to {path} and puts your data back.\n\
         If the card is pulled out during the test, up to 2 MiB can be lost.\n\
         Type yes to go on: "
    );
    io::stderr().flush().map_err(|e| e.to_string())?;
    let mut answer = String::new();
    io::stdin()
        .lock()
        .read_line(&mut answer)
        .map_err(|e| e.to_string())?;
    Ok(answer.trim() == "yes")
}

fn print_report(report: &Report) {
    let gb = |blocks: u64| blocks as f64 * BLOCK as f64 / 1e9;
    println!("says:  {:>8.2} GB", gb(report.claimed));
    println!("real:  {:>8.2} GB", gb(report.real));
    println!(
        "{}",
        match report.verdict {
            Verdict::Genuine => "PASS   it keeps data up to the end",
            Verdict::Drops => "FAIL   counterfeit: beyond the real size, data is lost",
            Verdict::Wraps =>
                "FAIL   counterfeit: beyond the real size, it writes over your first files",
        }
    );
}
