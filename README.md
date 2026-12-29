# id_vmem


## Use

```sh
vmem            # hello, world
vmem ada        # hello, ada
vmem --version
```

With Nix: `nix run github:Industrial/id_vmem`. With cargo: `cargo install id_vmem`.

## Development

```sh
devenv shell -- check       # fmt, clippy -D warnings, tests, cargo package
devenv shell -- check-nix   # alejandra, nix flake check
devenv shell -- coverage    # cargo llvm-cov, then id_vcov check against coverage.toml
devenv test                 # check and check-nix: the CI gate
```

## License

MIT
