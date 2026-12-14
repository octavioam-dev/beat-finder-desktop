# Contributing to BeatFinder

Thanks for your interest in contributing to BeatFinder! Whether you are fixing a bug, improving UI ergonomics, or adding audio workflow features, pull requests and issues are welcome.

## Getting Started

1. **Fork & clone** the repository.
2. **Create a feature branch** from `main` (e.g., `git checkout -b fix/waveform-zoom`).
3. **Keep changes focused.** If you plan to introduce a large architectural change or new dependency, open an issue first to discuss the approach.

## Code Quality Checks

Before opening a pull request, make sure your changes pass standard Rust checks:

```bash
cargo fmt --check
cargo clippy --all-targets
cargo test
```
# Licensing & Contributor Grant

BeatFinder is licensed under the Functional Source License, Version 1.1, MIT Future License (FSL-1.1-MIT).

By submitting a pull request, patch, or other contribution to this repository, you agree that:

1. You have the right to submit the contribution (it is your original work, or you have permission from the copyright holder).

2. Public License: Your contribution is licensed to the public under the project's FSL-1.1-MIT license.

3. Maintainer Commercial Grant: You grant the BeatFinder project maintainer (Octavio Aguayo Mancha) a perpetual, worldwide, non-exclusive, irrevocable, royalty-free license to use, reproduce, modify, sublicense, distribute, and commercialize your contribution—including in proprietary products or paid hosted services—without restriction.