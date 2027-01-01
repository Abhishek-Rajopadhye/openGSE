---
title: OpenGSE — Blueprint v2
date: 2026-12-31
status: approved 2026-12-31
supersedes: Ideation Blueprint (v1)
tags: [gamedev, grand-strategy, rust, godot, architecture, modding, open-source]
---

# OpenGSE: Blueprint v2

*An open grand strategy simulation engine*

**How to read this:** items marked **[Decided]** came from you or were accepted by you. Everything else is a proposal you can change. Numbers are starting points to tune.

## 1. Intent

Build an open-source, heavily moddable simulation engine, proven by a real game. The base game is itself a mod.

**The game [Decided]:** you are always a character. In the first version you lead a country in Europe from 1830 to 1920, acting directly or through ministers, generals and agents. New players can meet every major system at a general level before going deep.

**The feeling to aim for:** power is real but never absolute. You decide, other people carry it out, and everyone wants something.

### Goals
- A new player can start with everything delegated and gradually take control.
- Every important result can explain its causes.
- New resources, offices, laws, situations and maps need no engine changes.
- The same start, seed and commands always give the same result.

### Not in the first version
- Playing as a dynasty, party, movement, company, order or lone person
- Multiplayer and WASM plugins
- Colonies on the map
- Dates before 1830 or after 1920

### What would count as failure
- Ministers feel random or stupid.
- Losing power feels meaningless.
- The engine is impressive but there is no enjoyable game.
- Mods regularly break each other or put players' computers at risk.

## 2. Approaches considered

| Approach | Strength | Weakness |
|---|---|---|
| Engine first | Cleanest generic base | Fun is proven very late |
| Small playable game, grown outward | Tests the riskiest ideas early | Some early systems get reworked |
| Broad but shallow | Looks complete soonest | Hard to balance, unclear if the core is fun |

**[Decided] A hybrid of the first two.** Build the foundation properly from day one, but add a mechanic only when a playable stage needs it.

## 3. People, offices and institutions

### 3.1 Two kinds of actor
- A **person** has traits, skills, ambitions, bonds, health and knowledge.
- An **institution** has members, resources, laws and offices. Countries, companies, orders and secret societies are all institutions.

Institutions never act by themselves. A person acts through an office.

### 3.2 Offices
King, president, minister, general, regent and CEO are all offices. Each office defines:
- **Powers:** what its holder may order
- **Selection:** how someone gets it
- **Removal:** how someone loses it
- **Limits:** whose consent is needed

This replaces v1's `Cabinet` and `ControlSlot`. Shadow control means someone secretly influences or holds an office.

A king and a president use the same screens. Laws decide whether an action happens at once, needs a vote, or risks a revolt.

### 3.3 Rights
A right is a grantable power over a place or institution: tax, levy, justice, tolls, garrison or claim. It records its holder, grantor, terms and expiry.

This replaces the single `state_controller_id`. Vassals, chartered companies, treaty ports and occupations then share one system. Stage A needs only tax, levy, garrison and claim.

### 3.4 Bonds [Decided]

| Bond | Binds | Ends when |
|---|---|---|
| Friendship, grudge, personal promise | People | Either person dies |
| Marriage pact, blood tie | Dynasties | The houses break or die out |
| Alliance, debt, treaty | Countries | It expires or is broken |

A new leader therefore inherits treaties and debts, but not the last leader's friendships.

## 4. Who the player becomes next

### 4.1 Continuity [Decided]
The player has a current character and something their story follows.

| Follows | Next character | Ends when | Available |
|---|---|---|---|
| **Country** | Next holder of real executive power | The country ceases to exist | First version |
| **Dynasty** | Next heir | No heirs remain | Next |
| **Party or movement** | Its next leader, in or out of power | It dissolves | Later |
| **Company or order** | Its next leader | It dissolves or goes bankrupt | Later |
| **Person** | Nobody | The person dies | Later |

The engine asks "who is next?" If the answer is nobody, the game ends. Mods can add new rules.

### 4.2 Special cases [Decided]
- **Lost election or coup:** you become the winner. You inherit their cabinet, promises and supporters. Your former leader remains as an AI rival.
- **Reigning versus governing:** country players follow whoever holds real executive power. Dynasty players follow the monarch, even a weak one.
- **Civil war:** you choose a side.
- **One ruler, two countries:** you have one main country, and the other is partly autonomous.
- **Provoked overthrow:** removal causes lasting instability and divided loyalty, so it isn't a free upgrade.
- **Fast turnover:** ministers and unfinished plans can carry over, keeping handovers quick.
- **Country falls, dynasty survives:** once dynasty play exists, offer to continue as the dynasty.

### 4.3 Regency, captivity and illness [Decided]
You remain the child, captive or ill ruler. The regent governs. You receive reports and make minor decisions.

Proposed details:
- Time runs faster, pausing for reports and personal decisions.
- Decisions shape your traits, friendships and view of the regent.
- A child's influence grows with age.
- The regent has their own aims and may resist giving up power.

Isabella II of Spain, queen in 1833 at age two, is the Stage C test case.

### 4.4 Knowledge
You decided that knowing too much can't be fully solved. This proposal removes the harmful part:
- An action against a secret needs evidence held by your current character.
- State secrets pass on with the office. Personal secrets do not.
- What the player remembers is accepted in single-player.

## 5. Governing

### 5.1 Ministers
Each area of government, such as finance, war, foreign affairs and the interior, has one setting:

| Setting | You do | Minister does |
|---|---|---|
| **Delegate** | Read reports | Sets goals and acts |
| **Direct** | Set a goal | Chooses how to reach it |
| **Take over** | Use the full controls | Advises |

Two resources limit a leader:
- **Attention** limits how many areas you can take over. Start with two.
- **Authority** is spent to override ministers and defy pressure.

A minister's choice combines your goal, their skill, loyalty, bonds and private agenda. Every poor result must show a reason, such as "Delayed: your treasurer is loyal to the nobles."

The same decision system runs ministers and foreign leaders.

### 5.2 Pressure [Decided]
A leader's wishes and a country's actions are separate. Major decisions gather pressure from offices, social groups, treaties, bonds and public opinion.

```text
Mobilize against Germany?
  Generals: delay is fatal            +40
  Backing Serbia                      +25
  Public anger                        +15
  Tsar's friendship with the Kaiser   -20
  Fear of revolution                  -15
                              Result: +45
```

- **For the player,** pressure never makes the choice. It sets the price of defying it: authority, resignations, unrest or a coup.
- **For AI leaders,** pressure is added to their own preference.
- Government type determines how costly defiance is.

### 5.3 Goals
Each leader has personal ambitions. The country has a longer legacy that continues across leaders. Achieving an ambition gives authority; failing or abandoning it leaves a mark on your reputation.

## 6. The world

- **Population:** groups share a location, culture, religion and job. They have size, wealth, literacy and anger. Tiny matching groups merge.
- **Economy:** money and goods always have a source and destination. Regional markets set prices from supply, stock and need. Governments tax, spend, borrow and can default.
- **Buildings:** location, owner and governing country remain separate, as in v1.
- **War:** includes goals, support at home, mobilization from the population, supply, occupation and negotiated peace. Army stacks come first. Frontlines arrive in Stage D using the same battle rules.
- **Diplomacy:** a deal is a bundle of transferred rights, money, promises and treaties.
- **Splitting and merging:** revolts, independence and unions use one process that divides or combines land, debt, armies, treaties and people.
- **Information:** news and orders take time to travel. France begins with its optical telegraph; electric telegraphs arrive in Stage C.
- **Technology:** inventions become available over time, then spread through literacy, trade and investment.
- **Situations:** one multi-stage system runs local events, long-running national stories and international crises.
- **Chronicle:** important events are recorded and can create memories, grudges and future events.

Supply, trade, disease and news share the location graph and path cache, but each has its own calculation.

### 6.1 Currencies
**[Decided]** Money belongs to a currency. Currencies have exchange rates, a treasury can hold several, and countries can restrict or ban them. The rules and staging below are proposals.

**How it works**
- Currencies are defined in mod files, like goods.
- Amounts in different currencies cannot be added. They must be exchanged first.
- Each country has an official currency for taxes, wages and its accounts. A treasury can also hold reserves of others.
- An exchange is a swap with someone who holds the other currency. It never creates or destroys money.
- Each currency has one value against a shared reference. Exchange rates come from comparing two values, so trading in a circle can't create free profit.
- Exchanges round down, so swapping back and forth never makes money.
- Minting, printing and withdrawing money are explicit, recorded actions. They are the only ways the total amount of a currency can change.

**Each country treats each currency as one of these:**

| Status | Effect |
|---|---|
| **Official** | Must be accepted, including for taxes |
| **Accepted** | Can be used in trade |
| **Restricted** | Allowed only for chosen uses, such as foreign trade |
| **Banned** | Illegal to use, creating smuggling and a black market |

A currency "used everywhere" is not a special type. It is one that most countries accept because they trust it.

**Keeping it manageable:** the finance minister handles exchanges and reserves unless the player takes over. The main screen shows one total in the official currency, with details on request.

**Performance:** population groups and markets store plain amounts in their local official currency. Currency labels are needed only where money crosses between countries or treasuries.

| Stage | What is added |
|---|---|
| **A** | Every amount has a currency, fixed exchange values, treasuries with several currencies, and a new currency if Belgium becomes independent |
| **C** | Changing exchange values, trust, reserves, restrictions, bans, smuggling, gold and silver backing, and shared currencies |
| **D** | Leaving the gold standard, wartime printing, inflation and currency collapse |

### 6.2 Treasury and debt
**[Decided]** Cash and debt are separate. The treasury is money that can be spent now. Debt is money that must be repaid from it.

Example: a country with 38 borrows 1,000.

| | Before | After borrowing | After repaying 200 |
|---|---:|---:|---:|
| Treasury | 38 | 1,038 | 838 |
| Debt | 0 | 1,000 | 800 |
| Net position | 38 | 38 | 38 |

Proposed rules:
- A treasury can never go below zero, in any currency.
- Each loan records its lender, borrower, currency, amount still owed, interest rate and due date.
- The lender hands over real money, so borrowing never creates any.
- Interest is a separate cost, paid from the treasury to the lender.
- When a payment can't be met, the country must borrow, delay, cut spending, print money or default. Each has consequences.
- Net position is calculated when needed, never stored.

Debt in a foreign currency is riskier, because a country cannot print the money to repay it.

## 7. Moddable maps [Decided]

The built-in globe/flat toggle is gone. A map has three parts:

| Part | Contains | Changes the simulation? |
|---|---|---|
| **Topology** | Named maps, locations, connections, travel costs | Yes |
| **Layout** | ID texture, positions or 3D anchors | No |
| **Renderer** | Visuals, camera, clicking, map modes | No |

Rules:
- Distances and travel costs live in topology, never in the layout.
- Topology can be loaded, generated or changed during play.
- **[Decided]** One world can hold several named maps, such as Earth, Mars or an underground realm. Each location belongs to one map, and its ID is unique across the whole world.
- Links can join different maps, so routes, trade, supply and news can cross them through the same system. Maps with no links between them are separate.
- The base game uses one map. Several maps exist mainly for mods.
- A renderer receives location data and map modes. It reports clicks and supplies positions for units, borders and labels.
- Players can use different renderers with the same save.

Stage B ships a plain flat map as a mod and a crude node-and-line renderer to prove the contract. Globe, paper and star maps can then be made as mods.

## 8. Engine foundation

These exist from Stage A:

1. **Commands:** players, AI and replays change the world only through the same checked commands. Each names the person and office behind it.
2. **Repeatability:** integer math for the simulation, a seeded random generator, fixed processing order and a daily state fingerprint.
3. **Saves:** version number, migrations, mod list and stable text keys.
4. **Mods:** load order, changes to individual fields rather than whole files, and conflict reports.
5. **Rule language:** short conditions inside TOML, checked at load time.
6. **Explanations:** calculated values can list their causes on request.
7. **Invariants:** tests check that each currency, goods and people are never created or lost by accident.

### 8.1 Daily order
1. Apply accepted commands.
2. Complete arrivals due today, including armies, orders and news.
3. Resolve supply and battles.
4. Update populations and any markets due today.
5. Update people, offices and bonds.
6. Advance situations and pressure.
7. Let AI leaders and ministers issue commands for tomorrow.
8. Record history and the state fingerprint.

There is no hourly loop. Travel is scheduled by arrival date.

### 8.2 Performance rules
- Store large repeated data, such as population groups, in compact columns. Use ordinary structures for small sets.
- Group population work by market and contiguous location ranges, not `id % 30`.
- Spread market updates across the month, one whole market at a time.
- Re-check a condition only when something it reads has changed.
- Store one shared history of changes and apply news delay per country and region. Store false intelligence separately.
- Fully simulate officeholders, heirs and rivals. Create minor people when needed.
- Choose number precision per quantity, carry remainders and use wider integers for intermediate steps.
- Give anything named in history a permanent ID.
- Measure before adding threads.

**Provisional target:** a 90-year run without a player finishes in 30 minutes. That is about 33,000 days, or 54 ms per day.

## 9. Technology

| Part | Choice |
|---|---|
| Simulation | Rust **[Decided]** |
| Interface and map | Godot 4, from Stage B |
| Connection | `godot-rust`, in one thin layer |
| Data | TOML |
| Conditions | Small custom rule language |
| Unusual mod logic | Sandboxed Luau through `mlua`, added when a real mod needs it |
| Saves | Postcard inside a versioned wrapper |
| Stage A interface | Text interface using `ratatui` |

### Code areas
- **sim:** rules and state. No files, screens or Godot.
- **content:** loads mods, checks data and compiles conditions for sim.
- **cli:** text game and automated runs.
- **godot_bridge:** added in Stage B.

### Mod safety
- Ordinary mods contain only our data formats, checked by Rust.
- Do not load Godot scenes, resources or translation files from ordinary mods, because they can expose players to unsafe code.
- Renderers and other Godot mods are labelled as trusted code and need the player's consent.
- Luau can request commands but cannot directly change state. Rust performs important calculations.

## 10. Stages

### Stage A: The Crown in Crisis (text only)
**Period:** January 1830 to 1840.
**On the map:** France, Britain, Prussia, the Netherlands and a possible Belgium, using about 25 land locations plus sea zones.
**Off the map:** Austria and Russia act as simplified powers. The French expedition to Algiers is an event.

**Opening:** you are Charles X. Meet your council, choose an ambition, settle a dispute between ministers, take over one area and face growing unrest. If overthrown, continue as the new leader.

**Includes:**
- People, offices, ministers, pressure and succession
- Elections and legislatures in simple form
- Five goods: grain, coal, iron, cloth and arms
- Four broad population jobs: farmers, workers, middle class and elite
- Taxes, spending and debt
- Separate currencies with fixed exchange values
- Army stacks, supply, occupation and peace deals
- Belgian independence and a great-power conference
- Simple plots and evidence

**Complete when:**
- [ ] A player can go from 1830 to 1840, through at least one change of leader.
- [ ] Across 200 automated runs, Charles X is overthrown in some and survives in others.
- [ ] Belgium can become independent, remain Dutch or cause a wider war.
- [ ] Saving and reloading does not change the outcome.
- [ ] Windows, Mac and Linux produce the same fingerprints.
- [ ] Every ministerial result and pressure total can show its causes.
- [ ] A landless-society test mod and a space-map test mod run without engine changes.
- [ ] Most of five new players can explain why they kept or lost the throne.

### Stage B: The same game with a map
Add Godot, the two test renderers, minister reports, alerts, nested explanations and an introduction for new players.
**Complete when:** the Stage A game can be played without the text interface, and changing renderer does not change the fingerprint.

### Stage C: Europe to 1870
Add the rest of Europe with the smallest German states grouped, railways, electric telegraphs, technology, regencies, deeper espionage, changing exchange rates, currency restrictions and possible Italian and German unification.
**Complete when:** a full 1830–1870 game works, including a regency and a union of several countries.

### Stage D: Europe to 1920
Add mass politics, industrial economies, conscription, frontlines, trench warfare, early aircraft, wartime money printing and inflation.
**Complete when:** a 90-year run meets the performance target and a general European war can start, be avoided or end in different ways.

After Stage D: dynasties first, then parties and movements, then companies and orders.

## 11. Learning Rust while building Stage A

**[Decided] You write all project code. Claude guides, and helps debug when required.**

For each step, Claude will:
1. Explain the idea and why the project needs it.
2. Give you a small task and a clear finish line.
3. Offer hints in increasing detail when you are stuck.
4. Review your code and explain problems without rewriting it.
5. Help debug when you ask: read the code and errors, run the tests, find the cause and explain it. You make the fix.

Any Rust snippets will teach syntax using unrelated examples.

| Step | You build | You learn | Finished when |
|---|---|---|---|
| 1 | Exact number types for money and rates | Tools, structs, traits, tests | Rounding and overflow tests pass |
| 2 | Locations and connections | Ownership, borrowing, collections | You can find a route between two places |
| 3 | Calendar, commands, seeded randomness and a tiny text loop | Enums, matching, errors | The same commands give the same fingerprint |
| 4 | Data files and basic mods | Modules, crates, Serde | A mod changes one value without copying a file |
| 5 | Saves | Versioning and round-trip tests | A reloaded game continues identically |
| 6 | People, offices and succession | Modeling data, iterators | A king can die or be replaced and play continues |
| 7 | Conditions | Parsing, recursion | A TOML event triggers correctly and bad rules give clear errors |
| 8 | Ministers, pressure and explanations | Traits, code organization | You can delegate an area and see why it went wrong |
| 9 | Population and economy | Compact data, measuring speed | Money, goods and people balance after 10 years |
| 10 | War, diplomacy and Belgian independence | Larger state changes, refactoring | All three Belgian outcomes are possible |
| 11 | Full text game, test mods and automated runs | Interfaces, automation, profiling | The Stage A checklist passes |

The first genuinely playable moment is step 6. Steps 1 to 5 should stay small: build only what the next steps need.

The detailed tasks are in [stage_a_learning_plan.md](stage_a_learning_plan.md).

## 12. Project necessities

**During Stage A**
- Record the source of every historical figure and mark estimates.
- Report total money, prices, wars, revolts and leader changes from automated runs.
- Keep player-facing text in language files, not in rules.

**Before accepting outside contributions**
- **[Decided]** Code opens after Stage A. Other contributions are welcome now, under [CONTRIBUTING.md](../CONTRIBUTING.md).
- Use no assets, text or data copied from other games or their mods.

**Before public release**
- Automatic mod-file checking and documentation
- Remappable controls, scalable text and color-blind-safe maps
- Grammar support for generated text in several languages
- A clear policy for portraying slavery, colonial violence, persecution and atrocities: never hide them or make them a joke or reward
- Crash reports that players choose to send

### 12.1 Licensing
**[Decided]** True open source. Anyone may use, change, share or sell OpenGSE under these terms:

| Covers | License |
|---|---|
| Code | GPL-3.0-or-later |
| Game data, writing, documentation, art and music | CC BY-SA 4.0 |

Details are in [LICENSING.md](../LICENSING.md).

- Check that every library is GPL-compatible and every outside asset can be shared under CC BY-SA, or is kept separate and labelled.
- **[Decided]** Creators may monetize videos, streams and clips on any platform.
- **[Decided]** Mod authors have license guidance in [LICENSING.md](../LICENSING.md). Contributions use the project licenses.
- Before releasing on a store such as Steam, check that its terms and software kit are compatible with the GPL.

### 12.2 AI use
**[Decided]** AI use and its purpose are disclosed in [AI_USAGE.md](../AI_USAGE.md). Keep that page accurate as the project changes.

## 13. Main risks

| Risk | Response |
|---|---|
| The project grows too large | A mechanic waits until a stage needs it |
| Currencies become tedious bookkeeping | The finance minister handles them, and the main screen shows one total |
| Learning Rust slows progress | Small steps with a visible result |
| Ministers frustrate players | Show causes, allow overrides, test early with real players |
| History becomes a fixed script | Check that automated runs produce varied outcomes |
| `godot-rust` changes | Keep all Godot code in one thin area |
| The custom rule language expands forever | Only conditions and simple arithmetic; unusual logic goes to Luau |

## 14. Still open
These do not block step 1:
- Store release compatibility (section 12.1)
- Map-making tools for modders (decide in Stage B)
- Minimum computer to support (decide before Stage C)
