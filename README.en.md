# ClayPanel

[Русский](README.md) · **English** · [Română](README.ro.md)

A dark control panel for Windows 11. One Rust exe, no installation, no administrator rights.

![Home](docs/home.png)

![](docs/programs.png)

![](docs/mouse.png)

- The eight familiar sections and every item of the standard panel
- Search across the items and Windows' own tasks. Just start typing
- Panels of other programs get their own section
- Recent items, disk space and memory

Mouse, keyboard, power, File Explorer, visual effects, sound schemes, formats, clocks and Sticky Keys are set right in the program: changes apply at once and can be undone. There are also searchable lists of programs, services, connections and saved passwords with the actions you need. For the rest it opens the page in the Settings app, or the classic window if there is none; those items are listed separately. A shield marks items that run as administrator.

## Running

Download `claypanel.zip` from the [releases](https://github.com/AgressiveRuiner/clay-panel/releases/latest), unpack it and start `claypanel.exe`. `install.cmd` adds a Start menu shortcut, `install.cmd -Remove` removes it. The standard panel is left alone.

Keys: arrows and Enter pick a result, Esc clears the search and goes home.

`claypanel.exe --report file.json` writes which items this Windows has. Read only.

## Building

`cargo build --release`

MIT license. Onest font: SIL Open Font License, `assets/OFL.txt`. Not affiliated with Microsoft.
