{pkgs ? import <nixpkgs> {}}:
pkgs.mkShell {
  buildInputs = with pkgs; [
    rustup
    python3
    podman
  ];
  shellHook = ''
    rustup default stable
    rustup component add rust-src rustfmt clippy
    rustup target add x86_64-unknown-linux-gnu

    git config set core.hooksPath githooks
  '';
}
