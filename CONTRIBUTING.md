# Contributing to OpenGSE

Thank you for helping. Everyone taking part must follow the [Code of Conduct](CODE_OF_CONDUCT.md).

## What you can contribute now

| Contribution | Open? | How |
|---|---|---|
| Ideas and design feedback | Yes | Open an idea issue |
| Bug reports | Yes | Open a bug issue |
| Historical facts and sources | Yes | Open a historical source issue |
| Documentation fixes | Yes | Send a pull request |
| Feedback from testing | Yes | Open an issue |
| Code, tests and game data | **Not yet** | Opens after Stage A |

The maintainer is building Stage A personally to learn Rust. Please don't send code for it or post full solutions to tasks in the [learning plan](docs/stage_a_learning_plan.md). If you find a bug, describe the problem rather than sending a fix.

Security problems should be reported privately. See [SECURITY.md](SECURITY.md).

## Before opening an issue
1. Search for an existing issue on the same subject.
2. Keep each issue to one subject.
3. For ideas, check the [blueprint](docs/grand_strategy_engine_blueprint_v2.md). Items marked **[Decided]** are settled, but a serious problem with one is still worth raising.

Describe the mechanic you want and why it would be interesting. Please don't name other games or propose copying them.

## Sending a documentation change
Small fixes can go straight to a pull request. Open an issue first if you want to add a page, reorganize one or change its meaning.

1. Fork the repository and create a branch from `main`.
2. Follow the [documentation guidelines](docs/documentation_guidelines.md).
3. Keep the pull request to one subject.
4. Check your links and spelling.
5. Fill in the pull request form, including any AI use.

## Using AI
Contributors follow the same rule as the maintainer:

- AI may explain, research, review and help with wording.
- People write the code, tests and game data.
- Say what you used AI for. Basic spelling and grammar checks don't need mentioning.
- Check everything yourself. You are responsible for what you submit.
- AI is never a source for a historical fact.

## Licensing
By contributing, you agree to the contribution terms in [LICENSING.md](LICENSING.md). You keep the copyright in your work.

Only submit work you have the right to share. Never include code, text, art or data taken from other games or their mods. Name the source and license of any third-party material.

## Review and decisions
The maintainer reviews contributions and makes final decisions. Reviews consider whether a change:

- fits the blueprint and current stage
- is correct and clearly explained
- has sources where needed
- follows the licensing and AI rules

There is no guaranteed response time. A declined idea may still be useful later, and a reason will be given where possible.

## When code opens
These rules will apply, and this page will be updated first:

- Discuss larger changes in an issue before starting.
- Include tests for new behavior and bug fixes.
- `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` must pass without warnings.
- Document public items, including how they can fail.
- Simulation results must be identical on every computer, with no floating-point numbers.
- New libraries need a clear reason and a GPL-compatible license.
