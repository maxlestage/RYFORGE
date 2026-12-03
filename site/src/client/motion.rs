//! The motion that CSS cannot do alone: scroll reveals, progress bars, a navigation that
//! hides, parallax, scroll-linked timelines, scroll-spy, counters, scrambled labels,
//! sparks, the cursor, magnetic buttons, 3D tilt, the menu and the copy buttons.
//! Everything degrades to a static page.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{
    Element, HtmlElement, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit,
};

use super::{all, document, later, matches, on, on_passive, reduced_motion, request_frame, window};

pub fn init() {
    let root: HtmlElement = document().document_element().unwrap().unchecked_into();
    intro(&root);
    reveals();
    // Only now may the CSS hide what is not revealed yet: what is already on screen
    // was marked just above, so nothing blinks.
    let _ = root.class_list().add_1("hydrated");
    scroll_state(&root);
    counters();
    scramble();
    copy_buttons();
    toggles(&root);
    spotlight();
    if !reduced_motion() {
        sparks();
    }
    if matches("(hover: hover) and (pointer: fine)") && !reduced_motion() {
        let _ = root.class_list().add_1("has-cursor");
        cursor();
        magnetic();
        tilt();
        hero_mouse();
    }
}

fn set(el: &HtmlElement, name: &str, value: &str) {
    let _ = el.style().set_property(name, value);
}

fn viewport_height() -> f64 {
    window()
        .inner_height()
        .ok()
        .and_then(|h| h.as_f64())
        .unwrap_or(800.0)
}

fn scroll_y() -> f64 {
    window().scroll_y().unwrap_or(0.0)
}

fn observe(
    selector: &str,
    options: &IntersectionObserverInit,
    f: impl Fn(&IntersectionObserverEntry, &IntersectionObserver) + 'static,
) {
    let callback = Closure::<dyn Fn(js_sys::Array, IntersectionObserver)>::new(
        move |entries: js_sys::Array, io: IntersectionObserver| {
            for entry in entries.iter() {
                if let Ok(entry) = entry.dyn_into::<IntersectionObserverEntry>() {
                    f(&entry, &io);
                }
            }
        },
    );
    if let Ok(io) =
        IntersectionObserver::new_with_options(callback.as_ref().unchecked_ref(), options)
    {
        for el in all(selector) {
            io.observe(&el);
        }
    }
    callback.forget();
}

/// Once per visit: on the next pages, the preloader gets out of the way at once. A tap
/// also skips it.
fn intro(root: &HtmlElement) {
    let storage = window().session_storage().ok().flatten();
    let seen = storage
        .as_ref()
        .and_then(|s| s.get_item("ryforge-intro").ok().flatten())
        .is_some();
    if seen || reduced_motion() {
        let _ = root.class_list().add_1("intro-seen");
    } else if let Some(storage) = storage {
        let _ = storage.set_item("ryforge-intro", "1");
    }
    for loader in all(".loader") {
        let root = root.clone();
        on(&loader, "click", move |_: web_sys::Event| {
            let _ = root.class_list().add_1("intro-seen");
        });
    }
}

/// `[data-reveal]` elements appear when they scroll into view.
fn reveals() {
    let height = viewport_height();
    for el in all("[data-reveal]") {
        let rect = el.get_bounding_client_rect();
        if rect.top() < height * 0.92 && rect.bottom() > 0.0 {
            let _ = el.class_list().add_1("in");
        }
    }
    let options = IntersectionObserverInit::new();
    options.set_threshold(&JsValue::from_f64(0.0));
    options.set_root_margin("0px 0px -8% 0px");
    observe("[data-reveal]:not(.in)", &options, |entry, io| {
        if entry.is_intersecting() {
            let target = entry.target();
            let _ = target.class_list().add_1("in");
            io.unobserve(&target);
        }
    });
    // Safety net for browsers that miss an intersection (Safari on iOS while the page
    // scrolls with momentum): every scroll reveals what is already on screen.
    let ticking = Rc::new(Cell::new(false));
    on_passive(&window(), "scroll", move |_: web_sys::Event| {
        if ticking.replace(true) {
            return;
        }
        let ticking = ticking.clone();
        request_frame(move |_| {
            ticking.set(false);
            let height = viewport_height();
            for el in all("[data-reveal]:not(.in)") {
                let rect = el.get_bounding_client_rect();
                if rect.top() < height && rect.bottom() > 0.0 {
                    let _ = el.class_list().add_1("in");
                }
            }
            false
        });
    });
}

/// What the scroll position drives: the progress bar, the navigation (style, hidden
/// while going down), the parallax layers, the hero fading out, the timelines that fill
/// as they are read, and the active link of the navigation.
fn scroll_state(root: &HtmlElement) {
    let nav = all(".nav").into_iter().next();
    let parallax: Vec<(HtmlElement, f64)> = all("[data-parallax]")
        .into_iter()
        .map(|el| {
            let speed = el
                .get_attribute("data-parallax")
                .and_then(|s| s.parse().ok())
                .unwrap_or(0.2);
            (el, speed)
        })
        .collect();
    let timelines: Vec<(HtmlElement, Vec<HtmlElement>)> = all("[data-progress]")
        .into_iter()
        .map(|el| {
            let steps = el
                .query_selector_all("[data-stage], .ext")
                .ok()
                .map(|list| {
                    (0..list.length())
                        .filter_map(|i| list.item(i)?.dyn_into().ok())
                        .collect()
                })
                .unwrap_or_default();
            (el, steps)
        })
        .collect();
    let spy: Vec<(HtmlElement, Option<Element>)> = all("[data-spy]")
        .into_iter()
        .map(|link| {
            let id = link.get_attribute("data-spy").unwrap_or_default();
            let section = document().get_element_by_id(&id);
            (link, section)
        })
        .collect();
    let last = Rc::new(Cell::new(scroll_y()));
    let root = root.clone();
    let update = move || {
        let y = scroll_y();
        let vh = viewport_height();
        let max = (f64::from(document().document_element().unwrap().scroll_height()) - vh).max(1.0);
        set(
            &root,
            "--progress",
            &format!("{:.4}", (y / max).clamp(0.0, 1.0)),
        );
        set(&root, "--hero", &format!("{:.4}", (y / vh).clamp(0.0, 1.0)));
        if let Some(nav) = &nav {
            let list = nav.class_list();
            let _ = list.toggle_with_force("nav--scrolled", y > 24.0);
            let menu_open = root.class_list().contains("menu-open");
            let going_down = y > last.get() + 2.0;
            let going_up = y < last.get() - 2.0;
            if going_down && y > vh * 0.6 && !menu_open {
                let _ = list.add_1("nav--hidden");
            } else if going_up || y < vh * 0.6 {
                let _ = list.remove_1("nav--hidden");
            }
        }
        last.set(y);
        for (el, speed) in &parallax {
            set(el, "--py", &format!("{:.1}px", y * speed));
        }
        for (el, steps) in &timelines {
            let rect = el.get_bounding_client_rect();
            let p = ((vh * 0.7 - rect.top()) / rect.height().max(1.0)).clamp(0.0, 1.0);
            set(el, "--p", &format!("{p:.4}"));
            let n = steps.len().max(1) as f64;
            for (i, step) in steps.iter().enumerate() {
                let _ = step
                    .class_list()
                    .toggle_with_force("is-lit", p * n > i as f64 + 0.15);
            }
        }
        let mark = vh * 0.35;
        let mut current = None;
        for (i, (_, section)) in spy.iter().enumerate() {
            if let Some(section) = section {
                let rect = section.get_bounding_client_rect();
                if rect.top() <= mark && rect.bottom() > mark {
                    current = Some(i);
                }
            }
        }
        for (i, (link, _)) in spy.iter().enumerate() {
            let _ = link
                .class_list()
                .toggle_with_force("is-active", current == Some(i));
        }
    };
    let update = Rc::new(update);
    update();
    let ticking = Rc::new(Cell::new(false));
    let on_scroll = {
        let update = update.clone();
        move |_: web_sys::Event| {
            if ticking.replace(true) {
                return;
            }
            let ticking = ticking.clone();
            let update = update.clone();
            request_frame(move |_| {
                ticking.set(false);
                update();
                false
            });
        }
    };
    on_passive(&window(), "scroll", on_scroll.clone());
    on_passive(&window(), "resize", on_scroll);
}

/// `[data-count]` numbers count up (or down to zero) when they appear.
fn counters() {
    let options = IntersectionObserverInit::new();
    options.set_threshold(&JsValue::from_f64(0.4));
    observe("[data-count]", &options, |entry, io| {
        if !entry.is_intersecting() {
            return;
        }
        let target = entry.target();
        io.unobserve(&target);
        let Some(goal) = target
            .get_attribute("data-count")
            .and_then(|v| v.parse::<f64>().ok())
        else {
            return;
        };
        if reduced_motion() {
            return;
        }
        let from = if goal == 0.0 { 9.0 } else { 0.0 };
        let mut start = None;
        request_frame(move |now| {
            let t0 = *start.get_or_insert(now);
            let t = ((now - t0) / 1600.0).min(1.0);
            let eased = 1.0 - (1.0 - t).powi(3);
            let value = from + (goal - from) * eased;
            target.set_text_content(Some(&format!("{}", value.round() as i64)));
            t < 1.0
        });
    });
}

/// The labels of the sections decode themselves, from random glyphs to their text.
fn scramble() {
    if reduced_motion() {
        return;
    }
    let options = IntersectionObserverInit::new();
    options.set_threshold(&JsValue::from_f64(0.6));
    observe("[data-scramble]", &options, |entry, io| {
        if !entry.is_intersecting() {
            return;
        }
        let target = entry.target();
        io.unobserve(&target);
        let text: Vec<char> = target
            .get_attribute("data-scramble")
            .unwrap_or_default()
            .chars()
            .collect();
        const GLYPHS: &[char] = &[
            '#', '%', '&', '*', '+', '<', '>', '/', '\\', '=', '?', '{', '}', '[', ']', '0', '1',
            'R', 'Y', 'F', 'O', 'G', 'E', '▲', '◆', '█',
        ];
        let mut seed = 17u32;
        let mut start = None;
        request_frame(move |now| {
            let t0 = *start.get_or_insert(now);
            let t = ((now - t0) / 900.0).min(1.0);
            let done = (t * text.len() as f64) as usize;
            let out: String = text
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    if i < done || *c == ' ' {
                        *c
                    } else {
                        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                        GLYPHS[(seed >> 16) as usize % GLYPHS.len()]
                    }
                })
                .collect();
            target.set_text_content(Some(&out));
            t < 1.0
        });
    });
}

/// `[data-copy]` buttons copy their text and say so for a moment.
fn copy_buttons() {
    for button in all("[data-copy]") {
        let target = button.clone();
        on(&button, "click", move |_: web_sys::MouseEvent| {
            let text = target.get_attribute("data-copy").unwrap_or_default();
            let _ = window().navigator().clipboard().write_text(&text);
            let label = target.query_selector(".cmd__label").ok().flatten();
            let before = label.as_ref().and_then(|l| l.text_content());
            if let (Some(label), Some(copied)) = (&label, target.get_attribute("data-copied")) {
                label.set_text_content(Some(&copied));
            }
            let _ = target.class_list().add_1("is-copied");
            let target = target.clone();
            later(1800, move || {
                let _ = target.class_list().remove_1("is-copied");
                if let (Some(label), Some(before)) = (label, before) {
                    label.set_text_content(Some(&before));
                }
            });
        });
    }
}

/// The menu of small screens: the burger opens it, a link or Escape closes it.
fn toggles(root: &HtmlElement) {
    let set_open = {
        let root = root.clone();
        move |open: bool| {
            let _ = root.class_list().toggle_with_force("menu-open", open);
            for button in all("[data-toggle-menu]") {
                let _ = button.set_attribute("aria-expanded", &open.to_string());
            }
        }
    };
    for button in all("[data-toggle-menu]") {
        let root = root.clone();
        let set_open = set_open.clone();
        on(&button, "click", move |_: web_sys::MouseEvent| {
            set_open(!root.class_list().contains("menu-open"));
        });
    }
    for link in all(".menu a") {
        let set_open = set_open.clone();
        on(&link, "click", move |_: web_sys::MouseEvent| {
            set_open(false)
        });
    }
    on(&document(), "keydown", move |e: web_sys::KeyboardEvent| {
        if e.key() == "Escape" {
            set_open(false);
        }
    });
}

/// The light of the cards follows the finger or the pointer.
fn spotlight() {
    for card in all(".card, .cnb, .idcard, .eco") {
        let target = card.clone();
        on_passive(&card, "pointermove", move |e: web_sys::PointerEvent| {
            let rect = target.get_bounding_client_rect();
            let x = (f64::from(e.client_x()) - rect.left()) / rect.width().max(1.0) * 100.0;
            let y = (f64::from(e.client_y()) - rect.top()) / rect.height().max(1.0) * 100.0;
            set(&target, "--mx", &format!("{x:.1}%"));
            set(&target, "--my", &format!("{y:.1}%"));
        });
    }
}

/// Sparks: a tap on the hero throws a burst where it lands, and the forge strikes by
/// itself while it is on screen.
fn sparks() {
    for hero in all(".hero, .cta, .nf") {
        on_passive(&hero, "pointerdown", move |e: web_sys::PointerEvent| {
            burst(f64::from(e.client_x()), f64::from(e.client_y()), 16);
        });
    }
    let Some(core) = all("[data-forge]").into_iter().next() else {
        return;
    };
    fn strike(core: HtmlElement) {
        let next = core.clone();
        if !document().hidden() && scroll_y() < viewport_height() {
            let rect = core.get_bounding_client_rect();
            let _ = core.class_list().remove_1("is-striking");
            let _ = core.offset_width();
            let _ = core.class_list().add_1("is-striking");
            burst(
                rect.left() + rect.width() / 2.0,
                rect.top() + rect.height() / 2.0,
                12,
            );
        }
        later(2600, move || strike(next));
    }
    later(1800, move || strike(core));
}

thread_local! {
    static SEED: Cell<u32> = const { Cell::new(2024) };
}

fn random() -> f64 {
    SEED.with(|s| {
        let v = s.get().wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        s.set(v);
        f64::from(v >> 8) / f64::from(1u32 << 24)
    })
}

/// `count` sparks fly from (`x`, `y`) on the screen, then the burst removes itself.
fn burst(x: f64, y: f64, count: usize) {
    let doc = document();
    let Ok(layer) = doc.create_element("div") else {
        return;
    };
    let layer: HtmlElement = layer.unchecked_into();
    layer.set_class_name("burst");
    let _ = layer.set_attribute("aria-hidden", "true");
    set(&layer, "left", &format!("{x:.0}px"));
    set(&layer, "top", &format!("{y:.0}px"));
    for _ in 0..count {
        if let Ok(spark) = doc.create_element("span") {
            let spark: HtmlElement = spark.unchecked_into();
            let angle = random() * 360.0;
            let distance = 40.0 + random() * 90.0;
            let size = 2.0 + random() * 4.0;
            let hue = 20.0 + random() * 30.0;
            let _ = spark.set_attribute(
                "style",
                &format!(
                    "--a:{angle:.0}deg;--r:{distance:.0}px;--s:{size:.1}px;--h:{hue:.0};--t:{:.0}ms",
                    500.0 + random() * 500.0
                ),
            );
            let _ = layer.append_child(&spark);
        }
    }
    if let Some(body) = doc.body() {
        let _ = body.append_child(&layer);
    }
    later(1100, move || layer.remove());
}

/// The cursor: a dot that follows the pointer and a ring that catches up with it.
fn cursor() {
    let Some(el) = all(".cursor").into_iter().next() else {
        return;
    };
    let target = Rc::new(Cell::new((-100.0, -100.0)));
    let ring = Rc::new(RefCell::new((-100.0_f64, -100.0_f64)));
    {
        let target = target.clone();
        let el = el.clone();
        on_passive(&window(), "pointermove", move |e: web_sys::PointerEvent| {
            let (x, y) = (f64::from(e.client_x()), f64::from(e.client_y()));
            target.set((x, y));
            set(&el, "--x", &format!("{x:.1}px"));
            set(&el, "--y", &format!("{y:.1}px"));
            let hover = e
                .target()
                .and_then(|t| t.dyn_into::<Element>().ok())
                .and_then(|t| {
                    t.closest("a, button, [data-tilt], [data-forge]")
                        .ok()
                        .flatten()
                })
                .is_some();
            let _ = el.class_list().toggle_with_force("cursor--hover", hover);
        });
    }
    for (event, down) in [("pointerdown", true), ("pointerup", false)] {
        let el = el.clone();
        on_passive(&window(), event, move |_: web_sys::PointerEvent| {
            let _ = el.class_list().toggle_with_force("cursor--down", down);
        });
    }
    request_frame(move |_| {
        let (tx, ty) = target.get();
        let mut r = ring.borrow_mut();
        r.0 += (tx - r.0) * 0.18;
        r.1 += (ty - r.1) * 0.18;
        set(&el, "--rx", &format!("{:.1}px", r.0));
        set(&el, "--ry", &format!("{:.1}px", r.1));
        true
    });
}

/// `[data-magnetic]` buttons lean towards the pointer.
fn magnetic() {
    for el in all("[data-magnetic]") {
        let target = el.clone();
        on_passive(&el, "pointermove", move |e: web_sys::PointerEvent| {
            let rect = target.get_bounding_client_rect();
            let dx = f64::from(e.client_x()) - (rect.left() + rect.width() / 2.0);
            let dy = f64::from(e.client_y()) - (rect.top() + rect.height() / 2.0);
            set(&target, "--tx", &format!("{:.1}px", dx * 0.3));
            set(&target, "--ty", &format!("{:.1}px", dy * 0.4));
        });
        let target = el.clone();
        on_passive(&el, "pointerleave", move |_: web_sys::PointerEvent| {
            set(&target, "--tx", "0px");
            set(&target, "--ty", "0px");
        });
    }
}

/// `[data-tilt]` cards turn in 3D under the pointer.
fn tilt() {
    for el in all("[data-tilt]") {
        let target = el.clone();
        on_passive(&el, "pointermove", move |e: web_sys::PointerEvent| {
            let rect = target.get_bounding_client_rect();
            let x = (f64::from(e.client_x()) - rect.left()) / rect.width().max(1.0) - 0.5;
            let y = (f64::from(e.client_y()) - rect.top()) / rect.height().max(1.0) - 0.5;
            set(&target, "--ry", &format!("{:.2}deg", x * 10.0));
            set(&target, "--rx", &format!("{:.2}deg", -y * 10.0));
            let _ = target.class_list().add_1("is-tilting");
        });
        let target = el.clone();
        on_passive(&el, "pointerleave", move |_: web_sys::PointerEvent| {
            set(&target, "--ry", "0deg");
            set(&target, "--rx", "0deg");
            let _ = target.class_list().remove_1("is-tilting");
        });
    }
}

/// The hero layers drift with the pointer.
fn hero_mouse() {
    for hero in all(".hero") {
        let target = hero.clone();
        on_passive(&hero, "pointermove", move |e: web_sys::PointerEvent| {
            let rect = target.get_bounding_client_rect();
            let x = (f64::from(e.client_x()) - rect.left()) / rect.width().max(1.0) - 0.5;
            let y = (f64::from(e.client_y()) - rect.top()) / rect.height().max(1.0) - 0.5;
            set(&target, "--hx", &format!("{x:.3}"));
            set(&target, "--hy", &format!("{y:.3}"));
        });
    }
}
