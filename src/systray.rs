use anyhow::Result;
use std::sync::mpsc;
use tracing::info;

#[cfg(windows)]
pub fn run_systray() -> Result<()> {
    use tray_item::{IconSource, TrayItem};
    
    std::thread::spawn(|| {
        let mut tray = TrayItem::new(
            "Indexa",
            IconSource::Resource("icon"),
        ).unwrap_or_else(|_| {
            // Fallback if icon resource not found
            TrayItem::new("Indexa", IconSource::Data {
                data: include_bytes!("../assets/icon.ico").to_vec(),
                width: 64,
                height: 64,
            }).expect("Failed to create tray item")
        });

        tray.add_label("Indexa Daemon").ok();
        
        let (tx, rx) = mpsc::channel();
        
        tray.add_menu_item("Open Config", {
            let tx = tx.clone();
            move || {
                info!("Opening config...");
                // Open config file with default editor
                if let Err(e) = open_config() {
                    eprintln!("Failed to open config: {}", e);
                }
                tx.send(()).ok();
            }
        }).ok();

        tray.inner_mut().add_separator().ok();

        tray.add_menu_item("Quit", {
            move || {
                info!("Exiting from systray...");
                std::process::exit(0);
            }
        }).ok();

        // Keep the thread alive
        loop {
            match rx.recv() {
                Ok(_) => {}
                Err(_) => break,
            }
        }
    });

    Ok(())
}

#[cfg(windows)]
fn open_config() -> Result<()> {
    use std::process::Command;
    
    Command::new("notepad.exe")
        .arg("config.json")
        .spawn()?;
    
    Ok(())
}

#[cfg(not(windows))]
pub fn run_systray() -> Result<()> {
    // No-op on non-Windows platforms
    Ok(())
}
