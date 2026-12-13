# Contributing to PureSweep

Thank you for helping make **PureSweep** the best open-source disk cleaner for everyone!

## Ways to Contribute

1. **Add Safe App Cache Rules (`src-tauri/src/junk.rs`)**
   - Know a popular app that silently accumulates gigabytes of safe-to-delete cache? Add a rule with clear `title_en`/`title_ru` and `safety_note_en`/`safety_note_ru`.
   - **Golden Rule:** Never target directories containing user credentials, browser cookies, chat histories, save games, or project source files.
2. **Safety Shield Tests (`src-tauri/src/safety.rs`)**
   - Every new OS protection rule should come with a unit test under `#[cfg(test)]`.
3. **UI & Translations (`src/i18n/translations.ts`)**
   - Keep explanations friendly for non-technical users!

## Development Workflow

```bash
# 1. Install frontend dependencies
npm install

# 2. Run Rust unit tests
cd src-tauri && cargo test && cd ..

# 3. Build frontend TypeScript & bundle check
npm run build

# 4. Launch desktop app in live-reload mode
npm run tauri dev
```
