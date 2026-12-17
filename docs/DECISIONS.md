# Azimuth — Project Decision Record

***Status***: Living document · ***Last updated***: 2026-12-17 · ***Project***: Azimuth — a version-aware Geometry Dash launcher

---

## 1. Context

Geometry Dash spans ***v1.0 (2013) → v2.2091 (2026)***, plus spinoffs (Meltdown, Subzero, World, Lite). Each era changed save formats, physics, and mod support. Existing tooling is fragmented: `gdlib` covers modern saves only, Geode is version-locked, and old versions have no loader at all.

Prior art we're inspired by:

- ***Horizon (Minecraft)*** — a Rust reimplementation whose launcher is a thin, reliable control plane.
- ***Cadence*** — a from-scratch Rust reimplementation of GD 2.2091; proves physics-matching is possible, but for one version.
- ***gdclone*** — Bevy-based alternative client.

## 2. Goals

- Support launching ***GD 1.0 → 2.2091*** and spinoffs from one tool.
- Manage saves safely across eras (detect, back up, never corrupt).
- Handle mod loaders correctly per version (Geode where applicable, vanilla elsewhere).
- Be a ***reliable control plane*** — deterministic, logged, recoverable.
- ***Eventually cover the full reimplementation path in Rust*** — across versions, not just one. Sequenced after the launcher, not abandoned.
- Share one rendering/UI stack (GPUI) between launcher and the experimental client.

## 3. Non-Goals (for v1)

- Distributing game binaries or assets.
- Online/leaderboard integration as a third-party client.
- Bundling or shipping RobTop's files in any form.
- Shipping the Rust client as a stable, user-facing feature in v1 (deferred, not excluded).

## 4. Decisions

### D1 — Name: Azimuth

Same celestial family as Horizon; an azimuth is the bearing you set before you move — apt for a launcher. ***Azimuthal*** is reserved as an adjective/CLI sub-brand.

### D2 — Launcher-first; full reimplementation is a committed, sequenced goal

Azimuth v1 spawns the user's original executable as the stable path. The Rust reimplementation is a ***real target we intend to cover*** — including the 1.0–2.2091 range and spinoffs — but it is ***sequenced after the launcher***, not attempted first.
Rationale: sequencing, not impossibility. The launcher's infrastructure (version registry, profile isolation, save layer, asset import) is exactly the foundation a client needs, so nothing built now is wasted. Starting with the client would stall version coverage for a year before the first useful release. Experimental work is feature-flagged and starts with a single version (likely 2.2091), then widens.
Promotion rule: moving any client version from experimental to stable requires a new ADR.

### D3 — Bring-your-own-files

The launcher ships ***no game binaries, assets, or saves***. Users point it at their own installs. Enables legal defensibility and keeps the project out of distribution territory.

### D4 — Version-isolated profiles

Every version/spinoff is a `GameProfile` with its own install path, save path, loader config, and launch manifest. A 1.9 session can never contaminate a 2.2091 save.

### D5 — Save policy: detect → back up → dispatch

1. Read the save's `binaryVersion` header before touching anything.
2. Back up unconditionally.
3. Dispatch to our ***forked*** `gdlib` for 2.2+ and custom decoders for 1.x/2.0/2.1 (XOR `0xB` → URL-safe Base64 → gzip; schema varies by era).
4. Refuse to write a save whose format isn't fully supported.

Fork rationale: upstream `gdlib` does not support old save versions, decodes Windows/Linux only, is not guaranteed for spinoff saves, and its maintenance cadence is outside our control. Forking lets us add legacy-era decoders, extend platform support, and pin behavior against our version registry.

### D6 — Loader strategy is an enum, not a special case

`Vanilla - GeodeStable` (2.2081), `GeodeV6` (2.2091) - `LegacyLoader`.
The launcher selects based on profile version + detected loader state, and always exposes a vanilla escape hatch.

### D7 — Launch manifests as the reliability layer

Before every spawn, write a manifest: version, executable path + hash, save hash, loader version, env. On failure, diff against the last known-good manifest. This is the Horizon "differential harness" idea applied to launches.

### D8 — Workspace layout

```
azimuth/
├── core/      # version registry, profiles, manifests
├── saves/     # version-aware save parsing + backup (wraps forked gdlib)
├── game/      # loader detection, launch strategies
├── import/    # importing game files (APK / depot / archive)
└── gui/       # GPUI frontend
```

Crate names take the workspace name as a prefix at the Cargo level (e.g. `azimuth-core`) but the directory layout stays flat and prefix-free.

### D9 — Fork `gdlib`

We maintain our own fork of `gdlib` under the Azimuth org rather than depending on upstream directly. The fork is the save-layer dependency for `saves/`.
Divergence goals: legacy-era decoders (1.x/2.0/2.1), broader platform decode support, spinoff-save handling where feasible, and version-registry alignment.
Sync policy: track upstream for bugfixes; rebase our patches on top; tag fork releases against the GD version we support.

### D10 — GPUI for rendering and UI

We use ***GPUI*** (Zed's GPU-accelerated Rust UI framework) as the rendering/UI stack for both the launcher frontend (`gui/`) and the experimental client's renderer.
Rationale: one stack across both tracks — the launcher and the future client don't diverge into separate UI toolkits. GPUI gives GPU-accelerated rendering, a retained element tree, and an entity/context model that suits a tool-style launcher panel layout.
Caveats to plan around: GPUI is pre-1.0 with thin documentation, is oriented toward desktop application UI rather than game scenes, and has no built-in game loop or scene graph. The experimental client will need its own fixed-timestep loop, ECS (or equivalent), and sprite/batch layer on top of GPUI's GPU context — or a `wgpu` path where GPUI's abstraction doesn't fit. The choice is isolated in `gui/`, so a fallback remains possible.

## 5. Legal & Policy Stance

- RobTop's ***leaderboard guidelines*** prohibit gameplay modification — not sideloading. Azimuth does not modify gameplay and launches the real client, which talks to real servers.
- ***Sideloaded APKs are a policy gap, not a green light***. Operational risks: signature mismatch breaks cloud saves/updates; repacked APKs are a documented malware vector.
- ***Mitigation***: verify APK signing certificates against RobTop's known key before use; never redistribute; never modify a save format we don't fully understand.
- The ***reimplementation track*** is a fan project: BYO files, no asset distribution, no stats submission, explicit "not affiliated with RobTop" stance.

## 6. Risks

| Risk | Mitigation |
|------|------------|
| Fork diverges from upstream gdlib | Sync policy in D9; keep patches small and documented |
| gdlib breaks on a future GD patch | Pin + vendor; keep a minimal fallback decoder path |
| Geode version churn | Strategy enum + capability detection, not hardcoded versions |
| Legacy save schema unknown | Ship read-only viewer first; never write |
| Reimplementation scope creep | D2 sequencing; feature flag; new ADR to promote |
| GPUI pre-1.0 instability / thin docs | Isolate in gui/; pin version; keep wgpu fallback for client rendering |
| GPUI has no game loop / scene graph | Client supplies its own fixed-timestep loop and ECS; GPUI only for GPU context + UI |
| Version data staleness | Registry lives in data files, not code; easy to correct |

## 7. Open Questions

- Exact `binaryVersion` map per era (verify: 2.001 → 27; 2.2+ → 47/48).
- Which legacy eras get write support vs. read-only?
· Spinoff save handling — separate decoders or shared subset?
- Does `import/` support Steam depot import in v1, or archive/APK only?
- Licensing (proposed: MIT OR Apache-2.0, matching `gdlib`).
- Which version the client targets first, and what gates "experimental" (feature flag, separate binary, or branch)?
- For the client renderer: GPUI's GPU context end-to-end, or `wgpu` directly with GPUI only for menus?

## 8. Roadmap

***Phase 1 — Foundation***: workspace scaffold, `GameProfile` + registry (1.0, 1.9, 2.0, 2.11, 2.2091), GPUI shell, vanilla launch.

***Phase 2 — Saves***: fork `gdlib`, integrate for 2.2+, format detection, backup/restore UI.

***Phase 3 — Loaders & spinoffs***: Geode detection + strategies, spinoff profiles, legacy save research.

***Phase 4 — Reliability***: launch manifests, session logs, diff-on-failure.

***Phase 5 (experimental track, feature-flagged)***: prototype a Rust client for one version on GPUI; evaluate physics fidelity against the real game.

***Phase 6 (long-term)***: widen the client across versions toward full 1.0–2.2091 + spinoff coverage.
