import profile from "../../crates/katana-mathjax-rust-facts/owner-inputs.json" with { type: "json" };

export const mathjaxRustFactsSources = Object.freeze({
  logicalToPhysical: Object.freeze(Object.fromEntries([
    ...profile.rustInputs,
    ...profile.opaqueInputs,
  ].map(({ logical, path }) => [logical, path]))),
});

export const mathjaxRustFactsHostProfile = {
  packageName: "katana-mathjax-rust-facts",
  manifestPath: "crates/katana-mathjax-rust-facts/Cargo.toml",
  authorityFiles: [
    "Cargo.lock",
    "Cargo.toml",
    "crates/katana-mathjax-rust-facts/Cargo.toml",
    "crates/katana-mathjax-rust-facts/owner-inputs.json",
    "scripts/mathjax/owner-profile.ts",
  ],
  pythonSourceDirectories: ["scripts/mathjax"],
} as const;

export const mathjaxRustFactsModes = Object.freeze({
  static: Object.freeze({ argv: [] as const }),
  mermaidClassicScripts: Object.freeze({ argv: ["--mermaid-classic-scripts"] as const }),
  nativeWidthHash: Object.freeze({ argv: ["--native-width-hash"] as const }),
  machoNoso: Object.freeze({ argv: ["--macho-noso"] as const }),
});
