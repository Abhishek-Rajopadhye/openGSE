# OpenGSE

An open-source grand strategy simulation engine, written in Rust and designed for deep modding. Its base game is built as a mod, using the same tools available to everyone.

**Status: early development.** There is no playable game yet. The exact-number system for money and rates is finished; locations and travel come next.

## The idea
You play as a person, not a country. In the first version, you lead a European country from 1830, acting directly or through your ministers, generals and agents. They have their own loyalties and ambitions. If you die or lose power, the story continues with the country's next leader.

The first goal is *The Crown in Crisis*, a text-only game set in 1830–1840.

- [Design blueprint](docs/grand_strategy_engine_blueprint_v2.md)
- [Current learning and build plan](docs/stage_a_learning_plan.md)

## Try it
Install [Rust](https://rustup.rs), then run these in the project folder:

```bash
cargo run
```

```bash
cargo test
```

For now, `cargo run` only prints a greeting. The tests show what works.

## Get involved
Ideas, bug reports, historical sources, documentation and test feedback are welcome. Code contributions will open after Stage A, because the maintainer is writing it to learn Rust.

- [How to contribute](CONTRIBUTING.md)
- [Documentation guidelines](docs/documentation_guidelines.md)
- [Code of conduct](CODE_OF_CONDUCT.md)
- [Reporting a security problem](SECURITY.md)

## Licenses and AI
- Code is licensed under GPL-3.0-or-later, and content under CC BY-SA 4.0. See [LICENSING.md](LICENSING.md), which also covers mods, videos and streams.
- AI is used for teaching, design help, review and documentation. People write the code. See [AI_USAGE.md](AI_USAGE.md).
