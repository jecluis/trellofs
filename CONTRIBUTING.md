## Contributing

We welcome contributions! Please read the following guidelines before
submitting your changes.

### Requirements for All Contributions

#### Developer Certificate of Origin (DCO)

All contributions must include a DCO sign-off. By signing off your commits, you
certify that you have the right to submit the work under the project's license
and agree to the
[Developer Certificate of Origin](https://developercertificate.org/).

Add the sign-off by using the `-s` flag when committing:

```bash
git commit -s -m "component: your commit message"
```

This adds a `Signed-off-by: Your Name <your.email@example.com>` line to your
commit message.

#### GPG-Signed Commits

All commits must be GPG signed and ideally verified by GitHub. This ensures the
authenticity of contributions.

To set up GPG signing:

1. [Generate a GPG key](https://docs.github.com/en/authentication/managing-commit-signature-verification/generating-a-new-gpg-key)
2. [Add the GPG key to your GitHub account](https://docs.github.com/en/authentication/managing-commit-signature-verification/adding-a-gpg-key-to-your-github-account)
3. Configure Git to sign commits:

   ```bash
   git config --global user.signingkey YOUR_KEY_ID
   git config --global commit.gpgsign true
   ```

### Commit Guidelines

#### Logical Changes

Each commit should represent a single, logical change. Avoid combining
unrelated changes in a single commit. We prefer logical commits over squashing
because:

- **`git bisect`** - Binary search through commits to pinpoint exactly which
  change introduced a bug
- **`git blame`** - Understand the context and reasoning behind specific lines
  of code
- **Easier code review** - Reviewers can follow the progression of changes step
  by step, making reviews more thorough and efficient
- **Targeted reverts** - If a specific change introduces a problem, you can
  revert just that commit without losing unrelated work
- **Cherry-picking** - Easily pick specific fixes or features for backporting
  to release branches or hotfixes
- **Conflict resolution** - Smaller, focused commits make merge conflicts
  easier to understand and resolve
- **Historical documentation** - The commit history tells the story of how and
  why the codebase evolved, serving as living documentation

#### Commit Message Format

Use the following format for commit subjects:

```
component: short description of the change
```

Where `component` is the area of the codebase being modified, such as:

- `v2` - General, overarching changes to the Rust filesystem
- `v2/fs` - Changes to the Rust filesystem bits
- `v2/trello`- Changes to the Rust trello interface

Examples:

- `backend: add rate limiting to API endpoints`
- `frontend: fix navigation menu on mobile devices`
- `docs: update installation instructions`

#### Commit Message Body

Write descriptive commit messages that explain **what** changed and **why**.
Keep them informative but not overly verbose. The body should:

- Explain the motivation for the change
- Describe what was changed at a high level
- Note any important implementation details or trade-offs

### Pull Request Process

1. **Open an issue first** for significant changes to discuss the approach
2. **Fork the repository** and create a branch from `main`
3. **Follow branch naming conventions**: `feature/`, `fix/`, `docs/`,
   `refactor/`
4. **Ensure all checks pass**: linting, formatting, and tests
5. **Update documentation** if your changes affect user-facing behavior
6. **Link to related issues** in your PR description

### Code Style

#### Rust (`v2/`)

- Run `cargo fmt` before committing
- Ensure `cargo clippy` passes without warnings
- Add tests for new functionality
