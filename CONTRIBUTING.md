# Contributing to Kern

Kern is an early-stage project, and contributions that keep the code clear and approachable are welcome. This guide describes the current branch and testing workflow.

## Branch workflow

- `main` is the production branch. Changes are merged here when they are ready for a release.
- `dev` is the working development branch. It should remain runnable as development continues.
- Contributors should create a branch from `dev` in their fork, make their changes there, and open a pull request from that branch into the upstream `dev` branch.

First, fork `NoahBelstad/Kern` on GitHub. Then clone your fork, add the original repository as `upstream`, and create your branch from `upstream/dev`:

```bash
git clone https://github.com/NoahBelstad/Kern.git
cd Kern
git remote add upstream https://github.com/NoahBelstad/Kern.git
git fetch upstream
git switch -c feature/short-description upstream/dev
```

or use 'Fork' on github.

Push your branch to your fork and open a pull request from it:

```bash
git push -u origin feature/short-description
```

Keep your branch focused, and open the pull request against `dev`, not `main`. Maintainers will merge development work into `main` when it is ready for production.

## Tests and checks

Before opening a pull request, run the same checks used by CI from the repository root:

```bash
cargo fmt --check
cargo check --all-targets
cargo test
```

Add or update focused unit tests when changing behavior. Tests should cover the behavior being changed, relevant success and failure cases, and important boundary conditions. Place tests alongside the code using the existing `#[cfg(test)] mod tests` pattern. Keep tests deterministic and isolated so they verify logic without requiring a graphics window or user interaction where possible.

For changes that cannot be meaningfully covered by a unit test, include the manual verification you performed in the pull request description. Documentation-only changes do not need tests.

## Pull requests

Open your pull request from your fork branch into `NoahBelstad/Kern:dev`. Include a concise summary of the change and the checks or manual verification you completed. Keep unrelated changes in separate pull requests.

This contributing guide was partially written with AI assistance, and the information has been verified by a human.
