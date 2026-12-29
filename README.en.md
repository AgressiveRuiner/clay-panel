# ClayPanel

[Русский](README.md) · **English** · [Română](README.ro.md)

A dark control panel for Windows 11. One Rust exe, no installation, no administrator rights.

![Home](docs/home.png)

- The eight familiar sections and every item of the standard panel
- Search across the items and Windows' own tasks. Just start typing
- Panels of other programs get their own section
- Recent items, disk space and memory

Windows itself changes the settings: the program opens its pages. If the Settings app has a page, that one opens, otherwise the classic window. A shield marks items that run as administrator.

## Running

Start `claypanel.exe`. `install.cmd` adds a Start menu shortcut, `install.cmd -Remove` removes it. The standard panel is left alone.

Keys: arrows and Enter pick a result, Esc clears the search and goes home.

`claypanel.exe --report file.json` writes which items this Windows has. Read only.

## Building

`cargo build --release`

MIT license. Onest font: SIL Open Font License, `assets/OFL.txt`. Not affiliated with Microsoft.
