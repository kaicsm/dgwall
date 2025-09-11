# DGWall - Dynamic GNOME Wallpapers

DGWall automatically changes your GNOME desktop wallpaper and, optionally, your system theme based on the time of day.

## Features

- Optionally switches between light/dark themes based on the time of day
- Changes wallpapers to match the current period
- Uses system notifications to report any issues
- Runs automatically via systemd timer

## Installation

1. Build the project:

```sh
cargo build --release
```

2. Create the wallpapers directory:

```sh
mkdir -p ~/.config/dgwall/wallpapers
```

3. Add your wallpapers to `~/.config/dgwall/wallpapers` with the following names:

- `morning.[jpg|png]` - Used from 6:00 to 11:59
- `afternoon.[jpg|png]` - Used from 12:00 to 17:59
- `night.[jpg|png]` - Used from 18:00 to 23:59
- `dawn.[jpg|png]` - Used from 0:00 to 5:59

4. Install the systemd service and timer:

```sh
sudo mkdir -p /opt/dgwall/bin
sudo cp target/release/dgwall /opt/dgwall/bin/

mkdir -p ~/.config/systemd/user
cp dgwall.service ~/.config/systemd/user/
cp dgwall.timer ~/.config/systemd/user/

sudo systemctl daemon-reload
sudo systemctl enable --now dgwall.timer
```

## Configuration

To enable the theme switcher, create the config file at `~/.config/dgwall/config.toml` with the following content:

```toml
auto_theme = true
```

## Requirements

- GNOME 42 or later
- systemd for scheduling
- Rust with Cargo for building
