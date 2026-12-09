mod config;
mod router;

#[cfg(target_os = "macos")]
mod macos;

use std::env;
use std::fs;
use std::process;

fn print_help() {
    println!(
        "\
linkmux - ultra-lightweight macOS URL router & browser picker

USAGE:
  linkmux                                 Run as macOS URL handler (AppKit)
  linkmux init [--force]                  Create default config at ~/.config/linkmux/config.toml
  linkmux browsers                        List installed browsers and their bundle IDs
  linkmux test <url> [--source <bid>]     Dry-run routing rules for a URL
  linkmux open <url> [--picker]           Open a URL using rules (or show picker)
"
    );
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    // macOS launches .app bundles with no args or with `-psn_...`
    if args.is_empty() || args[0].starts_with("-psn_") {
        #[cfg(target_os = "macos")]
        {
            macos::run_app();
            return;
        }
        #[cfg(not(target_os = "macos"))]
        {
            eprintln!("GUI URL handler mode is only supported on macOS.");
            process::exit(1);
        }
    }

    match args[0].as_str() {
        "-h" | "--help" | "help" => print_help(),
        "browsers" => {
            #[cfg(target_os = "macos")]
            {
                for (name, bid) in macos::discover_browsers() {
                    println!("{name:<24} {bid}");
                }
            }
            #[cfg(not(target_os = "macos"))]
            eprintln!("Only supported on macOS.");
        }
        "init" => {
            let force = args.iter().any(|a| a == "--force" || a == "-f");
            let path = config::config_path();
            if path.exists() && !force {
                eprintln!(
                    "Config already exists at {} (use --force to overwrite)",
                    path.display()
                );
                process::exit(1);
            }
            if let Some(parent) = path.parent()
                && let Err(e) = fs::create_dir_all(parent)
            {
                eprintln!("Failed to create {}: {e}", parent.display());
                process::exit(1);
            }
            #[cfg(target_os = "macos")]
            let detected = macos::discover_browsers();
            #[cfg(not(target_os = "macos"))]
            let detected: Vec<(String, String)> = Vec::new();

            let content = config::sample_config(&detected);
            if let Err(e) = fs::write(&path, content) {
                eprintln!("Failed to write {}: {e}", path.display());
                process::exit(1);
            }
            println!("Wrote config to {}", path.display());
        }
        "test" => {
            if args.len() < 2 {
                eprintln!("Usage: linkmux test <url> [--source <bundle_id>] [--picker]");
                process::exit(1);
            }
            let raw_url = &args[1];
            let mut source_app: Option<String> = None;
            let mut force_picker = false;
            let mut i = 2;
            while i < args.len() {
                if args[i] == "--source" && i + 1 < args.len() {
                    source_app = Some(args[i + 1].clone());
                    i += 2;
                } else if args[i] == "--picker" {
                    force_picker = true;
                    i += 1;
                } else {
                    i += 1;
                }
            }
            let cfg = match config::load_config() {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("{e}");
                    process::exit(1);
                }
            };
            let res = router::route(&cfg, raw_url, source_app.as_deref(), force_picker);
            println!("url:      {}", res.url);
            println!("decision: {:?}", res.decision);
            if let Some(idx) = res.matched_rule_index {
                println!("rule:     #{idx}");
            } else {
                println!("rule:     (default)");
            }
        }
        "open" => {
            if args.len() < 2 {
                eprintln!("Usage: linkmux open <url> [--picker]");
                process::exit(1);
            }
            let raw_url = &args[1];
            let force_picker = args.iter().any(|a| a == "--picker");
            #[cfg(target_os = "macos")]
            {
                macos::run_cli_open(raw_url, force_picker);
            }
            #[cfg(not(target_os = "macos"))]
            {
                let _ = (raw_url, force_picker);
                eprintln!("Only supported on macOS.");
                process::exit(1);
            }
        }
        other => {
            eprintln!("Unknown command: {other}\n");
            print_help();
            process::exit(1);
        }
    }
}
