use chrono::{Local, Timelike};
use notify_rust::Notification;
use serde::Deserialize;
use std::{env, fs, path::Path, process::Command};

const CONFIG_PATH: &str = ".config/dgwall/config.toml";
const WALLPAPERS_PATH: &str = ".config/dgwall/wallpapers";

#[derive(Deserialize, Debug)]
struct Config {
    auto_theme: bool,
}

#[derive(PartialEq, Debug)]
enum SystemTheme {
    Dark,
    Light,
}

#[derive(Debug)]
enum DayTime {
    Morning,
    Afternoon,
    Night,
    Dawn,
}

impl DayTime {
    fn from_hour(hour: u32) -> Self {
        match hour {
            6..=11 => Self::Morning,
            12..=17 => Self::Afternoon,
            18..=23 => Self::Night,
            _ => Self::Dawn,
        }
    }
}

fn get_system_theme() -> Result<SystemTheme, String> {
    let output = match Command::new("gsettings")
        .arg("get")
        .arg("org.gnome.desktop.interface")
        .arg("color-scheme")
        .output()
    {
        Ok(output) => output,
        Err(e) => return Err(format!("Failed to execute gsettings: {}", e)),
    };

    if output.status.success() {
        let current_scheme = String::from_utf8_lossy(&output.stdout);
        if current_scheme.contains("prefer-dark") {
            return Ok(SystemTheme::Dark);
        } else {
            return Ok(SystemTheme::Light);
        }
    }

    let error_message = String::from_utf8_lossy(&output.stderr);
    Err(format!("Could not get system theme: {}", error_message))
}

fn set_system_theme(system_theme: &SystemTheme) {
    let theme_str = match system_theme {
        SystemTheme::Dark => "prefer-dark",
        SystemTheme::Light => "prefer-light",
    };

    if let Err(e) = Command::new("gsettings")
        .arg("set")
        .arg("org.gnome.desktop.interface")
        .arg("color-scheme")
        .arg(theme_str)
        .status()
    {
        let message = format!("Failed to set theme to {}: {}", theme_str, e);
        let _ = Notification::new().summary("DGWall").body(&message).show();
    }
}

fn find_wallpaper(base_path: &Path, name: &str) -> Option<String> {
    let exts = ["jpg", "JPG", "png", "PNG", "jpeg", "JPEG"];
    for ext in &exts {
        let path = base_path.join(format!("{}.{}", name, ext));
        if path.exists() {
            return Some(path.to_string_lossy().to_string());
        }
    }
    None
}

fn auto_theme(day_time: &DayTime, current_theme: &mut SystemTheme) {
    match day_time {
        DayTime::Morning | DayTime::Afternoon if *current_theme == SystemTheme::Dark => {
            set_system_theme(&SystemTheme::Light);
            *current_theme = SystemTheme::Light;
        }
        DayTime::Night | DayTime::Dawn if *current_theme == SystemTheme::Light => {
            set_system_theme(&SystemTheme::Dark);
            *current_theme = SystemTheme::Dark;
        }
        _ => {}
    }
}

fn main() {
    let home_dir = env::var("HOME").expect("Could not find HOME directory");
    let wallpapers_path = Path::new(&home_dir).join(WALLPAPERS_PATH);

    let config: Result<Config, String> =
        match fs::read_to_string(Path::new(&home_dir).join(CONFIG_PATH)) {
            Ok(content) => match toml::from_str(&content) {
                Ok(config) => Ok(config),
                Err(e) => Err(e.to_string()),
            },
            Err(e) => Err(e.to_string()),
        };

    let hour = Local::now().hour();
    let day_time = DayTime::from_hour(hour);

    let mut current_theme: SystemTheme = match get_system_theme() {
        Ok(theme) => theme,
        Err(e) => {
            let _ = Notification::new().summary("DGWall").body(&e).show();
            SystemTheme::Dark
        }
    };

    if let Ok(config) = config {
        if config.auto_theme {
            auto_theme(&day_time, &mut current_theme);
        }
    }

    let image_name = match day_time {
        DayTime::Morning => "morning",
        DayTime::Afternoon => "afternoon",
        DayTime::Night => "night",
        DayTime::Dawn => "dawn",
    };

    if let Some(path) = find_wallpaper(&wallpapers_path, image_name) {
        let picture_uri_arg = match current_theme {
            SystemTheme::Dark => "picture-uri-dark",
            SystemTheme::Light => "picture-uri",
        };

        if let Err(e) = Command::new("gsettings")
            .arg("set")
            .arg("org.gnome.desktop.background")
            .arg(picture_uri_arg)
            .arg(format!("file://{}", path))
            .status()
        {
            let message = format!("Could not set wallpaper: {}", e);
            let _ = Notification::new().summary("DGWall").body(&message).show();
        }
    } else {
        let message = format!("Wallpaper image not found: {}", image_name);
        let _ = Notification::new().summary("DGWall").body(&message).show();
    }
}
