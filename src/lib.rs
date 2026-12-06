// SPDX-License-Identifier: GPL-3.0-only
//! Vintner — the desktop environment brewed from Cider.
//!
//! Cider provides the framebuffer engine and window primitives.  Vintner
//! adds the desktop-level policy: a taskbar, window launching, focus by
//! click, and a simple application model.  Swap the renderer and the same
//! desktop runs on a host preview or a real framebuffer.
//!
//! `no_std` on purpose: the same shell links into a host preview binary or
//! into the Malus kernel, where there is no standard library.

#![no_std]

use cider::gfx_core::{colour, Desktop as Core, Rect};

pub const WIDTH: usize = 320;
pub const HEIGHT: usize = 200;
pub const TASKBAR_H: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Click(usize, usize),
    Launch { title: &'static [u8], body: u8 },
    Close(u32),
    Tick,
}

#[derive(Debug)]
pub struct Shell {
    pub core: Core,
    pub ticks: u64,
    pub clicks: u64,
    pub launches: u64,
    pub status: [u8; 40],
    pub status_len: u8,
}

impl Shell {
    pub fn new() -> Self {
        let mut core = Core::new();
        // taskbar is not a Cider window — Vintner paints it directly so
        // Cider stays a generic library with no desktop-specific concepts.
        core.bar = colour::BLUE;
        Self { core, ticks: 0, clicks: 0, launches: 0,
               status: [0u8; 40], status_len: 0 }
    }

    /// Minimal boot: two default windows so the desktop is never empty.
    pub fn boot(&mut self) {
        let _ = self.core.open(b"Welcome", Rect::new(12, 20, 130, 80), colour::BLACK);
        let _ = self.core.open(b"Files", Rect::new(170, 24, 138, 90), colour::BLUE);
        self.set_status(b"Vintner 0.1 - ready");
    }

    pub fn set_status(&mut self, s: &[u8]) {
        let n = s.len().min(self.status.len());
        self.status[..n].copy_from_slice(&s[..n]);
        self.status_len = n as u8;
    }

    pub fn handle(&mut self, ev: Event) {
        match ev {
            Event::Tick => { self.ticks += 1; }
            Event::Click(x, y) => {
                self.clicks += 1;
                if y < TASKBAR_H {
                    self.set_status(b"Taskbar clicked");
                    return;
                }
                if let Some(id) = self.core.hit(x, y) {
                    let _ = self.core.raise(id);
                    let title = self.core.get(id)
                        .map(|w| &w.title[..w.title_len as usize])
                        .unwrap_or(b"");
                    let mut msg = [0u8; 40];
                    msg[..7].copy_from_slice(b"Focus: ");
                    let n = title.len().min(33);
                    msg[7..7+n].copy_from_slice(&title[..n]);
                    self.set_status(&msg[..7+n]);
                } else {
                    self.set_status(b"No window here");
                }
            }
            Event::Launch { title, body } => {
                let cols = 100 + (self.launches as usize % 3) * 20;
                let area = Rect::new(40 + (self.launches as usize % 4) * 10,
                                     40 + (self.launches as usize % 3) * 20,
                                     cols, 70);
                if self.core.open(title, area, body).is_ok() {
                    self.launches += 1;
                    self.set_status(b"Launched a new window");
                } else {
                    self.set_status(b"Desktop full");
                }
            }
            Event::Close(id) => {
                if self.core.close(id).is_ok() { self.set_status(b"Window closed"); }
            }
        }
    }

    /// Paint through a sink; Vintner draws its taskbar first, then lets
    /// Cider paint windows over the desktop area.
    pub fn paint<C: FnMut(usize, usize, u8)>(&mut self, mut put: C) {
        for y in 0..TASKBAR_H {
            for x in 0..WIDTH { put(x, y, self.core.bar); }
        }
        // status text as a light strip whose length reflects the message
        for x in 0..self.status_len as usize {
            if x < WIDTH { put(x + 2, 3, colour::BRIGHT); }
        }
        // window area starts below the taskbar
        let _ = self.core.paint(|x, y, c| { if y >= TASKBAR_H { put(x, y, c); } });
    }

    pub fn window_count(&self) -> usize { self.core.count }
    pub fn focused(&self) -> Option<u32> { self.core.focused }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boot_creates_windows() {
        let mut s = Shell::new();
        s.boot();
        assert_eq!(s.window_count(), 2);
        assert_eq!(s.focused(), Some(2));
    }

    #[test]
    fn click_focuses_window() {
        let mut s = Shell::new();
        s.boot();
        s.handle(Event::Click(20, 30));
        assert_eq!(s.clicks, 1);
        assert_eq!(&s.status[..s.status_len as usize], b"Focus: Welcome");
    }

    #[test]
    fn taskbar_click_is_not_a_window() {
        let mut s = Shell::new();
        s.boot();
        s.handle(Event::Click(100, 4));
        assert_eq!(&s.status[..s.status_len as usize], b"Taskbar clicked");
    }

    #[test]
    fn click_empty_space() {
        let mut s = Shell::new();
        s.boot();
        s.handle(Event::Click(300, 190));
        assert_eq!(&s.status[..s.status_len as usize], b"No window here");
    }

    #[test]
    fn launch_adds_window() {
        let mut s = Shell::new();
        s.boot();
        s.handle(Event::Launch { title: b"Terminal", body: colour::BLACK });
        assert_eq!(s.window_count(), 3);
        assert_eq!(s.launches, 1);
    }

    #[test]
    fn close_removes_window() {
        let mut s = Shell::new();
        s.boot();
        s.handle(Event::Close(1));
        assert_eq!(s.window_count(), 1);
    }

    #[test]
    fn ticks_accumulate() {
        let mut s = Shell::new();
        for _ in 0..5 { s.handle(Event::Tick); }
        assert_eq!(s.ticks, 5);
    }
}
