{
  description = "Aegis Language Compiler";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs = { self, nixpkgs }: let
    system = "x86_64-linux";
    pkgs = nixpkgs.legacyPackages.${system};
  in {
    devShells.${system}.default = pkgs.mkShell {
      buildInputs = with pkgs; [
        cargo
        rustc
        rustfmt
        rust-analyzer 
        llvmPackages_latest.llvm
        clang
      ];

      shellHook = ''
        export PS1="[aegis-env] \w $ "
      '';
    };
  };
}
