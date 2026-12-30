{
  pkgs,
  lib,
  system,
}:
pkgs.mkShell {
  packages = with pkgs; [
    mdbook
    python3
  ];
}
