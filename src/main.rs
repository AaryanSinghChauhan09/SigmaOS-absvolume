#![forbid(unsafe_code)]
//! absvolume — audio volume channel manager.
//!
//! Commands:
//!   add <id> <name> <device> <level>   — register a channel (level 0-100)
//!   list                                — list channels
//!   level <id> <0-100>                  — set a channel's volume
//!   remove <id>                         — remove a channel
//!   stats                               — channel count and level stats
//!
//! State: `--file PATH`, `$ABS_VOLUME_FILE`, else
//! `$XDG_STATE_HOME/sigmaos/absvolume.json`.

use std::path::PathBuf;
use std::process::ExitCode;

use absvolume::{AudioVolume, VolumeChannel, VolumeError};

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("absvolume: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: absvolume [--file PATH] <command>\n\
         \n\
         commands:\n\
         \x20 add <id> <name> <device> <level>\n\
         \x20 list\n\
         \x20 level <id> <0-100>\n\
         \x20 remove <id>\n\
         \x20 stats";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn state_path(args: &[String]) -> Result<(PathBuf, Vec<String>), ExitCode> {
    let mut path = std::env::var("ABS_VOLUME_FILE")
        .map(PathBuf::from)
        .ok()
        .or_else(|| {
            std::env::var("XDG_STATE_HOME")
                .ok()
                .map(|d| PathBuf::from(d).join("sigmaos/absvolume.json"))
        })
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".local/state/sigmaos/absvolume.json"))
        })
        .unwrap_or_else(|| PathBuf::from("absvolume.json"));
    let mut rest = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--file" {
            match it.next() {
                Some(p) => path = PathBuf::from(p),
                None => return Err(fail("--file requires a path")),
            }
        } else {
            rest.push(a.clone());
        }
    }
    Ok((path, rest))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        help();
    }
    let (path, rest) = match state_path(&args) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let Some((cmd, cmd_args)) = rest.split_first() else {
        usage();
    };
    let mut vol = match AudioVolume::load_from(&path) {
        Ok(v) => v,
        Err(e) => return fail(format!("cannot load {}: {e}", path.display())),
    };
    let mut dirty = false;

    let code = match cmd.as_str() {
        "add" => {
            let (Some(id), Some(name), Some(device), Some(level_s)) = (
                cmd_args.first(),
                cmd_args.get(1),
                cmd_args.get(2),
                cmd_args.get(3),
            ) else {
                return fail("usage: add <id> <name> <device> <level>");
            };
            let level: u32 = match level_s.parse() {
                Ok(l) => l,
                Err(_) => return fail(format!("invalid level: {level_s}")),
            };
            let ch = VolumeChannel {
                id: id.clone(),
                name: name.clone(),
                device: device.clone(),
                level,
            };
            match vol.add_channel(ch) {
                Ok(()) => {
                    dirty = true;
                    println!("{id}: added ({name} @ {level}%)");
                    ExitCode::SUCCESS
                }
                Err(VolumeError::LevelOutOfRange(l)) => {
                    fail(format!("level {l} out of range (0-100)"))
                }
                Err(e) => fail(e),
            }
        }
        "list" => {
            for c in vol.channels() {
                println!("{}\t{}\t{}\t{}%", c.id, c.name, c.device, c.level);
            }
            ExitCode::SUCCESS
        }
        "level" => {
            let (Some(id), Some(level_s)) = (cmd_args.first(), cmd_args.get(1)) else {
                return fail("usage: level <id> <0-100>");
            };
            let level: u32 = match level_s.parse() {
                Ok(l) => l,
                Err(_) => return fail(format!("invalid level: {level_s}")),
            };
            match vol.set_level(id, level) {
                Ok(()) => {
                    dirty = true;
                    println!("{id}: level {level}%");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "remove" => {
            let Some(id) = cmd_args.first() else {
                return fail("remove requires a channel id");
            };
            if vol.remove_channel(id).is_some() {
                dirty = true;
                println!("{id}: removed");
                ExitCode::SUCCESS
            } else {
                fail(format!("no such channel: {id}"))
            }
        }
        "stats" => {
            let n = vol.channel_count();
            let max = vol.channels().map(|c| c.level).max().unwrap_or(0);
            let avg = if n == 0 {
                0
            } else {
                vol.channels().map(|c| u64::from(c.level)).sum::<u64>() / n as u64
            };
            println!("channels: {n}");
            println!("max:      {max}%");
            println!("avg:      {avg}%");
            ExitCode::SUCCESS
        }
        _ => usage(),
    };

    if dirty {
        if let Err(e) = vol.save_to(&path) {
            return fail(format!("cannot save {}: {e}", path.display()));
        }
    }
    code
}
