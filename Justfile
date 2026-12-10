# Keep the owner recipe self-contained when invoked from the candidate root.
REPO_ROOT := justfile_directory()
NATIVE_JUST_EXECUTABLE := just_executable()
CARGO := env_var_or_default("CARGO", "cargo")
CARGO_BUILD := env_var_or_default("CARGO_BUILD", CARGO)

# Verify the finite MathJax Rust consumer route with the pinned syn AST parser.
mathjax-consumer-facts root=REPO_ROOT:
    @CARGO_TARGET_DIR={{quote(root + "/target")}} bun {{quote(root + "/scripts/runtime-bundles/runtime-rust-facts-host.ts")}} run {{quote(root)}} mathjax {{quote(root)}}

rust-facts-host-build root=REPO_ROOT:
    @CARGO_TARGET_DIR={{quote(root + "/target")}} {{CARGO_BUILD}} build --locked -p katana-mathjax-rust-facts --bin mathjax_consumer_facts

rust-facts-host-metadata root=REPO_ROOT:
    @CARGO_TARGET_DIR={{quote(root + "/target")}} {{CARGO}} metadata --locked --format-version 1

rust-facts-host-prebuild:
    @CARGO_TARGET_DIR={{quote(REPO_ROOT + "/target")}} {{CARGO}} metadata --locked --format-version 1 | bun scripts/mathjax/rust-facts-owner-sources.ts {{quote(REPO_ROOT)}}
    bun scripts/runtime-bundles/runtime-rust-facts-host.ts prepare {{quote(REPO_ROOT)}}

# Verify the pinned MathJax import and tool inputs before producing evidence.
mathjax-import-pin-preflight:
    NODE_ENV=test bun scripts/runtime-bundles/runtime-mathjax-audit-evidence.ts preflight

mathjax-owned-evidence:
    NODE_ENV=test bun scripts/runtime-bundles/runtime-mathjax-audit-evidence.ts

mathjax-owned-evidence-verify:
    NODE_ENV=test bun scripts/runtime-bundles/runtime-mathjax-audit-evidence.ts verify

mathjax-owned-evidence-check: mathjax-owned-evidence
    NODE_ENV=test bun test --path-ignore-patterns 'tmp/**' ./scripts/runtime-bundles/runtime-unused-mathjax_test.ts ./scripts/runtime-bundles/runtime-mathjax-audit-evidence_test.ts
    just mathjax-owned-evidence-verify
