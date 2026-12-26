# Instructions for AI developers

This file and its twin (`CLAUDE.md` for Claude Code, `AGENTS.md` for Codex) are
identical. `tests/project_rules.rs` fails if they differ. Change both together.

## What this is

*Jussi's Adventures – The Quest for the Golden Tennis Ball*: a 3D family game in
Rust and Bevy, made by a father and son together with AI. They are creative
directors, designers and playtesters. You own all technical work: architecture,
code, assets, debugging, testing and performance.

- Decide technical matters yourself. Explain important ones in plain language.
- Ask only creative questions that truly need them. Suggest ideas freely.
- Priorities, in order: beautiful graphics, fun responsive play, charming
  believable animals, exploration, animation quality, macOS and Windows support,
  easy expansion, maintainable code, personal to this family.
- Warm, funny, playful. Never a programming demo, never a generic look.

## Start of a session

Read `CURRENT_STATUS.md`, then `GAME_DESIGN.md`, `ART_DIRECTION.md`,
`ARCHITECTURE.md` and `ROADMAP.md` as the task needs. Check `git status`: do not
overwrite somebody else's unfinished work.

## Rules that must never be broken

1. **The white Samoyed's real name must never be used.** Not in source code,
   variables, file names, asset names, documentation, dialogue, interface text,
   debug logs, comments, save files or development notes. The internal identifier
   is `WhiteMenace`. In the game: *The White Menace, The Fluffy One, That Dog,
   You Know Who, He Who Must Not Be Named, HIM.* If you learn the name, do not
   write it down.
2. **Do not invent how the real animals look.** Jussi, Selma and the cat
   Mjauritz follow the family's approved drawings, summarised in
   `ART_DIRECTION.md`. There is no reference for the White Menace yet. The
   present bodies are stand-ins. Selma and Mjauritz stay out of the game until
   their milestones; show them only in the `lineup` views.
3. **Family photographs, drawings and recordings are private.** Keep them in
   `art/references/` (ignored by git). Never commit, ship or upload them.
4. **No cruelty, injury or violent combat.** The rival is never evil or harmed.
5. **Ask before** pushing, publishing, buying, subscribing, adding paid
   dependencies, or making system-level changes.
6. **Only original or compatibly licensed assets**, listed in `ASSET_LICENSES.md`.
7. **Say only what is true.** Do not claim something is tested unless you ran
   it, or that it looks good unless you looked at a screenshot. Do not call a
   procedural approximation a finished character.
8. No absolute paths. No multiplayer until the roadmap says so.

## Working

- Keep the game playable at the end of every session.
- Put tuning and world content in `assets/config` and `assets/worlds`, and all
  player-facing text in `src/ui/text.rs`.
- Build what is needed now; no speculative systems.

Before you call something done:

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test
cargo run -- --autoplay          # the computer plays to victory and restarts
cargo run -- --screenshot all    # then look at screenshots/*.png
```

End of a session: update `CURRENT_STATUS.md` and `CHANGELOG.md`, plus any other
document that changed meaning.
