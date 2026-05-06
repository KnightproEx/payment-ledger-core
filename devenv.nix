{
  pkgs,
  lib,
  config,
  inputs,
  ...
}: {
  # env = {
  # };

  packages = [
    pkgs.cargo-sort
    # pkgs.buf
  ];

  scripts = {
    dc = {
      exec = "docker-compose -f docker/compose.yaml --profile infra --profile service \"$@\"";
      description = "Build and start project";
    };

    dc-service = {
      exec = "docker-compose -f docker/compose.yaml --profile service \"$@\"";
      description = "Build and start project";
    };

    dc-infra = {
      exec = "docker-compose -f docker/compose.yaml --profile infra \"$@\"";
      description = "Build and start project";
    };

    dc-init = {
      exec = "docker-compose -f docker/compose.yaml --profile init \"$@\"";
      description = "Build and start project";
    };

    tb = {
      exec = "tigerbeetle repl --addresses=0.0.0.0:3000 --cluster=0";
      description = "Enter tigerbeetle repl";
    };

    db = {
      exec = "docker exec -it db psql -U user \"$@\"";
      description = "Enter db";
    };
  };

  enterShell = ''
    git --version
    rustc --version
    cargo --version
    cargo build
  '';

  languages = {
    rust = {
      enable = true;
      toolchainFile = ./rust-toolchain.toml;
    };

    javascript = {
      enable = true;
      directory = "./frontned";
      bun = {
        enable = true;
        install.enable = true;
      };
    };
  };

  git-hooks.package = pkgs.prek;
  git-hooks.hooks = {
    # Rust
    # cargo-check.enable = true;
    cargo-sort.enable = true;
    rustfmt.enable = true;
    clippy.enable = true;

    # Nix
    alejandra.enable = true;

    # Dockerfile
    # hadolint.enable = true;

    # Protobuf
    # buf = {
    #   enable = true;
    #   entry = "buf format . && buf lint .";
    #   files = "api/*/*/.*\\.proto$";
    # };
  };
}
