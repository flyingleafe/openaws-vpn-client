use openaws_vpn_client::cmd::{connect_ovpn, kill_openvpn_with, run_ovpn, ProcessInfo};
use openaws_vpn_client::config::{Config, Pwd};
use openaws_vpn_client::dns::resolve_remote;
use openaws_vpn_client::local_config::LocalConfig;
use openaws_vpn_client::logger::StdoutLogger;
use openaws_vpn_client::saml_server::start_saml_receiver;
use std::path::PathBuf;
use std::process;
use std::sync::Arc;
use tokio::sync::Mutex as TokioMutex;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <path-to-.ovpn-file>", args[0]);
        process::exit(1);
    }

    let ovpn_path = PathBuf::from(&args[1]);
    if !ovpn_path.exists() {
        eprintln!("File not found: {}", ovpn_path.display());
        process::exit(1);
    }

    let log: Arc<dyn openaws_vpn_client::logger::Logger> = Arc::new(StdoutLogger);
    let runtime = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap(),
    );

    // Kill stale OpenVPN from previous run
    if let Some(pid) = LocalConfig::read_last_pid() {
        log.append(&format!("Found stale OpenVPN process (pid {}), killing...", pid));
        kill_openvpn_with(pid, true);
    }

    // Parse config
    let config = Config::new();
    config.save_config(&ovpn_path);
    LocalConfig::save_last_file(&ovpn_path);

    let remote = config
        .remote
        .lock()
        .unwrap()
        .clone()
        .expect("Failed to extract remote from .ovpn file");
    let config_path = config
        .config
        .lock()
        .unwrap()
        .clone()
        .expect("Failed to save cleaned config");

    // DNS resolution
    log.append(&format!("Resolving {}...", &remote.0));
    let addresses = resolve_remote(&remote.0, &*log, &runtime);
    if addresses.is_empty() {
        eprintln!("Failed to resolve any addresses for {}", remote.0);
        process::exit(1);
    }
    let addr = addresses[0].to_string();
    let port = remote.1;

    // Phase 1: Get SAML URL
    log.append("Phase 1: Starting OpenVPN to get SAML authentication URL...");
    let saml_info = runtime.block_on(run_ovpn(log.clone(), config_path.clone(), addr.clone(), port));

    // Open browser + print URL for headless use
    eprintln!("\n=== SAML Authentication ===");
    eprintln!("Opening browser for authentication...");
    eprintln!("If the browser doesn't open, visit this URL manually:");
    eprintln!("{}", &saml_info.url);
    eprintln!("===========================\n");
    let _ = open::that(&saml_info.url);

    // Start SAML server and wait for callback
    log.append("Waiting for SAML authentication callback on port 35001...");
    let pwd: Arc<TokioMutex<Option<Pwd>>> = Arc::new(TokioMutex::new(Some(Pwd {
        pwd: saml_info.pwd,
    })));
    let rx = start_saml_receiver(&runtime, pwd);
    let saml_data = rx.recv().expect("Failed to receive SAML response");
    log.append(&format!("SAML Data: {:?}...", &saml_data.data[..6]));

    // Phase 2: Connect with SAML credentials
    log.append("Phase 2: Connecting with SAML credentials...");
    let process_info = Arc::new(ProcessInfo::new());

    // Set up Ctrl+C handler
    {
        let process_info = process_info.clone();
        ctrlc::set_handler(move || {
            eprintln!("\nDisconnecting...");
            let pid = process_info.pid.lock().unwrap();
            if let Some(pid) = *pid {
                kill_openvpn_with(pid, true);
            }
            LocalConfig::save_last_pid(None);
            process::exit(0);
        })
        .expect("Failed to set Ctrl+C handler");
    }

    let exit_code = runtime.block_on(connect_ovpn(
        log.clone(),
        config_path,
        addr,
        port,
        saml_data,
        process_info,
        true,
    ));

    log.append(&format!("OpenVPN exited with code: {}", exit_code));
    LocalConfig::save_last_pid(None);
    process::exit(exit_code);
}
