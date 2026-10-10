# Migration Guide (0.4 to 0.5)

1. Rename `[store]` to `[workspace]` in `appleseed.toml`.
2. Regenerate `appleseed.lock` with `appleseed lock --refresh`.
3. Verify with `appleseed doctor --strict`.
