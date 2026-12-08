# Vintner

<p align="center">
  <img src="assets/vintner.png" alt="Vintner mascot" width="320">
</p>

**The desktop environment brewed from Cider.**

Vintner is an application built on top of [Cider](../Cider), the graphical
presentation layer for the Malus family.  Cider supplies the engine
(canvas, windows, focus/Z-order); Vintner supplies the desktop policy
(taskbar, launching, click-to-focus, an application model).

```
  Vintner  desktop environment    ← this repo (application)
     ↓ depends on
  Cider    graphics stack         ← library
     ↓
  Maluk    system layer
  Malus    kernel
```

## Why a separate repo

Cider is a **library**: anyone can use its window engine with any renderer.
Vintner is a **desktop**: an opinionated application of that library.  If
they lived together, developers wanting a different desktop would have to
fork out the demo — exactly the problem this split avoids.

To build your own desktop: `cargo add cider` (or depend on this repo) and you
start with the full engine, no separation work.

## Quick start

```sh
mise trust
mise run test       # 7 shell tests
mise run preview    # renders vintner.ppm after a scripted session
```

The scripted session boots two windows, focuses one, launches a third,
clicks empty space and advances three ticks — the rendered PPM shows the
result.  Convert it with:

```sh
python3 -c "from PIL import Image; Image.open('vintner.ppm').save('vintner.png')"
```

## Architecture

| Layer | Repo | Responsibility |
| :--- | :--- | :--- |
| Desktop shell | **Vintner** | Taskbar, launching, events, app model |
| Graphics engine | Cider | Canvas, windows, focus/Z-order, hit-test |
| Display backends | Cider | VGA mode 13h (experimental), host PPM |
| System | Maluk | Filesystem, user programs |
| Kernel | Malus | Scheduler, paging, syscalls |

The shell is renderer-agnostic: `Shell::paint` writes through a sink
`FnMut(x, y, colour)`.  The host preview implements it with a PPM buffer; a
real framebuffer backend implements it with `vga13::paint` instead.

## Status

Vintner 0.1.0 is a runnable **application framework**: taskbar, multiple
windows, click-to-focus, window launching/closing and an event model.  No GUI
toolkit dependency, no libc assumption — the host preview works anywhere
Rust runs.  Real hardware display is inherited from Cider's backends.

## License

GPL-3.0-only. See [LICENSE](LICENSE).
