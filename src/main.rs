use std::process::{Command, exit};

const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const CYAN: &str = "\x1b[36m";
const YELLOW: &str = "\x1b[33m";

fn parse_stat(s: &str) -> u64 {
    s.parse().unwrap_or(0)
}

fn main() {
    let since = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "midnight".to_string());

    let output = Command::new("git")
        .args(["log", &format!("--since={since}"), "--pretty=tformat:%H", "--numstat"])
        .output()
        .expect("failed to run git — is git installed?");

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let msg = stderr.trim();
        if msg.contains("does not have any commits") || msg.contains("bad default revision") {
            eprintln!("no commits found (empty repository)");
        } else if msg.contains("not a git repository") {
            eprintln!("not a git repository");
        } else {
            eprintln!("git error: {msg}");
        }
        exit(1);
    }

    let stdout = String::from_utf8_lossy(&output.stdout);

    let mut commits: u64 = 0;
    let mut lines: u64 = 0;
    let mut files: u64 = 0;

    for line in stdout.lines() {
        let mut parts = line.splitn(3, '\t');
        match (parts.next(), parts.next(), parts.next()) {
            (Some(h), None, None) if !h.is_empty() => commits += 1,
            (Some(added), Some(removed), Some(_)) if added != "-" || removed != "-" => {
                lines += parse_stat(added) + parse_stat(removed);
                files += 1;
            }
            _ => {}
        }
    }

    let (avg_lines, avg_files) = if commits > 0 {
        (lines as f64 / commits as f64, files as f64 / commits as f64)
    } else {
        (0.0, 0.0)
    };

    println!("+----------------------+");
    println!("|   {BOLD}AMs git stat{RESET}       |");
    println!("|   since: {since:<12}|");
    println!("+----------------------+");
    println!("| Commits:    {BOLD}{CYAN}{commits:<8}{RESET} |");
    println!("| Lines:      {BOLD}{CYAN}{lines:<8}{RESET} |");
    println!("| Files:      {BOLD}{CYAN}{files:<8}{RESET} |");
    println!("| Avg Lines:  {BOLD}{YELLOW}{avg_lines:<7.1} {RESET} |");
    println!("| Avg Files:  {BOLD}{YELLOW}{avg_files:<7.1} {RESET} |");
    println!("+----------------------+");
}
