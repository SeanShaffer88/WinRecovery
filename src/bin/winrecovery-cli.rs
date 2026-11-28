use std::ffi::CStr;
use std::io::{self, Write};
use std::process::ExitCode;
use winrecovery::ffi::*;

const HELP: &str = "Usage: winrecovery-cli restore-points | protection | recycle-bin [DRIVE] | programs | startup | services | drivers\n       winrecovery-cli plan create-restore-point DESCRIPTION | delete-restore-point SEQUENCE | empty-recycle-bin [DRIVE]\n       winrecovery-cli --help | --version";

fn run(args: &[String]) -> Result<(), (u8, String)> {
    let result = match args {
        [] => {
            println!("{HELP}");
            return Ok(());
        }
        [name] if name == "--help" || name == "-h" => {
            println!("{HELP}");
            return Ok(());
        }
        [name] if name == "--version" => {
            println!(env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        [name] if name == "restore-points" => wr_list_restore_points_json(),
        [name] if name == "protection" => wr_restore_point_protection_json(),
        [name] if name == "programs" => wr_list_installed_programs_json(),
        [name] if name == "startup" => wr_list_startup_entries_json(),
        [name] if name == "services" => wr_list_services_json(),
        [name] if name == "drivers" => wr_list_drivers_json(),
        [name] if name == "recycle-bin" => wr_recycle_bin_info_json(std::ptr::null()),
        [name, drive] if name == "recycle-bin" => {
            let drive =
                std::ffi::CString::new(drive.as_str()).map_err(|_| (2, "Invalid drive.".into()))?;
            wr_recycle_bin_info_json(drive.as_ptr())
        }
        [plan, action, description] if plan == "plan" && action == "create-restore-point" => {
            let clean = winrecovery::sanitize_description(description);
            if clean.trim().is_empty() {
                return Err((2, "Provide a restore point description.".into()));
            }
            println!(
                "{{\"dry_run\":true,\"action\":\"create-restore-point\",\"requires_admin\":true,\"description\":\"{}\"}}",
                winrecovery::json_escape(&clean)
            );
            return Ok(());
        }
        [plan, action, value] if plan == "plan" && action == "delete-restore-point" => {
            let sequence = value
                .parse::<u32>()
                .ok()
                .filter(|id| *id != 0)
                .ok_or_else(|| (2, "Enter a positive restore point sequence number.".into()))?;
            println!("{{\"dry_run\":true,\"action\":\"delete-restore-point\",\"requires_admin\":true,\"sequence\":{sequence}}}");
            return Ok(());
        }
        [plan, action, tail @ ..] if plan == "plan" && action == "empty-recycle-bin" => {
            let drive_json = match tail {
                [] => "null".into(),
                [drive]
                    if drive.len() == 2
                        && drive.as_bytes()[0].is_ascii_alphabetic()
                        && drive.as_bytes()[1] == b':' =>
                {
                    format!("\"{}\"", drive.to_ascii_uppercase())
                }
                _ => {
                    return Err((
                        2,
                        "Use a drive letter such as C: or omit it for all drives.".into(),
                    ))
                }
            };
            println!(
                "{{\"dry_run\":true,\"action\":\"empty-recycle-bin\",\"drive\":{drive_json}}}"
            );
            return Ok(());
        }
        _ => return Err((2, format!("Unknown command or invalid arguments.\n{HELP}"))),
    };
    if result.is_null() {
        let message = unsafe { CStr::from_ptr(wr_last_error()) }
            .to_string_lossy()
            .into_owned();
        return Err((1, format!("Error {}: {message}", wr_last_error_code())));
    }
    // The library owns this NUL-terminated UTF-8 string until its matching free call.
    let bytes = unsafe { CStr::from_ptr(result) }.to_bytes();
    let output = (|| {
        let mut out = io::stdout().lock();
        out.write_all(bytes)?;
        out.write_all(b"\n")?;
        out.flush()
    })();
    wr_free_string(result);
    output.map_err(|e| (1, e.to_string()))
}

fn main() -> ExitCode {
    let args: Option<Vec<String>> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().ok())
        .collect();
    match args
        .ok_or((2, "Arguments must be valid Unicode.".into()))
        .and_then(|args| run(&args))
    {
        Ok(()) => ExitCode::SUCCESS,
        Err((code, message)) => {
            eprintln!("{message}");
            ExitCode::from(code)
        }
    }
}
