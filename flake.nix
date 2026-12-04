{
  description = "Development environment for mcapi";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    { nixpkgs, rust-overlay, ... }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];
      forEachSystem = nixpkgs.lib.genAttrs systems;
    in
    {
      devShells = forEachSystem (
        system:
        let
          pkgs = import nixpkgs {
            inherit system;
            overlays = [ rust-overlay.overlays.default ];
          };

          mkDevShell =
            toolchain:
            pkgs.mkShell {
              packages = [
                toolchain
                pkgs.cargo-deny
              ];

              # pkg-config + openssl: `tls-native` / `tls-native-vendored` features
              # cmake + cc (from stdenv): aws-lc-sys build (`tls-aws-lc`, the default)
              nativeBuildInputs = [ pkgs.pkg-config ];
              buildInputs = [
                pkgs.openssl
                pkgs.cmake
              ];

              env.RUST_SRC_PATH = "${toolchain}/lib/rustlib/src/rust/library";

              shellHook = ''
                echo "mcapi dev shell: $(rustc --version), $(cargo --version)"
              '';
            };

          stable = pkgs.rust-bin.stable.latest.default.override {
            extensions = [
              "rust-src"
              "rustfmt"
              "clippy"
              "rust-analyzer"
            ];
          };

          msrv = pkgs.rust-bin.stable."1.88.0".default.override {
            extensions = [
              "rustfmt"
              "clippy"
            ];
          };
        in
        {
          default = mkDevShell stable;
          msrv = mkDevShell msrv;
        }
      );
    };
}
