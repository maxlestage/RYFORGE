//! The interactive parts of the site. Each island renders on the server like any view
//! and, compiled to WebAssembly, hydrates in the browser from the same code.

use paquets::prelude::*;

use crate::i18n::Lang;
use crate::icons::icon;
use crate::routes::link;

fn lang(props: &str) -> Lang {
    Lang::parse(props.split(':').next().unwrap_or("")).unwrap_or(Lang::En)
}

/// Every island, registered under the name used by [`island`].
pub const ISLANDS: [(&str, paquets::active::IslandFn); 2] =
    [("terminal", terminal), ("picker", picker)];

// ----- Terminal -----------------------------------------------------------------------

/// The command typed in the terminal.
pub const COMMAND: &str = "git push heroku main";
/// Ticks between the end of the command and the first line of the log.
const PAUSE: usize = 12;
/// Ticks between two lines of the log.
const LINE: usize = 13;
/// Lines of the log.
pub const LOG_LINES: usize = 7;

/// Ticks of the whole session.
pub const fn total() -> usize {
    COMMAND.len() + PAUSE + LINE * LOG_LINES
}

/// What is on screen after `tick` ticks: the characters of the command typed, and the
/// lines of the log shown.
pub fn visible(tick: usize) -> (usize, usize) {
    let typed = tick.min(COMMAND.len());
    let start = COMMAND.len() + PAUSE;
    let lines = if tick < start {
        0
    } else {
        ((tick - start) / LINE + 1).min(LOG_LINES)
    };
    (typed, lines)
}

/// A terminal that types `git push heroku main` and the build log of RYFORGE when it
/// scrolls into view. Without WebAssembly, the whole session is shown.
pub fn terminal(props: &str) -> Node {
    let t = lang(props).texts();
    let tick = use_state(total());
    let label = std::iter::once(format!("$ {COMMAND}"))
        .chain(t.term_log.iter().map(|l| (*l).to_owned()))
        .collect::<Vec<_>>()
        .join("\n");
    let rows = t.term_log.iter().enumerate().map(move |(i, line)| {
        let row = span()
            .class("term__line")
            .class_if("is-on", move || visible(tick.get()).1 > i)
            .text(*line);
        if i + 1 == LOG_LINES {
            row.class("term__line--ok")
        } else {
            row
        }
    });
    div()
        .class("window terminal")
        .attr("data-reveal", "")
        .on_mount(move |_el| {
            #[cfg(target_arch = "wasm32")]
            crate::client::terminal::start(_el, tick);
        })
        .child(
            div()
                .class("window__bar")
                .child(span().class("window__dot"))
                .child(span().class("window__dot"))
                .child(span().class("window__dot"))
                .child(em().child(icon("terminal")).text(t.term_title))
                .child(
                    button()
                        .class("term__replay")
                        .attr("type", "button")
                        .class_if("is-visible", move || tick.get() >= total())
                        .on_click(move |_| {
                            #[cfg(target_arch = "wasm32")]
                            crate::client::terminal::replay(tick);
                        })
                        .child(icon("replay"))
                        .child(span().text(t.term_replay)),
                ),
        )
        .child(
            div()
                .class("term__progress")
                .attr("aria-hidden", "true")
                .attr_dyn("style", move || {
                    format!("--p:{:.3}", tick.get() as f64 / total() as f64)
                }),
        )
        .child(
            pre()
                .class("term")
                .attr("aria-label", label)
                .child(
                    span()
                        .class("term__line is-on")
                        .child(span().class("term__prompt").text("$ "))
                        .child(span().class("term__cmd").text_dyn(move || {
                            COMMAND.chars().take(visible(tick.get()).0).collect()
                        }))
                        .child(
                            span()
                                .class("caret")
                                .attr("aria-hidden", "true")
                                .bool_attr("hidden", move || visible(tick.get()).1 > 0),
                        ),
                )
                .children(rows)
                .child(
                    span()
                        .class("term__line term__line--end")
                        .class_if("is-on", move || tick.get() >= total())
                        .child(span().class("term__prompt").text("$ "))
                        .child(span().class("caret").attr("aria-hidden", "true")),
                ),
        )
        .child(p().class("term__note").text(t.term_note))
        .into()
}

// ----- Language picker ----------------------------------------------------------------

/// The three languages as large links. With the `auto` prop (`en:auto`), the browser
/// opens the language of the visitor at once (the root of the static site, which has no
/// server to read `Accept-Language`).
pub fn picker(props: &str) -> Node {
    let auto = props.ends_with(":auto");
    nav()
        .class("picker")
        .attr("aria-label", lang(props).texts().lang_aria)
        .on_mount(move |_el| {
            #[cfg(target_arch = "wasm32")]
            if auto {
                crate::client::open_preferred_language();
            }
            let _ = auto;
        })
        .children(Lang::ALL.iter().enumerate().map(|(i, l)| {
            a().class("picker__lang")
                .href(link(&format!("/{}/", l.code())))
                .attr("hreflang", l.code())
                .attr("lang", l.code())
                .style(format!("--i:{i}"))
                .child(span().class("picker__code").text(l.code().to_uppercase()))
                .child(span().class("picker__name").text(l.name()))
                .child(span().class("picker__hint").text(l.texts().pick_title))
                .child(icon("arrow"))
        }))
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_session_types_then_prints() {
        assert_eq!(visible(0), (0, 0));
        assert_eq!(visible(COMMAND.len()), (COMMAND.len(), 0));
        assert_eq!(visible(COMMAND.len() + PAUSE), (COMMAND.len(), 1));
        assert_eq!(visible(total()), (COMMAND.len(), LOG_LINES));
        assert_eq!(visible(total() * 2), (COMMAND.len(), LOG_LINES));
    }

    #[test]
    fn islands_render_on_the_server() {
        let html = terminal("fr").render();
        assert!(html.contains("git push heroku main"));
        assert!(html.contains("RYFORGE · application Rythme détectée"));
        // The command, every line of the log and the final prompt.
        assert_eq!(html.matches("is-on").count(), 2 + LOG_LINES);
        let picker = picker("en:auto").render();
        for code in ["/en/", "/fr/", "/es/"] {
            assert!(picker.contains(&format!("href=\"{code}\"")));
        }
    }
}
