use sysinfo::{System};
use colored::*;
use std::thread;
use std::time::Duration;

fn main() {
    let mut sys = System::new_all();

    // Initial refresh
    sys.refresh_cpu();
    sys.refresh_memory();

    // CPU needs a tiny gap to calculate load correctly
    thread::sleep(Duration::from_millis(200));
    sys.refresh_cpu();

    let cpu_usage = sys.global_cpu_info().cpu_usage();
    let total_mem = sys.total_memory() / 1024 / 1024;
    let used_mem = sys.used_memory() / 1024 / 1024;
    let mem_percent = (used_mem as f32 / total_mem as f32) * 100.0;

    println!("\n{}", "─── NAOKO SYSTEM CORE ───".bold().magenta());

    // Pretty CPU Bar
    print_bar("CPU Load", cpu_usage, "green");

    // Pretty RAM Bar
    print_bar("Memory", mem_percent, "blue");

    // Static Info (Using the associated functions that caused the error)
    println!("{:<12} : {}", "OS".white().bold(), System::name().unwrap_or_default().cyan());
    println!("{:<12} : {}", "Kernel".white().bold(), System::kernel_version().unwrap_or_default().yellow());
    println!("{:<12} : {} hours", "Uptime".white().bold(), System::uptime() / 3600);

    println!("{}\n", "─────────────────────────".bold().magenta());
}

fn print_bar(label: &str, percentage: f32, color: &str) {
    let filled_len = (percentage / 5.0) as usize;
    let bar = format!(
        "{}{}",
        "█".repeat(filled_len).color(color),
        "░".repeat(20 - filled_len).white().dimmed()
    );
    println!("{:<12} : [{}] {:.1}%", label.white().bold(), bar, percentage);
}