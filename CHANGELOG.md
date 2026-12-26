# Changelog

Earlier versions are described in the [README](README.md#install) and on their [release pages](https://git.syntaxbyexample.com/intpa/ssbu-tile-cursor/releases).

## v0.2.4

- Fixes a memory error. Each time the plugin created a thread or a condition variable (which threads use to wait for each other), it wrote past the end of the memory it had reserved. This could cause rare random crashes. The plugin is now built with a corrected standard library.
- No other feature or behaviour changes beyond 0.2.3's below.

## v0.2.3 (not released on its own; included in v0.2.4)

- In an eight-seat Local Wireless character select, tile selection reads your own hand, panel and coin instead of assuming seat zero.
- When your hand disappears from the character select, the plugin stops filtering cursor input.
