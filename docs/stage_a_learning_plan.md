# OpenGSE Stage A Learning Plan

**Goal:** learn Rust by building the text-only game *The Crown in Crisis*, 1830–1840.
**Design:** [Blueprint v2](grand_strategy_engine_blueprint_v2.md)
**Your role:** write all project code and fixes.
**Claude's role:** explain, set tasks, give hints, review and help debug.

Steps 1–6 are detailed and end with the first playable moment. Steps 7–11 are outlined; we detail each when you reach it, using what you learned.

## How to use this plan

For each task:
1. Read the suggested chapter of [The Rust Book](https://doc.rust-lang.org/book/).
2. Write the listed checks as tests **before** writing the feature.
3. Run the tests and confirm they fail for the expected reason.
4. Write the simplest code that passes.
5. Ask for a review, then tidy up.

When stuck, open one hint at a time. You can also say:
- **"Explain [idea]"** for a lesson with an unrelated example
- **"Hint for 2.3"** for a small nudge
- **"Review step 1"** for feedback on your code
- **"Help me debug"** with the error and what you expected

### Commands you will use
| Command | Purpose |
|---|---|
| `cargo run` | Run the game |
| `cargo test` | Run all tests |
| `cargo fmt` | Format the code |
| `cargo clippy` | Find common mistakes |

A step is finished only when its tests pass and `cargo clippy` has no warnings you can't explain.

## Rules for the whole project
- No decimal floating-point numbers (`f32`, `f64`) in simulation results.
- The simulation never reads files, prints text or checks the real clock.
- Never let results depend on hash-map order.
- Bad player input, mods or saves produce a clear error, never a crash.
- Build only what this step needs.

---

## Step 0: Get ready
- [x] Install Rust using the official instructions at [rustup.rs](https://rustup.rs).
- [ ] Install an editor with the `rust-analyzer` extension.
- [x] Confirm that `rustc --version` and `cargo --version` both work in a new terminal.
- [x] In the project folder, run `cargo init --name opengse --vcs none`. This creates the project without setting up Git.
- [x] Run `cargo run` and see the greeting.
- [x] In `Cargo.toml`, set the license to `GPL-3.0-or-later`.

**Read:** chapters 1–3.

---

## Step 1: Exact numbers
**Why:** money must never appear or vanish through rounding, and every computer must get the same answer.
**Learn:** structs, methods, traits, `Option`, `Result` and tests.
**Read:** chapters 4, 5, 6, 9 and 11.
**File:** `src/numbers.rs`

### Decisions
- `Money` has two parts: an amount and a currency.
- The amount is a whole number of that currency's smallest coin, stored in an `i64`.
- The currency is a small numeric `CurrencyId`. Names, symbols and exchange values come later.
- `Rate` is a whole number of millionths. So 5% is 50,000 and 100% is 1,000,000.
- Applying a rate rounds **down** and also returns the leftover millionths.
- Anything too large returns an error.

### 1.1 Money
Create `Money` with checked addition and subtraction. Use two test currencies, francs and pounds.
- [x] 250 + 50 francs gives 300 francs.
- [x] 100 − 250 francs gives −150 francs. `Money` can be negative because it also describes changes, such as a monthly loss. A treasury cannot; that rule comes in step 3.
- [x] 100 francs + 100 pounds gives a "different currencies" error, not 200 of anything.
- [x] The largest possible amount + 1 of the same currency gives an "out of range" error, different from the currency error.
- [x] `Money` and `Rate` cannot be added together by accident. The compiler should refuse.

### 1.2 Rates
Apply a rate to money.

| Money | Rate | Result | Leftover |
|---:|---:|---:|---:|
| 1,000 | 5% | 50 | 0 |
| 999 | 5% | 49 | 950,000 |
| −999 | 5% | −50 | 50,000 |
| largest `i64` | 100% | largest `i64` | 0 |
| largest `i64` | 200% | error | — |

- [x] Every row passes, and the result keeps the original currency.

### 1.3 Carry the leftovers
Make a small accumulator that saves leftovers until they form a whole unit.
- [x] A fixed group of 100 people growing 0.1% a month gains nobody for nine months and one person in the tenth.

### 1.4 Split money fairly
Split an amount using whole-number weights without losing a coin. Leftover coins go to the shares with the largest remainder. Ties go to the earlier share.
- [x] 100 split equally among three gives 34, 33 and 33.
- [x] The parts always add up to the original amount and keep its currency.
- [x] An empty list, or weights totaling zero, gives an error.

<details><summary>Hint 1: preventing mix-ups</summary>
For <code>Rate</code> and <code>CurrencyId</code>, look up the "newtype pattern": a struct wrapped around one value. <code>Money</code> needs two named fields. For its two different failures, consider an enum.
</details>
<details><summary>Hint 2: large multiplication</summary>
Do the multiplication in a wider integer type, then check whether the answer fits when converting back.
</details>
<details><summary>Hint 3: rounding negatives</summary>
Ordinary division rounds toward zero. Look at the integer methods whose names contain <code>euclid</code>.
</details>

**Finish line:** all checks pass, and you can explain why `Money` isn't just an `i64`. Do not build exchange rates yet; they arrive in step 9.

---

## Step 2: A small world
**Why:** armies, trade and news all travel over the same connected locations.
**Learn:** ownership, borrowing, vectors, maps and iterators.
**Read:** chapters 4 again, 8 and 13.
**File:** `src/world.rs`

### Decisions
- Refer to a location by a small `LocationId`, not by holding a reference to it.
- One `World` holds every location. Each location belongs to a named map, such as Earth or Mars.
- Location IDs are unique across the whole world, not just within one map.
- Links work both ways and have a travel time in whole days, at least 1.
- Equal routes are settled by the lower location ID, so the answer never varies.

### 2.1 Locations and links
Build this test map. Travel times are test values, not historical claims.

| Link | Days |
|---|---:|
| Paris–Rouen | 4 |
| Paris–Lille | 7 |
| Rouen–Lille | 8 |
| Lille–Brussels | 4 |
| Brussels–Amsterdam | 7 |

Also add Dover with no links.
- [x] You can list a location's neighbors in the same order every time.
- [x] A link to a missing location gives an error.
- [x] A travel time of zero gives an error.

### 2.2 Find a route
Return the locations and total days, or no route.
- [x] Paris to Amsterdam takes 18 days through Lille and Brussels.
- [x] With Paris–Lille closed, it takes 23 days through Rouen.
- [x] Paris to Paris takes 0 days.
- [x] Paris to Dover has no route.
- [x] Two equal routes always give the same choice.

### 2.3 Named maps
Give every location a map. A link may join locations on different maps, which is how portals and space travel work. The base game uses one map.
- [x] Every location knows which map it belongs to.
- [x] Adding a location to a missing map gives an error.
- [x] A route can cross several maps.
- [x] A copied world keeps the same IDs, and changing the copy leaves the original alone.

<details><summary>Hint 1: the borrow checker complains</summary>
Store IDs in your route data and look locations up when needed. IDs can be copied; long-lived references are harder to manage.
</details>
<details><summary>Hint 2: which method?</summary>
Look up Dijkstra's algorithm. First solve it by repeatedly scanning for the nearest unvisited location. That is fast enough for 25 locations.
</details>
<details><summary>Hint 3: rebuilding the route</summary>
For each location, remember which location you reached it from. Then walk backward from the destination.
</details>

**Finish line:** you can explain when your code owns a value, borrows it or copies it.

---

## Step 3: Time, commands and repeatability
**Why:** saves, replays, automated tests and possible multiplayer all depend on this.
**Learn:** enums, `match`, error types and external libraries.
**Read:** chapters 6, 7 and 9.
**Files:** `src/date.rs`, `src/command.rs`, `src/sim.rs`, `src/main.rs`

### Decisions
- The game date is a number of days since 1 January 1830.
- Only a checked command may change the world on the player's behalf.
- Randomness comes from `rand_chacha`'s `ChaCha8Rng`, held inside the game state.
- The fingerprint uses `blake3` over the state in one fixed order. Rust's default hasher isn't suitable because its results may change between versions.

### 3.1 Calendar
- [ ] The day after 28 February 1832 is 29 February.
- [ ] The day after 28 February 1900 is 1 March.
- [ ] 1 January 1840 is day 3,652.

### 3.2 Commands
Start with `SetTaxRate`. Record who gave the command and through which office, using simple IDs until step 6.
- [ ] 0% and 100% are accepted.
- [ ] A negative rate or one above 100% is rejected with a reason.
- [ ] A rejected command leaves the world unchanged.

### 3.3 Daily loop
Each day, apply commands and then advance the date. On the first day of each month, add tax from a fixed test income to the treasury. Use one currency for now.
- [ ] At 10% tax on an income of 1,000 coins, the treasury gains 100 a month.
- [ ] Advancing 30 days at once matches advancing one day 30 times.

Make the treasury its own type, holding cash that can never be negative.
- [ ] A treasury with 100 can pay 100 and is left with 0.
- [ ] A treasury with 100 refuses to pay 250, reports that it is 150 short, and still holds 100.
- [ ] Paying or receiving a negative amount is refused.

### 3.4 Fingerprint and replay
Include the date, treasury amount and currency, tax rate and random-generator state.
- [ ] The same seed and commands give the same daily fingerprints.
- [ ] A different accepted command changes the fingerprint.
- [ ] A rejected command does not.
- [ ] Replaying a recorded command list gives the same final fingerprint.

### 3.5 Tiny text interface
Support `status`, `tax 10`, `next 30`, `help` and `quit`.
- [ ] Unknown words, missing numbers and blank lines give help, not a crash.
- [ ] `next 999999999` is refused with a stated maximum.
- [ ] End-of-input closes the game cleanly.

<details><summary>Hint 1: organizing commands</summary>
Use one enum variant for each kind of command, with its data inside. Let <code>match</code> tell you when you forgot a case.
</details>
<details><summary>Hint 2: checking and applying</summary>
Check everything first. Change the world only after nothing else can fail.
</details>
<details><summary>Hint 3: stable fingerprints</summary>
Convert every number to bytes using an explicitly named byte order. For lists, include the length as well as the items.
</details>

**Finish line:** play for a year, replay your commands and get the same fingerprint.

---

## Step 4: The base game becomes a mod
**Why:** if your own game uses the mod system, the system has to work.
**Learn:** modules, workspaces, file handling, Serde and useful errors.
**Read:** chapters 7, 9, 12 and 14.

### New structure
| Place | Responsibility |
|---|---|
| `crates/sim` | Rules and state only |
| `crates/content` | Finding, reading, combining and checking mods |
| `crates/cli` | The text game |
| `mods/base_game` | The base game's data |

`cli` may use both others. `content` may use `sim`. `sim` uses neither.

### 4.1 Reorganize
Move existing code without changing what it does.
- [ ] Every earlier test still passes.
- [ ] `sim` contains no file access or printing.

### 4.2 Load definitions
Each mod has a `mod.toml` with an ID, version and list of mods it needs. Define the five goods: grain, coal, iron, cloth and arms. Give each a permanent key, such as `base:grain`, a base price and a weight.

Also define the French franc and British pound, with permanent keys such as `base:french_franc`, a name, a symbol and a fixed exchange value in millionths of a shared reference. Record a source for historical values.

Move the step 2 test map into data files too. Give maps and locations permanent keys, such as `base:earth` and `base:paris`.
- [ ] The maps, locations and links load, and the step 2 routes still match.
- [ ] A location naming a missing map, or a link naming a missing location, reports the file and key.
- [ ] All five goods and both currencies load.
- [ ] An exchange value of zero or less is rejected.
- [ ] A misspelled field reports the file and field name.
- [ ] A duplicate key within one mod is rejected.
- [ ] A missing required mod is named in the error.

### 4.3 Change one field
Create a test mod that changes only grain's price from 100 to 120.
- [ ] Grain costs 120 and keeps its original weight.
- [ ] If two mods change the same field, the later mod wins and the conflict is reported.
- [ ] Changes to different fields both apply without a conflict.
- [ ] The order in which the computer lists folders doesn't affect the result.

<details><summary>Hint 1: partial changes</summary>
A complete definition and a change to one are different things. In a change, every field might be absent.
</details>
<details><summary>Hint 2: catching typos</summary>
Serde can reject fields it doesn't recognize. Search its container attributes.
</details>
<details><summary>Hint 3: fast lookups</summary>
Use text keys in files and saves. Convert them to small numeric IDs after loading.
</details>

**Finish line:** a mod changes the game without editing or copying a base file.

---

## Step 5: Reliable saves
**Why:** long games need saves that survive updates and damaged files.
**Learn:** serialization, versioning and careful file writing.
**Read:** chapters 9 and 12, plus the `postcard` documentation.

### Decisions
- A save begins with an OpenGSE marker and a version number that can be read before the rest.
- It then holds the list of active mods and versions, followed by the game state.
- `sim` defines the state. File reading and writing stay outside it.

### 5.1 Save and load
- [ ] Running 100 days gives the same fingerprint as running 40, saving, loading and running 60 more.
- [ ] The random generator continues from exactly the same point.

### 5.2 Handle bad files
- [ ] An empty, shortened or unrelated file gives a clear error.
- [ ] A save from a newer version is refused.
- [ ] A missing mod is named.
- [ ] If saving fails partway through, the previous save survives.

### 5.3 Upgrade an old save
Keep a small version 1 save as a test file. Add a harmless field and make version 2.
- [ ] The version 1 save loads with a sensible value for the new field.

<details><summary>Hint 1: a different result after loading</summary>
Compare the state piece by piece. The random generator, pending commands and carried leftovers are easy to forget.
</details>
<details><summary>Hint 2: protecting the old save</summary>
Write a complete new file beside the old one, then swap them.
</details>
<details><summary>Hint 3: old versions</summary>
Keep a simple copy of the old save's shape and convert it to the new one.
</details>

**Finish line:** a saved game continues exactly as if you had never stopped.

---

## Step 6: People, offices and succession
**Why:** this is the heart of OpenGSE and its first playable moment.
**Learn:** modeling connected data, iterators and larger state changes.
**Read:** chapters 10 and 13.

### Decisions
- A person and a country are separate. A person acts through an office.
- People get permanent IDs that are never reused.
- The player has a current person and follows a country.
- Regencies come in Stage C. Until then, a child ruler is noted but rules normally.

### Starting people

| Person | Born | Role |
|---|---|---|
| Charles X | 9 October 1757 | King of France |
| Louis Antoine, Duke of Angoulême | 6 August 1775 | Elder son of Charles |
| Henri, Duke of Bordeaux | 29 September 1820 | Grandson, through Charles's dead younger son |
| Louis-Philippe, Duke of Orléans | 6 October 1773 | Relative and rival claimant |

Check these dates against a source and record it in the data files.

### 6.1 People and offices
- [ ] A command from the king's office is accepted only if the person giving it is king.
- [ ] A dead person cannot give a command or take office.
- [ ] Age is correct on the day before and the day of a birthday.

### 6.2 Who is next?
Use this simplified rule: sons in order of birth, with a dead son's children taking his place.
- [ ] If Charles dies, Louis Antoine becomes king.
- [ ] If Louis Antoine is already dead, Henri becomes king.
- [ ] If both are dead, there is no heir under this rule.

### 6.3 Continue the story
- [ ] When Charles dies, the player becomes the new king.
- [ ] When a test command overthrows Charles, the player becomes Louis-Philippe.
- [ ] After the overthrow, Charles is still alive and marked as a rival.
- [ ] The treasury and tax rate stay with France.
- [ ] If there is no successor, the game ends with an explanation.
- [ ] If the new king dies on the same day, succession still settles correctly.
- [ ] Saving just before or after a succession changes nothing.

### 6.4 Natural death and history
Check once a year whether each person dies, using the game's random generator. Record deaths and changes of ruler in the Chronicle as numbers and IDs, then turn them into text only for display.
- [ ] The same seed gives the same deaths.
- [ ] The Chronicle still names the right person decades later.

<details><summary>Hint 1: circular family links</summary>
Store parents' IDs. Work out children by searching or by keeping a separate index.
</details>
<details><summary>Hint 2: changing several things at once</summary>
Work out the full result of a succession first. Then apply it in one place.
</details>
<details><summary>Hint 3: finding the heir</summary>
Ask the same question at each branch: "Is this son alive? If not, does his branch have an heir?"
</details>

**Finish line: first playable moment.** Start as Charles X, survive or be overthrown, and continue as someone else. Play it and note what feels promising or dull before going on.

---

## Steps 7–11: Outline

### Step 7: Rules and situations
- **Build:** conditions such as `country.legitimacy < 30 and general.loyalty < 20`, plus multi-stage situations defined in TOML.
- **Allow only:** numbers, known values, `+ - *`, comparisons, `and`, `or`, `not` and parentheses.
- **Learn:** parsing, recursion and `Box`.
- **Finish line:** a mod can add a situation without engine changes. Mistakes report their file and position. Extremely nested rules are refused, not allowed to crash the game.

### Step 8: Ministers and pressure
- **Build:** delegate, direct and take over; attention and authority; ambitions; bonds; simple elections and legislatures; plots and evidence; explanations.
- **Key check:** pressure prices the player's choice but never makes it.
- **Learn:** designing traits and organizing larger code.
- **Finish line:** you can lose the throne through your own choices, and the game can explain why. Let someone else try it here.

### Step 9: People and economy
- **Build:** four job groups, five goods, simple buildings, markets, wages, taxes, spending and debt.
- **Currencies:** let a treasury hold several, and exchange them by swapping with someone who holds the other. Use fixed values and round down.

  | Test values | Exchange | Result |
  |---|---|---:|
  | A = 2,500,000 and B = 1,000,000 | 100 A into B | 250 B |
  | Same | 7 B into A | 2 A |
  | Same | Those 2 A back into B | 5 B, never more than the original 7 |

- **Loans:** keep debt separate from the treasury. Each loan has a lender, borrower, currency, amount owed, interest rate and due date.

  | Action | Treasury | Debt | Net position |
  |---|---:|---:|---:|
  | Start | 38 | 0 | 38 |
  | Borrow 1,000 | 1,038 | 1,000 | 38 |
  | Repay 200 | 838 | 800 | 38 |

- **Loan checks:** the lender's cash falls by 1,000 when it lends and rises by 200 when repaid. A lender can't lend money it doesn't have. A missed payment is recorded and never makes the treasury negative.
- **Currency checks:** each currency's total stays the same after an exchange. An exchange fails without changing anything if either side has too little.
- **Learn:** compact data and measuring speed.
- **Finish line:** each currency, goods and people balance after 10 years. A bad grain harvest raises prices and anger.

### Step 10: War, diplomacy and Belgium
- **Build:** rights, treaties, army stacks, supply, occupation, peace deals, delayed news, country splitting, a new Belgian currency if it becomes independent, simplified Austria and Russia, and the Algiers event.
- **Learn:** larger state changes and refactoring.
- **Finish line:** Belgium can become independent, stay Dutch or cause a wider war. A split never loses or duplicates people, land, money or debt.

### Step 11: Complete Stage A
- **Build:** a clear `ratatui` interface, the full opening, automated runs, and the landless-society and space-map test mods.
- **Learn:** interfaces, automation and profiling.
- **Finish line:** every item in the blueprint's Stage A checklist passes, including tests on Windows, Mac and Linux and five new players.

---

## Progress log
Add a line after each step.

| Step | Finished | Hardest idea | What changed in the design |
|---|---|---|---|
| 1 | 2027-01-01 |Becuase Money needs currencies. And two different currencies cannot have arithmatic done directly. Thats why its not just an i64. i64 makes the math exact, while Money gives the number meaning i.e. You can't mix Money with population etc. | People and money use separate accumulators. Money has no `+` or `-` operators, only checked methods. |
| 2 | 2027-01-01, documentation comments still to add | *You fill this in* | One world can hold several named maps. Ties between routes are settled backward from the destination. |
| | | | |
