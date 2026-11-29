# rs-keybinds

A lightweight GTK4 layer-shell keybindings cheatsheet modal for Wayland compositors, built with [Relm4](https://relm4.org/) and `gtk4-layer-shell`.

## Features

- **Wayland Layer-Shell Overlay**: Renders centered on `Layer::Overlay` with exclusive keyboard focus (`rs-keybinds` layer-shell namespace).
- **Toggle Support**: Running `rs-keybinds` while an instance is already open closes the running instance (tracked via `$XDG_RUNTIME_DIR/rs-keybinds.pid`), making it easy to bind to a single compositor shortcut.
- **Fast Filtering**: Filter bindings by sidebar category or search across keys, descriptions, categories, and subcategories.
- **Quick Dismiss**: Press `Esc`, click the close button, or click outside the modal card to close.
- **Zero-Config Defaults + User Overrides**: Default keybindings (`default-config.toml`) and styles (`style.css`) are embedded in the binary at compile time, and can be overridden in `~/.config/rs-keybinds/`.

## Installation

### NixOS / Nix Flakes

Run directly without installing:

```sh
nix run github:annmaro/rs-keybinds
```

Or clone and build / open a development shell:

```sh
nix build
nix develop
```

To install via your system flake:

1. Add `rs-keybinds` to your `flake.nix` inputs (and pass `inputs` via `specialArgs` / `extraSpecialArgs`):

   ```nix
   inputs.rs-keybinds = {
     url = "github:annmaro/rs-keybinds";
     inputs.nixpkgs.follows = "nixpkgs";
   };
   ```

2. Add the package in your NixOS module (`configuration.nix`):

   ```nix
   environment.systemPackages = [
     inputs.rs-keybinds.packages.${pkgs.stdenv.hostPlatform.system}.default
   ];
   ```

3. Or in your Home Manager module (`home.nix`):

   ```nix
   home.packages = [
     inputs.rs-keybinds.packages.${pkgs.stdenv.hostPlatform.system}.default
   ];
   ```

### Cargo

Because `rs-keybinds` links against `gtk4` and `gtk4-layer-shell`, install the system development headers and `pkg-config` first:

- **Ubuntu / Debian**:
  ```sh
  sudo apt install libgtk-4-dev libgtk4-layer-shell-dev pkg-config
  ```
- **Arch Linux**:
  ```sh
  sudo pacman -S gtk4 gtk4-layer-shell
  ```
- **Fedora**:
  ```sh
  sudo dnf install gtk4-devel gtk4-layer-shell-devel pkgconfig
  ```

Then install from crates.io:

```sh
cargo install rs-keybinds
```

Or install the latest commit directly from GitHub:

```sh
cargo install --git https://github.com/annmaro/rs-keybinds
```

### Arch Linux (`PKGBUILD`)

A `PKGBUILD` is included in the repository:

```sh
makepkg -si
```

## Configuration

`rs-keybinds` looks for user files in `$XDG_CONFIG_HOME/rs-keybinds/` (falling back to `~/.config/rs-keybinds/`):

- `config.toml` — Custom categories and keybindings. If omitted (or invalid), the built-in `default-config.toml` is used.
- `colors.css` — Optional stylesheet loaded after the built-in CSS to override palette colors.
- `style.css` — Optional user stylesheet loaded at user priority (`STYLE_PROVIDER_PRIORITY_USER`) for full styling overrides.

> [!NOTE]
> The default configuration and UI header/search icons use Nerd Font glyphs. Make sure a Nerd Font is available in your GTK/system font configuration.

### Example `config.toml`

```toml
[[categories]]
id = "All"
name = "All Binds"
icon = "󰄲"

[[categories]]
id = "Launch"
name = "Launch"
icon = "󱓞"

[[binds]]
key = "Mod + Return"
desc = "Open terminal"
cat = "Launch"
subcat = "Terminal"
```

If `[[categories]]` is omitted, categories are generated automatically from the `cat` fields in `[[binds]]`, and an `"All"` category is always included.

## License

MIT
