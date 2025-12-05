#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::{Manager, GlobalShortcutManager};

use walkdir::WalkDir;

#[derive(Debug, Serialize, Deserialize, Clone)]
struct FileEntry {
    name: String,
    path: String,
    size: Option<u64>,
    modified: Option<u64>,
    #[serde(rename = "type")]
    entry_type: String, // "file" or "app"
    icon: Option<String>, // base64 encoded icon or icon path
}

#[tauri::command]
fn index_files() -> Vec<FileEntry> {
    let mut all_entries = Vec::new();
    
    // Index applications first
    let apps = index_applications();
    all_entries.extend(apps);
    
    // Then index files
    let home_dir = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    
    let search_paths = vec![
        home_dir.join("Desktop"),
        home_dir.join("Documents"),
        home_dir.join("Downloads"),
        home_dir.join("Pictures"),
        home_dir.join("Music"),
        home_dir.join("Videos"),
    ];

    let files: Vec<FileEntry> = search_paths
        .par_iter()
        .flat_map(|path| {
            WalkDir::new(path)
                .max_depth(4)
                .follow_links(false)
                .into_iter()
                .filter_map(|e| e.ok())
                .filter(|e| e.file_type().is_file())
                .filter_map(|entry| {
                    let path = entry.path();
                    let name = path.file_name()?.to_str()?.to_string();
                    let path_str = path.to_str()?.to_string();
                    
                    let metadata = fs::metadata(path).ok()?;
                    let size = Some(metadata.len());
                    let modified = metadata
                        .modified()
                        .ok()?
                        .duration_since(std::time::UNIX_EPOCH)
                        .ok()?
                        .as_secs();

                    Some(FileEntry {
                        name,
                        path: path_str,
                        size,
                        modified: Some(modified),
                        entry_type: "file".to_string(),
                        icon: None,
                    })
                })
                .collect::<Vec<_>>()
        })
        .collect();

    all_entries.extend(files);
    all_entries
}

fn index_applications() -> Vec<FileEntry> {
    let mut apps = Vec::new();
    
    #[cfg(target_os = "macos")]
    {
        // Index macOS applications
        let app_paths = vec![
            PathBuf::from("/Applications"),
            dirs::home_dir().unwrap_or_default().join("Applications"),
        ];
        
        for app_dir in app_paths {
            if let Ok(entries) = fs::read_dir(&app_dir) {
                for entry in entries.filter_map(|e| e.ok()) {
                    let path = entry.path();
                    if path.extension().and_then(|s| s.to_str()) == Some("app") {
                        if let Some(name) = path.file_stem().and_then(|s| s.to_str()) {
                            let path_str = path.to_str().unwrap_or("").to_string();
                            
                            // Get app icon path
                            let icon_path = path.join("Contents/Resources/AppIcon.icns");
                            let icon = if icon_path.exists() {
                                icon_path.to_str().map(|s| s.to_string())
                            } else {
                                None
                            };
                            
                            apps.push(FileEntry {
                                name: name.to_string(),
                                path: path_str,
                                size: None,
                                modified: None,
                                entry_type: "app".to_string(),
                                icon,
                            });
                        }
                    }
                }
            }
        }
    }
    
    #[cfg(target_os = "windows")]
    {
        // Index Windows applications
        let program_files = vec![
            PathBuf::from("C:\\Program Files"),
            PathBuf::from("C:\\Program Files (x86)"),
        ];
        
        for program_dir in program_files {
            if let Ok(entries) = fs::read_dir(&program_dir) {
                for entry in entries.filter_map(|e| e.ok()) {
                    let path = entry.path();
                    if path.is_dir() {
                        // Look for .exe files in the directory
                        if let Ok(exe_entries) = fs::read_dir(&path) {
                            for exe_entry in exe_entries.filter_map(|e| e.ok()) {
                                let exe_path = exe_entry.path();
                                if exe_path.extension().and_then(|s| s.to_str()) == Some("exe") {
                                    if let Some(name) = exe_path.file_stem().and_then(|s| s.to_str()) {
                                        apps.push(FileEntry {
                                            name: name.to_string(),
                                            path: exe_path.to_str().unwrap_or("").to_string(),
                                            size: None,
                                            modified: None,
                                            entry_type: "app".to_string(),
                                            icon: None,
                                        });
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    
    #[cfg(target_os = "linux")]
    {
        // Index Linux applications from .desktop files
        let app_paths = vec![
            PathBuf::from("/usr/share/applications"),
            dirs::home_dir().unwrap_or_default().join(".local/share/applications"),
        ];
        
        for app_dir in app_paths {
            if let Ok(entries) = fs::read_dir(&app_dir) {
                for entry in entries.filter_map(|e| e.ok()) {
                    let path = entry.path();
                    if path.extension().and_then(|s| s.to_str()) == Some("desktop") {
                        if let Some(name) = path.file_stem().and_then(|s| s.to_str()) {
                            apps.push(FileEntry {
                                name: name.to_string(),
                                path: path.to_str().unwrap_or("").to_string(),
                                size: None,
                                modified: None,
                                entry_type: "app".to_string(),
                                icon: None,
                            });
                        }
                    }
                }
            }
        }
    }
    
    apps
}

#[tauri::command]
async fn open_file(path: String, _entry_type: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        if _entry_type == "app" {
            std::process::Command::new(&path)
                .spawn()
                .map_err(|e| e.to_string())?;
        } else {
            std::process::Command::new("explorer")
                .arg(&path)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
    }
    
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    
    #[cfg(target_os = "linux")]
    {
        if _entry_type == "app" {
            std::process::Command::new("gtk-launch")
                .arg(&path)
                .spawn()
                .map_err(|e| e.to_string())?;
        } else {
            std::process::Command::new("xdg-open")
                .arg(&path)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
    }
    
    Ok(())
}

#[tauri::command]
async fn resize_window(window: tauri::Window, width: f64, height: f64) -> Result<(), String> {
    window
        .set_size(tauri::Size::Logical(tauri::LogicalSize { width, height }))
        .map_err(|e| e.to_string())?;
    
    Ok(())
}

#[tauri::command]
async fn position_window_top(window: tauri::Window) -> Result<(), String> {
    // Get the primary monitor
    let monitor = window
        .primary_monitor()
        .map_err(|e| e.to_string())?
        .ok_or("No primary monitor found")?;
    
    let monitor_size = monitor.size();
    let window_size = window.outer_size().map_err(|e| e.to_string())?;
    
    // Calculate position: center horizontally, 80px from top
    let x = (monitor_size.width as i32 - window_size.width as i32) / 2;
    let y = 400; // 400px from top of screen
    
    window
        .set_position(tauri::Position::Physical(tauri::PhysicalPosition { x, y }))
        .map_err(|e| e.to_string())?;
    
    Ok(())
}

fn main() {
    use tauri::{SystemTray, SystemTrayMenu, SystemTrayMenuItem, CustomMenuItem};
    
    // Create system tray menu
    let show = CustomMenuItem::new("show".to_string(), "Show Search");
    let quit = CustomMenuItem::new("quit".to_string(), "Quit");
    let tray_menu = SystemTrayMenu::new()
        .add_item(show)
        .add_native_item(SystemTrayMenuItem::Separator)
        .add_item(quit);
    
    let system_tray = SystemTray::new().with_menu(tray_menu);
    
    tauri::Builder::default()
        .system_tray(system_tray)
        .on_system_tray_event(|app, event| match event {
            tauri::SystemTrayEvent::MenuItemClick { id, .. } => {
                match id.as_str() {
                    "show" => {
                        let window = app.get_window("main").unwrap();
                        let _ = window.show();
                        let _ = window.set_focus();
                        let _ = window.emit("window-shown", ());
                    }
                    "quit" => {
                        std::process::exit(0);
                    }
                    _ => {}
                }
            }
            tauri::SystemTrayEvent::LeftClick { .. } => {
                let window = app.get_window("main").unwrap();
                if window.is_visible().unwrap_or(false) {
                    let _ = window.hide();
                } else {
                    let _ = window.show();
                    let _ = window.set_focus();
                    let _ = window.emit("window-shown", ());
                }
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            index_files,
            open_file,
            resize_window,
            position_window_top
        ])
        .setup(|app| {
            // Hide from dock on macOS - using Tauri's API instead of direct Cocoa calls
            #[cfg(target_os = "macos")]
            {
                app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            }
            
            let window = app.get_window("main").unwrap();
            
            // CRITICAL: Hide window immediately on startup before anything else
            let _ = window.hide();
            let _ = window.set_skip_taskbar(true);
            
            // Setup auto-launch
            setup_auto_launch(app);
            
            let window_clone = window.clone();
            
            // Register global shortcut: Cmd+Space (macOS) or Ctrl+Space (Windows/Linux)
            #[cfg(target_os = "macos")]
            let shortcut = "Command+Space";
            
            #[cfg(not(target_os = "macos"))]
            let shortcut = "Ctrl+Space";
            
            app.global_shortcut_manager()
                .register(shortcut, move || {
                    let window = window_clone.clone();
                    
                    if window.is_visible().unwrap_or(false) {
                        let _ = window.hide();
                    } else {
                        let _ = window.show();
                        let _ = window.set_focus();
                        let _ = window.emit("window-shown", ());
                    }
                })
                .expect("Failed to register global shortcut");
            
            // Handle focus loss - hide window when it loses focus
            let window_for_blur = window.clone();
            window.on_window_event(move |event| {
                if let tauri::WindowEvent::Focused(focused) = event {
                    if !focused {
                        let _ = window_for_blur.hide();
                    }
                }
            });
            
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn setup_auto_launch(_app: &tauri::App) {
    use auto_launch::AutoLaunchBuilder;
    
    let app_path = std::env::current_exe().unwrap_or_default();
    let app_name = "fastFinder";
    
    let auto = AutoLaunchBuilder::new()
        .set_app_name(app_name)
        .set_app_path(&app_path.to_string_lossy())
        .build();
    
    if let Ok(auto_launch) = auto {
        // Enable auto-launch if not already enabled
        if !auto_launch.is_enabled().unwrap_or(false) {
            let _ = auto_launch.enable();
        }
    }
}
