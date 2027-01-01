# Documentation Guidelines

Good documentation helps someone do or understand something without already knowing the project.

## Writing style
- Use plain English and short sentences.
- Put the most important point first.
- Explain technical words the first time you use them.
- Use the same word for the same thing throughout.
- Use American spelling, such as "color" and "license".
- Say what works now and what is only planned.
- Describe mechanics directly. Do not name other games, studios or their mods.

## Where things go

| Content | Place |
|---|---|
| Project introduction | `README.md` |
| Rules for taking part | `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md` and `SECURITY.md` |
| Licensing and AI use | `LICENSING.md` and `AI_USAGE.md` |
| Design, plans and guides | `docs/` |
| How code behaves | Comments in the code |

Name new files in `docs/` using lowercase words joined by underscores, such as `map_making_guide.md`.

Explain each subject fully in one place and link to it elsewhere.

## Formatting
- Use one main heading per page, and don't skip heading levels.
- Use tables for comparisons and numbered lists for ordered steps.
- Put commands, file names and code names in `backticks`.
- Give every code block a language, such as `bash`, `rust`, `toml` or `text`.
- Use relative links for files in this repository.
- Use descriptive link text, not "click here".
- Describe important images in their alternative text. Never rely on color alone.

## Design documents
- The blueprint says **what** OpenGSE should become. The learning plan says **how** the current stage is built.
- Mark something **[Decided]** only when the maintainer has decided it.
- When a decision changes, update every page it affects in the same pull request.
- Keep the original ideation document as a historical record.

## Code comments
- Use `///` above public items, and `//!` at the top of a file.
- Start with one sentence saying what the item does.
- Explain units, limits, rounding and surprising behavior.
- Add an `# Errors` section when something can fail.
- Use `//` inside code to explain **why**, not repeat what the code says.
- Check the result with `cargo doc --no-deps`.

## Historical information
Every historical fact used in the game needs a source. Record:

| Detail | Example of what to write |
|---|---|
| Claim | The exact date, number or event |
| Source | Author, title, year, and page or link |
| Certainty | Confirmed, estimated or disputed |
| Changes | Any rounding, conversion or simplification |

- Prefer academic works, archives and official records.
- An encyclopedia is a useful starting point, but follow its sources where possible.
- AI is not a source.
- If good sources disagree, record the disagreement.
- Mark invented or balancing values clearly so nobody mistakes them for history.
- Describe atrocities accurately and respectfully. Do not hide them, celebrate them or use them as jokes.

Summarize sources in your own words. Do not copy long passages.

## Before you submit
- [ ] The page is accurate today.
- [ ] Links and commands work.
- [ ] Historical facts have sources.
- [ ] Related pages are updated.
- [ ] Any AI help is mentioned in the pull request.
