---
title: Open-Source Grand Strategy Simulation Engine — Ideation Blueprint
date: 2026-12-31
status: ideation
tags:
  - gamedev
  - grand-strategy
  - rust
  - godot
  - architecture
  - modding
  - open-source
aliases:
  - GSG Engine Blueprint
  - Universal Historical Simulation Engine
---

# Open-Source Grand Strategy Simulation Engine
> **Vision:** A modular, open-source, data-driven historical and speculative simulation platform uniting deep systems for **population and economy, characters and dynasties, diplomacy and trade, industrial warfare, shadow influence, physical supply lines, and emergent history**, with first-class support for total-conversion mods, including **fantasy mechanics** and future **space layers**.

---

## 1. Thought Process & Design Philosophy

Most grand strategy engines fail to generalize because they bake game-specific assumptions into the core binary:
1. `Player == Landed Country` (breaks landless orders, megacorporations, secret societies, and adventurers).
2. Hardcoded resources (`gold`, `manpower`, `mana`), forcing modders to hijack unrelated systems to add new mechanics.
3. Tight coupling between **simulation topology** and **map visuals** (making dual spherical/flat maps, underground layers, or galaxy layers painful).
4. Heavy object-oriented designs that stall on CPU cache misses during late-game pop/economy updates.

**Core Design Mantra:**
> *Build a **generic, headless simulation engine** where the historical base game is simply **Mod #0** (`base_game/`). Everything—from France and the East India Company to an underground city's magic tower or an interstellar travel network—runs on the same small set of composable primitives.*

---

## 2. Technology Stack & Architecture Recommendation

Because grand strategy games are overwhelmingly **CPU-bound and data-bound** (minimal physics, massive state updates, dense UI), the architecture prioritizes simulation speed, memory layout, and clean separation of concerns.

| Option | Stack | Verdict |
| :--- | :--- | :--- |
| **Hybrid (Chosen)** | **Godot 4.x (UI & Map Shaders) + Rust (`godot-rust` GDExtension)** | Best balance of development speed and performance. Godot provides mature UI/rendering tools; Rust handles deterministic multi-threaded simulation cleanly. |
| **Pure ECS Engine** | Rust + Bevy | Strong built-in parallelism, but lacks a mature visual editor and faces frequent pre-1.0 API churn. |
| **Custom Engine** | Rust (or C++20) + `wgpu`/Vulkan + `egui`/Slint | Purest long-term control, but costs 6–12 months of windowing, font rendering, and UI plumbing before gameplay begins. |

### The One-Way Architectural Boundary
```
[ Pure Rust Simulation Core ]
  - Headless, Deterministic, Fixed-Point Math
  - Zero Godot / Rendering / UI Imports
         │
         ▼  (emits Dirty Entity IDs + Animation/UI Events)
[ Godot 4 Presentation Layer ]
  - Map Shaders (Sphere ↔ Flat Toggle)
  - Data-Driven UI Panels & Slot Injection
  - Input Handling & Audio
```
**Why this matters:** The entire simulation can run headless in a terminal for automated 500-year CI balance tests, AI-vs-AI observer runs, or dedicated multiplayer servers.

---

## 3. Dual Spherical / Flat Map & Multi-Layer Graph

To support both a **3D globe** and a **classic 2D flat map** (plus future *underground* or *space* layers):

* **Simulation Layer (Abstract Graph):** Provinces/locations are pure graph nodes connected by typed edges (`land`, `river`, `strait`, `sea_lane`, `hyperlane`, `portal`). The simulation never cares about pixels or latitude/longitude.
* **Graph Layers:**
  * `Layer 0`: Surface (Earth / Fantasy World)
  * `Layer 1`: Subterranean (underground cities and cave networks)
  * `Layer 2`: Orbit / Galaxy
  * **Portal Edges** seamlessly connect nodes across layers (e.g., mountain gates or starports), so pathfinding (`A*`), trade, and logistics work identically across layers.
* **Rendering Layer (Projection Shader):**
  * Use a single **Province ID Texture** (each pixel's RGB encodes a unique `LocationId`).
  * **Spherical Mode:** Map the ID texture onto a geodesic/UV sphere mesh with custom shaders for borders, elevation, and fog of war.
  * **Flat Mode:** Render the exact same ID texture onto a horizontally wrapping flat quad. Toggling views swaps the camera and shader—game state never changes.

---

## 4. The 7 Core Engine Primitives

Every planned mechanic maps cleanly onto **7 unified Rust structures/systems**:

### 4.1 `Actor` + `ControlSlot` (Play *Anything*, Landed or Landless)
Eliminates the `Player == Country` restriction. Every playable or AI-controlled entity is an `Actor` with an `actor_type`, `resources`, `variables`, `treaties`, and `cabinet`.

| Playable Archetype | Owns Land? | Core Gameplay Loop | Presence Mechanism |
| :--- | :--- | :--- | :--- |
| **Country / Empire** | Yes | Sovereignty, laws, taxation, large-scale war | Directly controls `Location` nodes |
| **Company** | Optional | Market share, dividends, monopolies | Owns `Building` instances inside foreign nations |
| **Religious Order (Templars)** | Optional | Crusades, banking, faith conversion | Holds Chapterhouses/Commanderies via treaties |
| **Secret Society (Illuminati)** | No | Influence, espionage, infiltrating courts | Holds hidden `Building` cells + `ControlSlots` |
| **Character** | Optional | Prestige, titles, dynasty, adventuring | Tied to a `Location` or `Court`, leading expeditions |

* **Shadow Control (`ControlSlot`):** Data-driven control slots attached to Actors/Locations (`Executive`, `Finance`, `Media`, `Military`, or mod-defined slots like `High Mage Council`). Landless societies and megacorps can seize slots inside sovereign nations without annexation.

### 4.2 `Location` + `Building` (Multi-Ownership & Foreign Investment)
Decouples a building's **physical location** from its **owner**:
```toml
[building_instance]
type = "iron_mine"
location_id = 402                # Ruhr (physically located here)
owner_actor_id = "krupp"         # Collects profits / dividends (can be foreign!)
state_controller_id = "prussia"  # Collects tariffs / enforces local laws
visibility = "public"            # public | chartered | secret (for societies)
```
* **Territory State Machine:** `Uncolonized → Occupied → Claimed → Territorial → Integrated`, scaling taxes, conscription, and assimilation.
* **Emergent Drama:** Nationalizing a foreign-owned mine simply flips `owner_actor_id`, automatically triggering diplomatic incidents or casus belli.

### 4.3 `Pop` & Economic Simulation
* **Structure of Arrays (SoA):** Pops are stored in contiguous flat vectors (`pop_sizes`, `pop_wealth`, `pop_literacy`, `pop_religion`, `pop_culture`, `pop_location`, `pop_profession`, `pop_militancy`).
* **Market Hubs:** Goods (raw materials and industrial outputs) clear supply/demand monthly through regional Market Hubs rather than tracking every cart globally.
* **Religion & Culture:** Traits/modifiers tied directly to Pop demographics, conversion resistance, doctrines, and holy sites.
* **Dynamic Interest Groups & Laws:** Pops contribute political influence to Estates/Interest Groups (`Landowners`, `Clergy`, `Industrialists`, `Mage Circles`). Laws alter actual simulation rules (who can own buildings, foreign investment legality, magic bans).

### 4.4 `Flow Network` (Supply, Trade, Diffusion & Information Latency)
One graph-flow engine powers four major mechanics simultaneously:
1. **Physical Military Logistics:** Depots push Supply Points outward along roads, rails, rivers, and sea lanes bounded by `edge.capacity`. Cutting a mountain pass starves an army.
2. **Economic Trade:** Goods route from extraction nodes to Market Hubs along lowest-cost edges.
3. **Diffusion:** Plagues (such as the Black Death), literacy, revolutionary ideas, and **Institutions** spread organically along high-traffic corridors.
4. **Information Latency & "Fog of Truth":** Separates **Ground Truth** from **Actor Perception** (timestamped snapshots with confidence scores). Early-era orders and news take weeks to travel; telegraphs/radio/subspace comms shrink latency. Espionage feeds degraded or false perception.

### 4.5 `Organization` + `Situation / Incident`
* **International Organizations:** Meta-Actors (HRE, Catholic Church, League of Nations, or an interstellar council) defined by membership rules, weighted voting laws, shared dues, and collective treasuries.
* **Unified State Machine:** One generic `Situation` engine handles:
  * **Events (Atomic):** Instant triggers (`condition → options → effects`).
  * **Situations (Local/Individual):** Multi-stage progress bars attached to one Actor/Location (*exploring ruins, expanding an underground city, long-term national stories, internal disasters, archaeological digs*).
  * **Incidents (International/Shared):** The same state machine shared across multiple Actors pushing a meter toward competing resolutions (*Thirty Years' War, an opium trade crisis, a galaxy-wide invasion*).

### 4.6 `DealItem` + `Cabinet` (Negotiated Diplomacy & Bureaucratic Friction)
* **Dynamic Trade Deals:** A single negotiation window evaluates a bundle of `DealItem` enums using the AI's utility scorer:
  * `TransferLocation(location_id)`
  * `TransferBuilding(building_id)` (foreign buyouts/concessions)
  * `GrantControlSlot(slot_id)` (shadow control)
  * `ResourceFlow(resource_id, amount, duration)`
  * `MarriageOrCharacter(character_id)`
  * `ShareIntel(perception_snapshot_id)`
* **Bureaucratic Friction:** Every `Actor` has a `Cabinet / Council` of Characters. Orders, law changes, and tax collection pass through bureaucratic capacity determined by council competence, loyalty, and alignment.

### 4.7 `Chronicle` + `Mod VFS` (Emergent History & Base Game as Mod #0)
* **Chronicle Engine:** Append-only compact event structs (`tick: u32`, `event_kind: u16`, `primary_actor: u32`, `secondary_actor: u32`, `location: u32`, `magnitude: i32`)—zero strings in the hot loop. Formats into readable history only when opened in the UI, and feeds dynamic grudges/hooks into missions and events.
* **Chronological Start Dates:** History files store a baseline year (e.g., `1337`) plus dated delta overrides (`history/provinces/`, `history/characters/`, `history/actors/`). Replaying deltas up to any bookmark reconstructs that start date.
* **Mission Trees:** Pure directed acyclic graphs (DAGs) defined in TOML/RON with `prerequisites`, `triggers`, and `effects`.

---

## 5. Hybrid Warfare System (Era-Adaptive & Space-Ready)

Bridges 14th-century stacks, 20th-century frontlines, and space fleets without switching engines:

* **Early Era:** Discrete army stacks maneuvering node-to-node. Battles resolve through tactical phases (`Skirmish → Melee → Pursuit`) with unit-on-unit counters and flanking.
* **Late Era:** Military doctrines unlock automated **Frontlines & Offensive Arrows**. Divisions simply automate distribution across connected border nodes using the exact same underlying province-to-province combat engine.
* **Naval / Space Theater:** Fleets operate over **Region Clusters** (Sea Zones or Star Clusters) executing high-level missions (`Patrol`, `Convoy Raiding`, `Blockade`, `Strike Force`, `Naval Invasion`). Flipping the graph ratio from 80% land nodes to 95% hyperlane/space nodes transforms the game into a space grand strategy game natively.

---

## 6. "Base Game as a Mod" & Total-Conversion Moddability

Modding is not an afterthought—the **base game is literally `mods/base_game/` ("Mod #0")**.

### 4 Generic Modding Primitives
1. **Generic Resource Pools:** Gold, Manpower, Stability, *Mana*, *Workshop Capacity*, *Refined Metals*, and *Social Cohesion* are all identical named numeric pools defined in `.toml` files attached to Scopes.
2. **Dynamic Key-Value Components:** Mods register arbitrary typed variables (`flags`, `counters`, `tags`, `lists`) on any entity (e.g., an underground city's `dig_level`), automatically handled by save/load serialization.
3. **Central Modifier Pipeline:** All calculations query a tagged Modifier Graph—mods register new modifier keys (e.g., `evocation_spell_power`, `subterranean_attrition`) without recompiling Rust.
4. **Data-Driven UI Slot Injection:** Godot screens expose named slots (`slot:topbar_resources`, `slot:province_tabs`, `slot:country_mechanics`). Mods *append* declarative UI cards or `.tscn` scenes without overwriting core files—eliminating mod conflicts.

### Virtual File System (VFS) & Scripting
* **Load-Order Overlay:** A mod's `common/goods/iron.toml` cleanly overrides or patches the base game's file.
* **Static Data:** `TOML` / `RON` (with JSON Schema validation for editor autocomplete).
* **Dynamic Hooks:** Embedded **Lua (`mlua`)** for events, triggers, UI button callbacks, and scripted effects (`on_monthly_tick`, `on_battle_won`, `on_situation_stage_complete`), with console **hot-reloading** (`reload_scripts`).
* **Performance Escape Hatch:** Optional **WASM (`wasmtime`)** plugins later for heavy total-conversion math running at near-native speed inside a safe sandbox.
* **Declarative AI Utility:** Actions declare outcome tags (`+gold`, `+threat`, `+mana`), and AI `Personas` weight them—so the AI automatically uses mod-added buildings, spells, and corporations without custom AI code.

---

## 7. Unified Tick Loop

| Frequency | Systems Updated |
| :--- | :--- |
| **Hourly / Sub-daily** | Army/fleet movement, frontline adjustments, information latency packets |
| **Daily** | Unit-on-unit tactical battles, attrition, supply flow updates, reinforcements, **1/30th bucketed Pop/Economy slice** |
| **Weekly / Monthly** | Market hub clearing, trade flow routing, building dividends, foreign tariffs, pop migration/merging |
| **Quarterly / Yearly** | Character aging/health/inheritance, Interest Group influence shifts, mission tree evaluation, institution checks |

---

## 8. Performance & Engine Optimizations (Day 1 Requirements)

1. **Data-Oriented Design (SoA):** Flat contiguous `Vec<T>` arrays for Pops, Locations, and Buildings to maximize L1/L2 CPU cache hit rates (10x–50x faster than OOP heap objects).
2. **Generational Indices & Zero-Alloc Hot Loop:** Refer to entities strictly via integer slots (`u32`/`u64`). Pre-allocate scratch buffers for pathfinding and market clearing at startup.
3. **Fixed-Point Deterministic Math:** Use scaled integers (`i64`, e.g., scale `10_000`) and seeded PRNG (`ChaCha8`) to eliminate floating-point desyncs in lockstep multiplayer and CI tests.
4. **30-Day Bucketed Parallel Ticks:** Shard Pops/Locations by `id % 30 == day_of_month` to avoid a "monthly stutter," where all updates land on the same day. Parallelize disjoint updates with `rayon`, merging cross-location side effects (migration/trade) deterministically.
5. **Dirty-Flag Propagation:** Cache derived values (tax, production). Push only changed entity IDs across the Rust → Godot boundary.
6. **Copy-on-Write (CoW) Overlays:** Lightweight diff layers allow instant "what-if" tooltips (*"What happens if I build this Iron Mine?"*) and AI lookahead without cloning world state.
7. **Pop Consolidation ("Merging") & Hierarchical Pathfinding (HPA\*):** Auto-merge tiny splinter pops sharing `(location, culture, religion, job)` below a threshold to prevent late-game collapse. Use region-level abstract graphs for fast long-distance pathfinding.

---

## 9. Phased Development Roadmap

- [ ] **Phase 0: Headless Rust Sandbox**
  - Set up Cargo workspace, VFS mod loader, TOML/RON & Lua (`mlua`) parsers, and fixed-point math helpers.
  - Build the 7 core structs on a 20-province fictional graph.
  - **Fantasy Mod Benchmark Test:** Implement a fake `Wizard Tower` draining a mod-defined `mana` resource and advancing a `dig_level` Situation purely inside `mods/test_magic/` without touching `src/`.
- [ ] **Phase 1: Interactive Globe & Flat Map (Godot 4 Bridge)**
  - Connect Rust core via `godot-rust` GDExtension.
  - Implement Province ID texture, border shaders, camera controls, and instant **Sphere ↔ Flat Map toggle**.
  - Build data-driven Province/Actor panels with UI Slot Injection and nested tooltips.
- [ ] **Phase 2: Warfare, Diplomacy & Characters**
  - Add army stacks, HPA\* pathfinding, physical supply lines, and tactical unit-on-unit combat.
  - Wire up Characters, Cabinets, `ControlSlot` shadow control, and `DealItem` dynamic trade negotiation.
  - Implement DAG Mission Trees loaded from data files.
- [ ] **Phase 3: Historical Bookmarks & Late-Game Expansion**
  - Add chronological delta history loader for multiple start dates.
  - Add naval/space mission regions and doctrine-unlocked frontline automation.
  - Add automated CI observer test suite (500-year headless stress runs).

---

## 10. Open Questions to Explore Next
- [ ] Exact Cargo workspace crate split (`engine_core`, `engine_mod`, `engine_sim`, `engine_godot_bridge`, `engine_cli`).
- [ ] Formal TOML/RON schema drafts for `Actor`, `Building`, `ControlSlot`, and `Situation`.
- [ ] Map authoring pipeline (tooling to paint Province ID maps, heightmaps, and graph edges cleanly for both base game and modders).