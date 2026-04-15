//! farvisec-bt - Bluetooth Security Scanner
//! 
//! A comprehensive Bluetooth security scanning tool that discovers devices,
//! gathers information, and checks for vulnerabilities.

mod bluetooth;
mod vulnerability;
mod reporting;

use clap::{Arg, Command};
use log::{error, info, warn};
use std::path::Path;

fn main() {
    env_logger::init();

    let matches = Command::new("farvisec-bt")
        .version("0.1.0")
        .about("Bluetooth security scanner")
        .arg(
            Arg::new("scan")
                .short('s')
                .long("scan")
                .help("Perform a Bluetooth device scan")
                .action(clap::ArgAction::SetTrue)
        )
        .arg(
            Arg::new("continuous")
                .short('c')
                .long("continuous")
                .help("Run in continuous scanning mode")
                .action(clap::ArgAction::SetTrue)
        )
        .arg(
            Arg::new("interval")
                .short('i')
                .long("interval")
                .value_name("SECONDS")
                .help("Scan interval in seconds for continuous mode")
                .default_value("60")
        )
        .arg(
            Arg::new("output")
                .short('o')
                .long("output")
                .value_name("FORMAT")
                .help("Output format: json, csv, html")
                .default_value("json")
        )
        .get_matches();

    let db_path = "vulnerabilities.db";
    let vuln_db = vulnerability::VulnerabilityDatabase::new(db_path).unwrap();
    let scanner = bluetooth::Scanner::new(vuln_db);
    let report_manager = reporting::ReportManager::new();

    if matches.get_flag("scan") {
        info!("Starting Bluetooth device scan...");
        let devices = scanner.scan_devices().expect("Failed to scan devices");
        info!("Scan completed. Found {} devices", devices.len());
        
        let mut vulnerabilities = HashMap::new();
        for device in &devices {
            let device_vulns = scanner.scan_device(device);
            if !device_vulns.is_empty() {
                vulnerabilities.insert(device.mac_address.clone(), device_vulns);
            }
        }
        
        let report = ScanReport {
            timestamp: chrono::Utc::now().to_rfc3339(),
            discovered_devices: devices,
            vulnerabilities,
        };
        
        let reports = report_manager.generate_reports(&report).expect("Failed to generate reports");
        
        match reports.get(matches.get_one::<String>("output").unwrap()) {
            Some(report_content) => {
                println!("{}", report_content);
            }
            None => {
                error!("Unsupported output format");
            }
        }
    }
    
    if matches.get_flag("continuous") {
        info!("Starting continuous scanning mode...");
        let interval = matches.get_one::<String>("interval")
            .unwrap()
            .parse::<u64>()
            .expect("Invalid interval value");
        
        loop {
            let devices = scanner.scan_devices().expect("Failed to scan devices");
            info!("Scan completed. Found {} devices", devices.len());
            
            // Process devices and generate reports
            
            std::thread::sleep(std::time::Duration::from_secs(interval));
        }
    }
}

// TODO: Add proper error handling
// TODO: Implement continuous scanning logic
// TODO: Add alerting system
// TODO: Implement web interface (optional)
// TODO: Add comprehensive logging
