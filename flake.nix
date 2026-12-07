{
  description = "nyancat-on-DE10lite simulation environment (Icarus Verilog + waveform viewers)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs =
    { self, nixpkgs }:
    let
      # Quartus does not run on macOS, but simulation does.
      # This shell only covers simulation, so it supports Linux and macOS.
      # Intel Macs (x86_64-darwin) are left out: nixpkgs 26.11 dropped them.
      # On an Intel Mac, install Icarus Verilog with Homebrew instead.
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          packages = [
            pkgs.iverilog # compile and run testbenches (the whole group must use the same version)
            pkgs.gtkwave # waveform viewer
            pkgs.surfer # waveform viewer, alternative to GTKWave
            pkgs.verilator # optional: `verilator --lint-only` for extra warnings
            pkgs.just # task runner: `just sim tb_xxx`, `just lint`, see ./justfile
            (pkgs.python3.withPackages (ps: [
              ps.pillow # read GIF frames for the GIF -> .hex tool
            ]))
          ];

          shellHook = ''
            echo "iverilog: $(iverilog -V 2>&1 | head -n 1)"
          '';
        };
      });
    };
}
