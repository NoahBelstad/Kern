# Contributing to Kern

Thank you for your interest in contributing to **Kern**. As an early-stage project, we welcome contributions that maintain a clean, readable, and approachable codebase. Please review this guide to understand what we are currently looking for, as well as our branching strategy, testing standards, and pull request process.

## Before You Contribute

### Proposing New Features

If you would like to add a new feature, **please open an issue first** to discuss whether the feature aligns with the project's direction before starting work. Issues are **not** required for small fixes, typos, or minor improvements.

### Early-Stage Development Expectations

Because Kern is still in extremely early development, most core architecture and features are planned to be implemented by the maintainers. As a result, feature proposals or issues may be declined for now—even if they are good ideas—and potentially revisited or implemented at a later stage.

Until we have a stable engine ready for broader feature work, we strongly recommend focusing contributions on smaller, high-impact areas such as:

* **Bug fixes**
* **UI updates**
* **Documentation improvements**
* **Missing unit tests**

## Branching Workflow

Kern uses a two-branch model to separate active development from production releases:

* **`main`**: The production branch. Changes are merged here only when ready for a release.
* **`dev`**: The primary development branch. This branch must remain in a runnable state at all times.

All contributions should originate from a feature branch created off `dev` in your personal fork and be submitted via pull request back to the upstream `dev` branch.

### Getting Started

1. **Fork the repository**: Navigate to [NoahBelstad/Kern](https://github.com/NoahBelstad/Kern) on GitHub and click the **Fork** button to create a copy under your account.

2. **Clone your fork and configure upstream**: Replace `<YOUR-USERNAME>` with your GitHub username.

   ```bash
   git clone https://github.com/YOUR-USERNAME/Kern.git
   cd Kern
   git remote add upstream https://github.com/NoahBelstad/Kern.git
   git fetch upstream
   ```

3. **Create a feature branch**: Branch off `upstream/dev` using a descriptive name.

   ```bash
   git switch -c feat/short-description upstream/dev
   ```

4. **Push your changes**: Once your work is committed, push the branch to your fork.

   ```bash
   git push -u origin feat/short-description
   ```

Keep each branch focused on a single task or fix, and always target `dev`—not `main`—when opening a pull request. Maintainers will handle merging `dev` into `main` for releases.

## Testing and Verification

Before submitting a pull request, run the following checks from the repository root to match our CI pipeline:

```bash
cargo fmt --check
cargo check --all-targets
cargo test
```

### Testing Guidelines

* **Unit Tests**: Add or update focused unit tests whenever you modify behavior. Tests should cover the primary change, relevant success and failure paths, and important boundary conditions.
* **Placement**: Place unit tests alongside the implementation using the existing `#[cfg(test)] mod tests` pattern.
* **Isolation**: Keep tests deterministic and isolated. Where possible, verify logic without requiring a graphics window or user interaction.
* **Manual Verification**: For changes that cannot be meaningfully covered by automated unit tests, document the manual verification steps you performed in the pull request description.
* **Documentation**: Documentation-only changes do not require tests.

## Pull Requests

When your changes are ready for review:

1. Open a pull request from your fork's feature branch into `NoahBelstad/Kern:dev`.
2. Provide a concise summary of what changed and why.
3. List the automated checks or manual verification steps completed.
4. Keep unrelated changes in separate pull requests to simplify the review process.

---

*Note: This contributing guide was prepared with AI assistance and has been reviewed and verified by a project maintainer.*