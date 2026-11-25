{
  description = "Entorno para aprender Rust";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
    in {
      devShells.${system}.default = pkgs.mkShell {
        packages = with pkgs; [
          cargo          # gestor de proyectos y dependencias
          rustc          # compilador
          rust-analyzer  # autocompletado y errores en el editor
          clippy         # linter: cargo clippy
          rustfmt        # formateador: cargo fmt
          rustlings      # ejercicios guiados
        ];

        # rust-analyzer necesita las fuentes de la librería estándar
        RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";

        # Caché de cargo dentro de la carpeta: al borrarla no queda nada en ~/.cargo
        shellHook = ''
          export CARGO_HOME="$PWD/.cargo"
          echo "🦀 $(rustc --version)"
        '';
      };
    };
}
