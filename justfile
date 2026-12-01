# verse-8vt
# Verse developer tasks. Run `just` to list them.
set shell := ["sh", "-cu"]

app := "target/Verse.app"

# List recipes
default:
    @just --list --unsorted

# --- Build and run ---------------------------------------------------------

# Debug build
build:
    cargo build

# Optimized build
release:
    cargo build --release

# Run the app against the real library
run *args:
    cargo run -- {{ args }}

# Type-check without producing a binary
check:
    cargo check --all-targets

# --- Quality ---------------------------------------------------------------

# Run the Rust tests (pass a filter, e.g. `just test poetry_forms`)
test *filter:
    cargo test {{ filter }}

# Format the code
fmt:
    cargo fmt

# Fail if formatting would change anything
fmt-check:
    cargo fmt --check

# Lint with clippy (reports warnings; the code has existing ones, so it won't fail on them)
lint:
    cargo clippy --all-targets

# Lint strictly: any clippy warning fails (will fail until existing warnings are fixed)
lint-strict:
    cargo clippy --all-targets -- -D warnings

# Everything CI would run: format, type-check, tests
ci: fmt-check check test

# --- macOS bundles ---------------------------------------------------------

# Build the Finder-launchable development bundle at target/Verse.app (unsigned)
bundle:
    scripts/bundle-macos.sh

# Build the bundle, then open it
open: bundle
    open {{ app }}

# Build the isolated native workflow-test app with a disposable library
workflow-test *flags:
    scripts/native-workflow-test.sh {{ flags }}

# Build the assistant-experiment test bundle
assistant-test:
    scripts/bundle-assistant-test-macos.sh

# Regenerate assets/Verse.icns from the icon script
icon:
    scripts/make-app-icon.sh

# --- Dependencies and docs -------------------------------------------------

# Open the API docs for this crate
doc:
    cargo doc --no-deps --open

# Update Cargo.lock within the pinned version constraints
update:
    cargo update

# --- Cleaning --------------------------------------------------------------

# Remove built .app bundles only (keeps the cargo build cache)
clean-bundles:
    rm -rf {{ app }} "target/Verse Assistant Test.app"

# Remove disposable workflow-test apps and libraries from /tmp
clean-tmp:
    rm -rf /tmp/verse-workflow.* /tmp/verse-swift-cache

# Remove all build output (target/ and /tmp test files); never touches your library
clean: clean-tmp
    cargo clean
