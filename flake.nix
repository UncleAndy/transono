{
  description = "Transono development environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs {
          inherit system;
        };

        isLinux = pkgs.stdenv.isLinux;

        # PipeWire, ALSA and glibc exist on Linux only: cpal pulls PipeWire in
        # through its pipewire feature, libspa-sys wants the PipeWire headers,
        # and bindgen wants glibc's. On Darwin the audio backend is CoreAudio,
        # a system framework, and none of the three exist there.
        linuxOnly = pkgs.lib.optionals isLinux;

        # Repairs the store permissions that root-owned build artefacts leave in
        # the working tree. It needs sudo and the host user names, so it stays a
        # Linux convenience: on Darwin the tree is owned by the user already.
        fixRights = pkgs.writeShellScriptBin "fixr" ''
          mkdir -p target
          sudo chown -R andy:hermes ./
          sudo chmod -R g+wX ./
        '';

        # pkg-config paths of the native libraries that the build scripts look
        # for. On Darwin only OpenSSL is needed: the audio stack is a system
        # framework there.
        pkgConfigPath = pkgs.lib.makeSearchPath "lib/pkgconfig" (
          if isLinux
          then [ pkgs.pipewire.dev pkgs.alsa-lib.dev ]
          else [ pkgs.openssl.dev ]
        );

      in {
        devShells.default = pkgs.mkShell {
          name = "transono-dev";

            shellHook = ''
              source ${./nix/prompt.sh}

              ${pkgs.lib.optionalString isLinux ''export BINDGEN_EXTRA_CLANG_ARGS="-isystem ${pkgs.glibc.dev}/include"''}

            mkdir -p .cargo
            cat <<EOF > .cargo/config.toml
[env]
PATH = { value = "${pkgs.lib.makeBinPath [ pkgs.pkg-config pkgs.clang pkgs.rustc pkgs.cargo ]}:\$PATH", relative = false }

PKG_CONFIG_PATH = { value = "${pkgConfigPath}", relative = false }

${pkgs.lib.optionalString isLinux ''BINDGEN_EXTRA_CLANG_ARGS = "-isystem ${pkgs.glibc.dev}/include"''}

LIBCLANG_PATH = "${pkgs.llvmPackages.libclang.lib}/lib"
EOF
'';

          nativeBuildInputs = with pkgs; linuxOnly [ fixRights ] ++ [
            pkg-config
            clang
            rustc
            cargo
            rustfmt
            clippy
            rust-analyzer
          ];

          buildInputs = with pkgs; linuxOnly [
            glibc.dev
            alsa-lib
            pipewire
          ] ++ [
            openssl
            llvmPackages.libclang
          ];

          LIBCLANG_PATH = "${pkgs.llvmPackages.libclang.lib}/lib";

          LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (linuxOnly [
            pkgs.alsa-lib
            pkgs.pipewire
          ] ++ [
            pkgs.openssl
          ]);
        };
      });
}
