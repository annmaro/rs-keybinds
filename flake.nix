{
  description = "A lightweight GTK4 layer-shell keybindings cheatsheet modal";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
      in
      {
        packages.default = pkgs.rustPlatform.buildRustPackage {
          pname = "rs-keybinds";
          version = "0.1.0";
          src = ./.;

          cargoLock = {
            lockFile = ./Cargo.lock;
          };

          nativeBuildInputs = with pkgs; [
            pkg-config
            wrapGAppsHook4
          ];

          buildInputs = with pkgs; [
            gtk4
            gtk4-layer-shell
          ];

          postInstall = ''
            install -Dm644 rs-keybinds.desktop $out/share/applications/rs-keybinds.desktop
          '';

          meta = with pkgs.lib; {
            description = "Keybindings cheatsheet overlay built with Relm4 and gtk4-layer-shell";
            homepage = "https://github.com/annmaro/rs-keybinds";
            license = licenses.mit;
            platforms = platforms.linux;
            mainProgram = "rs-keybinds";
          };
        };

        apps.default = {
          type = "app";
          program = "${self.packages.${system}.default}/bin/rs-keybinds";
        };

        devShells.default = pkgs.mkShell {
          nativeBuildInputs = with pkgs; [
            pkg-config
            wrapGAppsHook4
            rustc
            cargo
            clippy
            rustfmt
          ];
          buildInputs = with pkgs; [
            gtk4
            gtk4-layer-shell
          ];
        };
      });
}
